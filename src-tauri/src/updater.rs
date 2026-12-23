use crate::audio::downloads::BackgroundEvent;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GITHUB_RELEASES_API: &str = "https://api.github.com/repos/TITNsenpai/uns/releases/latest";
pub const GITHUB_RELEASES_PAGE: &str = "https://github.com/TITNsenpai/uns/releases/latest";
pub const INSTAPAY_SUPPORT_URL: &str = "https://ipn.eg/S/titn.mw1/instapay/261qia";
const TRUSTED_RELEASE_PREFIX: &str = "https://github.com/TITNsenpai/uns/";
const CACHE_TTL_SECS: u64 = 6 * 3600;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub notes_summary: String,
    pub download_url: String,
    pub release_url: String,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UpdateCacheFile {
    checked_at_unix: u64,
    payload: Value,
}

/// Parses a semantic version string such as `"v2.4.0"`, `"2.4"`, or `"2.4.0-beta.1"`.
pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core = stripped
        .split(&['-', '+'][..])
        .next()
        .unwrap_or("")
        .trim();
    if core.is_empty() {
        return None;
    }
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() < 2 || parts.len() > 3 {
        return None;
    }
    let major = parts[0].parse::<u32>().ok()?;
    let minor = parts[1].parse::<u32>().ok()?;
    let patch = if parts.len() == 3 {
        parts[2].parse::<u32>().ok()?
    } else {
        0
    };
    Some((major, minor, patch))
}

/// Returns `true` strictly when `candidate` represents a higher semver than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Strictly accepts only HTTPS URLs under the official Uns GitHub repository.
pub fn is_trusted_release_url(url: &str) -> bool {
    url.starts_with(TRUSTED_RELEASE_PREFIX)
}

fn normalize_version_str(tag: &str) -> String {
    let t = tag.trim();
    t.strip_prefix('v')
        .or_else(|| t.strip_prefix('V'))
        .unwrap_or(t)
        .to_string()
}

fn summarize_release_body(body: &str) -> String {
    for raw_line in body.lines() {
        let mut line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("<!--") {
            continue;
        }
        line = line
            .trim_start_matches(&['-', '*', '•', '>', ' '][..])
            .trim();
        if line.is_empty() || line.starts_with("http") {
            continue;
        }
        let cleaned = line.replace("**", "").replace('`', "");
        let mut out = String::new();
        for ch in cleaned.chars().take(110) {
            out.push(ch);
        }
        if cleaned.chars().count() > 110 {
            out.push('…');
        }
        return out;
    }
    "تحسينات في الأداء وإصلاحات جديدة لتطبيق أُنس.".to_string()
}

/// Parses a GitHub Releases API JSON payload against `CURRENT_VERSION`.
pub fn parse_github_release(val: &Value, is_portable: bool) -> Option<UpdateInfo> {
    parse_github_release_for_version(val, CURRENT_VERSION, is_portable)
}

pub fn parse_github_release_for_version(
    val: &Value,
    current_version: &str,
    is_portable: bool,
) -> Option<UpdateInfo> {
    if val.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    if val.get("prerelease").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    let tag_name = val.get("tag_name").and_then(|v| v.as_str())?.trim();
    if !is_newer_version(current_version, tag_name) {
        return None;
    }
    let raw_html_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or(GITHUB_RELEASES_PAGE);
    let release_url = if is_trusted_release_url(raw_html_url) {
        raw_html_url.to_string()
    } else {
        GITHUB_RELEASES_PAGE.to_string()
    };

    let wanted_asset = if is_portable {
        "Uns-Portable-Windows-x64.zip"
    } else {
        "Uns-Setup-Windows-x64.exe"
    };
    let mut download_url = release_url.clone();
    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.eq_ignore_ascii_case(wanted_asset) {
                if let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str()) {
                    if is_trusted_release_url(url) {
                        download_url = url.to_string();
                        break;
                    }
                }
            }
        }
    }

    let title = val
        .get("name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("أُنس {tag_name}"));
    let body = val.get("body").and_then(|v| v.as_str()).unwrap_or("");
    let published_at = val
        .get("published_at")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Some(UpdateInfo {
        version: normalize_version_str(tag_name),
        tag_name: tag_name.to_string(),
        title,
        notes_summary: summarize_release_body(body),
        download_url,
        release_url,
        published_at,
    })
}

fn cache_path(data_dir: &Path) -> PathBuf {
    data_dir.join("cache").join("update_check.json")
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_fresh_cache(data_dir: &Path) -> Option<Value> {
    let raw = fs::read_to_string(cache_path(data_dir)).ok()?;
    let cached: UpdateCacheFile = serde_json::from_str(&raw).ok()?;
    let age = now_unix_secs().saturating_sub(cached.checked_at_unix);
    if age < CACHE_TTL_SECS {
        Some(cached.payload)
    } else {
        None
    }
}

fn save_cache(data_dir: &Path, payload: &Value) {
    let path = cache_path(data_dir);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let rec = UpdateCacheFile {
        checked_at_unix: now_unix_secs(),
        payload: payload.clone(),
    };
    if let Ok(json) = serde_json::to_string(&rec) {
        let _ = fs::write(path, json);
    }
}

/// Checks GitHub Releases asynchronously (respecting 6h disk cache unless `force == true`).
pub fn spawn_update_check(
    rt: &tokio::runtime::Runtime,
    data_dir: PathBuf,
    is_portable: bool,
    force: bool,
    tx: std::sync::mpsc::Sender<BackgroundEvent>,
) {
    rt.spawn(async move {
        if !force {
            if let Some(cached_val) = load_fresh_cache(&data_dir) {
                let info = parse_github_release(&cached_val, is_portable);
                let _ = tx.send(BackgroundEvent::UpdateCheckResult {
                    manual: false,
                    result: Ok(info),
                });
                return;
            }
        }

        let client = match reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent(concat!("UnsQuran/", env!("CARGO_PKG_VERSION")))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = tx.send(BackgroundEvent::UpdateCheckResult {
                    manual: force,
                    result: Err(e.to_string()),
                });
                return;
            }
        };

        let resp = match client
            .get(GITHUB_RELEASES_API)
            .header("Accept", "application/vnd.github+json")
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.send(BackgroundEvent::UpdateCheckResult {
                    manual: force,
                    result: Err(e.to_string()),
                });
                return;
            }
        };

        if !resp.status().is_success() {
            let _ = tx.send(BackgroundEvent::UpdateCheckResult {
                manual: force,
                result: Err(format!("HTTP {}", resp.status().as_u16())),
            });
            return;
        }

        let payload: Value = match resp.text().await.map_err(|e| e.to_string()).and_then(|t| {
            serde_json::from_str::<Value>(&t).map_err(|e| e.to_string())
        }) {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(BackgroundEvent::UpdateCheckResult {
                    manual: force,
                    result: Err(e),
                });
                return;
            }
        };

        save_cache(&data_dir, &payload);
        let info = parse_github_release(&payload, is_portable);
        let _ = tx.send(BackgroundEvent::UpdateCheckResult {
            manual: force,
            result: Ok(info),
        });
    });
}

#[cfg(target_os = "windows")]
pub fn open_url_in_browser(url: &str) -> bool {
    if !is_trusted_release_url(url) {
        return false;
    }
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb = HSTRING::from("open");
    let target = HSTRING::from(url);
    let res = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    (res.0 as isize) > 32
}

#[cfg(not(target_os = "windows"))]
pub fn open_url_in_browser(_url: &str) -> bool {
    false
}

/// Opens strictly the hardcoded InstaPay support link in the user's browser.
#[cfg(target_os = "windows")]
pub fn open_support_url() -> bool {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb = HSTRING::from("open");
    let target = HSTRING::from(INSTAPAY_SUPPORT_URL);
    let res = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    (res.0 as isize) > 32
}

#[cfg(not(target_os = "windows"))]
pub fn open_support_url() -> bool {
    false
}

/// Copies UTF-8 text to the Windows clipboard silently without flashing a console window.
#[cfg(target_os = "windows")]
pub fn copy_text_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let Ok(mut child) = Command::new("clip")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin) = child.stdin.take() {
        if stdin.write_all(text.as_bytes()).is_err() {
            let _ = child.wait();
            return false;
        }
    }
    child.wait().map(|s| s.success()).unwrap_or(false)
}

#[cfg(not(target_os = "windows"))]
pub fn copy_text_to_clipboard(_text: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn semver_comparison_handles_prefixes_and_edges() {
        assert_eq!(parse_semver("v2.3.0"), Some((2, 3, 0)));
        assert_eq!(parse_semver("V2.4"), Some((2, 4, 0)));
        assert_eq!(parse_semver("2.4.1-beta.1+build.9"), Some((2, 4, 1)));
        assert_eq!(parse_semver("bad"), None);

        assert!(is_newer_version("2.3.0", "v2.3.1"));
        assert!(is_newer_version("2.3.0", "v2.4.0"));
        assert!(is_newer_version("2.3.0", "3.0.0"));
        assert!(!is_newer_version("2.3.0", "v2.3.0"));
        assert!(!is_newer_version("2.3.0", "v2.2.9"));
        assert!(!is_newer_version("2.3.0", "not-a-ver"));
    }

    #[test]
    fn parse_release_selects_right_asset_and_validates_origin() {
        let sample = json!({
            "tag_name": "v2.4.0",
            "name": "أُنس v2.4.0",
            "draft": false,
            "prerelease": false,
            "html_url": "https://github.com/TITNsenpai/uns/releases/tag/v2.4.0",
            "published_at": "2026-12-23T06:00:00Z",
            "body": "## What's New\n- **تحديث تلقائي** لكل المنصات",
            "assets": [
                {
                    "name": "Uns-Setup-Windows-x64.exe",
                    "browser_download_url": "https://github.com/TITNsenpai/uns/releases/download/v2.4.0/Uns-Setup-Windows-x64.exe"
                },
                {
                    "name": "Uns-Portable-Windows-x64.zip",
                    "browser_download_url": "https://github.com/TITNsenpai/uns/releases/download/v2.4.0/Uns-Portable-Windows-x64.zip"
                }
            ]
        });

        let setup = parse_github_release_for_version(&sample, "2.3.0", false).expect("setup update");
        assert_eq!(setup.version, "2.4.0");
        assert!(setup.download_url.ends_with("Uns-Setup-Windows-x64.exe"));
        assert_eq!(setup.notes_summary, "تحديث تلقائي لكل المنصات");

        let portable = parse_github_release_for_version(&sample, "2.3.0", true).expect("portable update");
        assert!(portable.download_url.ends_with("Uns-Portable-Windows-x64.zip"));

        let same = parse_github_release_for_version(&sample, "2.4.0", false);
        assert!(same.is_none());

        let draft = json!({ "tag_name": "v3.0.0", "draft": true });
        assert!(parse_github_release_for_version(&draft, "2.3.0", false).is_none());

        let pre = json!({ "tag_name": "v3.0.0", "prerelease": true });
        assert!(parse_github_release_for_version(&pre, "2.3.0", false).is_none());

        let untrusted = json!({
            "tag_name": "v2.5.0",
            "html_url": "https://evil.example.com/fake",
            "assets": [
                {
                    "name": "Uns-Setup-Windows-x64.exe",
                    "browser_download_url": "https://evil.example.com/malware.exe"
                }
            ]
        });
        let safe = parse_github_release_for_version(&untrusted, "2.3.0", false).expect("sanitized");
        assert_eq!(safe.release_url, GITHUB_RELEASES_PAGE);
        assert_eq!(safe.download_url, GITHUB_RELEASES_PAGE);
        assert!(!is_trusted_release_url(INSTAPAY_SUPPORT_URL));
        assert!(INSTAPAY_SUPPORT_URL.starts_with("https://ipn.eg/"));
    }
}
