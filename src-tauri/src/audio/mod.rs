pub mod ambient_sfx;
pub mod downloads;
pub mod hifz;
pub mod media_player;
pub mod recorder;
pub mod sync;
pub mod vad;

use std::sync::mpsc::Sender;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub enum SmtcAction {
    Play,
    Pause,
    Toggle,
    Next,
    Prev,
}

#[derive(Default)]
pub struct SmtcController {
    controls: Option<souvlaki::MediaControls>,
    last_meta_key: Option<(String, String, Option<String>, u64)>,
    last_playing: Option<bool>,
    last_pos_bucket: u64,
    was_enabled: bool,
}

impl SmtcController {
    pub fn init(&mut self, hwnd_raw: isize, tx: Sender<SmtcAction>) {
        let config = souvlaki::PlatformConfig {
            dbus_name: "com_uns_app",
            display_name: "أُنس — القرآن الكريم",
            hwnd: Some(hwnd_raw as *mut std::ffi::c_void),
        };
        if let Ok(mut controls) = souvlaki::MediaControls::new(config) {
            let _ = controls.attach(move |event: souvlaki::MediaControlEvent| {
                let action = match event {
                    souvlaki::MediaControlEvent::Play => Some(SmtcAction::Play),
                    souvlaki::MediaControlEvent::Pause | souvlaki::MediaControlEvent::Stop => Some(SmtcAction::Pause),
                    souvlaki::MediaControlEvent::Toggle => Some(SmtcAction::Toggle),
                    souvlaki::MediaControlEvent::Next => Some(SmtcAction::Next),
                    souvlaki::MediaControlEvent::Previous => Some(SmtcAction::Prev),
                    _ => None,
                };
                if let Some(act) = action {
                    let _ = tx.send(act);
                }
            });
            self.controls = Some(controls);
        }
    }

    pub fn update(
        &mut self,
        enabled: bool,
        playing: bool,
        title: &str,
        artist: &str,
        cover_path: Option<String>,
        pos_secs: f64,
        dur_secs: f64,
    ) {
        let Some(controls) = self.controls.as_mut() else {
            return;
        };
        if !enabled {
            if self.was_enabled {
                let _ = controls.set_playback(souvlaki::MediaPlayback::Stopped);
                self.was_enabled = false;
                self.last_playing = None;
            }
            return;
        }

        let dur_rounded = if dur_secs.is_finite() && dur_secs > 1.0 {
            dur_secs.round() as u64
        } else {
            0
        };
        let meta_key = (title.to_string(), artist.to_string(), cover_path.clone(), dur_rounded);
        if self.last_meta_key.as_ref() != Some(&meta_key) {
            let cover_url = cover_path.map(|p| {
                let f = p.replace('\\', "/");
                if f.starts_with('/') { format!("file://{f}") } else { format!("file:///{f}") }
            });
            let dur = if dur_rounded > 0 { Some(Duration::from_secs(dur_rounded)) } else { None };
            let _ = controls.set_metadata(souvlaki::MediaMetadata {
                title: Some(title),
                artist: Some(artist),
                album: Some("أُنس — القرآن الكريم"),
                cover_url: cover_url.as_deref(),
                duration: dur,
            });
            self.last_meta_key = Some(meta_key);
        }

        let pos_bucket = if pos_secs.is_finite() && pos_secs >= 0.0 {
            (pos_secs as u64) / 5
        } else {
            0
        };
        if !self.was_enabled || self.last_playing != Some(playing) || self.last_pos_bucket != pos_bucket {
            let pos = if pos_secs.is_finite() && pos_secs >= 0.0 {
                Some(souvlaki::MediaPosition(Duration::from_secs_f64(pos_secs)))
            } else {
                None
            };
            let playback = if playing {
                souvlaki::MediaPlayback::Playing { progress: pos }
            } else {
                souvlaki::MediaPlayback::Paused { progress: pos }
            };
            let _ = controls.set_playback(playback);
            self.was_enabled = true;
            self.last_playing = Some(playing);
            self.last_pos_bucket = pos_bucket;
        }
    }
}
