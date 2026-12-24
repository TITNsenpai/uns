use crate::audio::sync::AyahTimingEntry;
use std::time::Instant;

pub enum HifzAction {
    None,
    SeekMs(f64),
    PauseAudio,
    ResumeAndSeekMs(f64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HifzHideMode {
    Off,
    PartialWords,
    FullHide,
}

impl HifzHideMode {
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::PartialWords,
            Self::PartialWords => Self::FullHide,
            Self::FullHide => Self::Off,
        }
    }

    pub fn label_ar(self) -> &'static str {
        match self {
            Self::Off => "إظهار كامل",
            Self::PartialWords => "إخفاء تدريجي",
            Self::FullHide => "إخفاء كامل",
        }
    }
}

/// Formats an ayah for Hifz practice: keeps the first word as a cue in `PartialWords`
/// and masks subsequent words deterministically based on `hide_ratio` (`0.3` / `0.6` / `0.85`).
pub fn format_ayah_for_hifz(ayah_text: &str, mode: HifzHideMode, hide_ratio: f32) -> String {
    match mode {
        HifzHideMode::Off => ayah_text.to_string(),
        HifzHideMode::FullHide => "اختبار الحفظ نشط — استمع وردد من الذاكرة".to_string(),
        HifzHideMode::PartialWords => {
            let ratio = hide_ratio.clamp(0.2, 0.95);
            let words: Vec<&str> = ayah_text.split_whitespace().collect();
            if words.len() <= 2 {
                return ayah_text.to_string();
            }
            let total_maskable = words.len() - 1;
            let hide_count = ((total_maskable as f32) * ratio).round().clamp(1.0, total_maskable as f32) as usize;
            let mut out = Vec::with_capacity(words.len());
            for (i, w) in words.iter().enumerate() {
                if i == 0 {
                    out.push((*w).to_string());
                } else {
                    // Spread masked words smoothly from the end toward the start
                    let rank_from_end = words.len() - 1 - i;
                    let should_hide = rank_from_end < hide_count;
                    if should_hide {
                        let blanks = "ـ".repeat((w.chars().count() / 2).clamp(3, 6));
                        out.push(blanks);
                    } else {
                        out.push((*w).to_string());
                    }
                }
            }
            out.join(" ")
        }
    }
}

pub struct HifzTrainer {
    pub active: bool,
    pub surah: u16,
    pub from_ayah: u16,
    pub to_ayah: u16,
    pub ayah_repeat: u16,
    pub pause_seconds: u16,
    pub hide_text: bool,
    pub hide_mode: HifzHideMode,
    pub hide_ratio: f32,
    pub current_ayah: u16,
    pub current_rep: u16,
    pub waiting_delay: bool,
    delay_until: Option<Instant>,
    pub timings: Vec<AyahTimingEntry>,
}

impl HifzTrainer {
    pub fn new() -> Self {
        Self {
            active: false,
            surah: 1,
            from_ayah: 1,
            to_ayah: 7,
            ayah_repeat: 3,
            pause_seconds: 2,
            hide_text: false,
            hide_mode: HifzHideMode::Off,
            hide_ratio: 0.45,
            current_ayah: 1,
            current_rep: 1,
            waiting_delay: false,
            delay_until: None,
            timings: Vec::new(),
        }
    }

    pub fn cycle_hide_mode(&mut self) {
        self.hide_mode = self.hide_mode.cycle();
        self.hide_text = self.hide_mode == HifzHideMode::FullHide;
    }

    pub fn cycle_hide_ratio(&mut self) {
        self.hide_ratio = if self.hide_ratio < 0.4 {
            0.6
        } else if self.hide_ratio < 0.75 {
            0.85
        } else {
            0.3
        };
    }

    pub fn configure(&mut self, surah: u16, from_ayah: u16, to_ayah: u16, repeat: u16, pause_secs: u16) {
        self.surah = surah;
        self.from_ayah = from_ayah.max(1);
        self.to_ayah = to_ayah.max(self.from_ayah);
        self.ayah_repeat = repeat.max(1);
        self.pause_seconds = pause_secs;
    }

    pub fn start(&mut self, timings: Vec<AyahTimingEntry>) -> Option<f64> {
        self.stop();
        if timings.is_empty() {
            return None;
        }
        self.timings = timings;
        self.active = true;
        self.current_ayah = self.from_ayah;
        self.current_rep = 1;
        self.timing_for_ayah(self.current_ayah).map(|t| t.start_time)
    }

    /// Refreshes active ayah timings when background sync/VAD upgrades `Estimated` timings mid-session.
    pub fn update_timings(&mut self, timings: Vec<AyahTimingEntry>) {
        if !timings.is_empty() {
            self.timings = timings;
        }
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.waiting_delay = false;
        self.delay_until = None;
    }

    fn timing_for_ayah(&self, ayah: u16) -> Option<&AyahTimingEntry> {
        self.timings.iter().find(|t| t.ayah == ayah)
    }

    pub fn tick(&mut self, pos_ms: f64) -> HifzAction {
        if !self.active {
            return HifzAction::None;
        }
        if self.waiting_delay {
            if let Some(until) = self.delay_until {
                if Instant::now() >= until {
                    self.waiting_delay = false;
                    self.delay_until = None;
                    let seek_ms = self.advance_step();
                    return HifzAction::ResumeAndSeekMs(seek_ms);
                }
            }
            return HifzAction::None;
        }
        let Some(entry) = self.timing_for_ayah(self.current_ayah) else {
            return HifzAction::None;
        };
        if entry.end_time > 0.0 && pos_ms >= entry.end_time - 60.0 {
            if self.pause_seconds > 0 {
                self.waiting_delay = true;
                self.delay_until =
                    Some(Instant::now() + std::time::Duration::from_secs(self.pause_seconds as u64));
                return HifzAction::PauseAudio;
            }
            let seek_ms = self.advance_step();
            return HifzAction::SeekMs(seek_ms);
        }
        HifzAction::None
    }

    fn advance_step(&mut self) -> f64 {
        if self.current_rep < self.ayah_repeat {
            self.current_rep += 1;
        } else {
            self.current_rep = 1;
            self.current_ayah = if self.current_ayah < self.to_ayah {
                self.current_ayah + 1
            } else {
                self.from_ayah
            };
        }
        self.timing_for_ayah(self.current_ayah)
            .map(|t| t.start_time)
            .unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progressive_word_hiding() {
        let verse = "الْحَمْدُ لِلَّهِ رَبِّ الْعَالَمِينَ";
        assert_eq!(format_ayah_for_hifz(verse, HifzHideMode::Off, 0.5), verse);
        assert!(format_ayah_for_hifz(verse, HifzHideMode::FullHide, 0.5).contains("استمع وردد"));
        let partial = format_ayah_for_hifz(verse, HifzHideMode::PartialWords, 0.65);
        assert!(partial.starts_with("الْحَمْدُ"));
        assert!(partial.contains('ـ'));
    }
}
