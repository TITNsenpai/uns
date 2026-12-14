use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use uns_lib::audio::downloads::{
    migrate_audio_folder, spawn_tafsir_fetch, BackgroundEvent, DownloadManager,
};
use uns_lib::audio::hifz::{HifzAction, HifzTrainer};
use uns_lib::audio::sync::{SyncEngine, SyncKind};
use uns_lib::data::prayer::{
    compute_prayer_times_for_date, format_countdown_ar, format_minutes_12h_ar, PRAYER_CITIES,
};
use uns_lib::data::to_arabic_digits;
use uns_lib::ui::state_ui::format_mm_ss;
use uns_lib::ui::widgets::word_u16_range;

fn fresh_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("uns_m4_{label}_{}_{}", std::process::id(), nanos));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn test_sync_to_ayah_timings_drives_hifz_multi_ayah_repeat_loop() {
    let raw = r#"{
        "audio_file": {
            "audio_url": "https://verses.quran.com/Alafasy/mp3/001.mp3",
            "duration": 4600,
            "timestamps": [
                {"verse_key": "1:1", "timestamp_from": 0, "timestamp_to": 2000, "segments": [[1, 0, 1000], [2, 1000, 2000]]},
                {"verse_key": "1:2", "timestamp_from": 2000, "timestamp_to": 4500, "segments": [[1, 2000, 3200], [2, 3200, 4500]]}
            ]
        }
    }"#;

    let mut sync = SyncEngine::new();
    assert!(sync.load_quran_com_json(raw));
    assert_eq!(sync.kind, SyncKind::Word);
    assert!(sync.ayah_timings.is_empty());

    let timings = sync.to_ayah_timings();
    assert_eq!(timings.len(), 2);
    assert_eq!(timings[0].ayah, 1);
    assert_eq!(timings[1].ayah, 2);

    let mut hifz = HifzTrainer::new();
    hifz.configure(1, 1, 2, 2, 0);
    let start_ms = hifz.start(timings).expect("word-sync fallback must start Hifz");
    assert!((start_ms - 0.0).abs() < 0.01);
    assert!(hifz.active);
    assert_eq!(hifz.current_ayah, 1);
    assert_eq!(hifz.current_rep, 1);

    // End of ayah 1, rep 1 -> repeat ayah 1 (rep 2)
    match hifz.tick(1950.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 0.0).abs() < 0.01),
        _ => panic!("expected SeekMs back to ayah 1 start"),
    }
    assert_eq!(hifz.current_ayah, 1);
    assert_eq!(hifz.current_rep, 2);

    // End of ayah 1, rep 2 -> advance to ayah 2, rep 1
    match hifz.tick(1950.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 2000.0).abs() < 0.01),
        _ => panic!("expected SeekMs to ayah 2 start"),
    }
    assert_eq!(hifz.current_ayah, 2);
    assert_eq!(hifz.current_rep, 1);

    // End of ayah 2, rep 1 -> repeat ayah 2 (rep 2)
    match hifz.tick(4450.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 2000.0).abs() < 0.01),
        _ => panic!("expected SeekMs back to ayah 2 start"),
    }
    assert_eq!(hifz.current_ayah, 2);
    assert_eq!(hifz.current_rep, 2);

    // End of ayah 2, rep 2 -> wrap back to from_ayah (ayah 1, rep 1)
    match hifz.tick(4450.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 0.0).abs() < 0.01),
        _ => panic!("expected SeekMs wrap to from_ayah"),
    }
    assert_eq!(hifz.current_ayah, 1);
    assert_eq!(hifz.current_rep, 1);

    // Pause delay path + clean stop()
    hifz.configure(1, 1, 2, 2, 1);
    match hifz.tick(1950.0) {
        HifzAction::PauseAudio => assert!(hifz.waiting_delay),
        _ => panic!("expected PauseAudio when pause_seconds > 0"),
    }
    hifz.stop();
    assert!(!hifz.active);
    assert!(!hifz.waiting_delay);
}

#[test]
fn test_arabic_digits_bidi_and_word_u16_range() {
    assert_eq!(to_arabic_digits("07:17"), "٠٧:١٧");
    assert_eq!(to_arabic_digits("-120 ms"), "-١٢٠ ms");
    assert_eq!(to_arabic_digits("آية 282"), "آية ٢٨٢");

    assert_eq!(to_arabic_digits(&format_mm_ss(0.0)), "٠:٠٠");
    assert_eq!(to_arabic_digits(&format_mm_ss(-10.0)), "٠:٠٠");
    assert_eq!(to_arabic_digits(&format_mm_ss(f64::NAN)), "٠:٠٠");
    assert_eq!(to_arabic_digits(&format_mm_ss(437.9)), "٧:١٧");

    assert_eq!(format_minutes_12h_ar(0), "١٢:٠٠ ص");
    assert_eq!(format_minutes_12h_ar(720), "١٢:٠٠ م");
    assert_eq!(format_minutes_12h_ar(13 * 60 + 5), "٠١:٠٥ م");
    assert_eq!(format_countdown_ar(45), "٤٥ د");
    assert_eq!(format_countdown_ar(125), "٢ س ٥ د");

    // Verify UTF-16 ranges handle irregular whitespace and skip standalone Quranic pause marks
    let ayah = "  بِسْمِ  ٱللَّهِ\tٱلرَّحْمَٰنِ \u{06D6} ٱلرَّحِيمِ ";
    let u16_slice = |pos: u32, len: u32| -> String {
        let units: Vec<u16> = ayah.encode_utf16().collect();
        String::from_utf16(&units[pos as usize..(pos + len) as usize]).unwrap()
    };

    let (p1, l1) = word_u16_range(ayah, 1).unwrap();
    assert_eq!(u16_slice(p1, l1), "بِسْمِ");
    let (p2, l2) = word_u16_range(ayah, 2).unwrap();
    assert_eq!(u16_slice(p2, l2), "ٱللَّهِ");
    let (p3, l3) = word_u16_range(ayah, 3).unwrap();
    assert_eq!(u16_slice(p3, l3), "ٱلرَّحْمَٰنِ");
    // Standalone waqf mark \u{06D6} is skipped, so word 4 is ٱلرَّحِيمِ
    let (p4, l4) = word_u16_range(ayah, 4).unwrap();
    assert_eq!(u16_slice(p4, l4), "ٱلرَّحِيمِ");
    assert!(word_u16_range(ayah, 5).is_none());
}

#[test]
fn test_prayer_times_and_dial_geometry_invariants() {
    let cities = ["cairo", "makkah", "london", "casablanca"];
    let dates = [(2026, 12, 7), (2026, 7, 15)];
    let utc_hours = [0, 6, 12, 18, 23];

    for city in cities {
        assert!(PRAYER_CITIES.iter().any(|c| c.id == city));
        for (y, m, d) in dates {
            for uh in utc_hours {
                let pt = compute_prayer_times_for_date(city, y, m, d, uh, 30, 0);
                assert_eq!(pt.items.len(), 6);
                assert!(pt.next_index < 6);
                assert!(pt.remaining_mins >= 0);
                assert!(pt.now_angle_deg >= 0.0 && pt.now_angle_deg < 360.0);
                for item in &pt.items {
                    assert!(item.angle_deg >= 0.0 && item.angle_deg < 360.0);
                }
                for w in pt.items.windows(2) {
                    assert!(
                        w[0].minutes < w[1].minutes,
                        "{city} {y}-{m}-{d} {uh}:30 {} ({}) >= {} ({})",
                        w[0].id,
                        w[0].minutes,
                        w[1].id,
                        w[1].minutes
                    );
                }
            }
        }
    }

    // Dial vs bottom strip collision invariant across min window height (580) to 4K (2160)
    for win_h in [580.0_f32, 650.0, 760.0, 1080.0, 2160.0] {
        let ph = (win_h - 224.0).clamp(340.0, 580.0);
        let py = 64.0_f32;
        let dial_r = ((ph - 236.0) * 0.5).clamp(70.0, 142.0);
        let dial_cy = py + 82.0 + dial_r;
        let strip_y = py + ph - 82.0;
        let dial_bottom = dial_cy + dial_r;
        assert!(
            dial_bottom < strip_y,
            "dial_bottom ({dial_bottom}) overlapped strip_y ({strip_y}) at win_h={win_h}"
        );
    }
}

#[test]
fn test_download_manager_part_retention_and_tafsir_fail_events() {
    let data_dir = fresh_temp_dir("dl_tafsir");
    let audio_root = data_dir.join("audio_cache");
    let reciter_dir = audio_root.join("118_118");
    fs::create_dir_all(&reciter_dir).unwrap();

    // Pre-existing partial download (.mp3.part) must never be treated as completed .mp3
    let part_file = reciter_dir.join("001.mp3.part");
    let final_file = reciter_dir.join("001.mp3");
    fs::write(&part_file, vec![0xAAu8; 2048]).unwrap();

    assert!(DownloadManager::list_cached_surahs(&data_dir, None, "118_118").is_empty());
    assert!(DownloadManager::cached_audio_path(&data_dir, None, "118_118", 1).is_none());

    // Small/corrupt .mp3 (<= 1024 bytes) is rejected by cached_audio_path; >1024 is accepted
    let small_mp3 = reciter_dir.join("002.mp3");
    fs::write(&small_mp3, vec![0xBBu8; 512]).unwrap();
    assert!(DownloadManager::cached_audio_path(&data_dir, None, "118_118", 2).is_none());
    let valid_mp3 = reciter_dir.join("003.mp3");
    fs::write(&valid_mp3, vec![0xCCu8; 2048]).unwrap();
    assert_eq!(
        DownloadManager::cached_audio_path(&data_dir, None, "118_118", 3).as_ref(),
        Some(&valid_mp3)
    );

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let mut dm = DownloadManager::new();
    let (tx, rx) = channel::<BackgroundEvent>();

    // Invalid/untrusted URL must reject cleanly, keep .mp3.part intact, and never rename to .mp3
    dm.spawn_download(
        &rt,
        data_dir.clone(),
        None,
        "118_118".into(),
        1,
        "http://127.0.0.1:9/001.mp3".into(),
        tx.clone(),
    );
    match rx.recv_timeout(Duration::from_secs(2)).unwrap() {
        BackgroundEvent::Toast(_) => {}
        other => panic!("expected Toast on invalid URL, got {other:?}"),
    }
    assert!(part_file.exists(), ".mp3.part must be retained on rejection");
    assert!(!final_file.exists(), ".mp3 must NOT be created on error");
    assert!(dm.active.lock().unwrap().is_empty());

    // Already-cached .mp3 emits completed immediately without network
    dm.spawn_download(
        &rt,
        data_dir.clone(),
        None,
        "118_118".into(),
        3,
        "https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/3.mp3".into(),
        tx.clone(),
    );
    match rx.recv_timeout(Duration::from_secs(2)).unwrap() {
        BackgroundEvent::DownloadUpdate(p) => assert_eq!(p.status, "completed"),
        other => panic!("expected completed DownloadUpdate, got {other:?}"),
    }

    // Audio folder migration moves .mp3 files without promoting .mp3.part
    let new_audio_root = data_dir.join("audio_migrated");
    migrate_audio_folder(&audio_root, &new_audio_root);
    assert!(new_audio_root.join("118_118").join("003.mp3").exists());
    assert!(!new_audio_root.join("118_118").join("001.mp3").exists());
    assert!(part_file.exists(), ".mp3.part should remain in place");

    // Tafsir fetch: invalid surah (0 and 115) deterministically emits TafsirLoadFailed offline
    spawn_tafsir_fetch(&rt, data_dir.clone(), 0, tx.clone());
    match rx.recv_timeout(Duration::from_secs(2)).unwrap() {
        BackgroundEvent::TafsirLoadFailed(s) => assert_eq!(s, 0),
        other => panic!("expected TafsirLoadFailed(0), got {other:?}"),
    }
    spawn_tafsir_fetch(&rt, data_dir.clone(), 115, tx.clone());
    match rx.recv_timeout(Duration::from_secs(2)).unwrap() {
        BackgroundEvent::TafsirLoadFailed(s) => assert_eq!(s, 115),
        other => panic!("expected TafsirLoadFailed(115), got {other:?}"),
    }

    // Tafsir fetch from valid local cache emits TafsirLoaded and updates count_cached_tafsir
    let tafsir_dir = data_dir.join("cache").join("tafsir");
    fs::create_dir_all(&tafsir_dir).unwrap();
    fs::write(
        tafsir_dir.join("1.json"),
        r#"[{"n":1,"t":"تفسير الفاتحة"}]"#,
    )
    .unwrap();
    assert_eq!(DownloadManager::count_cached_tafsir(&data_dir), 1);
    spawn_tafsir_fetch(&rt, data_dir.clone(), 1, tx);
    match rx.recv_timeout(Duration::from_secs(2)).unwrap() {
        BackgroundEvent::TafsirLoaded(s, items) => {
            assert_eq!(s, 1);
            assert_eq!(items, vec![(1, "تفسير الفاتحة".to_string())]);
        }
        other => panic!("expected TafsirLoaded(1), got {other:?}"),
    }

    drop(rt);
    let _ = fs::remove_dir_all(&data_dir);
}
