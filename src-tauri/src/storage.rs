use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Daily Khatma reading/listening plan stored inside `state.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct KhatmaPlan {
    pub days: u16,
    pub start_day: i64,
    pub done_days: Vec<u16>,
}

impl Default for KhatmaPlan {
    fn default() -> Self {
        Self {
            days: 30,
            start_day: 0,
            done_days: Vec::new(),
        }
    }
}

/// Custom user Surah playlist stored inside `state.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub surahs: Vec<u16>,
}

/// Persisted user preferences and playback state stored in `app_data_dir/state.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PersistedState {
    pub last_surah: u16,
    pub last_reciter_id: String,
    pub last_position_secs: f64,
    pub volume: f64,
    pub speed: f64,
    pub repeat_mode: String,
    pub favorites: Vec<u16>,
    pub favorite_reciters: Vec<String>,
    pub playlists: Vec<Playlist>,
    pub bookmarks: Vec<String>,
    #[serde(default)]
    pub colored_bookmarks: HashMap<String, String>,
    #[serde(default = "default_wird_goal")]
    pub daily_wird_goal_ayahs: u32,
    #[serde(default)]
    pub daily_ayahs_read_today: u32,
    #[serde(default)]
    pub daily_ayahs_date: i64,
    #[serde(default)]
    pub daily_streak_count: u32,
    #[serde(default)]
    pub daily_streak_last_day: i64,
    pub background_id: String,
    pub custom_background_path: Option<String>,
    pub glass_intensity: f64,
    pub bg_brightness: f64,
    pub auto_rotate_bg: bool,
    pub auto_rotate_secs: u32,
    pub font_scale: f64,
    pub show_subtitle_ayah: bool,
    pub khatma: Option<KhatmaPlan>,
    pub hifz_memorized: HashMap<u16, Vec<[u16; 2]>>,
    pub hifz_review: HashMap<u16, i64>,
    pub track_resume: HashMap<String, f64>,
    pub custom_download_dir: Option<String>,
    pub prayer_city: String,
    pub notch_enabled: bool,
    pub sfx_enabled: bool,
    pub sfx_volume: f64,
    pub custom_positions: HashMap<String, [f64; 2]>,
    pub ui_theme: String,
    pub auto_rotate_media: String,
    pub sync_offset_ms: i32,
    pub lock_screen_controls_enabled: bool,
    pub breathing_focus_enabled: bool,
    pub ayah_progress_ring_enabled: bool,
    pub zen_sync_controls_enabled: bool,
    #[serde(default)]
    pub low_ram_mode: bool,
    #[serde(default = "default_true")]
    pub notch_autohide: bool,
    #[serde(default)]
    pub dismissed_update_version: Option<String>,
}

fn default_true() -> bool {
    true
}

fn default_wird_goal() -> u32 {
    20
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            last_surah: 1,
            last_reciter_id: "118_118".to_string(),
            last_position_secs: 0.0,
            volume: 0.85,
            speed: 1.0,
            repeat_mode: "auto_next".to_string(),
            favorites: vec![1, 18, 36, 55, 67],
            favorite_reciters: vec!["118_118".to_string(), "112_112".to_string()],
            playlists: vec![
                Playlist {
                    id: "dawn".to_string(),
                    name: "تلاوات الفجر الهادئة".to_string(),
                    surahs: vec![1, 36, 55, 67, 78],
                },
                Playlist {
                    id: "friday".to_string(),
                    name: "الكهف وسنن الجمعة".to_string(),
                    surahs: vec![18, 62, 87, 88],
                },
            ],
            bookmarks: Vec::new(),
            colored_bookmarks: HashMap::new(),
            daily_wird_goal_ayahs: 20,
            daily_ayahs_read_today: 0,
            daily_ayahs_date: 0,
            daily_streak_count: 0,
            daily_streak_last_day: 0,
            background_id: "space_jwst_nebula".to_string(),
            custom_background_path: None,
            glass_intensity: 0.55,
            bg_brightness: 0.92,
            auto_rotate_bg: false,
            auto_rotate_secs: 120,
            font_scale: 1.0,
            show_subtitle_ayah: true,
            khatma: None,
            hifz_memorized: HashMap::new(),
            hifz_review: HashMap::new(),
            track_resume: HashMap::new(),
            custom_download_dir: None,
            prayer_city: "cairo".to_string(),
            notch_enabled: true,
            sfx_enabled: true,
            sfx_volume: 0.85,
            custom_positions: HashMap::new(),
            ui_theme: "liquid_glass".to_string(),
            auto_rotate_media: "all".to_string(),
            sync_offset_ms: 75,
            lock_screen_controls_enabled: true,
            breathing_focus_enabled: false,
            ayah_progress_ring_enabled: true,
            zen_sync_controls_enabled: true,
            low_ram_mode: false,
            notch_autohide: true,
            dismissed_update_version: None,
        }
    }
}

/// Validates that a reciter identifier only contains safe path characters.
pub fn validate_reciter_id(reciter_id: &str) -> Result<(), String> {
    if reciter_id.is_empty() || reciter_id.len() > 64 {
        return Err("Invalid reciter ID length".to_string());
    }
    if !reciter_id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Invalid characters in reciter ID".to_string());
    }
    Ok(())
}

/// Validates surah numbers in the Quran range `1..=114`.
pub fn validate_surah(surah: u16) -> Result<(), String> {
    if !(1..=114).contains(&surah) {
        return Err(format!("Surah number out of range: {}", surah));
    }
    Ok(())
}

/// Validates that an audio download URL uses HTTPS and comes from a trusted recitation host.
pub fn validate_audio_url(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("Invalid URL: {}", e))?;
    if parsed.scheme() != "https" {
        return Err("Only HTTPS audio URLs are permitted".to_string());
    }
    let host = parsed.host_str().unwrap_or("");
    let path = parsed.path();
    let allowed = host == "mp3quran.net"
        || host.ends_with(".mp3quran.net")
        || host == "download.quranicaudio.com"
        || host == "mirrors.quranicaudio.com"
        || host == "verses.quran.com"
        || host == "audio.qurancdn.com"
        || host == "cdn.islamic.network"
        || host == "quranapi.pages.dev"
        || host == "everyayah.com"
        || host.ends_with(".everyayah.com")
        || host == "media.quranify.pro"
        || host == "archive.org"
        || host.ends_with(".archive.org")
        || (host == "raw.githubusercontent.com"
            && path.starts_with("/The-Quran-Project/Quran-Audio-Chapters/"))
        || (host == "github.com"
            && path.starts_with("/The-Quran-Project/Quran-Audio-Chapters/"));
    if !allowed {
        return Err(format!("Untrusted audio host: {}", host));
    }
    Ok(())
}

/// Returns the formatted 3-digit MP3 filename for a surah (e.g. `001.mp3`).
pub fn surah_filename(surah: u16) -> String {
    format!("{:03}.mp3", surah)
}

/// Builds the local cache path under a given audio root (`<audio_root>/<reciter_id>/<surah>.mp3`).
pub fn surah_cache_file(audio_root: &Path, reciter_id: &str, surah: u16) -> Result<PathBuf, String> {
    validate_reciter_id(reciter_id)?;
    validate_surah(surah)?;
    Ok(audio_root.join(reciter_id).join(surah_filename(surah)))
}

/// Builds the local cache path for word-synced timing JSON.
pub fn sync_file_path(base_dir: &Path, reciter_id: &str, surah: u16) -> Result<PathBuf, String> {
    validate_reciter_id(reciter_id)?;
    validate_surah(surah)?;
    Ok(base_dir
        .join("sync_cache")
        .join(reciter_id)
        .join(format!("{:03}.json", surah)))
}

/// Builds the cache path for Quran.com word-sync JSON (`sync_cache/qc_<qid>_<surah>.json`).
pub fn qc_sync_file_path(base_dir: &Path, qid: u16, surah: u16) -> Result<PathBuf, String> {
    validate_surah(surah)?;
    Ok(base_dir
        .join("sync_cache")
        .join(format!("qc_{qid}_{surah}.json")))
}

/// Builds the cache path for acoustic VAD timing JSON (`sync_cache/vad_<reciter_id>_<surah>.json`).
pub fn vad_sync_file_path(base_dir: &Path, reciter_id: &str, surah: u16) -> Result<PathBuf, String> {
    validate_reciter_id(reciter_id)?;
    validate_surah(surah)?;
    Ok(base_dir
        .join("sync_cache")
        .join(format!("vad_{reciter_id}_{surah}.json")))
}

/// Builds the sidecar path paired with an offline MP3 (`<audio_root>/<reciter_id>/<surah:03>.master.json`).
pub fn audio_master_sidecar_path(
    audio_root: &Path,
    reciter_id: &str,
    surah: u16,
) -> Result<PathBuf, String> {
    validate_reciter_id(reciter_id)?;
    validate_surah(surah)?;
    Ok(audio_root
        .join(reciter_id)
        .join(format!("{:03}.master.json", surah)))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioMasterSidecar {
    pub source: String,
    pub audio_url: String,
    #[serde(default)]
    pub quran_com_id: Option<u16>,
    #[serde(default)]
    pub timing_id: Option<i64>,
}

pub fn read_audio_master_sidecar(
    audio_root: &Path,
    reciter_id: &str,
    surah: u16,
) -> Option<AudioMasterSidecar> {
    let path = audio_master_sidecar_path(audio_root, reciter_id, surah).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<AudioMasterSidecar>(&raw).ok()
}

pub fn write_audio_master_sidecar(
    audio_root: &Path,
    reciter_id: &str,
    surah: u16,
    sidecar: &AudioMasterSidecar,
) -> Result<(), String> {
    let path = audio_master_sidecar_path(audio_root, reciter_id, surah)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(sidecar).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("master.json.tmp");
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

/// Reads persisted state from `state.json`, returning defaults if not yet created.
pub fn read_state(base_dir: &Path) -> Result<PersistedState, String> {
    let path = base_dir.join("state.json");
    if !path.exists() {
        return Ok(PersistedState::default());
    }
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut parsed: PersistedState = serde_json::from_str(&content).unwrap_or_default();
    parsed.last_reciter_id =
        crate::data::reciter_meta::normalize_legacy_reciter_id(&parsed.last_reciter_id);
    let mut norm_favs = Vec::with_capacity(parsed.favorite_reciters.len());
    for rid in parsed.favorite_reciters {
        let nr = crate::data::reciter_meta::normalize_legacy_reciter_id(&rid);
        if !norm_favs.contains(&nr) {
            norm_favs.push(nr);
        }
    }
    parsed.favorite_reciters = norm_favs;
    let mut norm_resume = HashMap::with_capacity(parsed.track_resume.len());
    for (k, v) in parsed.track_resume {
        if let Some((rid, surah)) = k.split_once(':') {
            let nr = crate::data::reciter_meta::normalize_legacy_reciter_id(rid);
            norm_resume.insert(format!("{nr}:{surah}"), v);
        } else {
            norm_resume.insert(k, v);
        }
    }
    parsed.track_resume = norm_resume;
    Ok(parsed)
}

/// Writes persisted state atomically to `state.json`.
pub fn write_state(base_dir: &Path, state: &PersistedState) -> Result<(), String> {
    fs::create_dir_all(base_dir).map_err(|e| e.to_string())?;
    let target = base_dir.join("state.json");
    let tmp = base_dir.join("state.json.tmp");
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    Ok(())
}

/// Validates an uploaded custom background extension (4K image or looping video) and returns normalized lowercase extension.
pub fn validate_image_extension(filename: &str) -> Result<String, String> {
    let ext = Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "mp4" | "webm" => Ok(ext),
        _ => Err("Unsupported background format. Use JPG, PNG, WebP, MP4, or WebM.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_surah_filename_and_validation() {
        assert_eq!(surah_filename(1), "001.mp3");
        assert_eq!(surah_filename(114), "114.mp3");
        assert!(validate_surah(1).is_ok());
        assert!(validate_surah(114).is_ok());
        assert!(validate_surah(0).is_err());
        assert!(validate_surah(115).is_err());
    }

    #[test]
    fn test_reciter_id_prevents_traversal() {
        assert!(validate_reciter_id("118_118").is_ok());
        assert!(validate_reciter_id("../etc").is_err());
        assert!(validate_reciter_id("").is_err());
    }

    #[test]
    fn test_audio_url_validation() {
        assert!(validate_audio_url("https://cdn.mp3quran.net/audio/mahmoud-husary/r1/001.mp3").is_ok());
        assert!(validate_audio_url("https://server8.mp3quran.net/afs/001.mp3").is_ok());
        assert!(validate_audio_url("https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/1.mp3").is_ok());
        assert!(validate_audio_url("https://everyayah.com/data/Husary_128kbps/001001.mp3").is_ok());
        assert!(validate_audio_url("https://audio.qurancdn.com/Alafasy/mp3/001.mp3").is_ok());
        assert!(validate_audio_url("https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/1.mp3").is_ok());
        assert!(validate_audio_url("https://mirrors.quranicaudio.com/quran/mishary_rashid_al_afasy/001.mp3").is_ok());
        assert!(validate_audio_url("https://media.quranify.pro/audio/reciter_audios/118/118/1179.mp3").is_ok());
        assert!(validate_audio_url("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/1.mp3").is_ok());
        assert!(validate_audio_url("https://raw.githubusercontent.com/evil/repo/main/001.mp3").is_err());
        assert!(validate_audio_url("http://cdn.mp3quran.net/audio/mahmoud-husary/r1/001.mp3").is_err());
        assert!(validate_audio_url("http://everyayah.com/data/Husary_128kbps/001001.mp3").is_err());
        assert!(validate_audio_url("https://evil.example.com/001.mp3").is_err());
    }

    #[test]
    fn test_state_roundtrip() {
        let dir = std::env::temp_dir().join("uns_state_test_merged");
        let _ = fs::remove_dir_all(&dir);
        let state = PersistedState {
            last_surah: 18,
            last_reciter_id: "112_112".to_string(),
            volume: 0.7,
            speed: 1.25,
            ..Default::default()
        };
        write_state(&dir, &state).expect("write failed");
        let loaded = read_state(&dir).expect("read failed");
        assert_eq!(state, loaded);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_sync_file_path() {
        let dir = PathBuf::from(r"C:\tmp\uns");
        assert_eq!(
            sync_file_path(&dir, "118_118", 1).unwrap(),
            PathBuf::from(r"C:\tmp\uns\sync_cache\118_118\001.json")
        );
        assert_eq!(
            qc_sync_file_path(&dir, 6, 18).unwrap(),
            PathBuf::from(r"C:\tmp\uns\sync_cache\qc_6_18.json")
        );
        assert_eq!(
            vad_sync_file_path(&dir, "cur_omar_hisham", 67).unwrap(),
            PathBuf::from(r"C:\tmp\uns\sync_cache\vad_cur_omar_hisham_67.json")
        );
        assert_eq!(
            audio_master_sidecar_path(&dir.join("audio_cache"), "118_118", 1).unwrap(),
            PathBuf::from(r"C:\tmp\uns\audio_cache\118_118\001.master.json")
        );
    }

    #[test]
    fn test_legacy_state_defaults() {
        let dir = std::env::temp_dir().join("uns_legacy_state_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // Legacy state file missing newer fields like `notch_enabled`, `sfx_enabled`, `prayer_city`
        // plus legacy reciter ID migration (`cur_islam_sobhi` -> `253_253`)
        fs::write(
            dir.join("state.json"),
            r#"{"last_surah":18,"last_reciter_id":"cur_islam_sobhi","favorite_reciters":["cur_islam_sobhi","118_118"],"track_resume":{"cur_islam_sobhi:18":42.5},"volume":0.6}"#,
        )
        .unwrap();
        let loaded = read_state(&dir).expect("legacy read failed");
        assert_eq!(loaded.last_surah, 18);
        assert_eq!(loaded.last_reciter_id, "253_253");
        assert_eq!(loaded.favorite_reciters, vec!["253_253".to_string(), "118_118".to_string()]);
        assert_eq!(loaded.track_resume.get("253_253:18").copied(), Some(42.5));
        assert_eq!(loaded.volume, 0.6);
        assert!(loaded.notch_enabled);
        assert!(loaded.sfx_enabled);
        assert_eq!(loaded.prayer_city, "cairo");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_audio_master_sidecar_roundtrip() {
        let dir = std::env::temp_dir().join("uns_sidecar_test");
        let _ = fs::remove_dir_all(&dir);
        let audio_root = dir.join("audio_cache");
        let sidecar = AudioMasterSidecar {
            source: "quran_com".into(),
            audio_url: "https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/1.mp3".into(),
            quran_com_id: Some(6),
            timing_id: Some(118),
        };
        write_audio_master_sidecar(&audio_root, "118_118", 1, &sidecar).unwrap();
        let read_back = read_audio_master_sidecar(&audio_root, "118_118", 1).unwrap();
        assert_eq!(sidecar, read_back);
        let _ = fs::remove_dir_all(&dir);
    }
}
