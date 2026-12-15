use crate::audio::downloads::BackgroundEvent;
use crate::audio::sync::{estimate_phonetic_weight, AyahTimingEntry};
use crate::data::quran::Ayah;
use crate::storage::vad_sync_file_path;
use rodio::{Decoder, Source};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, OnceLock};

pub const VAD_FRAME_MS: f64 = 40.0;

#[derive(Debug, Clone)]
pub struct VadAudioFrames {
    pub frames: Vec<f32>,
    pub frame_ms: f64,
    pub total_duration_ms: f64,
}

#[derive(Debug, Clone, Copy)]
struct SilenceValley {
    midpoint_ms: f64,
    dur_ms: f64,
}

static VAD_SINGLE_FLIGHT: OnceLock<Mutex<()>> = OnceLock::new();

fn single_flight_lock() -> &'static Mutex<()> {
    VAD_SINGLE_FLIGHT.get_or_init(|| Mutex::new(()))
}

/// Computes streaming 40ms mono RMS energy frames from an arbitrary `f32` sample iterator
/// without ever buffering full-file PCM in memory. Checks `cancel` every 4096 samples.
pub fn stream_rms_frames_from_samples<I>(
    samples: I,
    channels: usize,
    sample_rate: usize,
    cancel: &AtomicBool,
) -> Result<VadAudioFrames, String>
where
    I: Iterator<Item = f32>,
{
    let ch = channels.max(1);
    let sr = sample_rate.max(8000);
    let mono_per_frame = ((sr as f64 * VAD_FRAME_MS) / 1000.0).round().max(1.0) as usize;

    let mut frames = Vec::with_capacity(1024);
    let mut raw_sample_count: usize = 0;
    let mut total_mono_samples: u64 = 0;

    let mut ch_sum: f64 = 0.0;
    let mut ch_idx: usize = 0;
    let mut frame_sq_sum: f64 = 0.0;
    let mut frame_mono_count: usize = 0;

    for sample in samples {
        raw_sample_count += 1;
        if (raw_sample_count & 4095) == 0 && cancel.load(Ordering::Relaxed) {
            return Err("cancelled".to_string());
        }
        ch_sum += sample as f64;
        ch_idx += 1;
        if ch_idx >= ch {
            let mono = ch_sum / ch as f64;
            ch_sum = 0.0;
            ch_idx = 0;
            frame_sq_sum += mono * mono;
            frame_mono_count += 1;
            total_mono_samples += 1;
            if frame_mono_count >= mono_per_frame {
                let rms = (frame_sq_sum / frame_mono_count as f64).sqrt() as f32;
                frames.push(rms);
                frame_sq_sum = 0.0;
                frame_mono_count = 0;
            }
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }
    if frame_mono_count > 0 {
        let rms = (frame_sq_sum / frame_mono_count as f64).sqrt() as f32;
        frames.push(rms);
    }

    let total_duration_ms = (total_mono_samples as f64 / sr as f64) * 1000.0;
    Ok(VadAudioFrames {
        frames,
        frame_ms: VAD_FRAME_MS,
        total_duration_ms,
    })
}

/// Streams a local MP3 via `rodio::Decoder` into 40ms RMS energy frames (zero full-PCM allocation).
pub fn extract_rms_frames_from_mp3(
    path: &Path,
    cancel: &AtomicBool,
) -> Result<VadAudioFrames, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("cancelled".to_string());
    }
    let file = File::open(path).map_err(|e| format!("VAD open failed: {e}"))?;
    let byte_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let decoder = Decoder::builder()
        .with_data(BufReader::new(file))
        .with_byte_len(byte_len)
        .with_hint("mp3")
        .with_mime_type("audio/mpeg")
        .build()
        .map_err(|e| format!("VAD decode failed: {e}"))?;

    let channels = (decoder.channels().get() as usize).max(1);
    let sample_rate = (decoder.sample_rate().get() as usize).max(8000);
    stream_rms_frames_from_samples(decoder, channels, sample_rate, cancel)
}

fn extract_silence_valleys(frames: &[f32], frame_ms: f64) -> Vec<SilenceValley> {
    let mut non_zero: Vec<f32> = frames
        .iter()
        .copied()
        .filter(|&v| v.is_finite() && v > 1e-6)
        .collect();
    if non_zero.is_empty() {
        return Vec::new();
    }
    non_zero.sort_by(|a, b| a.total_cmp(b));
    let p20_idx = ((non_zero.len() as f64) * 0.20) as usize;
    let noise_floor = non_zero[p20_idx.min(non_zero.len() - 1)].max(1e-5) as f64;
    let max_rms = non_zero[non_zero.len() - 1] as f64;
    let silence_thresh = (noise_floor * 2.2).clamp(1e-4, (max_rms * 0.45).max(1e-4));

    let min_frames = (220.0 / frame_ms).ceil().max(1.0) as usize;
    let mut valleys = Vec::new();
    let mut run_start: Option<usize> = None;

    for (idx, &rms) in frames.iter().enumerate() {
        let is_silent = (rms as f64) <= silence_thresh;
        if is_silent {
            if run_start.is_none() {
                run_start = Some(idx);
            }
        } else if let Some(s) = run_start.take() {
            let count = idx - s;
            if count >= min_frames {
                let dur_ms = count as f64 * frame_ms;
                let mid_ms = (s as f64 + (count as f64) * 0.5) * frame_ms;
                valleys.push(SilenceValley {
                    midpoint_ms: mid_ms,
                    dur_ms,
                });
            }
        }
    }
    if let Some(s) = run_start {
        let count = frames.len() - s;
        if count >= min_frames {
            let dur_ms = count as f64 * frame_ms;
            let mid_ms = (s as f64 + (count as f64) * 0.5) * frame_ms;
            valleys.push(SilenceValley {
                midpoint_ms: mid_ms,
                dur_ms,
            });
        }
    }
    valleys
}

/// Aligns ayahs against 40ms RMS energy frames using adaptive 20th-percentile floor,
/// Bismillah intro anchoring, Tajweed phonetic weights, and monotonic valley snapping.
pub fn align_ayahs_from_rms_frames(
    surah: u16,
    ayahs: &[Ayah],
    vad: &VadAudioFrames,
) -> Result<Vec<AyahTimingEntry>, String> {
    if ayahs.is_empty() || vad.frames.is_empty() || vad.total_duration_ms <= 1000.0 {
        return Err("Insufficient audio frames or ayahs for VAD alignment".into());
    }
    let total_ms = vad.total_duration_ms;
    let n = ayahs.len();

    let mut weights = Vec::with_capacity(n);
    let mut total_w = 0.0_f64;
    for a in ayahs {
        let w = estimate_phonetic_weight(&a.t);
        weights.push(w);
        total_w += w;
    }
    if total_w <= 0.0 {
        return Err("Zero phonetic weight sum".into());
    }

    let valleys = extract_silence_valleys(&vad.frames, vad.frame_ms);

    let has_bismillah = surah != 1 && surah != 9 && total_ms > 12_000.0;
    let mut t_bismillah = 0.0_f64;
    let mut prev_valley_idx: isize = -1;

    if has_bismillah {
        let t_bis_exp = (total_ms * 0.14).min(5200.0);
        let bis_max_ms = (total_ms * 0.35).min(11_000.0);
        let bis_half_win = 2600.0_f64.max(t_bis_exp * 0.65);
        let mut best_bis: Option<(usize, f64, f64)> = None;
        for (idx, v) in valleys.iter().enumerate() {
            if v.midpoint_ms > bis_max_ms {
                break;
            }
            if v.midpoint_ms >= 1500.0 && v.dur_ms >= 280.0 {
                let bonus = (v.dur_ms - 280.0).clamp(0.0, 1000.0) * 0.35;
                let score = (v.midpoint_ms - t_bis_exp).abs() - bonus;
                if (v.midpoint_ms - t_bis_exp).abs() <= bis_half_win
                    && best_bis.map(|b| score < b.2).unwrap_or(true)
                {
                    best_bis = Some((idx, v.midpoint_ms, score));
                }
            }
        }
        if let Some((idx, mid, _)) = best_bis {
            t_bismillah = mid;
            prev_valley_idx = idx as isize;
        } else {
            t_bismillah = t_bis_exp;
        }
    }

    let avail = (total_ms - t_bismillah).max(0.0);
    let avail_ms = avail.max(1.0);
    let min_step_ms = (avail / (n as f64).max(1.0) * 0.25).clamp(1.0, 250.0);
    let mut boundaries = Vec::with_capacity(n + 1);
    boundaries.push(t_bismillah);

    let mut cum_w = 0.0_f64;
    let mut prev_boundary = t_bismillah;

    for i in 0..(n - 1) {
        cum_w += weights[i];
        let t_exp = t_bismillah + avail_ms * (cum_w / total_w);
        let ayah_dur = avail_ms * (weights[i] / total_w);
        let half_win = 1800.0_f64.max(0.35 * ayah_dur);
        let remaining = (n - i + 1) as f64;
        let rem_budget = (total_ms - prev_boundary).max(0.0);
        let step_floor = min_step_ms.min(rem_budget / remaining);
        let min_next = prev_boundary + step_floor;
        let max_next = (total_ms - ((n - i) as f64) * step_floor)
            .max(min_next)
            .min(total_ms);

        let mut best: Option<(usize, f64, f64)> = None;
        let start_search = (prev_valley_idx + 1).max(0) as usize;
        for (idx, v) in valleys.iter().enumerate().skip(start_search) {
            if v.midpoint_ms > t_exp + half_win || v.midpoint_ms > max_next {
                break;
            }
            if v.midpoint_ms < min_next {
                continue;
            }
            if (v.midpoint_ms - t_exp).abs() <= half_win {
                let bonus = (v.dur_ms - 220.0).clamp(0.0, 1200.0) * 0.45;
                let score = (v.midpoint_ms - t_exp).abs() - bonus;
                if best.map(|b| score < b.2).unwrap_or(true) {
                    best = Some((idx, v.midpoint_ms, score));
                }
            }
        }

        let mut t_picked = if let Some((idx, mid, _)) = best {
            prev_valley_idx = idx as isize;
            mid
        } else {
            t_exp
        };
        t_picked = t_picked
            .clamp(min_next.min(total_ms), max_next)
            .max(prev_boundary)
            .min(total_ms);
        prev_boundary = t_picked;
        boundaries.push(t_picked);
    }
    boundaries.push(total_ms);

    let mut out = Vec::with_capacity(n + if has_bismillah { 1 } else { 0 });
    if has_bismillah && t_bismillah > 50.0 {
        out.push(AyahTimingEntry {
            ayah: 0,
            start_time: 0.0,
            end_time: t_bismillah.min(total_ms),
        });
    }
    for i in 0..n {
        let s = boundaries[i].min(total_ms);
        let e = boundaries[i + 1].max(s).min(total_ms);
        out.push(AyahTimingEntry {
            ayah: ayahs[i].n,
            start_time: s,
            end_time: e,
        });
    }
    Ok(out)
}

/// Reads cached VAD timings from `sync_cache/vad_<reciter_id>_<surah>.json` if present.
pub fn load_cached_vad_timings(
    data_dir: &Path,
    reciter_id: &str,
    surah: u16,
) -> Option<Vec<AyahTimingEntry>> {
    let path = vad_sync_file_path(data_dir, reciter_id, surah).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    let parsed: Vec<AyahTimingEntry> = serde_json::from_str(&raw).ok()?;
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

/// Saves VAD timings atomically to `sync_cache/vad_<reciter_id>_<surah>.json`.
pub fn save_cached_vad_timings(
    data_dir: &Path,
    reciter_id: &str,
    surah: u16,
    timings: &[AyahTimingEntry],
) -> Result<(), String> {
    let path = vad_sync_file_path(data_dir, reciter_id, surah)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string(timings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

/// Spawns single-flight background VAD decoding for a local MP3 file and emits
/// `BackgroundEvent::VadReady` tagged with `load_generation`.
pub fn spawn_vad_analysis(
    rt: &tokio::runtime::Runtime,
    load_generation: u64,
    data_dir: PathBuf,
    reciter_id: String,
    surah: u16,
    mp3_path: PathBuf,
    ayahs: Vec<Ayah>,
    cancel: Arc<AtomicBool>,
    tx: Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        if let Some(cached) = load_cached_vad_timings(&data_dir, &reciter_id, surah) {
            if !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(BackgroundEvent::VadReady {
                    load_generation,
                    reciter_id,
                    surah,
                    timings: cached,
                });
            }
            return;
        }

        let data_dir_c = data_dir.clone();
        let rec_c = reciter_id.clone();
        let cancel_c = Arc::clone(&cancel);
        let res = tokio::task::spawn_blocking(move || -> Result<Vec<AyahTimingEntry>, String> {
            let _guard = single_flight_lock()
                .lock()
                .map_err(|_| "VAD lock poisoned".to_string())?;
            if cancel_c.load(Ordering::Relaxed) {
                return Err("cancelled".to_string());
            }
            let frames = extract_rms_frames_from_mp3(&mp3_path, &cancel_c)?;
            let aligned = align_ayahs_from_rms_frames(surah, &ayahs, &frames)?;
            let _ = save_cached_vad_timings(&data_dir_c, &rec_c, surah, &aligned);
            Ok(aligned)
        })
        .await;

        if cancel.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(Ok(timings)) = res {
            if !timings.is_empty() {
                let _ = tx.send(BackgroundEvent::VadReady {
                    load_generation,
                    reciter_id,
                    surah,
                    timings,
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synth_pcm_with_valleys(
        sample_rate: usize,
        total_secs: f64,
        silence_windows_ms: &[(f64, f64)],
    ) -> Vec<f32> {
        let total_samples = (total_secs * sample_rate as f64) as usize;
        let mut out = Vec::with_capacity(total_samples);
        for i in 0..total_samples {
            let t_ms = (i as f64 / sample_rate as f64) * 1000.0;
            let in_silence = silence_windows_ms
                .iter()
                .any(|&(s, e)| t_ms >= s && t_ms <= e);
            if in_silence {
                out.push(0.001);
            } else {
                // 220 Hz tone
                let phase = 2.0 * std::f64::consts::PI * 220.0 * (i as f64 / sample_rate as f64);
                out.push((phase.sin() * 0.45) as f32);
            }
        }
        out
    }

    #[test]
    fn test_vad_streaming_rms_and_valley_snapping() {
        let sample_rate = 16_000;
        // Surah 2 (with Bismillah):
        // 0..4200ms Bismillah + pause at 3900..4500ms (mid 4200ms)
        // Ayah 1: 4200..9600ms (valley shifted off phonetic estimate at 9300..9900ms, mid 9600ms)
        // Ayah 2: 9600..21000ms (valley at 20700..21300ms, mid 21000ms)
        // Ayah 3: 21000..30000ms
        let samples = synth_pcm_with_valleys(
            sample_rate,
            30.0,
            &[(3900.0, 4500.0), (9300.0, 9900.0), (20700.0, 21300.0)],
        );
        let cancel = AtomicBool::new(false);
        let vad = stream_rms_frames_from_samples(samples.into_iter(), 1, sample_rate, &cancel).unwrap();
        assert!((vad.total_duration_ms - 30_000.0).abs() < 50.0);

        let ayahs = vec![
            Ayah { n: 1, t: "الم ذلك الكتاب لا ريب فيه".into(), p: 2, j: 1 },
            Ayah { n: 2, t: "هدى للمتقين الذين يؤمنون بالغيب ويقيمون الصلاة ومما رزقناهم ينفقون".into(), p: 2, j: 1 },
            Ayah { n: 3, t: "والذين يؤمنون بما أنزل إليك وما أنزل من قبلك وبالآخرة هم يوقنون".into(), p: 2, j: 1 },
        ];
        let aligned = align_ayahs_from_rms_frames(2, &ayahs, &vad).unwrap();
        // Should emit ayah 0 (Bismillah) + ayahs 1, 2, 3
        assert_eq!(aligned.len(), 4);
        assert_eq!(aligned[0].ayah, 0);
        assert!((aligned[0].end_time - 4200.0).abs() < 200.0);
        assert_eq!(aligned[1].ayah, 1);
        assert!((aligned[1].end_time - 9600.0).abs() < 200.0);
        assert_eq!(aligned[2].ayah, 2);
        assert!((aligned[2].end_time - 21000.0).abs() < 200.0);
        assert_eq!(aligned[3].ayah, 3);
        assert!((aligned[3].end_time - 30_000.0).abs() < 100.0);
    }

    #[test]
    fn test_vad_cancellation_aborts_every_4096_samples() {
        let cancel = AtomicBool::new(true);
        let samples = std::iter::repeat(0.25_f32).take(32_000);
        let res = stream_rms_frames_from_samples(samples, 1, 16_000, &cancel);
        assert_eq!(res.unwrap_err(), "cancelled");
    }

    #[test]
    fn test_vad_real_mp3_decode_read_only() {
        let mp3 = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("assets")
            .join("ambient")
            .join("rain.mp3");
        if mp3.exists() {
            let cancel = AtomicBool::new(false);
            let vad = extract_rms_frames_from_mp3(&mp3, &cancel).unwrap();
            assert!(!vad.frames.is_empty());
            assert!(vad.total_duration_ms > 1000.0);
        }
    }

    #[test]
    fn test_vad_tight_duration_286_ayahs_monotonic() {
        let sample_rate = 16_000;
        let samples = synth_pcm_with_valleys(
            sample_rate,
            30.0,
            &[(3900.0, 4500.0), (14_000.0, 14_400.0), (22_000.0, 22_400.0)],
        );
        let cancel = AtomicBool::new(false);
        let vad =
            stream_rms_frames_from_samples(samples.into_iter(), 1, sample_rate, &cancel).unwrap();
        assert!((vad.total_duration_ms - 30_000.0).abs() < 50.0);

        let ayahs: Vec<Ayah> = (1..=286)
            .map(|n| Ayah {
                n,
                t: "ذَٰلِكَ الْكِتَابُ لَا رَيْبَ فِيهِ هُدًى لِّلْمُتَّقِينَ".into(),
                p: 2,
                j: 1,
            })
            .collect();
        let aligned = align_ayahs_from_rms_frames(2, &ayahs, &vad).unwrap();
        assert_eq!(aligned.len(), 287);
        assert_eq!(aligned[0].ayah, 0);
        for (idx, entry) in aligned.iter().enumerate() {
            if idx > 0 {
                assert_eq!(entry.ayah, idx as u16);
            }
            assert!(entry.start_time.is_finite() && entry.end_time.is_finite());
            assert!(entry.start_time >= 0.0);
            assert!(
                entry.start_time < entry.end_time,
                "non-positive span at idx {idx}: {}..{}",
                entry.start_time,
                entry.end_time
            );
            assert!(
                entry.end_time <= vad.total_duration_ms,
                "end_time {} exceeded total_duration_ms {} at idx {idx}",
                entry.end_time,
                vad.total_duration_ms
            );
        }
        for (idx, w) in aligned.windows(2).enumerate() {
            assert!(
                w[0].end_time <= w[1].start_time,
                "non-monotonic boundary between {idx} and {}: {} > {}",
                idx + 1,
                w[0].end_time,
                w[1].start_time
            );
        }
    }
}
