use crate::audio::sync::{AyahTimingEntry, SyncEngine};
use crate::catalog::{fetch_json, load_or_build_catalog};
use crate::data::resolve_audio_root;
use crate::storage::{
    audio_master_sidecar_path, qc_sync_file_path, surah_cache_file, vad_sync_file_path,
    validate_audio_url, validate_reciter_id, validate_surah, write_audio_master_sidecar,
    AudioMasterSidecar,
};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};

const MP3QURAN_TIMING_API: &str = "https://www.mp3quran.net/api/v3/ayat_timing";
const ALQURAN_TAFSIR_API: &str = "https://api.alquran.cloud/v1/surah";

#[derive(Clone, Default)]
pub struct DownloadControl {
    pub paused: Arc<AtomicBool>,
    pub cancelled: Arc<AtomicBool>,
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub reciter_id: String,
    pub surah: u16,
    pub progress: f32,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub status: String,
}

#[derive(Debug)]
pub enum BackgroundEvent {
    CatalogLoaded(Value),
    QaSurahsLoaded(String, HashMap<u16, String>),
    SyncDataLoaded {
        load_generation: u64,
        reciter_id: String,
        surah: u16,
        word_json: Option<String>,
        timing_val: Option<Value>,
    },
    VadReady {
        load_generation: u64,
        reciter_id: String,
        surah: u16,
        timings: Vec<AyahTimingEntry>,
    },
    TafsirLoaded(u16, Vec<(u16, String)>),
    TafsirLoadFailed(u16),
    TafsirBatchProgress(u16, u16),
    DownloadUpdate(DownloadProgress),
    ResolvedAudioReady {
        load_generation: u64,
        reciter_id: String,
        surah: u16,
        local_path: PathBuf,
    },
    ResolvedAudioFailed {
        load_generation: u64,
        reciter_id: String,
        surah: u16,
    },
    UpdateCheckResult {
        manual: bool,
        result: Result<Option<crate::updater::UpdateInfo>, String>,
    },
    Toast(String),
}

pub struct DownloadManager {
    pub active: Arc<Mutex<HashMap<String, DownloadControl>>>,
    pub states: HashMap<String, DownloadProgress>,
}

impl DownloadManager {
    pub fn new() -> Self {
        Self {
            active: Arc::new(Mutex::new(HashMap::new())),
            states: HashMap::new(),
        }
    }

    pub fn key(reciter_id: &str, surah: u16) -> String {
        format!("{reciter_id}:{surah}")
    }

    pub fn list_cached_surahs(data_dir: &Path, custom_dir: Option<&str>, reciter_id: &str) -> HashSet<u16> {
        let mut set = HashSet::new();
        if validate_reciter_id(reciter_id).is_err() {
            return set;
        }
        let (audio_root, _) = resolve_audio_root(data_dir, custom_dir);
        let dir = audio_root.join(reciter_id);
        let Ok(entries) = fs::read_dir(dir) else {
            return set;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("mp3") {
                if let Some(num) = path.file_stem().and_then(|s| s.to_str()).and_then(|s| s.parse::<u16>().ok()) {
                    if (1..=114).contains(&num) {
                        set.insert(num);
                    }
                }
            }
        }
        set
    }

    pub fn cached_audio_path(data_dir: &Path, custom_dir: Option<&str>, reciter_id: &str, surah: u16) -> Option<PathBuf> {
        let (audio_root, _) = resolve_audio_root(data_dir, custom_dir);
        let path = surah_cache_file(&audio_root, reciter_id, surah).ok()?;
        if path.exists() && fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > 1024 {
            Some(path)
        } else {
            None
        }
    }

    pub fn count_cached_tafsir(data_dir: &Path) -> u16 {
        let dir = data_dir.join("cache").join("tafsir");
        if !dir.exists() {
            return 0;
        }
        (1u16..=114)
            .filter(|s| dir.join(format!("{s}.json")).exists())
            .count() as u16
    }

    pub fn pause(&self, reciter_id: &str, surah: u16) {
        let k = Self::key(reciter_id, surah);
        if let Ok(map) = self.active.lock() {
            if let Some(c) = map.get(&k) {
                c.paused.store(true, Ordering::Relaxed);
            }
        }
    }

    pub fn cancel(&mut self, data_dir: &Path, custom_dir: Option<&str>, reciter_id: &str, surah: u16) {
        let k = Self::key(reciter_id, surah);
        let mut was_active = false;
        if let Ok(map) = self.active.lock() {
            if let Some(c) = map.get(&k) {
                c.cancelled.store(true, Ordering::Relaxed);
                was_active = true;
            }
        }
        if !was_active {
            let (audio_root, _) = resolve_audio_root(data_dir, custom_dir);
            if let Ok(target) = surah_cache_file(&audio_root, reciter_id, surah) {
                let _ = fs::remove_file(target.with_extension("mp3.part"));
            }
            self.states.remove(&k);
        }
    }

    pub fn delete_cached(data_dir: &Path, custom_dir: Option<&str>, reciter_id: &str, surah: u16) {
        let (audio_root, _) = resolve_audio_root(data_dir, custom_dir);
        if let Ok(target) = surah_cache_file(&audio_root, reciter_id, surah) {
            let _ = fs::remove_file(&target);
            let _ = fs::remove_file(target.with_extension("mp3.part"));
            let _ = fs::remove_file(target.with_extension("vad.json"));
        }
        if let Ok(master_path) = audio_master_sidecar_path(&audio_root, reciter_id, surah) {
            let _ = fs::remove_file(master_path);
        }
        if let Ok(vad_path) = vad_sync_file_path(data_dir, reciter_id, surah) {
            let _ = fs::remove_file(vad_path);
        }
    }

    pub fn spawn_download(
        &mut self,
        rt: &tokio::runtime::Runtime,
        data_dir: PathBuf,
        custom_dir: Option<String>,
        reciter_id: String,
        surah: u16,
        url: String,
        tx: std::sync::mpsc::Sender<BackgroundEvent>,
    ) {
        if validate_audio_url(&url).is_err() || validate_surah(surah).is_err() || validate_reciter_id(&reciter_id).is_err() {
            let _ = tx.send(BackgroundEvent::Toast("رابط التحميل غير مدعوم أو غير آمن".into()));
            return;
        }
        let (audio_root, _) = resolve_audio_root(&data_dir, custom_dir.as_deref());
        let Ok(target) = surah_cache_file(&audio_root, &reciter_id, surah) else {
            return;
        };
        if target.exists() {
            let len = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
            let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                reciter_id,
                surah,
                progress: 1.0,
                downloaded_bytes: len,
                total_bytes: len,
                status: "completed".into(),
            }));
            return;
        }
        let key = Self::key(&reciter_id, surah);
        let ctrl = DownloadControl::default();
        if let Ok(mut map) = self.active.lock() {
            if let Some(prev) = map.get(&key) {
                prev.cancelled.store(true, Ordering::Relaxed);
            }
            map.insert(key.clone(), ctrl.clone());
        }
        let active_ref = Arc::clone(&self.active);

        rt.spawn(async move {
            let ok = execute_download_to_target(
                &url,
                &target,
                &reciter_id,
                surah,
                &ctrl,
                &tx,
            )
            .await;
            let _ = active_ref.lock().map(|mut m| m.remove(&key));
            if ok {
                let sidecar = AudioMasterSidecar {
                    source: "mp3quran".into(),
                    audio_url: url,
                    quran_com_id: None,
                    timing_id: None,
                };
                let _ = write_audio_master_sidecar(&audio_root, &reciter_id, surah, &sidecar);
            }
        });
    }

    /// Asynchronously resolves Quran.com master URL (when `quran_com_id` is `Some`) before
    /// downloading the MP3 and writing its paired `.master.json` sidecar.
    pub fn spawn_download_resolved(
        &mut self,
        rt: &tokio::runtime::Runtime,
        data_dir: PathBuf,
        custom_dir: Option<String>,
        reciter_id: String,
        quran_com_id: Option<u16>,
        timing_id: Option<i64>,
        surah: u16,
        expected_ayahs_count: usize,
        fallback_urls: Vec<String>,
        tx: std::sync::mpsc::Sender<BackgroundEvent>,
    ) {
        if validate_surah(surah).is_err() || validate_reciter_id(&reciter_id).is_err() {
            let _ = tx.send(BackgroundEvent::Toast("بيانات السورة أو القارئ غير صالحة".into()));
            return;
        }
        let (audio_root, _) = resolve_audio_root(&data_dir, custom_dir.as_deref());
        let Ok(target) = surah_cache_file(&audio_root, &reciter_id, surah) else {
            return;
        };
        if target.exists() {
            let len = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
            let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                reciter_id,
                surah,
                progress: 1.0,
                downloaded_bytes: len,
                total_bytes: len,
                status: "completed".into(),
            }));
            return;
        }
        let key = Self::key(&reciter_id, surah);
        let ctrl = DownloadControl::default();
        if let Ok(mut map) = self.active.lock() {
            if let Some(prev) = map.get(&key) {
                prev.cancelled.store(true, Ordering::Relaxed);
            }
            map.insert(key.clone(), ctrl.clone());
        }
        let active_ref = Arc::clone(&self.active);

        rt.spawn(async move {
            let mut chosen_source = if timing_id.is_some() { "mp3quran" } else { "generic" }.to_string();
            let mut chosen_url: Option<String> = fallback_urls
                .into_iter()
                .find(|u| validate_audio_url(u).is_ok());

            if let Some(qid) = quran_com_id {
                if let Some((_, qc_url)) =
                    fetch_or_load_qc_sync(&data_dir, qid, surah, expected_ayahs_count).await
                {
                    if validate_audio_url(&qc_url).is_ok() {
                        chosen_source = "quran_com".to_string();
                        chosen_url = Some(qc_url);
                    }
                }
            }

            if ctrl.cancelled.load(Ordering::Relaxed) {
                let _ = active_ref.lock().map(|mut m| m.remove(&key));
                let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                    reciter_id,
                    surah,
                    progress: 0.0,
                    downloaded_bytes: 0,
                    total_bytes: 0,
                    status: "cancelled".into(),
                }));
                return;
            }

            let Some(url) = chosen_url else {
                let _ = active_ref.lock().map(|mut m| m.remove(&key));
                let _ = tx.send(BackgroundEvent::Toast("رابط التحميل غير مدعوم أو غير آمن".into()));
                return;
            };

            // Pre-cache ayat_timing concurrently when mp3quran is chosen
            if chosen_source == "mp3quran" {
                if let Some(tid) = timing_id {
                    let _ = fetch_or_load_mp3quran_timing(&data_dir, tid, surah).await;
                }
            }

            let ok = execute_download_to_target(
                &url,
                &target,
                &reciter_id,
                surah,
                &ctrl,
                &tx,
            )
            .await;
            let _ = active_ref.lock().map(|mut m| m.remove(&key));
            if ok {
                let sidecar = AudioMasterSidecar {
                    source: chosen_source,
                    audio_url: url,
                    quran_com_id,
                    timing_id,
                };
                let _ = write_audio_master_sidecar(&audio_root, &reciter_id, surah, &sidecar);
            }
        });
    }
}

async fn execute_download_to_target(
    url: &str,
    target: &Path,
    reciter_id: &str,
    surah: u16,
    ctrl: &DownloadControl,
    tx: &std::sync::mpsc::Sender<BackgroundEvent>,
) -> bool {
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp_path = target.with_extension("mp3.part");
    let existing_len = fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);
    let client = reqwest::Client::new();
    let mut req = client.get(url);
    if existing_len > 0 {
        req = req.header("Range", format!("bytes={existing_len}-"));
    }
    let Ok(mut resp) = req.send().await else {
        let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
            reciter_id: reciter_id.to_string(),
            surah,
            progress: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            status: "error".into(),
        }));
        return false;
    };
    let is_resumed = resp.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    if !is_resumed && !resp.status().is_success() {
        let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
            reciter_id: reciter_id.to_string(),
            surah,
            progress: 0.0,
            downloaded_bytes: 0,
            total_bytes: 0,
            status: "error".into(),
        }));
        return false;
    }
    let open_res = if is_resumed {
        OpenOptions::new().create(true).append(true).open(&tmp_path).map(|f| {
            let rem = resp.content_length().unwrap_or(0);
            (f, existing_len, if rem > 0 { existing_len + rem } else { 0 })
        })
    } else {
        File::create(&tmp_path).map(|f| (f, 0u64, resp.content_length().unwrap_or(0)))
    };
    let Ok((mut file, mut downloaded, total_bytes)) = open_res else {
        return false;
    };

    let mut last_emit = Instant::now();
    let mut stream_ok = true;
    loop {
        match resp.chunk().await {
            Ok(Some(chunk)) => {
                if ctrl.cancelled.load(Ordering::Relaxed) {
                    drop(file);
                    let _ = fs::remove_file(&tmp_path);
                    let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                        reciter_id: reciter_id.to_string(),
                        surah,
                        progress: 0.0,
                        downloaded_bytes: 0,
                        total_bytes,
                        status: "cancelled".into(),
                    }));
                    return false;
                }
                if ctrl.paused.load(Ordering::Relaxed) {
                    let _ = file.flush();
                    drop(file);
                    let prog = if total_bytes > 0 { (downloaded as f32 / total_bytes as f32).min(1.0) } else { 0.0 };
                    let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                        reciter_id: reciter_id.to_string(),
                        surah,
                        progress: prog,
                        downloaded_bytes: downloaded,
                        total_bytes,
                        status: "paused".into(),
                    }));
                    return false;
                }
                if file.write_all(&chunk).is_err() {
                    stream_ok = false;
                    break;
                }
                downloaded += chunk.len() as u64;
                if last_emit.elapsed() >= Duration::from_millis(120) {
                    last_emit = Instant::now();
                    let prog = if total_bytes > 0 { (downloaded as f32 / total_bytes as f32).min(1.0) } else { 0.0 };
                    let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
                        reciter_id: reciter_id.to_string(),
                        surah,
                        progress: prog,
                        downloaded_bytes: downloaded,
                        total_bytes,
                        status: "downloading".into(),
                    }));
                }
            }
            Ok(None) => break,
            Err(_) => {
                stream_ok = false;
                break;
            }
        }
    }
    let _ = file.flush();
    drop(file);
    if stream_ok && downloaded > 0 && fs::rename(&tmp_path, target).is_ok() {
        let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
            reciter_id: reciter_id.to_string(),
            surah,
            progress: 1.0,
            downloaded_bytes: downloaded,
            total_bytes: total_bytes.max(downloaded),
            status: "completed".into(),
        }));
        true
    } else {
        let prog = if total_bytes > 0 { (downloaded as f32 / total_bytes as f32).min(1.0) } else { 0.0 };
        let _ = tx.send(BackgroundEvent::DownloadUpdate(DownloadProgress {
            reciter_id: reciter_id.to_string(),
            surah,
            progress: prog,
            downloaded_bytes: downloaded,
            total_bytes,
            status: "error".into(),
        }));
        false
    }
}

pub fn spawn_catalog_fetch(
    rt: &tokio::runtime::Runtime,
    data_dir: PathBuf,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        let cache_dir = data_dir.join("cache");
        if let Ok(val) = load_or_build_catalog(&cache_dir).await {
            let _ = tx.send(BackgroundEvent::CatalogLoaded(val));
        }
    });
}

pub fn spawn_qa_surahs_fetch(
    rt: &tokio::runtime::Runtime,
    data_dir: PathBuf,
    reciter_id: String,
    qa_qari_id: i64,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        let cache_dir = data_dir.join("cache").join("qa_surahs");
        let cache_path = cache_dir.join(format!("{qa_qari_id}.json"));
        let val = if cache_path.exists() {
            fs::read_to_string(&cache_path)
                .ok()
                .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        } else {
            None
        };
        let resolved = match val {
            Some(v) => Some(v),
            None => {
                let url = format!("https://quranicaudio.com/api/qaris/{qa_qari_id}/audio_files/mp3");
                if let Ok(data) = fetch_json(&url).await {
                    let mut map = serde_json::Map::new();
                    for item in data.as_array().into_iter().flatten() {
                        if let (Some(sid), Some(fnm)) = (item["surah_id"].as_u64(), item["file_name"].as_str()) {
                            if (1..=114).contains(&sid) {
                                map.entry(sid.to_string()).or_insert_with(|| Value::String(fnm.to_string()));
                            }
                        }
                    }
                    let obj = Value::Object(map);
                    if fs::create_dir_all(&cache_dir).is_ok() {
                        if let Ok(s) = serde_json::to_string(&obj) {
                            let _ = fs::write(&cache_path, s);
                        }
                    }
                    Some(obj)
                } else {
                    None
                }
            }
        };
        if let Some(Value::Object(obj)) = resolved {
            let parsed: HashMap<u16, String> = obj
                .into_iter()
                .filter_map(|(k, v)| Some((k.parse::<u16>().ok()?, v.as_str()?.to_string())))
                .collect();
            if !parsed.is_empty() {
                let _ = tx.send(BackgroundEvent::QaSurahsLoaded(reciter_id, parsed));
            }
        }
    });
}

/// Reads any previously cached Quran.com word-sync JSON (`sync_cache/qc_{qid}_{surah}.json`)
/// synchronously, validating that it matches `expected_ayahs_count` and has a valid trusted audio_url.
pub fn inspect_cached_qc_sync_url(
    data_dir: &Path,
    qid: u16,
    surah: u16,
    expected_ayahs_count: usize,
) -> Option<(String, String)> {
    let cache_path = qc_sync_file_path(data_dir, qid, surah).ok()?;
    let raw = fs::read_to_string(&cache_path).ok()?;
    let mut eng = SyncEngine::new();
    if !eng.load_quran_com_json(&raw) || !eng.validate_word_sync_matches_surah(expected_ayahs_count) {
        return None;
    }
    let url = eng.active_sync_url?;
    if validate_audio_url(&url).is_ok() {
        Some((raw, url))
    } else {
        None
    }
}

async fn fetch_or_load_qc_sync(
    data_dir: &Path,
    qid: u16,
    surah: u16,
    expected_ayahs_count: usize,
) -> Option<(String, String)> {
    if let Some(cached) = inspect_cached_qc_sync_url(data_dir, qid, surah, expected_ayahs_count) {
        return Some(cached);
    }
    let cache_path = qc_sync_file_path(data_dir, qid, surah).ok()?;
    let url = format!("https://api.quran.com/api/v4/chapter_recitations/{qid}/{surah}?segments=true");
    let resp = reqwest::get(&url).await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = resp.text().await.ok()?;
    let mut eng = SyncEngine::new();
    if !eng.load_quran_com_json(&body) || !eng.validate_word_sync_matches_surah(expected_ayahs_count) {
        return None;
    }
    let audio_url = eng.active_sync_url?;
    if validate_audio_url(&audio_url).is_err() {
        return None;
    }
    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&cache_path, &body);
    Some((body, audio_url))
}

async fn fetch_or_load_mp3quran_timing(data_dir: &Path, tid: i64, surah: u16) -> Option<Value> {
    if tid <= 0 {
        return None;
    }
    let cache_dir = data_dir.join("cache").join("timings");
    let cache_path = cache_dir.join(format!("{tid}_{surah}.json"));
    if let Ok(raw) = fs::read_to_string(&cache_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                return Some(v);
            }
        }
    }
    let url = format!("{MP3QURAN_TIMING_API}?surah={surah}&read={tid}");
    if let Ok(v) = fetch_json(&url).await {
        if v.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            if fs::create_dir_all(&cache_dir).is_ok() {
                if let Ok(s) = serde_json::to_string(&v) {
                    let _ = fs::write(&cache_path, s);
                }
            }
            return Some(v);
        }
    }
    None
}

/// Fallback resolver when direct WinRT streaming fails (e.g., archive.org multi-hop redirects or
/// strict CDNs). Uses `reqwest` with HTTP redirects + User-Agent to cache a valid MP3 locally.
pub fn spawn_resolve_audio_fallback(
    rt: &tokio::runtime::Runtime,
    load_generation: u64,
    data_dir: PathBuf,
    reciter_id: String,
    surah: u16,
    urls: Vec<String>,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        let safe_id: String = reciter_id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let cache_dir = data_dir.join("cache").join("stream_tmp");
        let dst = cache_dir.join(format!("{safe_id}_{surah:03}.mp3"));
        if dst.exists() && fs::metadata(&dst).map(|m| m.len()).unwrap_or(0) > 8192 {
            let _ = tx.send(BackgroundEvent::ResolvedAudioReady {
                load_generation,
                reciter_id,
                surah,
                local_path: dst,
            });
            return;
        }
        let Ok(client) = reqwest::Client::builder()
            .timeout(Duration::from_secs(28))
            .user_agent(concat!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) UnsQuran/", env!("CARGO_PKG_VERSION")))
            .build()
        else {
            let _ = tx.send(BackgroundEvent::ResolvedAudioFailed {
                load_generation,
                reciter_id,
                surah,
            });
            return;
        };
        let _ = fs::create_dir_all(&cache_dir);
        for url in urls {
            if !url.starts_with("https://") && !url.starts_with("http://") {
                continue;
            }
            if let Ok(resp) = client.get(&url).send().await {
                if !resp.status().is_success() {
                    continue;
                }
                if let Ok(bytes) = resp.bytes().await {
                    if bytes.len() > 8192 {
                        let tmp = dst.with_extension("part");
                        if fs::write(&tmp, &bytes).is_ok() && fs::rename(&tmp, &dst).is_ok() {
                            let _ = tx.send(BackgroundEvent::ResolvedAudioReady {
                                load_generation,
                                reciter_id,
                                surah,
                                local_path: dst,
                            });
                            return;
                        }
                    }
                }
            }
        }
        let _ = tx.send(BackgroundEvent::ResolvedAudioFailed {
            load_generation,
            reciter_id,
            surah,
        });
    });
}

/// Concurrently fetches BOTH Quran.com word segments (when `quran_com_id` is `Some`) AND
/// MP3Quran `ayat_timing` (when `timing_id` is `Some`) so each master source has paired timings.
pub fn spawn_sync_fetch(
    rt: &tokio::runtime::Runtime,
    load_generation: u64,
    data_dir: PathBuf,
    reciter_id: String,
    quran_com_id: Option<u16>,
    timing_id: Option<i64>,
    surah: u16,
    expected_ayahs_count: usize,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        let qc_fut = async {
            if let Some(qid) = quran_com_id {
                fetch_or_load_qc_sync(&data_dir, qid, surah, expected_ayahs_count)
                    .await
                    .map(|(raw, _)| raw)
            } else {
                None
            }
        };
        let timing_fut = async {
            if let Some(tid) = timing_id {
                fetch_or_load_mp3quran_timing(&data_dir, tid, surah).await
            } else {
                None
            }
        };
        let (word_json, timing_val) = tokio::join!(qc_fut, timing_fut);

        let _ = tx.send(BackgroundEvent::SyncDataLoaded {
            load_generation,
            reciter_id,
            surah,
            word_json,
            timing_val,
        });
    });
}

async fn load_or_fetch_tafsir(data_dir: &Path, surah: u16) -> Result<Vec<(u16, String)>, String> {
    validate_surah(surah)?;
    let cache_dir = data_dir.join("cache").join("tafsir");
    let cache_path = cache_dir.join(format!("{surah}.json"));
    if cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&raw) {
                let items: Vec<(u16, String)> = arr
                    .iter()
                    .map(|a| (a["n"].as_u64().unwrap_or(0) as u16, a["t"].as_str().unwrap_or("").to_string()))
                    .collect();
                if !items.is_empty() {
                    return Ok(items);
                }
            }
        }
    }
    let url = format!("{ALQURAN_TAFSIR_API}/{surah}/ar.muyassar");
    let resp = fetch_json(&url).await?;
    let mut items = Vec::new();
    let mut compact = Vec::new();
    for a in resp["data"]["ayahs"].as_array().into_iter().flatten() {
        let n = a["numberInSurah"].as_u64().unwrap_or(0) as u16;
        let t = a["text"].as_str().unwrap_or("").to_string();
        compact.push(json!({ "n": n, "t": t }));
        items.push((n, t));
    }
    if !items.is_empty() && fs::create_dir_all(&cache_dir).is_ok() {
        if let Ok(s) = serde_json::to_string(&Value::Array(compact)) {
            let _ = fs::write(&cache_path, s);
        }
    }
    Ok(items)
}

pub fn spawn_tafsir_fetch(
    rt: &tokio::runtime::Runtime,
    data_dir: PathBuf,
    surah: u16,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        match load_or_fetch_tafsir(&data_dir, surah).await {
            Ok(items) if !items.is_empty() => {
                let _ = tx.send(BackgroundEvent::TafsirLoaded(surah, items));
            }
            _ => {
                let _ = tx.send(BackgroundEvent::TafsirLoadFailed(surah));
            }
        }
    });
}

pub fn spawn_download_all_tafsir(
    rt: &tokio::runtime::Runtime,
    data_dir: PathBuf,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        for s in 1u16..=114 {
            let _ = load_or_fetch_tafsir(&data_dir, s).await;
            let _ = tx.send(BackgroundEvent::TafsirBatchProgress(s, 114));
        }
    });
}

pub fn migrate_audio_folder(old_root: &Path, new_root: &Path) {
    if old_root == new_root || !old_root.exists() {
        return;
    }
    let Ok(reciters) = fs::read_dir(old_root) else {
        return;
    };
    for entry in reciters.flatten() {
        let r_path = entry.path();
        if !r_path.is_dir() {
            continue;
        }
        let Some(r_name) = r_path.file_name() else {
            continue;
        };
        let dst = new_root.join(r_name);
        if fs::create_dir_all(&dst).is_err() {
            continue;
        }
        if let Ok(files) = fs::read_dir(&r_path) {
            for f in files.flatten() {
                let fp = f.path();
                let Some(fname_str) = fp.file_name().and_then(|s| s.to_str()) else {
                    continue;
                };
                let should_move = fname_str.ends_with(".mp3")
                    || fname_str.ends_with(".master.json")
                    || fname_str.ends_with(".vad.json");
                if should_move {
                    let df = dst.join(fname_str);
                    if !df.exists() && fs::rename(&fp, &df).is_err() {
                        if fs::copy(&fp, &df).is_ok() {
                            let _ = fs::remove_file(&fp);
                        }
                    }
                }
            }
        }
    }
}

pub fn open_folder_in_explorer(path: &Path) {
    let _ = fs::create_dir_all(path);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        if std::process::Command::new("explorer")
            .arg(path)
            .creation_flags(CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP)
            .spawn()
            .is_ok()
        {
            return;
        }
    }
    let _ = std::process::Command::new("explorer").arg(path).spawn();
}

#[cfg(target_os = "windows")]
pub fn get_windows_autostart() -> bool {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    };
    unsafe {
        let subkey = HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let val_name = HSTRING::from("Uns");
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let exists = RegQueryValueExW(hkey, &val_name, None, None, None, None).is_ok();
            let _ = RegCloseKey(hkey);
            exists
        } else {
            false
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn get_windows_autostart() -> bool {
    false
}

#[cfg(target_os = "windows")]
pub fn set_windows_autostart(enabled: bool) -> Result<bool, String> {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
    };
    let subkey = HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Run");
    let val_name = HSTRING::from("Uns");
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        let wide: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = unsafe {
            std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * std::mem::size_of::<u16>())
        };
        let mut hkey = HKEY::default();
        let res = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &subkey,
                Some(0),
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut hkey,
                None,
            )
        };
        if res.is_err() {
            return Err("تعذر فتح مفتاح التشغيل التلقائي في الويندوز".into());
        }
        let set_res = unsafe { RegSetValueExW(hkey, &val_name, Some(0), REG_SZ, Some(bytes)) };
        unsafe { let _ = RegCloseKey(hkey); }
        let _ = wide.len();
        if set_res.is_err() {
            return Err("تعذر تسجيل التشغيل التلقائي في الويندوز".into());
        }
        Ok(true)
    } else {
        unsafe {
            let mut hkey = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, Some(0), KEY_WRITE, &mut hkey).is_ok() {
                let _ = RegDeleteValueW(hkey, &val_name);
                let _ = RegCloseKey(hkey);
            }
        }
        Ok(false)
    }
}

#[cfg(target_os = "windows")]
pub fn pick_folder_dialog(owner: windows::Win32::Foundation::HWND, title: &str) -> Option<PathBuf> {
    use windows::core::HSTRING;
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};

    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = dialog.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
        let h_title = HSTRING::from(title);
        let _ = dialog.SetTitle(&h_title);
        if dialog.Show(Some(owner)).is_err() {
            return None;
        }
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0 as *const _));
        s.map(PathBuf::from)
    }
}

#[cfg(target_os = "windows")]
pub fn pick_media_file_dialog(owner: windows::Win32::Foundation::HWND) -> Option<PathBuf> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, SIGDN_FILESYSPATH};

    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = dialog.SetOptions(FOS_FORCEFILESYSTEM);
        let h_title = HSTRING::from("اختر صورة أو فيديو للخلفية");
        let _ = dialog.SetTitle(&h_title);
        let name = HSTRING::from("صور وفيديو (JPG, PNG, WebP, MP4, WebM)");
        let spec = HSTRING::from("*.jpg;*.jpeg;*.png;*.webp;*.mp4;*.webm");
        let filters = [COMDLG_FILTERSPEC {
            pszName: PCWSTR(name.as_ptr()),
            pszSpec: PCWSTR(spec.as_ptr()),
        }];
        let _ = dialog.SetFileTypes(&filters);
        if dialog.Show(Some(owner)).is_err() {
            return None;
        }
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0 as *const _));
        s.map(PathBuf::from)
    }
}
