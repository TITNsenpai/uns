use rodio::decoder::LoopedDecoder;
use rodio::{ChannelCount, Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Sample, SampleRate, Source};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub enum AmbientStream {
    File(LoopedDecoder<BufReader<File>>),
    Mem(LoopedDecoder<Cursor<Vec<u8>>>),
}

impl Iterator for AmbientStream {
    type Item = Sample;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            AmbientStream::File(d) => d.next(),
            AmbientStream::Mem(d) => d.next(),
        }
    }
}

impl Source for AmbientStream {
    #[inline]
    fn current_span_len(&self) -> Option<usize> {
        match self {
            AmbientStream::File(d) => d.current_span_len(),
            AmbientStream::Mem(d) => d.current_span_len(),
        }
    }

    #[inline]
    fn channels(&self) -> ChannelCount {
        match self {
            AmbientStream::File(d) => d.channels(),
            AmbientStream::Mem(d) => d.channels(),
        }
    }

    #[inline]
    fn sample_rate(&self) -> SampleRate {
        match self {
            AmbientStream::File(d) => d.sample_rate(),
            AmbientStream::Mem(d) => d.sample_rate(),
        }
    }

    #[inline]
    fn total_duration(&self) -> Option<Duration> {
        None
    }

    #[inline]
    fn try_seek(&mut self, pos: Duration) -> Result<(), rodio::source::SeekError> {
        match self {
            AmbientStream::File(d) => d.try_seek(pos),
            AmbientStream::Mem(d) => d.try_seek(pos),
        }
    }
}

/// Opens a local ambient MP3 as a zero-copy looping stream with explicit MP3 hints,
/// retrying from memory if buffered file probing encounters an edge case.
pub fn open_ambient_looped(path: &Path) -> Result<AmbientStream, String> {
    let file = File::open(path).map_err(|e| format!("open failed ({}): {e}", path.display()))?;
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if let Ok(looped) = Decoder::builder()
        .with_data(BufReader::new(file))
        .with_byte_len(len)
        .with_hint("mp3")
        .with_mime_type("audio/mpeg")
        .with_seekable(true)
        .build_looped()
    {
        return Ok(AmbientStream::File(looped));
    }

    let bytes = std::fs::read(path).map_err(|e| format!("read failed ({}): {e}", path.display()))?;
    let byte_len = bytes.len() as u64;
    Decoder::builder()
        .with_data(Cursor::new(bytes))
        .with_byte_len(byte_len)
        .with_hint("mp3")
        .with_mime_type("audio/mpeg")
        .with_seekable(true)
        .build_looped()
        .map(AmbientStream::Mem)
        .map_err(|e| format!("decode failed ({}): {e}", path.display()))
}

#[derive(Debug, Clone, Copy)]
pub struct AmbientTrackMeta {
    pub id: &'static str,
    pub label: &'static str,
    pub rel_path: &'static str,
}

pub const AMBIENT_TRACKS: &[AmbientTrackMeta] = &[
    AmbientTrackMeta { id: "rain", label: "مطر هادئ على الأوراق", rel_path: "assets/ambient/rain.mp3" },
    AmbientTrackMeta { id: "rain_window", label: "مطر على الزجاج", rel_path: "assets/ambient/rain_window.mp3" },
    AmbientTrackMeta { id: "heavy_rain", label: "مطر غزير", rel_path: "assets/ambient/heavy_rain.mp3" },
    AmbientTrackMeta { id: "ocean", label: "أمواج البحر", rel_path: "assets/ambient/ocean.mp3" },
    AmbientTrackMeta { id: "river", label: "جدول ونهر هادئ", rel_path: "assets/ambient/river.mp3" },
    AmbientTrackMeta { id: "waterfall", label: "شلال طبيعي", rel_path: "assets/ambient/waterfall.mp3" },
    AmbientTrackMeta { id: "droplets", label: "قطرات ندى", rel_path: "assets/ambient/droplets.mp3" },
    AmbientTrackMeta { id: "wind", label: "حفيف الرياح والأشجار", rel_path: "assets/ambient/wind.mp3" },
    AmbientTrackMeta { id: "birds", label: "عصافير الفجر", rel_path: "assets/ambient/birds.mp3" },
    AmbientTrackMeta { id: "jungle", label: "غابة وطيور حية", rel_path: "assets/ambient/jungle.mp3" },
    AmbientTrackMeta { id: "thunder", label: "رعد بعيد", rel_path: "assets/ambient/thunder.mp3" },
    AmbientTrackMeta { id: "campfire", label: "مدفأة وحطب هادئ", rel_path: "assets/ambient/campfire.mp3" },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SfxKind {
    Tap,
    ToggleOn,
    ToggleOff,
    Complete,
    Card,
    Open,
    Close,
}

impl SfxKind {
    fn rel_path(self) -> &'static str {
        match self {
            SfxKind::Tap => "assets/sfx/tap.mp3",
            SfxKind::ToggleOn => "assets/sfx/toggle_on.mp3",
            SfxKind::ToggleOff => "assets/sfx/toggle_off.mp3",
            SfxKind::Complete => "assets/sfx/complete.mp3",
            SfxKind::Card => "assets/sfx/wave_card.mp3",
            SfxKind::Open => "assets/sfx/wave_open.mp3",
            SfxKind::Close => "assets/sfx/wave_close.mp3",
        }
    }

    fn base_volume(self) -> f32 {
        match self {
            SfxKind::Tap => 0.72,
            SfxKind::ToggleOn | SfxKind::ToggleOff => 0.78,
            SfxKind::Complete => 0.88,
            SfxKind::Card | SfxKind::Open => 0.68,
            SfxKind::Close => 0.60,
        }
    }

    fn cooldown_ms(self) -> u64 {
        match self {
            SfxKind::Tap => 50,
            SfxKind::ToggleOn | SfxKind::ToggleOff => 60,
            SfxKind::Card => 95,
            SfxKind::Open | SfxKind::Close => 120,
            SfxKind::Complete => 260,
        }
    }
}

pub struct NativeAmbientAndSfx {
    assets_root: PathBuf,
    sink: Option<MixerDeviceSink>,
    ambient_players: HashMap<&'static str, Player>,
    pub levels: HashMap<&'static str, f32>,
    fade_ratio: f32,
    sfx_bytes: HashMap<SfxKind, Vec<u8>>,
    last_sfx: HashMap<SfxKind, Instant>,
    pub sfx_enabled: bool,
    pub sfx_volume: f32,
    rng_state: u32,
}

impl NativeAmbientAndSfx {
    pub fn new(assets_root: &Path, sfx_enabled: bool, sfx_volume: f32) -> Self {
        let mut levels = HashMap::new();
        for t in AMBIENT_TRACKS {
            levels.insert(t.id, 0.0);
        }
        let mut sfx_bytes = HashMap::new();
        for kind in [
            SfxKind::Tap,
            SfxKind::ToggleOn,
            SfxKind::ToggleOff,
            SfxKind::Complete,
            SfxKind::Card,
            SfxKind::Open,
            SfxKind::Close,
        ] {
            if let Ok(bytes) = std::fs::read(assets_root.join(kind.rel_path())) {
                sfx_bytes.insert(kind, bytes);
            }
        }
        Self {
            assets_root: assets_root.to_path_buf(),
            sink: None,
            ambient_players: HashMap::new(),
            levels,
            fade_ratio: 1.0,
            sfx_bytes,
            last_sfx: HashMap::new(),
            sfx_enabled,
            sfx_volume: sfx_volume.clamp(0.0, 1.0),
            rng_state: 0x9E37_79B9,
        }
    }

    fn ensure_sink(&mut self) -> Option<&MixerDeviceSink> {
        if self.sink.is_none() {
            if let Ok(mut opened) = DeviceSinkBuilder::open_default_sink() {
                opened.log_on_drop(false);
                self.sink = Some(opened);
            }
        }
        self.sink.as_ref()
    }

    pub fn set_level(&mut self, id: &str, value: f32) {
        let Some(meta) = AMBIENT_TRACKS.iter().find(|t| t.id == id) else {
            return;
        };
        let clamped = value.clamp(0.0, 1.0);
        self.levels.insert(meta.id, clamped);
        if clamped <= 0.01 {
            if let Some(p) = self.ambient_players.remove(meta.id) {
                p.stop();
            }
            return;
        }
        let vol = (clamped * 0.92 * self.fade_ratio).clamp(0.0, 1.0);
        if let Some(player) = self.ambient_players.get(meta.id) {
            if !player.empty() {
                player.set_volume(vol);
                player.play();
                return;
            }
        }
        self.ambient_players.remove(meta.id);
        let full_path = self.assets_root.join(meta.rel_path);
        let Ok(source) = open_ambient_looped(&full_path) else {
            return;
        };
        let Some(sink) = self.ensure_sink() else {
            return;
        };
        let player = Player::connect_new(sink.mixer());
        player.set_volume(vol);
        player.append(source);
        player.play();
        self.ambient_players.insert(meta.id, player);
    }

    pub fn mute_all(&mut self) {
        for (_, p) in self.ambient_players.drain() {
            p.stop();
        }
        for v in self.levels.values_mut() {
            *v = 0.0;
        }
    }

    pub fn is_any_active(&self) -> bool {
        self.levels.values().any(|&v| v > 0.01)
    }

    pub fn set_fade_ratio(&mut self, ratio: f32) {
        self.fade_ratio = ratio.clamp(0.0, 1.0);
        for (id, player) in &self.ambient_players {
            let lvl = self.levels.get(id).copied().unwrap_or(0.0);
            player.set_volume((lvl * 0.92 * self.fade_ratio).clamp(0.0, 1.0));
        }
    }

    pub fn play_sfx(&mut self, kind: SfxKind, recitation_playing: bool) {
        if !self.sfx_enabled || self.sfx_volume <= 0.01 {
            return;
        }
        if recitation_playing && kind == SfxKind::Card {
            return;
        }
        let now = Instant::now();
        if let Some(prev) = self.last_sfx.get(&kind) {
            if now.duration_since(*prev) < Duration::from_millis(kind.cooldown_ms()) {
                return;
            }
        }
        self.last_sfx.insert(kind, now);

        let Some(raw) = self.sfx_bytes.get(&kind).cloned() else {
            return;
        };
        let raw_len = raw.len() as u64;
        let Ok(source) = Decoder::builder()
            .with_data(Cursor::new(raw))
            .with_byte_len(raw_len)
            .with_hint("mp3")
            .with_mime_type("audio/mpeg")
            .build()
        else {
            return;
        };
        let quiet_factor = if recitation_playing { 0.24 } else { 1.0 };
        let final_vol = (kind.base_volume() * self.sfx_volume * 0.68 * quiet_factor).clamp(0.01, 0.85);
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 17;
        self.rng_state ^= self.rng_state << 5;
        let pitch = 0.97 + ((self.rng_state % 600) as f32 / 10000.0);

        let Some(sink) = self.ensure_sink() else {
            return;
        };
        let player = Player::connect_new(sink.mixer());
        player.set_volume(final_vol);
        player.set_speed(pitch);
        player.append(source);
        player.play();
        player.detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_ambient_tracks_decode_and_audible() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let assets_root = manifest_dir.parent().unwrap().join("src");
        let mut too_quiet = Vec::new();
        for track in AMBIENT_TRACKS {
            let p = assets_root.join(track.rel_path);
            assert!(p.exists(), "missing ambient track: {}", p.display());
            let mut src = open_ambient_looped(&p).expect("open ambient track");
            let ch = src.channels().get();
            let sr = src.sample_rate().get();
            assert_eq!(ch, 2, "track {} should be stereo", track.id);
            assert!(sr >= 22_050, "track {} unexpected sample_rate {}", track.id, sr);

            let want = (sr as usize) * (ch as usize) * 8;
            let mut sum_sq = 0.0f64;
            let mut max_abs = 0.0f64;
            let mut n = 0usize;
            for _ in 0..want {
                if let Some(s) = src.next() {
                    let v = s as f64;
                    sum_sq += v * v;
                    let av = v.abs();
                    if av > max_abs {
                        max_abs = av;
                    }
                    n += 1;
                } else {
                    break;
                }
            }
            assert_eq!(n, want, "track {} decoded fewer samples than 8s ({n}/{want})", track.id);
            let rms = (sum_sq / (n.max(1) as f64)).sqrt();
            let rms_dbfs = if rms > 1e-12 { 20.0 * rms.log10() } else { -120.0 };
            let peak_dbfs = if max_abs > 1e-12 { 20.0 * max_abs.log10() } else { -120.0 };
            println!(
                "AMBIENT {} => {} Hz {} ch | 8s RMS = {:.2} dBFS | peak = {:.2} dBFS",
                track.id, sr, ch, rms_dbfs, peak_dbfs
            );
            // Sparse single water droplets naturally contain quiet pauses between drops.
            let rms_floor = if track.id == "droplets" { -44.0 } else { -36.0 };
            if peak_dbfs <= -15.0 || rms_dbfs <= rms_floor {
                too_quiet.push(format!(
                    "{} (RMS {:.2} dBFS, peak {:.2} dBFS, {} Hz)",
                    track.id, rms_dbfs, peak_dbfs, sr
                ));
            }
        }
        assert!(
            too_quiet.is_empty(),
            "Ambient tracks too quiet/inaudible (peak <= -15 dBFS or RMS <= -36 dBFS): {}",
            too_quiet.join(", ")
        );

        for kind in [
            SfxKind::Tap,
            SfxKind::ToggleOn,
            SfxKind::ToggleOff,
            SfxKind::Complete,
            SfxKind::Card,
            SfxKind::Open,
            SfxKind::Close,
        ] {
            let p = assets_root.join(kind.rel_path());
            let raw = std::fs::read(&p).expect("read sfx");
            let raw_len = raw.len() as u64;
            let dec = Decoder::builder()
                .with_data(Cursor::new(raw))
                .with_byte_len(raw_len)
                .with_hint("mp3")
                .with_mime_type("audio/mpeg")
                .build()
                .expect("decode sfx");
            let count = dec.take(2000).count();
            assert!(count > 100, "SFX {:?} too few samples: {}", kind, count);
        }
    }
}
