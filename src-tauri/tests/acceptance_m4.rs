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

#[test]
fn test_hifz_trainer_update_timings_on_sync_upgrade() {
    use uns_lib::audio::sync::AyahTimingEntry;

    let mut hifz = HifzTrainer::new();
    hifz.configure(1, 1, 2, 2, 0);
    let initial_estimated = vec![
        AyahTimingEntry { ayah: 1, start_time: 0.0, end_time: 5000.0 },
        AyahTimingEntry { ayah: 2, start_time: 5000.0, end_time: 10000.0 },
    ];
    let s0 = hifz.start(initial_estimated).unwrap();
    assert!((s0 - 0.0).abs() < 0.01);

    // Upgrade timings mid-session (e.g. VadReady / SyncDataLoaded arrived)
    let upgraded_vad = vec![
        AyahTimingEntry { ayah: 1, start_time: 0.0, end_time: 3000.0 },
        AyahTimingEntry { ayah: 2, start_time: 3000.0, end_time: 7500.0 },
    ];
    hifz.update_timings(upgraded_vad);

    // At 2950ms, old estimate wouldn't trigger repeat, but upgraded timing triggers repeat!
    match hifz.tick(2950.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 0.0).abs() < 0.01),
        _ => panic!("expected SeekMs after HifzTrainer::update_timings"),
    }
    assert_eq!(hifz.current_rep, 2);

    // Rep 2 ends at 3000ms -> advances to ayah 2 starting at 3000ms
    match hifz.tick(2950.0) {
        HifzAction::SeekMs(ms) => assert!((ms - 3000.0).abs() < 0.01),
        _ => panic!("expected SeekMs to updated ayah 2 start_time"),
    }
    assert_eq!(hifz.current_ayah, 2);
}

#[test]
fn test_delete_cached_and_migrate_handle_sidecars() {
    use uns_lib::storage::{
        audio_master_sidecar_path, vad_sync_file_path, write_audio_master_sidecar,
        AudioMasterSidecar,
    };

    let data_dir = fresh_temp_dir("sidecar_lifecycle");
    let audio_root = data_dir.join("audio_cache");
    let rec_dir = audio_root.join("112_112");
    fs::create_dir_all(&rec_dir).unwrap();

    let mp3 = rec_dir.join("018.mp3");
    let vad_local = rec_dir.join("018.vad.json");
    let vad_cache = vad_sync_file_path(&data_dir, "112_112", 18).unwrap();
    fs::create_dir_all(vad_cache.parent().unwrap()).unwrap();

    fs::write(&mp3, vec![0xCCu8; 2048]).unwrap();
    fs::write(&vad_local, r#"[{"ayah":1,"start_time":0,"end_time":1000}]"#).unwrap();
    fs::write(&vad_cache, r#"[{"ayah":1,"start_time":0,"end_time":1000}]"#).unwrap();
    write_audio_master_sidecar(
        &audio_root,
        "112_112",
        18,
        &AudioMasterSidecar {
            source: "quran_com".into(),
            audio_url: "https://download.quranicaudio.com/qdc/minshawi/murattal/18.mp3".into(),
            quran_com_id: Some(9),
            timing_id: Some(112),
        },
    )
    .unwrap();

    let sidecar_path = audio_master_sidecar_path(&audio_root, "112_112", 18).unwrap();
    assert!(sidecar_path.exists());

    // Migrate moves .mp3, .master.json, and .vad.json together
    let migrated_root = data_dir.join("audio_migrated");
    migrate_audio_folder(&audio_root, &migrated_root);
    assert!(migrated_root.join("112_112").join("018.mp3").exists());
    assert!(migrated_root.join("112_112").join("018.master.json").exists());
    assert!(migrated_root.join("112_112").join("018.vad.json").exists());

    // delete_cached removes .mp3, .master.json, .vad.json, and sync_cache/vad_*.json
    let custom_str = migrated_root.to_string_lossy().into_owned();
    DownloadManager::delete_cached(&data_dir, Some(&custom_str), "112_112", 18);
    assert!(!migrated_root.join("112_112").join("018.mp3").exists());
    assert!(!migrated_root.join("112_112").join("018.master.json").exists());
    assert!(!migrated_root.join("112_112").join("018.vad.json").exists());
    assert!(!vad_cache.exists());

    let _ = fs::remove_dir_all(&data_dir);
}

#[test]
fn test_reciter_meta_and_vad_cache_integration() {
    use std::sync::atomic::AtomicBool;
    use uns_lib::audio::vad::{
        align_ayahs_from_rms_frames, load_cached_vad_timings, save_cached_vad_timings,
        stream_rms_frames_from_samples,
    };
    use uns_lib::data::quran::Ayah;
    use uns_lib::data::reciter_meta::{fallback_reciters, normalize_legacy_reciter_id};
    use uns_lib::storage::validate_audio_url;

    assert_eq!(normalize_legacy_reciter_id("cur_islam_sobhi"), "253_253");
    let recs = fallback_reciters();
    assert!(recs.iter().any(|r| r.id == "118_118" && r.timing_id == Some(118)));
    assert!(recs.iter().any(|r| r.id == "112_112" && r.quran_com_id == Some(9) && r.timing_id == Some(112)));
    assert!(recs.iter().any(|r| r.id == "112_113" && r.quran_com_id == Some(8) && r.timing_id.is_none()));
    assert!(recs.iter().any(|r| r.id == "12_12" && r.timing_id == Some(12)));
    assert!(recs.iter().any(|r| r.id == "253_253"));
    assert!(validate_audio_url("https://everyayah.com/data/Minshawy_Murattal_128kbps/001001.mp3").is_ok());
    assert!(validate_audio_url("https://audio.qurancdn.com/Alafasy/mp3/001.mp3").is_ok());

    let data_dir = fresh_temp_dir("vad_cache_e2e");
    let sr = 16_000usize;
    let total_samples = sr * 18;
    let mut pcm = Vec::with_capacity(total_samples);
    for i in 0..total_samples {
        let t_ms = (i as f64 / sr as f64) * 1000.0;
        if (7700.0..=8300.0).contains(&t_ms) {
            pcm.push(0.001_f32);
        } else {
            let ph = 2.0 * std::f64::consts::PI * 240.0 * (i as f64 / sr as f64);
            pcm.push((ph.sin() * 0.4) as f32);
        }
    }
    let cancel = AtomicBool::new(false);
    let frames = stream_rms_frames_from_samples(pcm.into_iter(), 1, sr, &cancel).unwrap();
    let ayahs = vec![
        Ayah { n: 1, t: "قُلْ هُوَ اللَّهُ أَحَدٌ".into(), p: 604, j: 30 },
        Ayah { n: 2, t: "اللَّهُ الصَّمَدُ لَمْ يَلِدْ وَلَمْ يُولَدْ".into(), p: 604, j: 30 },
    ];
    let aligned = align_ayahs_from_rms_frames(112, &ayahs, &frames).unwrap();
    save_cached_vad_timings(&data_dir, "cur_omar_hisham", 112, &aligned).unwrap();
    let loaded = load_cached_vad_timings(&data_dir, "cur_omar_hisham", 112).unwrap();
    assert_eq!(loaded, aligned);

    let mut eng = SyncEngine::new();
    assert!(eng.load_vad_timings(&loaded));
    assert_eq!(eng.kind, SyncKind::Vad);
    assert_eq!(eng.evaluate_scaled(112, 4.0, 0, Some(60.0)).unwrap().ayah_num, 1);

    let _ = fs::remove_dir_all(&data_dir);
}

#[test]
fn test_vad_tight_duration_286_ayahs_in_30s_monotonic() {
    use uns_lib::audio::vad::{align_ayahs_from_rms_frames, VadAudioFrames};
    use uns_lib::data::quran::Ayah;

    let frame_ms = 40.0;
    let total_frames = (30_000.0 / frame_ms) as usize;
    let mut frames = vec![0.35_f32; total_frames];
    // Inject a clean Bismillah silence valley around 4200ms (frames 98..112)
    for f in &mut frames[98..112] {
        *f = 0.001;
    }
    let vad = VadAudioFrames {
        frame_ms,
        total_duration_ms: 30_000.0,
        frames,
    };
    let ayahs: Vec<Ayah> = (1..=286)
        .map(|n| Ayah {
            n,
            t: "قُلْ هُوَ اللَّهُ أَحَدٌ".into(),
            p: 2,
            j: 1,
        })
        .collect();

    let aligned = align_ayahs_from_rms_frames(2, &ayahs, &vad).unwrap();
    assert_eq!(aligned.len(), 287);
    assert_eq!(aligned[0].ayah, 0);
    for (idx, entry) in aligned.iter().enumerate() {
        assert!(entry.start_time >= 0.0);
        assert!(entry.start_time < entry.end_time);
        assert!(entry.end_time <= 30_000.0);
        if idx > 0 {
            assert_eq!(entry.ayah, idx as u16);
        }
    }
    for w in aligned.windows(2) {
        assert!(w[0].end_time <= w[1].start_time);
    }

    let mut eng = SyncEngine::new();
    assert!(eng.load_vad_timings(&aligned));
    assert_eq!(eng.kind, SyncKind::Vad);
}

#[test]
fn test_non_timed_reciter_253_253_estimated_hifz_and_khatma_timings() {
    use uns_lib::data::quran::Ayah;
    use uns_lib::data::reciter_meta::fallback_reciters;

    let recs = fallback_reciters();
    let islam = recs
        .iter()
        .find(|r| r.id == "253_253")
        .expect("253_253 must exist in fallback_reciters");
    assert!(islam.quran_com_id.is_none());
    assert!(islam.timing_id.is_none());

    // Non-timed reciters build Estimated timings synchronously in load_current_surah
    let ayahs = vec![
        Ayah { n: 1, t: "الْحَمْدُ لِلَّهِ رَبِّ الْعَالَمِينَ".into(), p: 1, j: 1 },
        Ayah { n: 2, t: "الرَّحْمَٰنِ الرَّحِيمِ".into(), p: 1, j: 1 },
        Ayah { n: 3, t: "مَالِكِ يَوْمِ الدِّينِ".into(), p: 1, j: 1 },
        Ayah { n: 4, t: "إِيَّاكَ نَعْبُدُ وَإِيَّاكَ نَسْتَعِينُ".into(), p: 1, j: 1 },
    ];
    let mut sync = SyncEngine::new();
    sync.build_estimated_timings(18, &ayahs, 40.0);
    assert_eq!(sync.kind, SyncKind::Estimated);

    let timings = sync.to_ayah_timings();
    assert_eq!(timings.len(), 5); // Bismillah (0) + ayahs 1..=4

    // KhatmaStartWird seeks directly to target ayah using synchronous Estimated timings
    let ayah3 = timings.iter().find(|t| t.ayah == 3).expect("ayah 3 timing must exist");
    assert!(ayah3.start_time > 0.0 && ayah3.start_time < ayah3.end_time);

    // HifzStart starts immediately using synchronous Estimated timings without waiting for SyncDataLoaded
    let mut hifz = HifzTrainer::new();
    hifz.configure(18, 2, 3, 2, 0);
    let start_ms = hifz
        .start(timings)
        .expect("Estimated timings must start HifzTrainer immediately for non-timed reciters");
    assert!(hifz.active);
    let ayah2 = sync.to_ayah_timings().into_iter().find(|t| t.ayah == 2).unwrap();
    assert!((start_ms - ayah2.start_time).abs() < 0.01);
    match hifz.tick(ayah2.end_time - 30.0) {
        HifzAction::SeekMs(ms) => assert!((ms - ayah2.start_time).abs() < 0.01),
        _ => panic!("expected Hifz repeat SeekMs on Estimated timings"),
    }
    assert_eq!(hifz.current_rep, 2);
}
