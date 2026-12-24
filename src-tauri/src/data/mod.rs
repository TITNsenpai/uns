pub mod adhkar;
pub mod backgrounds_meta;
pub mod khatma;
pub mod prayer;
pub mod quran;
pub mod reciter_meta;

use std::path::PathBuf;

/// Resolves the root data directory (`exe_dir/data` in Portable mode when `portable.flag` exists,
/// otherwise `%APPDATA%\com.uns.app`, unless overridden by `--data-dir`).
pub fn resolve_app_data_dir(cli_override: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = cli_override {
        return dir;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("portable.flag").exists() {
                let data = dir.join("data");
                let _ = std::fs::create_dir_all(&data);
                return data;
            }
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            return PathBuf::from(appdata).join("com.uns.app");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("uns_data")
}

/// Locates the shared assets directory containing `data/quran.json` and `assets/fonts/`.
pub fn resolve_assets_root() -> PathBuf {
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("src"));
        candidates.push(cwd.join("..").join("src"));
        candidates.push(cwd.clone());
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("src"));
            candidates.push(dir.join("resources"));
            candidates.push(dir.to_path_buf());
            if let Some(p1) = dir.parent() {
                candidates.push(p1.join("src"));
                if let Some(p2) = p1.parent() {
                    candidates.push(p2.join("src"));
                    if let Some(p3) = p2.parent() {
                        candidates.push(p3.join("src"));
                    }
                }
            }
        }
    }

    for cand in candidates {
        if cand.join("data").join("quran.json").exists()
            && cand.join("assets").join("fonts").join("AmiriQuran-Regular.ttf").exists()
        {
            return cand;
        }
    }

    PathBuf::from(r"C:\Users\Asus\.gemini\antigravity\scratch\uns\src")
}

/// Converts ASCII digits `0..9` into Eastern Arabic-Indic digits `٠..٩`.
pub fn to_arabic_digits(input: &str) -> String {
    const DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
    input
        .chars()
        .map(|c| {
            if c.is_ascii_digit() {
                DIGITS[(c as u8 - b'0') as usize]
            } else {
                c
            }
        })
        .collect()
}

/// Resolves the offline audio cache root directory using `state.custom_download_dir` or default.
pub fn resolve_audio_root(data_dir: &std::path::Path, custom_dir: Option<&str>) -> (PathBuf, bool) {
    if let Some(custom) = custom_dir.map(str::trim).filter(|s| !s.is_empty()) {
        return (PathBuf::from(custom), true);
    }
    (data_dir.join("audio_cache"), false)
}
