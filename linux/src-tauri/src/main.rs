#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../../../src-tauri/src/catalog.rs"]
mod catalog;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tokio::io::AsyncWriteExt;

const MP3QURAN_TIMING_API: &str = "https://www.mp3quran.net/api/v3/ayat_timing";
const ALQURAN_TAFSIR_API: &str = "https://api.alquran.cloud/v1/surah";
const MAX_CUSTOM_BG_BYTES: usize = 80 * 1024 * 1024;

#[derive(Clone, Default)]
struct DownloadControl {
    paused: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}

struct AppState {
    downloads: Mutex<HashMap<String, DownloadControl>>,
    http: reqwest::Client,
}

impl AppState {
    fn new() -> Self {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(12))
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            downloads: Mutex::new(HashMap::new()),
            http,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DirInfo {
    path: String,
    is_custom: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadProgressPayload {
    reciter_id: String,
    surah: u16,
    progress: f32,
    downloaded_bytes: u64,
    total_bytes: u64,
    status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TafsirItem {
    n: u16,
    t: String,
}

fn host_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    // Strip AppImage runtime variables so host GUI helpers (zenity/kdialog/xdg-open) resolve system libraries.
    for var in [
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "APPIMAGE",
        "APPDIR",
        "OWD",
        "XDG_DATA_DIRS",
    ] {
        cmd.env_remove(var);
    }
    cmd
}

fn validate_external_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.starts_with("https://github.com/TITNsenpai/uns/")
        || trimmed == "https://ipn.eg/S/titn.mw1/instapay/261qia"
    {
        return Ok(());
    }
    Err("External URL is not in the allowlist".to_string())
}

fn app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn validate_reciter_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 80
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err("Invalid reciter ID".to_string());
    }
    Ok(())
}

fn validate_surah(surah: u16) -> Result<(), String> {
    if !(1..=114).contains(&surah) {
        return Err("Surah must be between 1 and 114".to_string());
    }
    Ok(())
}

fn validate_audio_url(url: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("Invalid URL: {e}"))?;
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
        return Err(format!("Untrusted audio host: {host}"));
    }
    Ok(())
}

fn is_radiojar_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("radiojar.com")
        || host.to_ascii_lowercase().ends_with(".radiojar.com")
}

fn validate_radio_url(url: &str) -> Result<reqwest::Url, String> {
    let parsed = reqwest::Url::parse(url).map_err(|e| format!("Invalid radio URL: {e}"))?;
    if parsed.scheme() != "https" {
        return Err("Only HTTPS radio URLs are permitted".to_string());
    }
    let host = parsed.host_str().unwrap_or("");
    let allowed = is_radiojar_host(host)
        || host == "awwabradio.com"
        || host == "radio.xecod.com"
        || host == "backup.qurango.net";
    if !allowed {
        return Err(format!("Untrusted radio host: {host}"));
    }
    Ok(parsed)
}

fn upgrade_radiojar_location(base: &reqwest::Url, location: &str) -> Result<String, String> {
    let mut next = base
        .join(location.trim())
        .map_err(|e| format!("Invalid redirect location: {e}"))?;
    if !matches!(next.scheme(), "http" | "https") {
        return Err("Unsupported redirect scheme".to_string());
    }
    let host = next.host_str().unwrap_or("");
    if !is_radiojar_host(host) {
        return Err(format!("Untrusted radio redirect host: {host}"));
    }
    if next.scheme() == "http" {
        let _ = next.set_scheme("https");
    }
    Ok(next.to_string())
}

#[tauri::command]
async fn resolve_radio_stream_url(url: String) -> Result<String, String> {
    let parsed = validate_radio_url(&url)?;
    let host = parsed.host_str().unwrap_or("");
    if !is_radiojar_host(host) {
        return Ok(url);
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(6))
        .user_agent("UnsQuran/2.5.1")
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client.get(parsed.clone()).send().await.map_err(|e| e.to_string())?;
    if resp.status().is_redirection() {
        if let Some(loc) = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
        {
            return upgrade_radiojar_location(&parsed, loc);
        }
        return Err("Radio redirect missing Location header".to_string());
    }
    if resp.status().is_success() {
        return Ok(url);
    }
    Err(format!("Radio stream returned HTTP {}", resp.status()))
}

fn validate_bg_extension(filename: &str) -> Result<String, String> {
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

fn state_file(base: &Path) -> PathBuf {
    base.join("state.json")
}

fn read_state_json(base: &Path) -> Value {
    let path = state_file(base);
    if !path.exists() {
        return json!({});
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}))
}

fn write_state_json(base: &Path, state: &Value) -> Result<(), String> {
    fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let target = state_file(base);
    let tmp = base.join("state.json.tmp");
    let serialized = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(&tmp, serialized).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    Ok(())
}

fn resolve_audio_root(base: &Path) -> (PathBuf, bool) {
    let st = read_state_json(base);
    if let Some(custom) = st["custom_download_dir"].as_str().filter(|s| !s.trim().is_empty()) {
        let p = PathBuf::from(custom.trim());
        if fs::create_dir_all(&p).is_ok() {
            return (p, true);
        }
    }
    let def = base.join("audio_cache");
    let _ = fs::create_dir_all(&def);
    (def, false)
}

fn surah_cache_file(audio_root: &Path, reciter_id: &str, surah: u16) -> Result<PathBuf, String> {
    validate_reciter_id(reciter_id)?;
    validate_surah(surah)?;
    Ok(audio_root.join(reciter_id).join(format!("{surah:03}.mp3")))
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

#[tauri::command]
fn load_app_state(app: AppHandle) -> Result<Value, String> {
    let base = app_data_dir(&app)?;
    Ok(read_state_json(&base))
}

#[tauri::command]
fn save_app_state(app: AppHandle, state: Value) -> Result<(), String> {
    let base = app_data_dir(&app)?;
    if !state.is_object() {
        return Err("State payload must be a JSON object".to_string());
    }
    write_state_json(&base, &state)
}

#[tauri::command]
async fn fetch_reciters_catalog(app: AppHandle) -> Result<Value, String> {
    let base = app_data_dir(&app)?;
    catalog::load_or_build_catalog(&base).await
}

#[tauri::command]
async fn fetch_qa_surahs(qa_qari_id: i64) -> Result<Value, String> {
    if qa_qari_id <= 0 {
        return Err("Invalid QuranicAudio qari ID".to_string());
    }
    catalog::fetch_qa_surahs_map(qa_qari_id).await
}

#[tauri::command]
async fn fetch_surah_sync_data(
    app: AppHandle,
    quran_reciter_id: u16,
    reciter_id: String,
    surah: u16,
) -> Result<String, String> {
    validate_reciter_id(&reciter_id)?;
    validate_surah(surah)?;
    let base = app_data_dir(&app)?;
    let cache_dir = base.join("sync_cache");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_path = cache_dir.join(format!("qc_{quran_reciter_id}_{surah}.json"));
    if let Ok(raw) = fs::read_to_string(&cache_path) {
        if raw.len() > 24 {
            return Ok(raw);
        }
    }
    let url = format!(
        "https://api.quran.com/api/v4/chapter_recitations/{quran_reciter_id}/{surah}?segments=true"
    );
    let resp = reqwest::get(&url).await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let raw = resp.text().await.map_err(|e| e.to_string())?;
    let _ = fs::write(&cache_path, &raw);
    Ok(raw)
}

#[tauri::command]
async fn fetch_ayah_timings(app: AppHandle, timing_id: i64, surah: u16) -> Result<Value, String> {
    validate_surah(surah)?;
    let base = app_data_dir(&app)?;
    let cache_dir = base.join("sync_cache");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_path = cache_dir.join(format!("timing_{timing_id}_{surah}.json"));
    if let Ok(raw) = fs::read_to_string(&cache_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            return Ok(v);
        }
    }
    let url = format!("{MP3QURAN_TIMING_API}?surah={surah}&read={timing_id}");
    let val = catalog::fetch_json(&url).await?;
    if let Ok(raw) = serde_json::to_string(&val) {
        let _ = fs::write(&cache_path, raw);
    }
    Ok(val)
}

async fn load_or_fetch_tafsir(
    base: &Path,
    http: &reqwest::Client,
    surah: u16,
) -> Result<Vec<TafsirItem>, String> {
    validate_surah(surah)?;
    let dir = base.join("tafsir_cache");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{surah:03}.json"));
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<TafsirItem>>(&raw) {
            if !items.is_empty() {
                return Ok(items);
            }
        }
    }
    let url = format!("{ALQURAN_TAFSIR_API}/{surah}/ar.muyassar");
    let resp = http.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let data: Value = resp
        .text()
        .await
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))?;
    let mut items = Vec::new();
    for ay in data["data"]["ayahs"].as_array().into_iter().flatten() {
        if let (Some(n), Some(t)) = (ay["numberInSurah"].as_u64(), ay["text"].as_str()) {
            items.push(TafsirItem {
                n: n as u16,
                t: t.trim().to_string(),
            });
        }
    }
    if items.is_empty() {
        return Err("Empty Tafsir response".to_string());
    }
    if let Ok(raw) = serde_json::to_string(&items) {
        let _ = fs::write(&path, raw);
    }
    Ok(items)
}

#[tauri::command]
async fn fetch_surah_tafsir(
    app: AppHandle,
    state: State<'_, AppState>,
    surah: u16,
) -> Result<Vec<TafsirItem>, String> {
    let base = app_data_dir(&app)?;
    load_or_fetch_tafsir(&base, &state.http, surah).await
}

#[tauri::command]
fn count_cached_tafsir(app: AppHandle) -> Result<u16, String> {
    let base = app_data_dir(&app)?;
    let dir = base.join("tafsir_cache");
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(0);
    };
    let count = entries
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
        .filter(|e| e.metadata().map(|m| m.len() > 20).unwrap_or(false))
        .count();
    Ok(count as u16)
}

#[tauri::command]
async fn download_all_tafsir(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<u16, String> {
    let base = app_data_dir(&app)?;
    let mut consecutive_errs = 0u8;
    for s in 1..=114u16 {
        match load_or_fetch_tafsir(&base, &state.http, s).await {
            Ok(_) => consecutive_errs = 0,
            Err(e) => {
                consecutive_errs += 1;
                if consecutive_errs >= 5 {
                    return Err(format!("تعذر تحميل التفسير (5 أخطاء متتالية): {e}"));
                }
            }
        }
        let _ = app.emit(
            "tafsir-offline-progress",
            json!({ "done": s, "total": 114u16 }),
        );
    }
    count_cached_tafsir(app)
}

#[tauri::command]
fn list_cached_surahs(app: AppHandle, reciter_id: String) -> Result<Vec<u16>, String> {
    validate_reciter_id(&reciter_id)?;
    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let dir = audio_root.join(&reciter_id);
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for ent in entries.flatten() {
        let p = ent.path();
        if p.extension().and_then(|s| s.to_str()) == Some("mp3")
            && ent.metadata().map(|m| m.len() > 1024).unwrap_or(false)
        {
            if let Some(n) = p
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.parse::<u16>().ok())
                .filter(|n| (1..=114).contains(n))
            {
                out.push(n);
            }
        }
    }
    out.sort_unstable();
    Ok(out)
}

#[tauri::command]
fn get_cached_audio_path(
    app: AppHandle,
    reciter_id: String,
    surah: u16,
) -> Result<Option<String>, String> {
    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let path = surah_cache_file(&audio_root, &reciter_id, surah)?;
    if path.exists() && fs::metadata(&path).map(|m| m.len() > 1024).unwrap_or(false) {
        return Ok(Some(path.to_string_lossy().into_owned()));
    }
    Ok(None)
}

#[tauri::command]
fn get_cached_audio_master(
    app: AppHandle,
    reciter_id: String,
    surah: u16,
) -> Result<Option<Value>, String> {
    validate_reciter_id(&reciter_id)?;
    validate_surah(surah)?;
    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let sidecar = audio_root
        .join(&reciter_id)
        .join(format!("{surah:03}.master.json"));
    if let Ok(raw) = fs::read_to_string(sidecar) {
        return Ok(serde_json::from_str::<Value>(&raw).ok());
    }
    Ok(None)
}

#[tauri::command]
async fn download_surah_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    reciter_id: String,
    surah: u16,
    url: String,
) -> Result<(), String> {
    validate_reciter_id(&reciter_id)?;
    validate_surah(surah)?;
    validate_audio_url(&url)?;

    let key = format!("{reciter_id}:{surah}");
    let ctrl = DownloadControl::default();
    {
        let mut map = state.downloads.lock().map_err(|_| "lock poisoned")?;
        if map.contains_key(&key) {
            return Err("Download already in progress".to_string());
        }
        map.insert(key.clone(), ctrl.clone());
    }

    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let target = surah_cache_file(&audio_root, &reciter_id, surah)?;
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let part = target.with_extension("mp3.part");
    let existing = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);

    let emit_progress = |progress: f32, downloaded: u64, total: u64, status: &str| {
        let _ = app.emit(
            "download-progress",
            DownloadProgressPayload {
                reciter_id: reciter_id.clone(),
                surah,
                progress,
                downloaded_bytes: downloaded,
                total_bytes: total,
                status: status.to_string(),
            },
        );
    };

    let result: Result<(), String> = async {
        let mut req = state.http.get(&url);
        if existing > 0 {
            req = req.header(reqwest::header::RANGE, format!("bytes={existing}-"));
        }
        let mut resp = req.send().await.map_err(|e| e.to_string())?;
        if resp.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && existing > 1024 {
            fs::rename(&part, &target).map_err(|e| e.to_string())?;
            emit_progress(1.0, existing, existing, "completed");
            return Ok(());
        }
        if !resp.status().is_success() {
            return Err(format!("HTTP {}", resp.status()));
        }

        let is_partial = resp.status() == reqwest::StatusCode::PARTIAL_CONTENT && existing > 0;
        let mut downloaded = if is_partial { existing } else { 0 };
        let total = resp
            .content_length()
            .map(|c| c + if is_partial { existing } else { 0 })
            .unwrap_or(0);

        let mut file = if is_partial {
            tokio::fs::OpenOptions::new()
                .append(true)
                .open(&part)
                .await
                .map_err(|e| e.to_string())?
        } else {
            tokio::fs::File::create(&part)
                .await
                .map_err(|e| e.to_string())?
        };

        let mut last_emit = Instant::now();
        emit_progress(
            if total > 0 { downloaded as f32 / total as f32 } else { 0.0 },
            downloaded,
            total,
            "downloading",
        );

        while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
            if ctrl.cancelled.load(Ordering::Relaxed) {
                drop(file);
                let _ = fs::remove_file(&part);
                emit_progress(0.0, 0, 0, "cancelled");
                return Err("cancelled".to_string());
            }
            if ctrl.paused.load(Ordering::Relaxed) {
                let _ = file.flush().await;
                let prog = if total > 0 { downloaded as f32 / total as f32 } else { 0.0 };
                emit_progress(prog, downloaded, total, "paused");
                return Err("paused".to_string());
            }
            file.write_all(&chunk).await.map_err(|e| e.to_string())?;
            downloaded += chunk.len() as u64;
            if last_emit.elapsed() >= Duration::from_millis(180) {
                let prog = if total > 0 { downloaded as f32 / total as f32 } else { 0.0 };
                emit_progress(prog, downloaded, total, "downloading");
                last_emit = Instant::now();
            }
        }
        file.flush().await.map_err(|e| e.to_string())?;
        drop(file);

        if downloaded < 1024 {
            let _ = fs::remove_file(&part);
            return Err("Downloaded file is too small".to_string());
        }
        fs::rename(&part, &target).map_err(|e| e.to_string())?;
        emit_progress(1.0, downloaded, downloaded, "completed");
        Ok(())
    }
    .await;

    if let Ok(mut map) = state.downloads.lock() {
        map.remove(&key);
    }
    result
}

#[tauri::command]
fn pause_surah_download(state: State<'_, AppState>, reciter_id: String, surah: u16) -> Result<(), String> {
    let key = format!("{reciter_id}:{surah}");
    if let Ok(map) = state.downloads.lock() {
        if let Some(ctrl) = map.get(&key) {
            ctrl.paused.store(true, Ordering::Relaxed);
        }
    }
    Ok(())
}

#[tauri::command]
fn cancel_surah_download(
    app: AppHandle,
    state: State<'_, AppState>,
    reciter_id: String,
    surah: u16,
) -> Result<(), String> {
    validate_reciter_id(&reciter_id)?;
    validate_surah(surah)?;
    let key = format!("{reciter_id}:{surah}");
    if let Ok(map) = state.downloads.lock() {
        if let Some(ctrl) = map.get(&key) {
            ctrl.cancelled.store(true, Ordering::Relaxed);
        }
    }
    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let _ = fs::remove_file(audio_root.join(&reciter_id).join(format!("{surah:03}.mp3.part")));
    Ok(())
}

#[tauri::command]
fn delete_cached_surah(app: AppHandle, reciter_id: String, surah: u16) -> Result<(), String> {
    let base = app_data_dir(&app)?;
    let (audio_root, _) = resolve_audio_root(&base);
    let path = surah_cache_file(&audio_root, &reciter_id, surah)?;
    let _ = fs::remove_file(&path);
    let _ = fs::remove_file(path.with_extension("mp3.part"));
    let _ = fs::remove_file(audio_root.join(&reciter_id).join(format!("{surah:03}.master.json")));
    Ok(())
}

#[tauri::command]
fn get_download_directory(app: AppHandle) -> Result<DirInfo, String> {
    let base = app_data_dir(&app)?;
    let (p, is_custom) = resolve_audio_root(&base);
    Ok(DirInfo {
        path: p.to_string_lossy().into_owned(),
        is_custom,
    })
}

#[tauri::command]
fn set_download_directory(app: AppHandle, dir_path: Option<String>) -> Result<DirInfo, String> {
    let base = app_data_dir(&app)?;
    let mut st = read_state_json(&base);
    if let Some(dir) = dir_path.filter(|s| !s.trim().is_empty()) {
        let p = PathBuf::from(dir.trim());
        fs::create_dir_all(&p).map_err(|e| format!("Cannot create directory: {e}"))?;
        let _ = app.asset_protocol_scope().allow_directory(&p, true);
        st["custom_download_dir"] = Value::String(p.to_string_lossy().into_owned());
        write_state_json(&base, &st)?;
        return Ok(DirInfo {
            path: p.to_string_lossy().into_owned(),
            is_custom: true,
        });
    }
    st["custom_download_dir"] = Value::Null;
    write_state_json(&base, &st)?;
    let (def, _) = resolve_audio_root(&base);
    let _ = app.asset_protocol_scope().allow_directory(&def, true);
    Ok(DirInfo {
        path: def.to_string_lossy().into_owned(),
        is_custom: false,
    })
}

#[tauri::command]
async fn pick_download_folder(app: AppHandle) -> Result<Option<DirInfo>, String> {
    let chosen = tauri::async_runtime::spawn_blocking(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let out = host_command("zenity")
            .args([
                "--file-selection",
                "--directory",
                "--title=اختر مجلد حفظ التلاوات",
            ])
            .output()
            .or_else(|_| {
                host_command("kdialog")
                    .args([
                        "--getexistingdirectory",
                        &home,
                        "--title",
                        "اختر مجلد حفظ التلاوات",
                    ])
                    .output()
            })
            .map_err(|_| "لا توجد أداة اختيار مجلدات (ثبّت zenity أو kdialog)".to_string())?;
        if !out.status.success() {
            return Ok::<Option<String>, String>(None);
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            Ok(None)
        } else {
            Ok(Some(s))
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    let Some(path) = chosen else {
        return Ok(None);
    };
    Ok(Some(set_download_directory(app, Some(path))?))
}

#[tauri::command]
fn open_download_folder(app: AppHandle) -> Result<(), String> {
    let base = app_data_dir(&app)?;
    let (dir, _) = resolve_audio_root(&base);
    let _ = fs::create_dir_all(&dir);
    host_command("xdg-open")
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("Failed to open folder: {e}"))?;
    Ok(())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    validate_external_url(&url)?;
    host_command("xdg-open")
        .arg(url.trim())
        .spawn()
        .map_err(|e| format!("Failed to open URL: {e}"))?;
    Ok(())
}

fn install_custom_background_file(app: &AppHandle, target_ext: &str, src: &Path) -> Result<String, String> {
    let meta = fs::metadata(src).map_err(|e| e.to_string())?;
    if meta.len() == 0 || meta.len() as usize > MAX_CUSTOM_BG_BYTES {
        return Err("Background file size must be between 1 byte and 80 MB".to_string());
    }
    let base = app_data_dir(app)?;
    let dir = base.join("custom_bg");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(format!("background.{target_ext}"));
    if let Ok(entries) = fs::read_dir(&dir) {
        for ent in entries.flatten() {
            if ent.path() != target {
                let _ = fs::remove_file(ent.path());
            }
        }
    }
    fs::copy(src, &target).map_err(|e| e.to_string())?;
    let _ = app.asset_protocol_scope().allow_directory(&dir, true);
    let mut st = read_state_json(&base);
    let path_str = target.to_string_lossy().into_owned();
    st["custom_background_path"] = Value::String(path_str.clone());
    st["background_id"] = Value::String("custom".to_string());
    write_state_json(&base, &st)?;
    Ok(path_str)
}

#[tauri::command]
async fn pick_custom_background(app: AppHandle) -> Result<Option<String>, String> {
    let picked = tauri::async_runtime::spawn_blocking(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let out = host_command("zenity")
            .args([
                "--file-selection",
                "--title=اختر خلفية (صورة أو فيديو)",
                "--file-filter=Media | *.jpg *.jpeg *.png *.webp *.mp4 *.webm",
            ])
            .output()
            .or_else(|_| {
                host_command("kdialog")
                    .args([
                        "--getopenfilename",
                        &home,
                        "*.jpg *.jpeg *.png *.webp *.mp4 *.webm | Media files",
                    ])
                    .output()
            })
            .map_err(|_| "لا توجد أداة اختيار ملفات (ثبّت zenity أو kdialog)".to_string())?;
        if !out.status.success() {
            return Ok::<Option<PathBuf>, String>(None);
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            Ok(None)
        } else {
            Ok(Some(PathBuf::from(s)))
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    let Some(src) = picked else {
        return Ok(None);
    };
    let ext = validate_bg_extension(&src.to_string_lossy())?;
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || install_custom_background_file(&app_clone, &ext, &src))
        .await
        .map_err(|e| e.to_string())?
        .map(Some)
}

#[tauri::command]
async fn save_custom_background(
    app: AppHandle,
    filename: String,
    bytes: Vec<u8>,
) -> Result<String, String> {
    let ext = validate_bg_extension(&filename)?;
    if bytes.is_empty() || bytes.len() > MAX_CUSTOM_BG_BYTES {
        return Err("Background file size must be between 1 byte and 80 MB".to_string());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let base = app_data_dir(&app)?;
        let dir = base.join("custom_bg");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let target = dir.join(format!("background.{ext}"));
        if let Ok(entries) = fs::read_dir(&dir) {
            for ent in entries.flatten() {
                if ent.path() != target {
                    let _ = fs::remove_file(ent.path());
                }
            }
        }
        fs::write(&target, &bytes).map_err(|e| e.to_string())?;
        let _ = app.asset_protocol_scope().allow_directory(&dir, true);
        let mut st = read_state_json(&base);
        let path_str = target.to_string_lossy().into_owned();
        st["custom_background_path"] = Value::String(path_str.clone());
        st["background_id"] = Value::String("custom".to_string());
        write_state_json(&base, &st)?;
        Ok(path_str)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn read_custom_background_data_url(app: AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let base = app_data_dir(&app)?;
        let st = read_state_json(&base);
        let Some(path_str) = st["custom_background_path"].as_str() else {
            return Ok(None);
        };
        let path = PathBuf::from(path_str);
        if !path.exists() {
            return Ok(None);
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        let mime = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            _ => return Ok(None),
        };
        let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
        if meta.len() > 25 * 1024 * 1024 {
            return Ok(None);
        }
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        Ok(Some(format!("data:{mime};base64,{}", encode_base64(&bytes))))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_window_fullscreen(window: WebviewWindow, fullscreen: bool) -> Result<(), String> {
    window.set_fullscreen(fullscreen).map_err(|e| e.to_string())
}

#[tauri::command]
fn focus_main_window(window: WebviewWindow) -> Result<(), String> {
    let _ = window.unminimize();
    window.set_focus().map_err(|e| e.to_string())
}

// Windows-only shell integrations kept as clean no-ops so the shared frontend invokes cleanly.
#[tauri::command]
fn set_notch_visible(_visible: bool, _zen: Option<bool>) {}

#[tauri::command]
fn set_notch_bounds(_expanded: bool, _width: Option<f64>, _height: Option<f64>) {}

#[tauri::command]
fn update_lock_screen_media(
    _enabled: Option<bool>,
    _playing: Option<bool>,
    _title: Option<String>,
    _artist: Option<String>,
    _cover_rel_path: Option<String>,
    _position_secs: Option<f64>,
    _duration_secs: Option<f64>,
) {
}

#[tauri::command]
fn get_windows_autostart() -> bool {
    false
}

#[tauri::command]
fn set_windows_autostart(_enabled: bool) -> bool {
    false
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::new())
        .setup(|app| {
            if let Ok(base) = app_data_dir(app.handle()) {
                let (audio_root, _) = resolve_audio_root(&base);
                let _ = app.asset_protocol_scope().allow_directory(&audio_root, true);
                let custom_bg = base.join("custom_bg");
                let _ = fs::create_dir_all(&custom_bg);
                let _ = app.asset_protocol_scope().allow_directory(&custom_bg, true);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_app_state,
            save_app_state,
            fetch_reciters_catalog,
            fetch_qa_surahs,
            fetch_surah_sync_data,
            fetch_ayah_timings,
            fetch_surah_tafsir,
            count_cached_tafsir,
            download_all_tafsir,
            list_cached_surahs,
            get_cached_audio_path,
            get_cached_audio_master,
            download_surah_audio,
            pause_surah_download,
            cancel_surah_download,
            delete_cached_surah,
            get_download_directory,
            set_download_directory,
            pick_download_folder,
            open_download_folder,
            open_external_url,
            resolve_radio_stream_url,
            pick_custom_background,
            save_custom_background,
            read_custom_background_data_url,
            set_window_fullscreen,
            focus_main_window,
            set_notch_visible,
            set_notch_bounds,
            update_lock_screen_media,
            get_windows_autostart,
            set_windows_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Uns Linux desktop application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linux_audio_url_whitelist() {
        assert!(validate_audio_url("https://server8.mp3quran.net/afs/001.mp3").is_ok());
        assert!(validate_audio_url("https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/1.mp3").is_ok());
        assert!(validate_audio_url("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/1.mp3").is_ok());
        assert!(validate_audio_url("https://raw.githubusercontent.com/evil/repo/main/1.mp3").is_err());
        assert!(validate_audio_url("http://server8.mp3quran.net/afs/001.mp3").is_err());
    }

    #[test]
    fn test_linux_radio_url_whitelist_and_upgrade() {
        let base = validate_radio_url("https://stream.radiojar.com/8s5u5tpdtwzuv").unwrap();
        assert!(validate_radio_url("https://awwabradio.com/cairo").is_ok());
        assert!(validate_radio_url("https://radio.xecod.com/station/quran-cairo").is_ok());
        assert!(validate_radio_url("https://backup.qurango.net/radio/mix").is_ok());
        assert!(validate_radio_url("http://stream.radiojar.com/8s5u5tpdtwzuv").is_err());
        assert!(validate_radio_url("https://evil.example/stream").is_err());
        let upgraded = upgrade_radiojar_location(
            &base,
            "http://n0a.radiojar.com/8s5u5tpdtwzuv?rj-ttl=5&rj-tok=abc",
        )
        .unwrap();
        assert_eq!(
            upgraded,
            "https://n0a.radiojar.com/8s5u5tpdtwzuv?rj-ttl=5&rj-tok=abc"
        );
        assert!(upgrade_radiojar_location(&base, "http://evil.example/stream").is_err());
    }

    #[test]
    fn test_linux_validators_and_base64() {
        assert!(validate_reciter_id("118_118").is_ok());
        assert!(validate_reciter_id("../secret").is_err());
        assert!(validate_surah(1).is_ok());
        assert!(validate_surah(115).is_err());
        assert!(validate_bg_extension("scene.webp").is_ok());
        assert!(validate_bg_extension("bad.svg").is_err());
        assert!(validate_external_url("https://github.com/TITNsenpai/uns/releases").is_ok());
        assert!(validate_external_url("https://ipn.eg/S/titn.mw1/instapay/261qia").is_ok());
        assert!(validate_external_url("https://evil.example/payload").is_err());
        assert_eq!(encode_base64(b"Uns"), "VW5z");
        assert_eq!(encode_base64(b"a"), "YQ==");
        assert_eq!(encode_base64(b"ab"), "YWI=");
    }
}
