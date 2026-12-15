use crate::audio::sync::AyahTimingEntry;
use std::time::Instant;

pub enum HifzAction {
    None,
    SeekMs(f64),
    PauseAudio,
    ResumeAndSeekMs(f64),
}

pub struct HifzTrainer {
    pub active: bool,
    pub surah: u16,
    pub from_ayah: u16,
    pub to_ayah: u16,
    pub ayah_repeat: u16,
    pub pause_seconds: u16,
    pub hide_text: bool,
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
            current_ayah: 1,
            current_rep: 1,
            waiting_delay: false,
            delay_until: None,
            timings: Vec::new(),
        }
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
