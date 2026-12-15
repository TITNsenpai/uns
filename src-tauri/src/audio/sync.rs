use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct WordSegment {
    pub word_idx: u16,
    pub start_ms: f64,
    pub end_ms: f64,
}

#[derive(Debug, Clone)]
pub struct AyahSyncItem {
    pub ayah_num: u16,
    pub timestamp_from: f64,
    pub timestamp_to: f64,
    pub segments: Vec<WordSegment>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AyahTimingEntry {
    pub ayah: u16,
    pub start_time: f64,
    pub end_time: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ActiveSync {
    pub ayah_num: u16,
    pub word_index: Option<u16>,
    pub ayah_progress: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncKind {
    None,
    Estimated,
    Vad,
    Word,
    Ayah,
}

/// Shared Tajweed/Madd phonetic weight estimator (exact parity with JS `estimatePhoneticWeight`).
pub fn estimate_phonetic_weight(text: &str) -> f64 {
    let mut weight = 0.0_f64;
    for c in text.chars() {
        if matches!(c, '\u{0621}'..='\u{064A}' | '\u{0671}') {
            weight += 1.0;
        }
        match c {
            'ا' | 'آ' | 'و' | 'ي' | 'ى' | '\u{0670}' => weight += 0.85,
            '\u{0651}' => weight += 0.65,
            '\u{064B}'..='\u{064D}' => weight += 0.45,
            '\u{0653}' => weight += 1.6,
            _ => {}
        }
    }
    weight.max(3.5)
}

pub struct SyncEngine {
    pub word_ayahs: Vec<AyahSyncItem>,
    pub ayah_timings: Vec<AyahTimingEntry>,
    pub active_sync_url: Option<String>,
    pub api_duration_secs: Option<f64>,
    pub kind: SyncKind,
}

impl SyncEngine {
    pub fn new() -> Self {
        Self {
            word_ayahs: Vec::new(),
            ayah_timings: Vec::new(),
            active_sync_url: None,
            api_duration_secs: None,
            kind: SyncKind::None,
        }
    }

    pub fn clear(&mut self) {
        self.word_ayahs.clear();
        self.ayah_timings.clear();
        self.active_sync_url = None;
        self.api_duration_secs = None;
        self.kind = SyncKind::None;
    }

    pub fn load_quran_com_json(&mut self, raw: &str) -> bool {
        let Ok(parsed) = serde_json::from_str::<Value>(raw) else {
            return false;
        };
        let audio_file = &parsed["audio_file"];
        let Some(raw_url) = audio_file["audio_url"].as_str() else {
            return false;
        };
        let url = normalize_audio_url(raw_url);
        let api_dur = audio_file["duration"]
            .as_f64()
            .filter(|&d| d.is_finite() && d > 0.0)
            .map(|d| if d > 36_000.0 { d / 1000.0 } else { d })
            .filter(|&d| d > 1.0 && d < 36_000.0);
        let Some(timestamps) = audio_file["timestamps"].as_array() else {
            return false;
        };
        let mut items = Vec::with_capacity(timestamps.len());
        for (idx, item) in timestamps.iter().enumerate() {
            let ayah_num = item["verse_key"]
                .as_str()
                .and_then(|k| k.split(':').nth(1))
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or((idx + 1) as u16);
            let ts_from = item["timestamp_from"].as_f64().unwrap_or(0.0).max(0.0);
            let raw_to = item["timestamp_to"].as_f64().unwrap_or(0.0);
            // Derive end_ms strictly from timestamp_to (never trust duration, which can be negative in live API)
            let ts_to = raw_to.max(ts_from + 50.0);
            let mut segments = Vec::new();
            if let Some(arr) = item["segments"].as_array() {
                for seg in arr {
                    if let Some(vals) = seg.as_array() {
                        if vals.len() >= 3 {
                            let w = vals[0].as_u64().unwrap_or(0) as u16;
                            let s_ms = vals[1].as_f64().unwrap_or(0.0);
                            let e_ms = vals[2].as_f64().unwrap_or(0.0);
                            if w > 0 && s_ms.is_finite() && e_ms.is_finite() && e_ms > s_ms {
                                segments.push(WordSegment {
                                    word_idx: w,
                                    start_ms: s_ms,
                                    end_ms: e_ms,
                                });
                            }
                        }
                    }
                }
            }
            segments.sort_by(|a, b| {
                a.start_ms
                    .total_cmp(&b.start_ms)
                    .then_with(|| a.word_idx.cmp(&b.word_idx))
            });
            items.push(AyahSyncItem {
                ayah_num,
                timestamp_from: ts_from,
                timestamp_to: ts_to,
                segments,
            });
        }
        items.sort_by(|a, b| {
            a.timestamp_from
                .total_cmp(&b.timestamp_from)
                .then_with(|| a.ayah_num.cmp(&b.ayah_num))
        });
        self.word_ayahs = items;
        self.ayah_timings.clear();
        self.active_sync_url = if url.is_empty() { None } else { Some(url) };
        self.api_duration_secs = api_dur;
        self.kind = if self.word_ayahs.is_empty() {
            SyncKind::None
        } else {
            SyncKind::Word
        };
        self.kind == SyncKind::Word
    }

    /// Validates that loaded Quran.com word-sync timestamps plausibly cover the target surah.
    pub fn validate_word_sync_matches_surah(&self, expected_ayahs_count: usize) -> bool {
        if self.word_ayahs.is_empty() || expected_ayahs_count == 0 {
            return false;
        }
        let min_ayahs = (expected_ayahs_count / 2).max(1);
        if self.word_ayahs.len() < min_ayahs {
            return false;
        }
        let first = &self.word_ayahs[0];
        let last = self.word_ayahs.last().unwrap();
        if !first.timestamp_from.is_finite()
            || !last.timestamp_to.is_finite()
            || last.timestamp_to <= first.timestamp_from
        {
            return false;
        }
        for w in self.word_ayahs.windows(2) {
            if w[1].timestamp_from < w[0].timestamp_from {
                return false;
            }
        }
        if expected_ayahs_count > 1 && (last.timestamp_to - first.timestamp_from) < (min_ayahs.min(3) as f64 * 200.0) {
            return false;
        }
        true
    }

    /// Loads Tier 3A acoustic VAD silence-aligned timings.
    pub fn load_vad_timings(&mut self, entries: &[AyahTimingEntry]) -> bool {
        let mut list: Vec<AyahTimingEntry> = entries
            .iter()
            .filter(|t| t.start_time.is_finite() && t.end_time.is_finite() && t.end_time > t.start_time)
            .cloned()
            .collect();
        list.sort_by(|a, b| {
            a.start_time
                .total_cmp(&b.start_time)
                .then_with(|| a.ayah.cmp(&b.ayah))
        });
        if list.is_empty() {
            return false;
        }
        self.word_ayahs.clear();
        self.ayah_timings = list;
        self.active_sync_url = None;
        self.api_duration_secs = None;
        self.kind = SyncKind::Vad;
        true
    }

    /// Best known total track duration (in seconds) derived from timing metadata.
    pub fn total_duration_secs(&self) -> Option<f64> {
        let word_end = self
            .word_ayahs
            .iter()
            .map(|a| a.timestamp_to / 1000.0)
            .fold(0.0_f64, f64::max);
        let ayah_end = self
            .ayah_timings
            .iter()
            .map(|t| t.end_time / 1000.0)
            .fold(0.0_f64, f64::max);
        let best = [word_end, ayah_end, self.api_duration_secs.unwrap_or(0.0)]
            .into_iter()
            .fold(0.0_f64, f64::max);
        if best > 1.0 && best < 36_000.0 {
            Some(best)
        } else {
            None
        }
    }

    /// Builds Tajweed/Madd phonetic-weighted timings across a surah when neither word-level,
    /// ayah-level server timings, nor VAD alignments are available yet.
    pub fn build_estimated_timings(
        &mut self,
        surah: u16,
        ayahs: &[crate::data::quran::Ayah],
        total_duration_secs: f64,
    ) {
        if ayahs.is_empty() || total_duration_secs <= 1.0 {
            return;
        }
        let total_ms = total_duration_secs * 1000.0;
        let has_bismillah = surah != 1 && surah != 9 && total_ms > 12_000.0;
        let intro_ms = if has_bismillah {
            (total_ms * 0.14).min(5200.0)
        } else {
            0.0
        };
        let avail_ms = (total_ms - intro_ms).max(1000.0);

        let mut weights = Vec::with_capacity(ayahs.len());
        let mut weight_sum = 0.0f64;
        for a in ayahs {
            let w = estimate_phonetic_weight(&a.t);
            weights.push(w);
            weight_sum += w;
        }
        if weight_sum <= 0.0 {
            return;
        }

        let mut out = Vec::with_capacity(ayahs.len() + if has_bismillah { 1 } else { 0 });
        if has_bismillah {
            out.push(AyahTimingEntry {
                ayah: 0,
                start_time: 0.0,
                end_time: intro_ms,
            });
        }
        let mut cursor = intro_ms;
        for (idx, a) in ayahs.iter().enumerate() {
            let span = avail_ms * (weights[idx] / weight_sum);
            let next = if idx + 1 == ayahs.len() { total_ms } else { cursor + span };
            out.push(AyahTimingEntry {
                ayah: a.n,
                start_time: cursor,
                end_time: next,
            });
            cursor = next;
        }
        self.ayah_timings = out;
        if self.kind == SyncKind::None || self.kind == SyncKind::Estimated {
            self.kind = SyncKind::Estimated;
        }
    }

    pub fn load_mp3quran_timings(&mut self, val: &Value) -> bool {
        let Some(arr) = val.as_array() else {
            return false;
        };
        let mut list = Vec::with_capacity(arr.len());
        for item in arr {
            if let Some(ayah) = item["ayah"].as_i64() {
                if ayah >= 0 {
                    let start_time = item["start_time"].as_f64().unwrap_or(0.0).max(0.0);
                    let end_time = item["end_time"].as_f64().unwrap_or(0.0);
                    if start_time.is_finite() && end_time.is_finite() {
                        list.push(AyahTimingEntry {
                            ayah: ayah as u16,
                            start_time,
                            end_time,
                        });
                    }
                }
            }
        }
        list.sort_by(|a, b| {
            a.start_time
                .total_cmp(&b.start_time)
                .then_with(|| a.ayah.cmp(&b.ayah))
        });
        for i in 0..list.len() {
            if list[i].end_time <= list[i].start_time {
                let next_start = list
                    .get(i + 1)
                    .map(|n| n.start_time)
                    .filter(|&ns| ns > list[i].start_time);
                list[i].end_time = next_start.unwrap_or(list[i].start_time + 50.0);
            }
        }
        self.ayah_timings = list;
        if !self.ayah_timings.is_empty() && self.kind != SyncKind::Word {
            self.kind = SyncKind::Ayah;
        }
        !self.ayah_timings.is_empty()
    }

    /// Detects strong duration mismatch between MP3Quran `ayat_timing` and the playing MP3.
    pub fn check_ayah_timing_duration_mismatch(&self, actual_duration_ms: f64) -> bool {
        if self.kind != SyncKind::Ayah || self.ayah_timings.is_empty() {
            return false;
        }
        let timing_total_ms = self
            .ayah_timings
            .iter()
            .map(|t| t.end_time)
            .fold(0.0_f64, f64::max);
        if timing_total_ms <= 1000.0 || actual_duration_ms <= 1000.0 {
            return false;
        }
        let diff = (actual_duration_ms - timing_total_ms).abs();
        let threshold = 4000.0_f64.max(timing_total_ms * 0.08);
        diff > threshold
    }

    pub fn to_ayah_timings(&self) -> Vec<AyahTimingEntry> {
        if !self.ayah_timings.is_empty() {
            return self.ayah_timings.clone();
        }
        self.word_ayahs
            .iter()
            .map(|w| AyahTimingEntry {
                ayah: w.ayah_num,
                start_time: w.timestamp_from,
                end_time: w.timestamp_to,
            })
            .collect()
    }

    pub fn evaluate(&self, surah: u16, pos_secs: f64, sync_offset_ms: i32) -> Option<ActiveSync> {
        self.evaluate_scaled(surah, pos_secs, sync_offset_ms, None)
    }

    pub fn evaluate_scaled(
        &self,
        surah: u16,
        pos_secs: f64,
        sync_offset_ms: i32,
        actual_duration_secs: Option<f64>,
    ) -> Option<ActiveSync> {
        if self.word_ayahs.is_empty() && self.ayah_timings.is_empty() {
            return None;
        }
        // Compensate automatically ONLY for server-sourced Word/Ayah tables if master duration differs
        // noticeably; explicitly exclude SyncKind::Vad and SyncKind::Estimated.
        let mut eff_pos = pos_secs.max(0.0);
        if matches!(self.kind, SyncKind::Word | SyncKind::Ayah) {
            if let (Some(actual_d), Some(sync_d)) = (actual_duration_secs, self.total_duration_secs()) {
                if actual_d > 15.0 && sync_d > 15.0 {
                    let ratio = sync_d / actual_d;
                    if (ratio - 1.0).abs() > 0.035 && ratio > 0.45 && ratio < 2.2 {
                        eff_pos *= ratio;
                    }
                }
            }
        }
        let ms = (eff_pos * 1000.0 + sync_offset_ms as f64).max(0.0);
        let has_opening_bismillah = surah != 1 && surah != 9;

        if !self.word_ayahs.is_empty() {
            let first = &self.word_ayahs[0];
            if has_opening_bismillah && first.timestamp_from > 1800.0 && ms < first.timestamp_from - 200.0 {
                return Some(ActiveSync { ayah_num: 0, word_index: None, ayah_progress: 0.0 });
            }
            let matched = if ms < first.timestamp_from {
                Some(first)
            } else {
                let mut lo: isize = 0;
                let mut hi: isize = self.word_ayahs.len() as isize - 1;
                let mut hit = None;
                while lo <= hi {
                    let mid = (lo + hi) >> 1;
                    let item = &self.word_ayahs[mid as usize];
                    if ms < item.timestamp_from {
                        hi = mid - 1;
                    } else if ms > item.timestamp_to {
                        lo = mid + 1;
                    } else {
                        hit = Some(item);
                        break;
                    }
                }
                hit.or_else(|| {
                    if hi >= 0 {
                        let h_idx = hi as usize;
                        if let Some(next_item) = self.word_ayahs.get(h_idx + 1) {
                            if next_item.timestamp_from - ms <= 150.0 {
                                return Some(next_item);
                            }
                        }
                        Some(&self.word_ayahs[h_idx])
                    } else {
                        None
                    }
                })
            };

            if let Some(item) = matched {
                let mut active_word = None;
                let seg_max_word = item.segments.iter().map(|s| s.word_idx).max().unwrap_or(0);
                if !item.segments.is_empty() && ms >= item.timestamp_from {
                    let mut slo: isize = 0;
                    let mut shi: isize = item.segments.len() as isize - 1;
                    while slo <= shi {
                        let smid = (slo + shi) >> 1;
                        let seg = &item.segments[smid as usize];
                        if ms < seg.start_ms {
                            shi = smid - 1;
                        } else if ms > seg.end_ms {
                            slo = smid + 1;
                        } else {
                            active_word = Some(seg.word_idx);
                            break;
                        }
                    }
                    if active_word.is_none() && ms <= item.timestamp_to && shi >= 0 {
                        active_word = Some(item.segments[shi as usize].word_idx);
                    }
                }
                let span = (item.timestamp_to - item.timestamp_from).max(1.0);
                let mut progress = ((ms - item.timestamp_from) / span).clamp(0.0, 1.0) as f32;
                if let (Some(w), true) = (active_word, seg_max_word > 0) {
                    let wp = (w as f32 / seg_max_word as f32).clamp(0.0, 1.0);
                    progress = progress.max(wp);
                }
                return Some(ActiveSync {
                    ayah_num: item.ayah_num,
                    word_index: active_word,
                    ayah_progress: progress,
                });
            }
        }

        if !self.ayah_timings.is_empty() {
            let explicit_zero = self.ayah_timings.iter().find(|t| t.ayah == 0);
            let first_pos = self.ayah_timings.iter().find(|t| t.ayah > 0);
            if has_opening_bismillah {
                if let Some(z) = explicit_zero {
                    if ms >= z.start_time && ms < z.end_time {
                        return Some(ActiveSync { ayah_num: 0, word_index: None, ayah_progress: 0.0 });
                    }
                }
                if let Some(fp) = first_pos {
                    if fp.start_time > 1800.0 && ms < fp.start_time - 200.0 {
                        return Some(ActiveSync { ayah_num: 0, word_index: None, ayah_progress: 0.0 });
                    }
                }
            }
            let hit = self
                .ayah_timings
                .iter()
                .filter(|t| t.ayah > 0)
                .find(|t| ms >= t.start_time && ms <= t.end_time)
                .or_else(|| first_pos.filter(|fp| ms < fp.start_time))
                .or_else(|| {
                    self.ayah_timings
                        .iter()
                        .rev()
                        .find(|t| t.ayah > 0 && ms >= t.start_time)
                });
            if let Some(t) = hit {
                let span = (t.end_time - t.start_time).max(1.0);
                let prog = ((ms - t.start_time) / span).clamp(0.0, 1.0) as f32;
                return Some(ActiveSync {
                    ayah_num: t.ayah,
                    word_index: None,
                    ayah_progress: prog,
                });
            }
        }

        None
    }
}

fn normalize_audio_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    if trimmed.starts_with("//") {
        return format!("https:{trimmed}");
    }
    format!("https://verses.quran.com/{}", trimmed.trim_start_matches('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_sync_binary_search() {
        let raw = r#"{"audio_file":{"audio_url":"https://verses.quran.com/1.mp3","timestamps":[{"verse_key":"1:1","timestamp_from":0,"timestamp_to":3500,"segments":[[1,0,900],[2,900,1900],[3,1900,3400]]},{"verse_key":"1:2","timestamp_from":3500,"timestamp_to":7000,"segments":[[1,3500,4800]]}]}}"#;
        let mut eng = SyncEngine::new();
        assert!(eng.load_quran_com_json(raw));
        let a = eng.evaluate(1, 1.2, 0).unwrap();
        assert_eq!(a.ayah_num, 1);
        assert_eq!(a.word_index, Some(2));
        let b = eng.evaluate(1, 4.0, 0).unwrap();
        assert_eq!(b.ayah_num, 2);
        assert_eq!(b.word_index, Some(1));
    }

    #[test]
    fn test_unsorted_timestamps_negative_duration_and_malformed_segments() {
        // Live Quran.com quirks: out-of-order timestamps (18:15 before 18:1), negative duration,
        // and 1-element malformed segment [1] alongside invalid e_ms <= s_ms segment.
        let raw = r#"{
            "audio_file": {
                "audio_url": "https://download.quranicaudio.com/qdc/siddiq_al-minshawi/mujawwad/018.mp3",
                "duration": -12000,
                "timestamps": [
                    {"verse_key": "18:2", "timestamp_from": 9000, "timestamp_to": 14500, "duration": -5500, "segments": [[1, 9000, 11000], [2, 12000, 12000], [3, 12100, 14500]]},
                    {"verse_key": "18:1", "timestamp_from": 4500, "timestamp_to": 8800, "duration": -4300, "segments": [[1], [1, 4500, 6200], [2, 6200, 8800]]}
                ]
            }
        }"#;
        let mut eng = SyncEngine::new();
        assert!(eng.load_quran_com_json(raw));
        assert!(eng.validate_word_sync_matches_surah(2));
        assert_eq!(eng.word_ayahs[0].ayah_num, 1);
        assert_eq!(eng.word_ayahs[1].ayah_num, 2);
        assert!((eng.word_ayahs[0].timestamp_to - 8800.0).abs() < 0.01);
        assert_eq!(eng.word_ayahs[0].segments.len(), 2);
        assert_eq!(eng.word_ayahs[1].segments.len(), 2);
        // Breath gap hold at 8.85s (between 8800ms and 9000ms) -> 9000 - 8850 = 150ms -> snaps to ayah 2,
        // while at 8.82s (180ms before 9000ms) -> holds ayah 1!
        assert_eq!(eng.evaluate(18, 8.82, 0).unwrap().ayah_num, 1);
        assert_eq!(eng.evaluate(18, 9.50, 0).unwrap().ayah_num, 2);
        // Positive sync_offset_ms shifts position forward
        assert_eq!(eng.evaluate(18, 4.45, 75).unwrap().ayah_num, 1);
    }

    #[test]
    fn test_validate_word_sync_disqualifies_empty_or_partial() {
        let empty = r#"{"audio_file":{"audio_url":"https://download.quranicaudio.com/qdc/siddiq_al-minshawi/mujawwad/001.mp3","timestamps":[]}}"#;
        let mut eng = SyncEngine::new();
        assert!(!eng.load_quran_com_json(empty));
        assert!(!eng.validate_word_sync_matches_surah(7));

        let too_few = r#"{"audio_file":{"audio_url":"https://verses.quran.com/1.mp3","timestamps":[{"verse_key":"1:1","timestamp_from":0,"timestamp_to":2000,"segments":[[1,0,1000]]}]}}"#;
        assert!(eng.load_quran_com_json(too_few));
        assert!(!eng.validate_word_sync_matches_surah(7));
    }

    #[test]
    fn test_sync_total_duration_and_relative_url() {
        let raw = r#"{"audio_file":{"audio_url":"Alafasy/mp3/001.mp3","duration":46200,"timestamps":[{"verse_key":"1:1","timestamp_from":0,"timestamp_to":5200,"segments":[]},{"verse_key":"1:7","timestamp_from":31000,"timestamp_to":45800,"segments":[]}]}}"#;
        let mut eng = SyncEngine::new();
        assert!(eng.load_quran_com_json(raw));
        assert_eq!(
            eng.active_sync_url.as_deref(),
            Some("https://verses.quran.com/Alafasy/mp3/001.mp3")
        );
        let dur = eng.total_duration_secs().unwrap();
        assert!((dur - 46.2).abs() < 0.05);

        let mut eng2 = SyncEngine::new();
        let arr = serde_json::json!([
            {"ayah": 0, "start_time": 0.0, "end_time": 4200.0},
            {"ayah": 2, "start_time": 8200.0, "end_time": 12450.0},
            {"ayah": 1, "start_time": 4200.0, "end_time": 0.0}
        ]);
        assert!(eng2.load_mp3quran_timings(&arr));
        assert_eq!(eng2.ayah_timings[0].ayah, 0);
        assert_eq!(eng2.ayah_timings[1].ayah, 1);
        assert!((eng2.ayah_timings[1].end_time - 8200.0).abs() < 0.01);
        assert!((eng2.total_duration_secs().unwrap() - 12.45).abs() < 0.01);
        assert!(eng2.check_ayah_timing_duration_mismatch(30_000.0));
        assert!(!eng2.check_ayah_timing_duration_mismatch(12_800.0));
    }

    #[test]
    fn test_to_ayah_timings_word_and_ayah_modes() {
        let raw = r#"{"audio_file":{"audio_url":"https://verses.quran.com/1.mp3","timestamps":[{"verse_key":"1:1","timestamp_from":0,"timestamp_to":3500,"segments":[[1,0,900]]},{"verse_key":"1:2","timestamp_from":3500,"timestamp_to":7000,"segments":[]}]}}"#;
        let mut eng = SyncEngine::new();
        assert!(eng.load_quran_com_json(raw));
        let timings = eng.to_ayah_timings();
        assert_eq!(timings.len(), 2);
        assert_eq!(timings[0].ayah, 1);
        assert!((timings[0].start_time - 0.0).abs() < 0.01);
        assert!((timings[0].end_time - 3500.0).abs() < 0.01);
        assert_eq!(timings[1].ayah, 2);
        assert!((timings[1].start_time - 3500.0).abs() < 0.01);
        assert!((timings[1].end_time - 7000.0).abs() < 0.01);
    }

    #[test]
    fn test_estimated_timings_and_evaluate_scaled_excludes_vad() {
        let ayahs = vec![
            crate::data::quran::Ayah { n: 1, t: "الحمد لله رب العالمين".into(), p: 1, j: 1 },
            crate::data::quran::Ayah { n: 2, t: "الرحمن الرحيم مالك يوم الدين".into(), p: 1, j: 1 },
            crate::data::quran::Ayah { n: 3, t: "إياك نعبد وإياك نستعين".into(), p: 1, j: 1 },
        ];
        let mut eng = SyncEngine::new();
        eng.build_estimated_timings(2, &ayahs, 30.0);
        assert_eq!(eng.kind, SyncKind::Estimated);
        assert_eq!(eng.evaluate(2, 0.5, 0).unwrap().ayah_num, 0);
        assert_eq!(eng.evaluate(2, 29.0, 0).unwrap().ayah_num, 3);

        // Drift compensation applies for Word/Ayah
        let mut eng_drift = SyncEngine::new();
        let arr = serde_json::json!([
            {"ayah": 1, "start_time": 0.0, "end_time": 50000.0},
            {"ayah": 2, "start_time": 50000.0, "end_time": 100000.0}
        ]);
        assert!(eng_drift.load_mp3quran_timings(&arr));
        assert_eq!(eng_drift.evaluate_scaled(1, 150.0, 0, Some(200.0)).unwrap().ayah_num, 2);
        assert_eq!(eng_drift.evaluate_scaled(1, 50.0, 0, Some(200.0)).unwrap().ayah_num, 1);

        // SyncKind::Vad MUST NOT be rescaled by evaluate_scaled even if actual_duration_secs differs
        let mut eng_vad = SyncEngine::new();
        assert!(eng_vad.load_vad_timings(&[
            AyahTimingEntry { ayah: 1, start_time: 0.0, end_time: 20_000.0 },
            AyahTimingEntry { ayah: 2, start_time: 20_000.0, end_time: 40_000.0 },
        ]));
        assert_eq!(eng_vad.kind, SyncKind::Vad);
        // At 15s (which would rescale to 30s -> ayah 2 if scaling ran), Vad MUST stay at ayah 1!
        assert_eq!(eng_vad.evaluate_scaled(1, 15.0, 0, Some(80.0)).unwrap().ayah_num, 1);
    }

    #[test]
    fn test_phonetic_weight_madd_shadda_tanween_floor() {
        assert!((estimate_phonetic_weight("ق") - 3.5).abs() < 0.01);
        let w_madd = estimate_phonetic_weight("قَآلُوا۟");
        let w_plain = estimate_phonetic_weight("قَلَبَ");
        assert!(w_madd > w_plain);
        assert!(estimate_phonetic_weight("إِيَّاكَ") > estimate_phonetic_weight("إِيَاكَ"));
        assert!(estimate_phonetic_weight("عَلِيمٌ") > estimate_phonetic_weight("عَلِيم"));
    }
}
