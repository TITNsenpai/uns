use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use windows::core::HSTRING;
use windows::Foundation::{TimeSpan, TypedEventHandler, Uri};
use windows::Media::Core::MediaSource;
use windows::Media::Playback::{MediaPlaybackState, MediaPlayer};

const CAIRO_STREAM_URLS: &[&str] = &[
    "https://stream.radiojar.com/8s5u5tpdtwzuv",
    "https://awwabradio.com/cairo",
    "https://radio.xecod.com/station/quran-cairo",
    "https://backup.qurango.net/radio/mix",
];

#[derive(Debug, Clone, Default)]
pub struct PlaybackSnapshot {
    pub playing: bool,
    pub buffering: bool,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub ended_flag: bool,
    pub failed_flag: bool,
    pub radio_failed: bool,
}

pub struct WinRtMediaController {
    player: Option<MediaPlayer>,
    radio_player: Option<MediaPlayer>,
    ended_flag: Arc<AtomicBool>,
    failed_flag: Arc<AtomicBool>,
    radio_failed_flag: Arc<AtomicBool>,
    radio_active: bool,
    radio_url_idx: usize,
    radio_opening_started_at: Option<Instant>,
    source_opened: bool,
    volume: f64,
    speed: f64,
    candidate_urls: Vec<String>,
    candidate_idx: usize,
    all_failed: bool,
    opening_started_at: Option<Instant>,
    pending_seek_secs: Mutex<Option<f64>>,
    virtual_pos_secs: f64,
    seek_hold: Option<(f64, Instant)>,
}

impl WinRtMediaController {
    pub fn new(initial_volume: f64, initial_speed: f64) -> Result<Self, String> {
        Ok(Self {
            player: None,
            radio_player: None,
            ended_flag: Arc::new(AtomicBool::new(false)),
            failed_flag: Arc::new(AtomicBool::new(false)),
            radio_failed_flag: Arc::new(AtomicBool::new(false)),
            radio_active: false,
            radio_url_idx: 0,
            radio_opening_started_at: None,
            source_opened: false,
            volume: initial_volume.clamp(0.0, 1.0),
            speed: initial_speed.clamp(0.5, 2.0),
            candidate_urls: Vec::new(),
            candidate_idx: 0,
            all_failed: false,
            opening_started_at: None,
            pending_seek_secs: Mutex::new(None),
            virtual_pos_secs: 0.0,
            seek_hold: None,
        })
    }

    pub fn candidate_urls(&self) -> &[String] {
        &self.candidate_urls
    }

    pub fn active_url(&self) -> Option<&str> {
        self.candidate_urls.get(self.candidate_idx).map(String::as_str)
    }

    pub fn mark_all_failed(&mut self) {
        self.all_failed = true;
        self.opening_started_at = None;
    }

    pub fn has_candidates(&self) -> bool {
        !self.candidate_urls.is_empty()
    }

    pub fn is_source_opened(&self) -> bool {
        self.source_opened
    }

    pub fn append_fallback_url(&mut self, url: String) {
        if !url.is_empty() && !self.candidate_urls.contains(&url) {
            self.candidate_urls.push(url);
        }
    }

    pub fn switch_primary_url(&mut self, url: String, keep_pos: f64, keep_playing: bool) {
        if url.is_empty() || self.active_url() == Some(url.as_str()) {
            return;
        }
        self.candidate_urls.retain(|u| u != &url);
        self.candidate_urls.insert(0, url);
        self.candidate_idx = 0;
        self.all_failed = false;
        self.ended_flag.store(false, Ordering::Relaxed);
        self.failed_flag.store(false, Ordering::Relaxed);
        let clean_pos = keep_pos.max(0.0);
        *self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner()) =
            if clean_pos > 0.05 { Some(clean_pos) } else { None };
        if keep_playing {
            self.open_current_candidate(true);
        } else {
            self.source_opened = false;
            self.opening_started_at = None;
        }
    }

    fn ensure_player(&mut self) -> Option<&MediaPlayer> {
        if self.player.is_none() {
            let player = MediaPlayer::new().ok()?;
            if let Ok(cmd) = player.CommandManager() {
                let _ = cmd.SetIsEnabled(false);
            }
            let _ = player.SetVolume(self.volume);
            let ef = Arc::clone(&self.ended_flag);
            let _ = player.MediaEnded(&TypedEventHandler::new(move |_, _| {
                ef.store(true, Ordering::Relaxed);
                Ok(())
            }));
            let ff = Arc::clone(&self.failed_flag);
            let _ = player.MediaFailed(&TypedEventHandler::new(move |_, _| {
                ff.store(true, Ordering::Relaxed);
                Ok(())
            }));
            self.player = Some(player);
        }
        self.player.as_ref()
    }

    fn ensure_radio_player(&mut self) -> Option<&MediaPlayer> {
        if self.radio_player.is_none() {
            let radio_player = MediaPlayer::new().ok()?;
            if let Ok(cmd) = radio_player.CommandManager() {
                let _ = cmd.SetIsEnabled(false);
            }
            let _ = radio_player.SetVolume(self.volume);
            let rf = Arc::clone(&self.radio_failed_flag);
            let _ = radio_player.MediaFailed(&TypedEventHandler::new(move |_, _| {
                rf.store(true, Ordering::Relaxed);
                Ok(())
            }));
            self.radio_player = Some(radio_player);
        }
        self.radio_player.as_ref()
    }

    pub fn load_track(&mut self, urls: Vec<String>, autoplay: bool, seek_secs: f64) {
        self.stop_radio();
        self.ended_flag.store(false, Ordering::Relaxed);
        self.failed_flag.store(false, Ordering::Relaxed);
        self.candidate_urls = urls;
        self.candidate_idx = 0;
        self.all_failed = false;
        self.source_opened = false;
        self.opening_started_at = None;
        let clean_seek = seek_secs.max(0.0);
        self.virtual_pos_secs = clean_seek;
        self.seek_hold = if clean_seek > 0.05 {
            Some((clean_seek, Instant::now() + Duration::from_millis(1500)))
        } else {
            None
        };
        *self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner()) =
            if clean_seek > 0.05 { Some(clean_seek) } else { None };
        if autoplay {
            self.open_current_candidate(true);
        } else if let Some(p) = self.player.as_ref() {
            let _ = p.Pause();
        }
    }

    fn open_current_candidate(&mut self, autoplay: bool) {
        let Some(url) = self.candidate_urls.get(self.candidate_idx).cloned() else {
            self.failed_flag.store(true, Ordering::Relaxed);
            return;
        };
        let uri_str = normalize_source_uri(&url);
        let h_str = HSTRING::from(uri_str.as_str());
        if let Ok(uri) = Uri::CreateUri(&h_str) {
            if let Ok(source) = MediaSource::CreateFromUri(&uri) {
                let vol = self.volume;
                let spd = self.speed;
                if let Some(p) = self.ensure_player() {
                    let _ = p.Pause();
                    let _ = p.SetSource(&source);
                    let _ = p.SetVolume(vol);
                    if let Ok(session) = p.PlaybackSession() {
                        let _ = session.SetPlaybackRate(spd);
                    }
                    if autoplay {
                        let _ = p.Play();
                        self.opening_started_at = Some(Instant::now());
                    } else {
                        self.opening_started_at = None;
                    }
                    self.source_opened = true;
                    return;
                }
            }
        }
        self.source_opened = false;
        self.opening_started_at = None;
        self.failed_flag.store(true, Ordering::Relaxed);
    }

    pub fn try_fallback_mirror(&mut self) -> bool {
        if self.candidate_idx + 1 < self.candidate_urls.len() {
            self.candidate_idx += 1;
            self.failed_flag.store(false, Ordering::Relaxed);
            self.open_current_candidate(true);
            return true;
        }
        self.all_failed = true;
        self.opening_started_at = None;
        false
    }

    pub fn play(&mut self) {
        self.stop_radio();
        if self.all_failed {
            self.candidate_idx = 0;
            self.all_failed = false;
            self.failed_flag.store(false, Ordering::Relaxed);
            self.open_current_candidate(true);
            return;
        }
        if !self.source_opened && !self.candidate_urls.is_empty() {
            self.open_current_candidate(true);
            return;
        }
        let spd = self.speed;
        if let Some(p) = self.ensure_player() {
            if let Ok(session) = p.PlaybackSession() {
                let _ = session.SetPlaybackRate(spd);
            }
            let _ = p.Play();
        }
        self.opening_started_at = Some(Instant::now());
    }

    pub fn pause(&mut self) {
        self.opening_started_at = None;
        if let Some(p) = self.player.as_ref() {
            let _ = p.Pause();
        }
    }

    pub fn seek_secs(&mut self, secs: f64) {
        let target = secs.max(0.0);
        self.virtual_pos_secs = target;
        self.seek_hold = Some((target, Instant::now() + Duration::from_millis(1250)));
        if !self.source_opened || self.player.is_none() {
            *self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner()) = Some(target);
            return;
        }
        if let Some(p) = self.player.as_ref() {
            if let Ok(session) = p.PlaybackSession() {
                let st = session.PlaybackState().unwrap_or(MediaPlaybackState::None);
                let ticks = (target * 10_000_000.0).round() as i64;
                if matches!(st, MediaPlaybackState::None | MediaPlaybackState::Opening) {
                    *self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner()) = Some(target);
                    if st == MediaPlaybackState::Opening {
                        let _ = session.SetPosition(TimeSpan { Duration: ticks });
                    }
                } else if session.SetPosition(TimeSpan { Duration: ticks }).is_err() {
                    *self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner()) = Some(target);
                }
            }
        }
    }

    pub fn set_volume(&mut self, vol: f64) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(p) = self.player.as_ref() {
            let _ = p.SetVolume(self.volume);
        }
        if let Some(rp) = self.radio_player.as_ref() {
            let _ = rp.SetVolume(self.volume);
        }
    }

    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed.clamp(0.5, 2.0);
        if let Some(p) = self.player.as_ref() {
            if let Ok(session) = p.PlaybackSession() {
                let _ = session.SetPlaybackRate(self.speed);
            }
        }
    }

    pub fn start_radio(&mut self) {
        if let Some(p) = self.player.as_ref() {
            let _ = p.Pause();
        }
        self.opening_started_at = None;
        self.radio_active = true;
        self.radio_url_idx = 0;
        self.radio_failed_flag.store(false, Ordering::Relaxed);
        self.open_radio_url();
    }

    fn open_radio_url(&mut self) {
        let url = CAIRO_STREAM_URLS[self.radio_url_idx % CAIRO_STREAM_URLS.len()];
        let h_str = HSTRING::from(url);
        let mut opened = false;
        if let Ok(uri) = Uri::CreateUri(&h_str) {
            if let Ok(source) = MediaSource::CreateFromUri(&uri) {
                let vol = self.volume;
                if let Some(rp) = self.ensure_radio_player() {
                    let _ = rp.SetSource(&source);
                    let _ = rp.SetVolume(vol);
                    let _ = rp.Play();
                    opened = true;
                }
            }
        }
        if opened {
            self.radio_opening_started_at = Some(Instant::now());
        } else {
            self.radio_opening_started_at = None;
            self.radio_failed_flag.store(true, Ordering::Relaxed);
        }
    }

    pub fn stop_radio(&mut self) {
        self.radio_opening_started_at = None;
        self.radio_failed_flag.store(false, Ordering::Relaxed);
        if self.radio_active {
            self.radio_active = false;
            if let Some(rp) = self.radio_player.as_ref() {
                let _ = rp.Pause();
            }
        }
    }

    pub fn is_radio_active(&self) -> bool {
        self.radio_active
    }

    pub fn poll(&mut self) -> PlaybackSnapshot {
        if self.radio_active {
            let mut radio_failed_now = self.radio_failed_flag.swap(false, Ordering::Relaxed);
            let session = self.radio_player.as_ref().and_then(|rp| rp.PlaybackSession().ok());
            let state = session
                .as_ref()
                .and_then(|s| s.PlaybackState().ok())
                .unwrap_or(MediaPlaybackState::None);
            if state == MediaPlaybackState::Playing {
                self.radio_opening_started_at = None;
            } else if !radio_failed_now
                && self
                    .radio_opening_started_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_secs(8))
            {
                self.radio_opening_started_at = None;
                radio_failed_now = true;
            }
            if radio_failed_now {
                if self.radio_url_idx + 1 < CAIRO_STREAM_URLS.len() {
                    self.radio_url_idx += 1;
                    self.open_radio_url();
                    return PlaybackSnapshot {
                        buffering: true,
                        ..Default::default()
                    };
                } else {
                    self.stop_radio();
                    return PlaybackSnapshot {
                        radio_failed: true,
                        ..Default::default()
                    };
                }
            }
            return PlaybackSnapshot {
                playing: state == MediaPlaybackState::Playing,
                buffering: matches!(state, MediaPlaybackState::Opening | MediaPlaybackState::Buffering)
                    || self.radio_opening_started_at.is_some(),
                position_secs: 0.0,
                duration_secs: 0.0,
                ended_flag: false,
                failed_flag: false,
                radio_failed: false,
            };
        }

        let ended_flag = self.ended_flag.swap(false, Ordering::Relaxed);
        let failed_flag = self.failed_flag.swap(false, Ordering::Relaxed);

        if !self.source_opened || self.player.is_none() {
            return PlaybackSnapshot {
                playing: false,
                buffering: false,
                position_secs: self.virtual_pos_secs,
                duration_secs: 0.0,
                ended_flag,
                failed_flag,
                radio_failed: false,
            };
        }

        let Some(player) = self.player.as_ref() else {
            return PlaybackSnapshot {
                position_secs: self.virtual_pos_secs,
                ended_flag,
                failed_flag,
                ..Default::default()
            };
        };
        let Ok(session) = player.PlaybackSession() else {
            return PlaybackSnapshot {
                position_secs: self.virtual_pos_secs,
                ended_flag,
                failed_flag,
                ..Default::default()
            };
        };
        let state = session.PlaybackState().unwrap_or(MediaPlaybackState::None);
        let pos_ticks = session.Position().map(|t| t.Duration).unwrap_or(0);
        let dur_ticks = session.NaturalDuration().map(|t| t.Duration).unwrap_or(0);
        let raw_pos = if pos_ticks > 0 && pos_ticks < 360_000_000_000 {
            pos_ticks as f64 / 10_000_000.0
        } else {
            0.0
        };
        let duration_secs = if dur_ticks > 10_000_000 && dur_ticks < 360_000_000_000 {
            dur_ticks as f64 / 10_000_000.0
        } else {
            0.0
        };

        if state == MediaPlaybackState::Playing && (raw_pos > 0.05 || duration_secs > 1.0) {
            self.opening_started_at = None;
        }
        let mut timed_out_failed = failed_flag;
        if !timed_out_failed && !ended_flag && !self.all_failed {
            if let Some(started) = self.opening_started_at {
                let stalled = matches!(state, MediaPlaybackState::None | MediaPlaybackState::Opening | MediaPlaybackState::Buffering)
                    && raw_pos < 0.05
                    && duration_secs < 1.0;
                if stalled && started.elapsed() >= Duration::from_secs(7) {
                    self.opening_started_at = None;
                    timed_out_failed = true;
                } else if state == MediaPlaybackState::Paused {
                    self.opening_started_at = None;
                }
            }
        }
        let failed_flag = timed_out_failed;

        if !matches!(state, MediaPlaybackState::None | MediaPlaybackState::Opening)
            && (duration_secs > 1.0 || matches!(state, MediaPlaybackState::Playing | MediaPlaybackState::Paused))
        {
            let mut pend = self.pending_seek_secs.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(seek) = pend.take() {
                let clamped = if duration_secs > 1.5 {
                    seek.min(duration_secs - 0.4).max(0.0)
                } else {
                    seek.max(0.0)
                };
                let ticks = (clamped * 10_000_000.0).round() as i64;
                if session.SetPosition(TimeSpan { Duration: ticks }).is_ok() {
                    self.virtual_pos_secs = clamped;
                    self.seek_hold = Some((clamped, Instant::now() + Duration::from_millis(1250)));
                } else if duration_secs <= 1.0 {
                    *pend = Some(seek);
                }
            }
        }

        let position_secs = if let Some((hold_target, hold_until)) = self.seek_hold {
            if Instant::now() >= hold_until || (raw_pos - hold_target).abs() <= 1.20 {
                self.seek_hold = None;
                self.virtual_pos_secs = raw_pos;
                raw_pos
            } else {
                hold_target
            }
        } else {
            self.virtual_pos_secs = raw_pos;
            raw_pos
        };

        PlaybackSnapshot {
            playing: state == MediaPlaybackState::Playing,
            buffering: matches!(state, MediaPlaybackState::Opening | MediaPlaybackState::Buffering),
            position_secs,
            duration_secs,
            ended_flag,
            failed_flag,
            radio_failed: false,
        }
    }
}

pub fn normalize_source_uri(input: &str) -> String {
    if input.starts_with("http://") || input.starts_with("https://") || input.starts_with("file:///") {
        return input.to_string();
    }
    let forward = input.replace('\\', "/");
    if forward.starts_with('/') {
        format!("file://{forward}")
    } else {
        format!("file:///{forward}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_source_uri_and_unopened_seek_hold() {
        assert_eq!(
            normalize_source_uri(r"C:\Audio\001.mp3"),
            "file:///C:/Audio/001.mp3"
        );
        assert_eq!(
            normalize_source_uri("https://server13.mp3quran.net/husr/001.mp3"),
            "https://server13.mp3quran.net/husr/001.mp3"
        );

        let mut mc = WinRtMediaController::new(0.8, 1.0).unwrap();
        mc.load_track(
            vec!["https://server13.mp3quran.net/husr/001.mp3".into()],
            false,
            12.0,
        );
        assert!(mc.has_candidates());
        assert!(!mc.is_source_opened());
        let snap1 = mc.poll();
        assert!((snap1.position_secs - 12.0).abs() < 0.01);

        mc.seek_secs(42.5);
        let snap2 = mc.poll();
        assert!((snap2.position_secs - 42.5).abs() < 0.01);

        mc.append_fallback_url("https://verses.quran.com/001.mp3".into());
        mc.append_fallback_url("https://verses.quran.com/001.mp3".into());
        assert_eq!(mc.candidate_urls.len(), 2);
    }

    #[test]
    fn test_radio_exhaustion_stops_radio_and_flags_failure() {
        let mut mc = WinRtMediaController::new(0.8, 1.0).unwrap();
        mc.radio_active = true;
        mc.radio_url_idx = CAIRO_STREAM_URLS.len() - 1;
        mc.radio_failed_flag.store(true, Ordering::Relaxed);
        let snap = mc.poll();
        assert!(!mc.is_radio_active());
        assert!(snap.radio_failed);
    }

    #[test]
    fn test_radio_stall_timeout_advances_and_exhausts() {
        assert!(CAIRO_STREAM_URLS.len() >= 4);
        assert!(CAIRO_STREAM_URLS.iter().all(|u| u.starts_with("https://") && !u.contains("?t=")));

        let mut mc = WinRtMediaController::new(0.8, 1.0).unwrap();
        mc.radio_active = true;
        mc.radio_url_idx = CAIRO_STREAM_URLS.len() - 1;
        mc.radio_opening_started_at = Some(Instant::now() - Duration::from_secs(9));
        let snap = mc.poll();
        assert!(!mc.is_radio_active());
        assert!(mc.radio_opening_started_at.is_none());
        assert!(snap.radio_failed);
    }
}
