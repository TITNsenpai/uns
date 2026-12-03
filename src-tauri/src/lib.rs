mod catalog;
mod storage;

use catalog::{fetch_json, load_or_build_catalog};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use storage::{
    read_state, surah_cache_file, sync_file_path, validate_audio_url, validate_image_extension,
    validate_reciter_id, validate_surah, write_state, PersistedState,
};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const MAX_CUSTOM_BG_BYTES: usize = 64 * 1024 * 1024;
const MP3QURAN_TIMING_API: &str = "https://www.mp3quran.net/api/v3/ayat_timing";
const ALQURAN_TAFSIR_API: &str = "https://api.alquran.cloud/v1/surah";

#[derive(Clone, Default)]
struct DownloadControl {
    paused: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}

#[derive(Default)]
struct ActiveDownloadsState(Mutex<HashMap<String, DownloadControl>>);

#[derive(Default)]
struct LockScreenMediaState {
    controls: Mutex<Option<souvlaki::MediaControls>>,
}

#[tauri::command]
fn update_lock_screen_media(
    app: AppHandle,
    state: tauri::State<'_, LockScreenMediaState>,
    enabled: bool,
    playing: bool,
    title: String,
    artist: String,
    cover_rel_path: Option<String>,
    position_secs: f64,
    duration_secs: f64,
) -> Result<(), String> {
    let Ok(mut guard) = state.controls.lock() else {
        return Ok(());
    };
    let Some(controls) = guard.as_mut() else {
        return Ok(());
    };
    if !enabled {
        let _ = controls.set_playback(souvlaki::MediaPlayback::Stopped);
        return Ok(());
    }
    let cover_url = cover_rel_path.and_then(|rel| {
        if rel.is_empty() || rel.starts_with("data:") {
            return None;
        }
        let clean_rel = rel.trim_start_matches('/');
        let candidate = app
            .path()
            .resource_dir()
            .ok()
            .map(|d| d.join(clean_rel))
            .filter(|p| p.exists())
            .or_else(|| {
                std::env::current_dir()
                    .ok()
                    .map(|d| d.join("src").join(clean_rel))
                    .filter(|p| p.exists())
            });
        candidate.map(|p| {
            let s = p.to_string_lossy().replace('\\', "/");
            if s.starts_with('/') {
                format!("file://{}", s)
            } else {
                format!("file:///{}", s)
            }
        })
    });
    let dur = if duration_secs.is_finite() && duration_secs > 1.0 {
        Some(Duration::from_secs_f64(duration_secs))
    } else {
        None
    };
    let _ = controls.set_metadata(souvlaki::MediaMetadata {
        title: Some(&title),
        artist: Some(&artist),
        album: Some("أُنس — القرآن الكريم"),
        cover_url: cover_url.as_deref(),
        duration: dur,
    });
    let pos = if position_secs.is_finite() && position_secs >= 0.0 {
        Some(souvlaki::MediaPosition(Duration::from_secs_f64(position_secs)))
    } else {
        None
    };
    let playback = if playing {
        souvlaki::MediaPlayback::Playing { progress: pos }
    } else {
        souvlaki::MediaPlayback::Paused { progress: pos }
    };
    let _ = controls.set_playback(playback);
    Ok(())
}

fn download_key(reciter_id: &str, surah: u16) -> String {
    format!("{}:{}", reciter_id, surah)
}

#[tauri::command]
fn set_window_fullscreen(window: tauri::Window, fullscreen: bool) -> Result<(), String> {
    window
        .set_fullscreen(fullscreen)
        .map_err(|e| format!("Failed to update fullscreen state: {}", e))
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadProgressPayload {
    reciter_id: String,
    surah: u16,
    progress: f64,
    downloaded_bytes: u64,
    total_bytes: u64,
    status: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadDirectoryInfo {
    path: String,
    is_custom: bool,
}

fn app_data_root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {}", e))
}

fn resolve_audio_root(app: &AppHandle) -> Result<(PathBuf, bool), String> {
    let data_dir = app_data_root(app)?;
    let state = read_state(&data_dir).unwrap_or_default();
    if let Some(custom) = state.custom_download_dir.as_deref().map(str::trim) {
        if !custom.is_empty() {
            let p = PathBuf::from(custom);
            let _ = app.asset_protocol_scope().allow_directory(&p, true);
            return Ok((p, true));
        }
    }
    let default_dir = data_dir.join("audio_cache");
    let _ = app.asset_protocol_scope().allow_directory(&default_dir, true);
    Ok((default_dir, false))
}

#[tauri::command]
fn load_app_state(app: AppHandle) -> Result<PersistedState, String> {
    let dir = app_data_root(&app)?;
    read_state(&dir)
}

#[tauri::command]
fn save_app_state(app: AppHandle, state: PersistedState) -> Result<(), String> {
    let dir = app_data_root(&app)?;
    write_state(&dir, &state)
}

#[tauri::command]
fn save_custom_background(
    app: AppHandle,
    filename: String,
    bytes: Vec<u8>,
) -> Result<String, String> {
    if bytes.is_empty() || bytes.len() > MAX_CUSTOM_BG_BYTES {
        return Err("Background file must be between 1 byte and 64 MB".to_string());
    }
    let ext = validate_image_extension(&filename)?;
    let bg_dir = app_data_root(&app)?.join("backgrounds");
    fs::create_dir_all(&bg_dir).map_err(|e| e.to_string())?;

    if let Ok(entries) = fs::read_dir(&bg_dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                if name.starts_with("custom.") {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    let target = bg_dir.join(format!("custom.{}", ext));
    fs::write(&target, &bytes).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = *chunk.get(1).unwrap_or(&0) as usize;
        let b2 = *chunk.get(2).unwrap_or(&0) as usize;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(triple >> 18) & 0x3F] as char);
        out.push(TABLE[(triple >> 12) & 0x3F] as char);
        out.push(if chunk.len() > 1 { TABLE[(triple >> 6) & 0x3F] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[triple & 0x3F] as char } else { '=' });
    }
    out
}

/// Reads the user's saved custom background as a base64 data URL so WebView2 renders it reliably without protocol/CORS issues.
#[tauri::command]
fn read_custom_background_data_url(app: AppHandle) -> Result<Option<String>, String> {
    let bg_dir = app_data_root(&app)?.join("backgrounds");
    if !bg_dir.exists() {
        return Ok(None);
    }
    for (ext, mime) in [("jpg", "image/jpeg"), ("jpeg", "image/jpeg"), ("png", "image/png"), ("webp", "image/webp")] {
        let candidate = bg_dir.join(format!("custom.{}", ext));
        if candidate.exists() {
            let bytes = fs::read(&candidate).map_err(|e| e.to_string())?;
            return Ok(Some(format!("data:{};base64,{}", mime, encode_base64(&bytes))));
        }
    }
    Ok(None)
}

#[tauri::command]
fn get_cached_audio_path(
    app: AppHandle,
    reciter_id: String,
    surah: u16,
) -> Result<Option<String>, String> {
    let (audio_root, _) = resolve_audio_root(&app)?;
    let path = surah_cache_file(&audio_root, &reciter_id, surah)?;
    if path.exists() {
        Ok(Some(path.to_string_lossy().into_owned()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
fn list_cached_surahs(app: AppHandle, reciter_id: String) -> Result<Vec<u16>, String> {
    validate_reciter_id(&reciter_id)?;
    let (audio_root, _) = resolve_audio_root(&app)?;
    let reciter_dir = audio_root.join(&reciter_id);
    if !reciter_dir.exists() {
        return Ok(Vec::new());
    }
    let mut cached = Vec::new();
    let entries = fs::read_dir(&reciter_dir).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("mp3") {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if let Ok(num) = stem.parse::<u16>() {
                    if (1..=114).contains(&num) {
                        cached.push(num);
                    }
                }
            }
        }
    }
    cached.sort_unstable();
    Ok(cached)
}

#[tauri::command]
fn get_download_directory(app: AppHandle) -> Result<DownloadDirectoryInfo, String> {
    let (path, is_custom) = resolve_audio_root(&app)?;
    Ok(DownloadDirectoryInfo {
        path: path.to_string_lossy().into_owned(),
        is_custom,
    })
}

fn copy_or_move_cached_audio(src_root: &PathBuf, dst_root: &PathBuf) {
    if src_root == dst_root || !src_root.exists() {
        return;
    }
    let Ok(reciters) = fs::read_dir(src_root) else { return; };
    for entry in reciters.flatten() {
        let r_path = entry.path();
        if !r_path.is_dir() {
            continue;
        }
        let Some(r_name) = r_path.file_name() else { continue; };
        let dst_reciter = dst_root.join(r_name);
        if fs::create_dir_all(&dst_reciter).is_err() {
            continue;
        }
        if let Ok(files) = fs::read_dir(&r_path) {
            for f in files.flatten() {
                let fp = f.path();
                if fp.extension().and_then(|e| e.to_str()) == Some("mp3") {
                    if let Some(fname) = fp.file_name() {
                        let dest_file = dst_reciter.join(fname);
                        if !dest_file.exists() && fs::rename(&fp, &dest_file).is_err() {
                            if fs::copy(&fp, &dest_file).is_ok() {
                                let _ = fs::remove_file(&fp);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[tauri::command]
fn set_download_directory(
    app: AppHandle,
    dir_path: Option<String>,
) -> Result<DownloadDirectoryInfo, String> {
    let (old_root, _) = resolve_audio_root(&app)?;
    let data_dir = app_data_root(&app)?;
    let mut state = read_state(&data_dir)?;
    if let Some(raw) = dir_path.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let target = PathBuf::from(raw);
        fs::create_dir_all(&target).map_err(|e| format!("تعذر إنشاء المجلد: {}", e))?;
        let probe = target.join(".uns_write_test");
        fs::write(&probe, b"ok").map_err(|e| format!("المجلد غير قابل للكتابة: {}", e))?;
        let _ = fs::remove_file(&probe);
        let _ = app.asset_protocol_scope().allow_directory(&target, true);
        copy_or_move_cached_audio(&old_root, &target);
        state.custom_download_dir = Some(target.to_string_lossy().into_owned());
    } else {
        let default_dir = data_dir.join("audio_cache");
        let _ = fs::create_dir_all(&default_dir);
        copy_or_move_cached_audio(&old_root, &default_dir);
        state.custom_download_dir = None;
    }
    write_state(&data_dir, &state)?;
    get_download_directory(app)
}

#[tauri::command]
fn open_download_folder(app: AppHandle) -> Result<(), String> {
    let (path, _) = resolve_audio_root(&app)?;
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("تعذر فتح المجلد: {}", e))?;
    }
    Ok(())
}

#[cfg(target_os = "windows")]
#[tauri::command]
async fn pick_download_folder(app: AppHandle) -> Result<Option<DownloadDirectoryInfo>, String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let current = resolve_audio_root(&app)
        .map(|(p, _)| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let chosen = tokio_spawn_folder_dialog(current, CREATE_NO_WINDOW)?;
    match chosen {
        Some(dir_str) => Ok(Some(set_download_directory(app, Some(dir_str))?)),
        None => Ok(None),
    }
}

#[cfg(target_os = "windows")]
fn tokio_spawn_folder_dialog(current: String, creation_flags: u32) -> Result<Option<String>, String> {
    use std::os::windows::process::CommandExt;
    let escaped = current.replace('\'', "''");
    let script = format!(
        "[Console]::OutputEncoding=[System.Text.Encoding]::UTF8; Add-Type -AssemblyName System.Windows.Forms; $d=New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description='اختر مجلد حفظ التلاوات الأوفلاين (أُنس)'; $d.UseDescriptionForTitle=$true; if(Test-Path '{}'){{$d.SelectedPath='{}'}}; if($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK){{Write-Output $d.SelectedPath}}",
        escaped, escaped
    );
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-STA", "-Command", &script])
        .creation_flags(creation_flags)
        .output()
        .map_err(|e| format!("تعذر فتح نافذة اختيار المجلد: {}", e))?;
    if !output.status.success() {
        return Err("تعذر تشغيل مستعرض المجلدات".to_string());
    }
    let path_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if path_str.is_empty() {
        Ok(None)
    } else {
        Ok(Some(path_str))
    }
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
async fn pick_download_folder(_app: AppHandle) -> Result<Option<DownloadDirectoryInfo>, String> {
    Ok(None)
}

#[tauri::command]
async fn download_surah_audio(
    app: AppHandle,
    downloads: tauri::State<'_, ActiveDownloadsState>,
    reciter_id: String,
    surah: u16,
    url: String,
) -> Result<String, String> {
    validate_audio_url(&url)?;
    let (audio_root, _) = resolve_audio_root(&app)?;
    let target = surah_cache_file(&audio_root, &reciter_id, surah)?;
    if target.exists() {
        let len = fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
        let _ = app.emit(
            "download-progress",
            DownloadProgressPayload {
                reciter_id: reciter_id.clone(),
                surah,
                progress: 1.0,
                downloaded_bytes: len,
                total_bytes: len,
                status: "completed".to_string(),
            },
        );
        return Ok(target.to_string_lossy().into_owned());
    }

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let key = download_key(&reciter_id, surah);
    let ctrl = DownloadControl::default();
    {
        let mut map = downloads.0.lock().map_err(|_| "Lock poisoned")?;
        if let Some(prev) = map.get(&key) {
            prev.cancelled.store(true, Ordering::Relaxed);
        }
        map.insert(key.clone(), ctrl.clone());
    }

    let tmp_path = target.with_extension("mp3.part");
    let existing_len = fs::metadata(&tmp_path).map(|m| m.len()).unwrap_or(0);

    let client = reqwest::Client::new();
    let mut req = client.get(&url);
    if existing_len > 0 {
        req = req.header("Range", format!("bytes={}-", existing_len));
    }
    let mut response = req
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    let is_resumed = response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    if !is_resumed && !response.status().is_success() {
        let mut map = downloads.0.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&key);
        return Err(format!("Download failed with status {}", response.status()));
    }

    let (mut file, mut downloaded, total_bytes) = if is_resumed {
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&tmp_path)
            .map_err(|e| e.to_string())?;
        let remaining = response.content_length().unwrap_or(0);
        let total = if remaining > 0 { existing_len + remaining } else { 0 };
        (f, existing_len, total)
    } else {
        let f = File::create(&tmp_path).map_err(|e| e.to_string())?;
        let total = response.content_length().unwrap_or(0);
        (f, 0u64, total)
    };

    let init_progress = if total_bytes > 0 {
        (downloaded as f64 / total_bytes as f64).min(1.0)
    } else {
        0.0
    };
    let _ = app.emit(
        "download-progress",
        DownloadProgressPayload {
            reciter_id: reciter_id.clone(),
            surah,
            progress: init_progress,
            downloaded_bytes: downloaded,
            total_bytes,
            status: "downloading".to_string(),
        },
    );

    let mut last_emit = Instant::now();

    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|e| format!("Stream read error: {}", e))?
    {
        if ctrl.cancelled.load(Ordering::Relaxed) {
            drop(file);
            let _ = fs::remove_file(&tmp_path);
            let mut map = downloads.0.lock().unwrap_or_else(|e| e.into_inner());
            map.remove(&key);
            let _ = app.emit(
                "download-progress",
                DownloadProgressPayload {
                    reciter_id: reciter_id.clone(),
                    surah,
                    progress: 0.0,
                    downloaded_bytes: 0,
                    total_bytes,
                    status: "cancelled".to_string(),
                },
            );
            return Err("cancelled".to_string());
        }
        if ctrl.paused.load(Ordering::Relaxed) {
            let _ = file.flush();
            drop(file);
            let progress = if total_bytes > 0 {
                (downloaded as f64 / total_bytes as f64).min(1.0)
            } else {
                0.0
            };
            let mut map = downloads.0.lock().unwrap_or_else(|e| e.into_inner());
            map.remove(&key);
            let _ = app.emit(
                "download-progress",
                DownloadProgressPayload {
                    reciter_id: reciter_id.clone(),
                    surah,
                    progress,
                    downloaded_bytes: downloaded,
                    total_bytes,
                    status: "paused".to_string(),
                },
            );
            return Err("paused".to_string());
        }

        file.write_all(&chunk).map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        if last_emit.elapsed() >= Duration::from_millis(100) {
            last_emit = Instant::now();
            let progress = if total_bytes > 0 {
                (downloaded as f64 / total_bytes as f64).min(1.0)
            } else {
                0.0
            };
            let _ = app.emit(
                "download-progress",
                DownloadProgressPayload {
                    reciter_id: reciter_id.clone(),
                    surah,
                    progress,
                    downloaded_bytes: downloaded,
                    total_bytes,
                    status: "downloading".to_string(),
                },
            );
        }
    }

    file.flush().map_err(|e| e.to_string())?;
    drop(file);
    fs::rename(&tmp_path, &target).map_err(|e| e.to_string())?;

    {
        let mut map = downloads.0.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(&key);
    }

    let _ = app.emit(
        "download-progress",
        DownloadProgressPayload {
            reciter_id,
            surah,
            progress: 1.0,
            downloaded_bytes: downloaded,
            total_bytes: total_bytes.max(downloaded),
            status: "completed".to_string(),
        },
    );

    Ok(target.to_string_lossy().into_owned())
}

#[tauri::command]
fn pause_surah_download(
    downloads: tauri::State<'_, ActiveDownloadsState>,
    reciter_id: String,
    surah: u16,
) -> Result<(), String> {
    let key = download_key(&reciter_id, surah);
    let map = downloads.0.lock().map_err(|_| "Lock poisoned")?;
    if let Some(ctrl) = map.get(&key) {
        ctrl.paused.store(true, Ordering::Relaxed);
    }
    Ok(())
}

#[tauri::command]
fn cancel_surah_download(
    app: AppHandle,
    downloads: tauri::State<'_, ActiveDownloadsState>,
    reciter_id: String,
    surah: u16,
) -> Result<(), String> {
    let key = download_key(&reciter_id, surah);
    let active = {
        let map = downloads.0.lock().map_err(|_| "Lock poisoned")?;
        if let Some(ctrl) = map.get(&key) {
            ctrl.cancelled.store(true, Ordering::Relaxed);
            true
        } else {
            false
        }
    };
    if !active {
        let (audio_root, _) = resolve_audio_root(&app)?;
        let part = surah_cache_file(&audio_root, &reciter_id, surah)?.with_extension("mp3.part");
        if part.exists() {
            let _ = fs::remove_file(&part);
        }
        let _ = app.emit(
            "download-progress",
            DownloadProgressPayload {
                reciter_id,
                surah,
                progress: 0.0,
                downloaded_bytes: 0,
                total_bytes: 0,
                status: "cancelled".to_string(),
            },
        );
    }
    Ok(())
}

#[tauri::command]
fn delete_cached_surah(app: AppHandle, reciter_id: String, surah: u16) -> Result<(), String> {
    let (audio_root, _) = resolve_audio_root(&app)?;
    let target = surah_cache_file(&audio_root, &reciter_id, surah)?;
    if target.exists() {
        fs::remove_file(&target).map_err(|e| e.to_string())?;
    }
    let part = target.with_extension("mp3.part");
    if part.exists() {
        let _ = fs::remove_file(&part);
    }
    Ok(())
}

/// Fetches the unified reciter & historical-era catalog (mp3quran.net + QuranicAudio).
#[tauri::command]
async fn fetch_reciters_catalog(app: AppHandle) -> Result<Value, String> {
    let cache_dir = app_data_root(&app)?.join("cache");
    load_or_build_catalog(&cache_dir).await
}

/// Fetches exact available surah filenames for a QuranicAudio era collection, cached locally.
#[tauri::command]
async fn fetch_qa_surahs(app: AppHandle, qa_qari_id: i64) -> Result<Value, String> {
    if qa_qari_id <= 0 {
        return Ok(json!({}));
    }
    let cache_dir = app_data_root(&app)?.join("cache").join("qa_surahs");
    let cache_path = cache_dir.join(format!("{}.json", qa_qari_id));
    if cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                return Ok(parsed);
            }
        }
    }

    let url = format!("https://quranicaudio.com/api/qaris/{}/audio_files/mp3", qa_qari_id);
    let data = fetch_json(&url).await?;
    let mut map = serde_json::Map::new();
    for item in data.as_array().into_iter().flatten() {
        if let (Some(surah_id), Some(file_name)) =
            (item["surah_id"].as_u64(), item["file_name"].as_str())
        {
            if (1..=114).contains(&surah_id) {
                map.entry(surah_id.to_string())
                    .or_insert_with(|| Value::String(file_name.to_string()));
            }
        }
    }

    let result = Value::Object(map);
    if fs::create_dir_all(&cache_dir).is_ok() {
        if let Ok(serialized) = serde_json::to_string(&result) {
            let _ = fs::write(&cache_path, serialized);
        }
    }
    Ok(result)
}

/// Fetches verse-by-verse audio timings (ms) for a reciter+surah, cached locally.
#[tauri::command]
async fn fetch_ayah_timings(
    app: AppHandle,
    timing_id: i64,
    surah: u16,
) -> Result<Value, String> {
    validate_surah(surah)?;
    if timing_id <= 0 {
        return Ok(Value::Array(Vec::new()));
    }

    let cache_dir = app_data_root(&app)?.join("cache").join("timings");
    let cache_path = cache_dir.join(format!("{}_{}.json", timing_id, surah));
    if cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                return Ok(parsed);
            }
        }
    }

    let url = format!("{}?surah={}&read={}", MP3QURAN_TIMING_API, surah, timing_id);
    let data = fetch_json(&url).await?;

    if fs::create_dir_all(&cache_dir).is_ok() {
        if let Ok(serialized) = serde_json::to_string(&data) {
            let _ = fs::write(&cache_path, serialized);
        }
    }

    Ok(data)
}

/// Fetches Arabic Tafsir Al-Muyassar for a surah from alquran.cloud, cached locally.
#[tauri::command]
async fn fetch_surah_tafsir(app: AppHandle, surah: u16) -> Result<Value, String> {
    validate_surah(surah)?;

    let cache_dir = app_data_root(&app)?.join("cache").join("tafsir");
    let cache_path = cache_dir.join(format!("{}.json", surah));
    if cache_path.exists() {
        if let Ok(raw) = fs::read_to_string(&cache_path) {
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw) {
                return Ok(parsed);
            }
        }
    }

    let url = format!("{}/{}/ar.muyassar", ALQURAN_TAFSIR_API, surah);
    let resp = fetch_json(&url).await?;

    let compact: Vec<Value> = resp["data"]["ayahs"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|a| {
            json!({
                "n": a["numberInSurah"].as_u64().unwrap_or(0),
                "t": a["text"].as_str().unwrap_or("")
            })
        })
        .collect();

    let result = Value::Array(compact);
    if fs::create_dir_all(&cache_dir).is_ok() {
        if let Ok(serialized) = serde_json::to_string(&result) {
            let _ = fs::write(&cache_path, serialized);
        }
    }

    Ok(result)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TafsirOfflineProgress {
    done: u16,
    total: u16,
}

#[tauri::command]
fn count_cached_tafsir(app: AppHandle) -> Result<u16, String> {
    let cache_dir = app_data_root(&app)?.join("cache").join("tafsir");
    if !cache_dir.exists() {
        return Ok(0);
    }
    let mut count: u16 = 0;
    for s in 1u16..=114 {
        if cache_dir.join(format!("{}.json", s)).exists() {
            count += 1;
        }
    }
    Ok(count)
}

#[tauri::command]
async fn download_all_tafsir(app: AppHandle) -> Result<u16, String> {
    let mut done: u16 = 0;
    for s in 1u16..=114 {
        if fetch_surah_tafsir(app.clone(), s).await.is_ok() {
            done += 1;
        }
        let _ = app.emit("tafsir-offline-progress", TafsirOfflineProgress { done: s, total: 114 });
    }
    Ok(done)
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn get_windows_autostart() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Uns"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn get_windows_autostart() -> bool {
    false
}

#[cfg(target_os = "windows")]
#[tauri::command]
fn set_windows_autostart(enabled: bool) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        let out = std::process::Command::new("reg")
            .args(["add", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Uns", "/t", "REG_SZ", "/d", &val, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err("تعذر تسجيل التشغيل التلقائي في الويندوز".to_string());
        }
        Ok(true)
    } else {
        let _ = std::process::Command::new("reg")
            .args(["delete", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "Uns", "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        Ok(false)
    }
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
fn set_windows_autostart(_enabled: bool) -> Result<bool, String> {
    Ok(false)
}

/// Fetches word-by-word and ayah-by-ayah synced timings from Quran.com v4, cached locally.
#[tauri::command]
async fn fetch_surah_sync_data(
    app: AppHandle,
    quran_reciter_id: u16,
    reciter_id: String,
    surah: u16,
) -> Result<String, String> {
    validate_surah(surah)?;
    let dir = app_data_root(&app)?;
    let cache_path = sync_file_path(&dir, &reciter_id, surah)?;
    if cache_path.exists() {
        if let Ok(cached) = fs::read_to_string(&cache_path) {
            return Ok(cached);
        }
    }

    let url = format!(
        "https://api.quran.com/api/v4/chapter_recitations/{}/{}?segments=true",
        quran_reciter_id, surah
    );
    let response = reqwest::get(&url)
        .await
        .map_err(|e| format!("Sync fetch error: {}", e))?;
    if !response.status().is_success() {
        return Err(format!("Sync API status: {}", response.status()));
    }
    let body = response.text().await.map_err(|e| e.to_string())?;

    if let Some(parent) = cache_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = cache_path.with_extension("json.tmp");
    if fs::write(&tmp, &body).is_ok() {
        let _ = fs::rename(&tmp, &cache_path);
    }

    Ok(body)
}

#[cfg(target_os = "windows")]
mod win_notch {
    use std::ffi::c_void;
    use tauri::WebviewWindow;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }

    #[repr(C)]
    struct IoCounters {
        read_operation_count: u64,
        write_operation_count: u64,
        other_operation_count: u64,
        read_transfer_count: u64,
        write_transfer_count: u64,
        other_transfer_count: u64,
    }

    #[repr(C)]
    struct JobObjectBasicLimitInfo {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    struct JobObjectExtendedLimitInfo {
        basic_limit_information: JobObjectBasicLimitInfo,
        io_info: IoCounters,
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(lp_job_attributes: *mut c_void, lp_name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(
            h_job: *mut c_void,
            job_object_info_class: u32,
            lp_job_object_info: *mut c_void,
            cb_job_object_info_length: u32,
        ) -> i32;
        fn AssignProcessToJobObject(h_job: *mut c_void, h_process: *mut c_void) -> i32;
        fn GetCurrentProcess() -> *mut c_void;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }

    /// Group all child processes (including WebView2 helpers) under a Job with
    /// KILL_ON_JOB_CLOSE and assign a single unified AppUserModelID for Task Manager.
    pub fn setup_process_group_and_aumid() {
        const JOB_OBJECT_EXTENDED_LIMIT_INFO: u32 = 9;
        const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x2000;
        unsafe {
            let aumid: Vec<u16> = "com.uns.app\0".encode_utf16().collect();
            let _ = SetCurrentProcessExplicitAppUserModelID(aumid.as_ptr());

            let job = CreateJobObjectW(std::ptr::null_mut(), std::ptr::null());
            if !job.is_null() {
                let mut info: JobObjectExtendedLimitInfo = std::mem::zeroed();
                info.basic_limit_information.limit_flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                SetInformationJobObject(
                    job,
                    JOB_OBJECT_EXTENDED_LIMIT_INFO,
                    (&mut info as *mut JobObjectExtendedLimitInfo).cast::<c_void>(),
                    std::mem::size_of::<JobObjectExtendedLimitInfo>() as u32,
                );
                let _ = AssignProcessToJobObject(job, GetCurrentProcess());
                // Intentionally keep the job handle open for the process lifetime so closing/End Task kills children.
                let _ = job;
            }
        }
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowLongPtrW(hwnd: *mut c_void, n_index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: *mut c_void, n_index: i32, dw_new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: *mut c_void,
            hwnd_insert_after: *mut c_void,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowRect(hwnd: *mut c_void, lp_rect: *mut Rect) -> i32;
        fn MonitorFromWindow(hwnd: *mut c_void, dw_flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(hmonitor: *mut c_void, lpmi: *mut MonitorInfo) -> i32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
    }

    pub fn strip_notch_caption_chrome(win: &WebviewWindow) {
        const GWL_STYLE: i32 = -16;
        const GWL_EXSTYLE: i32 = -20;
        const WS_POPUP: isize = 0x8000_0000u32 as isize;
        const WS_CAPTION: isize = 0x00C0_0000;
        const WS_THICKFRAME: isize = 0x0004_0000;
        const WS_MINIMIZEBOX: isize = 0x0002_0000;
        const WS_MAXIMIZEBOX: isize = 0x0001_0000;
        const WS_SYSMENU: isize = 0x0008_0000;
        const WS_BORDER: isize = 0x0080_0000;
        const WS_EX_TOOLWINDOW: isize = 0x0000_0080;
        const WS_EX_WINDOWEDGE: isize = 0x0000_0100;
        const WS_EX_CLIENTEDGE: isize = 0x0000_0200;
        const WS_EX_DLGMODALFRAME: isize = 0x0000_0001;

        if let Ok(hwnd) = win.hwnd() {
            unsafe {
                let style = GetWindowLongPtrW(hwnd.0, GWL_STYLE);
                let clean_style = (style
                    & !(WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_BORDER))
                    | WS_POPUP;
                if clean_style != style {
                    SetWindowLongPtrW(hwnd.0, GWL_STYLE, clean_style);
                }
                let ex_style = GetWindowLongPtrW(hwnd.0, GWL_EXSTYLE);
                let clean_ex =
                    (ex_style & !(WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_DLGMODALFRAME)) | WS_EX_TOOLWINDOW;
                if clean_ex != ex_style {
                    SetWindowLongPtrW(hwnd.0, GWL_EXSTYLE, clean_ex);
                }
            }
        }
    }

    /// Atomically move + resize the frameless notch window in a single SetWindowPos call
    /// (avoids SetWindowRgn caption-bar regressions and eliminates horizontal resize jumps).
    pub fn set_notch_atomic_rect(
        win: &WebviewWindow,
        x_px: i32,
        y_px: i32,
        w_px: i32,
        h_px: i32,
    ) {
        const HWND_TOPMOST: isize = -1;
        const SWP_NOACTIVATE: u32 = 0x0010;
        const SWP_FRAMECHANGED: u32 = 0x0020;
        strip_notch_caption_chrome(win);
        if let Ok(hwnd) = win.hwnd() {
            unsafe {
                SetWindowPos(
                    hwnd.0,
                    HWND_TOPMOST as *mut c_void,
                    x_px,
                    y_px,
                    w_px,
                    h_px,
                    SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
    }

    pub fn is_external_fullscreen(
        main_win: Option<&WebviewWindow>,
        notch_win: Option<&WebviewWindow>,
    ) -> bool {
        unsafe {
            let fg = GetForegroundWindow();
            if fg.is_null() || IsWindowVisible(fg) == 0 {
                return false;
            }
            if let Some(m) = main_win.and_then(|w| w.hwnd().ok()) {
                if fg == m.0 {
                    return false;
                }
            }
            if let Some(n) = notch_win.and_then(|w| w.hwnd().ok()) {
                if fg == n.0 {
                    return false;
                }
            }
            let mut wr = Rect::default();
            if GetWindowRect(fg, &mut wr) == 0 {
                return false;
            }
            let hmon = MonitorFromWindow(fg, 2);
            if hmon.is_null() {
                return false;
            }
            let mut mi = MonitorInfo {
                cb_size: std::mem::size_of::<MonitorInfo>() as u32,
                rc_monitor: Rect::default(),
                rc_work: Rect::default(),
                dw_flags: 0,
            };
            if GetMonitorInfoW(hmon, &mut mi) == 0 {
                return false;
            }
            let mw = mi.rc_monitor.right - mi.rc_monitor.left;
            let mh = mi.rc_monitor.bottom - mi.rc_monitor.top;
            let ww = wr.right - wr.left;
            let wh = wr.bottom - wr.top;
            ww >= mw && wh >= mh && wr.left <= mi.rc_monitor.left + 2 && wr.top <= mi.rc_monitor.top + 2
        }
    }
}

const NOTCH_WIN_W: f64 = 480.0;
const NOTCH_WIN_H: f64 = 316.0;
const NOTCH_COLLAPSED_W: f64 = 286.0;
const NOTCH_COLLAPSED_H: f64 = 48.0;

struct NotchAutoHideState {
    user_visible: Mutex<bool>,
    in_zen: AtomicBool,
    fullscreen_hidden: AtomicBool,
}

impl Default for NotchAutoHideState {
    fn default() -> Self {
        Self {
            user_visible: Mutex::new(true),
            in_zen: AtomicBool::new(false),
            fullscreen_hidden: AtomicBool::new(false),
        }
    }
}

fn compute_notch_top_center_x(app: &AppHandle, width: f64) -> f64 {
    let monitor = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let mon_w = (m.size().width as f64) / scale.max(0.5);
        return ((mon_w - width) / 2.0).max(0.0);
    }
    500.0
}

fn position_notch_window(app: &AppHandle, win: &tauri::WebviewWindow, width: f64, height: f64) {
    let monitor = app
        .get_webview_window("main")
        .and_then(|w| w.current_monitor().ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let scale = m.scale_factor().max(0.5);
        let mon_x = m.position().x;
        let mon_y = m.position().y;
        let mon_w_px = m.size().width as i32;
        let w_px = (width * scale).round() as i32;
        let h_px = (height * scale).round() as i32;
        let x_px = mon_x + ((mon_w_px - w_px) / 2).max(0);
        #[cfg(target_os = "windows")]
        {
            win_notch::set_notch_atomic_rect(win, x_px, mon_y, w_px, h_px);
            return;
        }
    }
    let x = compute_notch_top_center_x(app, width);
    let _ = win.set_size(LogicalSize::new(width, height));
    let _ = win.set_position(LogicalPosition::new(x, 0.0));
}

#[tauri::command]
fn set_notch_bounds(
    app: AppHandle,
    _expanded: bool,
    width: f64,
    height: f64,
) -> Result<(), String> {
    let win = app
        .get_webview_window("notch")
        .ok_or_else(|| "Notch window not found".to_string())?;
    let w = width.clamp(96.0, NOTCH_WIN_W);
    let h = height.clamp(16.0, NOTCH_WIN_H);
    position_notch_window(&app, &win, w, h);
    Ok(())
}

#[tauri::command]
fn set_notch_visible(
    app: AppHandle,
    state: tauri::State<'_, NotchAutoHideState>,
    visible: bool,
    zen: Option<bool>,
) -> Result<(), String> {
    if let Some(is_zen) = zen {
        state.in_zen.store(is_zen, Ordering::Relaxed);
    } else if let Ok(mut guard) = state.user_visible.lock() {
        *guard = visible;
    }
    let effective = visible
        && !state.in_zen.load(Ordering::Relaxed)
        && !state.fullscreen_hidden.load(Ordering::Relaxed);
    let win = app
        .get_webview_window("notch")
        .ok_or_else(|| "Notch window not found".to_string())?;
    if effective {
        position_notch_window(&app, &win, NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H);
        let _ = win.set_always_on_top(true);
        win.show().map_err(|e| e.to_string())?;
        #[cfg(target_os = "windows")]
        win_notch::strip_notch_caption_chrome(&win);
    } else {
        win.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn focus_main_window(app: AppHandle) -> Result<(), String> {
    let main_win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;
    let _ = main_win.unminimize();
    let _ = main_win.show();
    main_win.set_focus().map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "windows")]
    win_notch::setup_process_group_and_aumid();

    tauri::Builder::default()
        .manage(ActiveDownloadsState::default())
        .manage(NotchAutoHideState::default())
        .manage(LockScreenMediaState::default())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(target_os = "windows")]
            {
                if let Some(main_win) = app.get_webview_window("main") {
                    if let Ok(raw_hwnd) = main_win.hwnd() {
                        let config = souvlaki::PlatformConfig {
                            dbus_name: "com_uns_app",
                            display_name: "أُنس — القرآن الكريم",
                            hwnd: Some(raw_hwnd.0 as *mut std::ffi::c_void),
                        };
                        if let Ok(mut controls) = souvlaki::MediaControls::new(config) {
                            let smtc_app = app.handle().clone();
                            let _ = controls.attach(move |event: souvlaki::MediaControlEvent| {
                                let cmd = match event {
                                    souvlaki::MediaControlEvent::Play => Some("play"),
                                    souvlaki::MediaControlEvent::Pause | souvlaki::MediaControlEvent::Stop => Some("pause"),
                                    souvlaki::MediaControlEvent::Toggle => Some("toggle"),
                                    souvlaki::MediaControlEvent::Next => Some("next"),
                                    souvlaki::MediaControlEvent::Previous => Some("previous"),
                                    _ => None,
                                };
                                if let Some(action) = cmd {
                                    let _ = smtc_app.emit("smtc-media-command", action);
                                }
                            });
                            if let Some(smtc_state) = app.try_state::<LockScreenMediaState>() {
                                if let Ok(mut guard) = smtc_state.controls.lock() {
                                    *guard = Some(controls);
                                }
                            }
                        }
                    }
                }
            }
            let initial_notch = app_data_root(app.handle())
                .ok()
                .and_then(|d| read_state(&d).ok())
                .map(|s| s.notch_enabled)
                .unwrap_or(true);
            if let Some(st) = app.try_state::<NotchAutoHideState>() {
                if let Ok(mut guard) = st.user_visible.lock() {
                    *guard = initial_notch;
                }
            }
            let init_x = compute_notch_top_center_x(app.handle(), NOTCH_COLLAPSED_W);
            let notch_builder = WebviewWindowBuilder::new(
                app,
                "notch",
                WebviewUrl::App("notch.html".into()),
            )
            .title("أُنس | Dynamic Island")
            .inner_size(NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H)
            .position(init_x, 0.0)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focused(false)
            .visible(initial_notch);
            if let Ok(notch_win) = notch_builder.build() {
                position_notch_window(app.handle(), &notch_win, NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H);
            }

            #[cfg(target_os = "windows")]
            {
                let watcher_handle = app.handle().clone();
                std::thread::spawn(move || loop {
                    std::thread::sleep(Duration::from_millis(900));
                    let main_w = watcher_handle.get_webview_window("main");
                    let notch_w = watcher_handle.get_webview_window("notch");
                    let ext_fs = win_notch::is_external_fullscreen(main_w.as_ref(), notch_w.as_ref());
                    let Some(st) = watcher_handle.try_state::<NotchAutoHideState>() else {
                        continue;
                    };
                    let prev_fs = st.fullscreen_hidden.swap(ext_fs, Ordering::Relaxed);
                    if prev_fs != ext_fs {
                        if let Some(nw) = notch_w {
                            let user_on = st.user_visible.lock().map(|g| *g).unwrap_or(true);
                            let in_zen = st.in_zen.load(Ordering::Relaxed);
                            if ext_fs || !user_on || in_zen {
                                let _ = nw.hide();
                            } else {
                                let _ = nw.set_always_on_top(true);
                                let _ = nw.show();
                                win_notch::strip_notch_caption_chrome(&nw);
                            }
                        }
                    }
                });
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { .. } = event {
                    window.app_handle().exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            load_app_state,
            save_app_state,
            set_window_fullscreen,
            set_notch_bounds,
            set_notch_visible,
            focus_main_window,
            save_custom_background,
            read_custom_background_data_url,
            get_cached_audio_path,
            list_cached_surahs,
            get_download_directory,
            set_download_directory,
            pick_download_folder,
            open_download_folder,
            download_surah_audio,
            pause_surah_download,
            cancel_surah_download,
            delete_cached_surah,
            count_cached_tafsir,
            download_all_tafsir,
            get_windows_autostart,
            set_windows_autostart,
            fetch_reciters_catalog,
            fetch_qa_surahs,
            fetch_ayah_timings,
            fetch_surah_sync_data,
            fetch_surah_tafsir,
            update_lock_screen_media
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
