use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::core::{Interface, HSTRING};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const UNINSTALL_REG_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Uns";

/// Embedded release payload of the main Uns desktop application.
static UNS_EXE_PAYLOAD: &[u8] = include_bytes!("../../../src-tauri/target/release/uns.exe");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallerInitInfo {
    pub mode: String,
    pub install_dir: String,
    pub is_installed: bool,
    pub version: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOptions {
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
}

pub fn install_dir() -> Result<PathBuf, String> {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "LOCALAPPDATA environment variable is not set".to_string())?;
    Ok(PathBuf::from(local_app_data).join("Uns"))
}

pub fn app_exe_path(base_dir: &Path) -> PathBuf {
    base_dir.join("uns.exe")
}

pub fn uninstaller_exe_path(base_dir: &Path) -> PathBuf {
    base_dir.join("uns-uninstall.exe")
}

pub fn user_data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|v| PathBuf::from(v).join("com.uns.app"))
}

pub fn start_menu_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|v| {
        PathBuf::from(v)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("أُنس.lnk")
    })
}

pub fn desktop_shortcut_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|v| PathBuf::from(v).join("Desktop").join("أُنس.lnk"))
}

pub fn detect_mode(args: &[String], app_installed: bool) -> String {
    if args.iter().any(|a| a == "--uninstall") {
        "uninstall".to_string()
    } else if app_installed {
        "already_installed".to_string()
    } else {
        "install".to_string()
    }
}

#[cfg(test)]
pub fn escape_ps_single_quoted(value: &str) -> String {
    value.replace('\'', "''")
}

pub fn terminate_running_uns() {
    let _ = Command::new("taskkill")
        .args(["/IM", "uns.exe", "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    std::thread::sleep(std::time::Duration::from_millis(450));
}

/// Creates a `.lnk` Windows shortcut via native UTF-16LE Win32 COM (`IShellLinkW` + `IPersistFile`),
/// preserving Arabic filenames and descriptions regardless of the OS non-Unicode codepage.
pub fn create_windows_shortcut(target: &Path, lnk_path: &Path, description: &str) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let work_dir = target.parent().unwrap_or_else(|| Path::new(""));

    unsafe {
        let co_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = co_hr.is_ok();
        let res = (|| -> Result<(), String> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("CoCreateInstance(ShellLink) failed: {}", e))?;

            let target_h = HSTRING::from(target.as_os_str());
            let work_dir_h = HSTRING::from(work_dir.as_os_str());
            let desc_h = HSTRING::from(description);
            let lnk_h = HSTRING::from(lnk_path.as_os_str());

            link.SetPath(&target_h)
                .map_err(|e| format!("IShellLinkW::SetPath failed: {}", e))?;
            link.SetWorkingDirectory(&work_dir_h)
                .map_err(|e| format!("IShellLinkW::SetWorkingDirectory failed: {}", e))?;
            link.SetDescription(&desc_h)
                .map_err(|e| format!("IShellLinkW::SetDescription failed: {}", e))?;
            link.SetIconLocation(&target_h, 0)
                .map_err(|e| format!("IShellLinkW::SetIconLocation failed: {}", e))?;

            let persist: IPersistFile = link
                .cast()
                .map_err(|e| format!("QueryInterface(IPersistFile) failed: {}", e))?;
            persist
                .Save(&lnk_h, true)
                .map_err(|e| format!("IPersistFile::Save failed: {}", e))?;
            Ok(())
        })();
        if should_uninit {
            CoUninitialize();
        }
        res?;
    }

    if !lnk_path.exists() {
        return Err(format!("Shortcut file was not created at {}", lnk_path.display()));
    }
    Ok(())
}

pub fn register_uninstall_entry(
    dir: &Path,
    app_exe: &Path,
    uninstaller_exe: &Path,
) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(UNINSTALL_REG_SUBKEY, KEY_WRITE)
        .map_err(|e| format!("Registry error: {}", e))?;

    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller_exe.to_string_lossy());
    key.set_value("DisplayName", &"أُنس | Uns")
        .map_err(|e| e.to_string())?;
    key.set_value("DisplayVersion", &"0.1.0")
        .map_err(|e| e.to_string())?;
    key.set_value("Publisher", &"Uns Open Source")
        .map_err(|e| e.to_string())?;
    key.set_value("InstallLocation", &dir.to_string_lossy().as_ref())
        .map_err(|e| e.to_string())?;
    key.set_value("DisplayIcon", &app_exe.to_string_lossy().as_ref())
        .map_err(|e| e.to_string())?;
    key.set_value("UninstallString", &uninstall_cmd)
        .map_err(|e| e.to_string())?;
    key.set_value("NoModify", &1u32).map_err(|e| e.to_string())?;
    key.set_value("NoRepair", &1u32).map_err(|e| e.to_string())?;
    let size_kb = (UNS_EXE_PAYLOAD.len() / 1024) as u32;
    key.set_value("EstimatedSize", &size_kb)
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn unregister_uninstall_entry() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hkcu.delete_subkey_all(UNINSTALL_REG_SUBKEY);
}

pub fn run_install_step(step: u8, options: &InstallOptions) -> Result<String, String> {
    let dir = install_dir()?;
    let app_exe = app_exe_path(&dir);
    let uninstaller_exe = uninstaller_exe_path(&dir);

    match step {
        1 => {
            terminate_running_uns();
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            Ok("تم تجهيز مجلد التثبيت بنجاح".to_string())
        }
        2 => {
            let mut last_err = None;
            for attempt in 0..6 {
                match fs::write(&app_exe, UNS_EXE_PAYLOAD) {
                    Ok(()) => {
                        last_err = None;
                        break;
                    }
                    Err(e) => {
                        last_err = Some(e);
                        if attempt < 5 {
                            terminate_running_uns();
                            std::thread::sleep(std::time::Duration::from_millis(250));
                        }
                    }
                }
            }
            if let Some(e) = last_err {
                return Err(format!("تعذر نسخ ملف البرنامج: {}", e));
            }

            if let Ok(current_exe) = std::env::current_exe() {
                if current_exe != uninstaller_exe {
                    let _ = fs::copy(&current_exe, &uninstaller_exe);
                }
            }
            Ok("تم تثبيت ملفات «أُنس» الأساسية".to_string())
        }
        3 => {
            register_uninstall_entry(&dir, &app_exe, &uninstaller_exe)?;
            if options.start_menu_shortcut {
                if let Some(lnk) = start_menu_shortcut_path() {
                    create_windows_shortcut(&app_exe, &lnk, "أُنس — استماع وقراءة القرآن الكريم")?;
                }
            }
            if options.desktop_shortcut {
                if let Some(lnk) = desktop_shortcut_path() {
                    create_windows_shortcut(&app_exe, &lnk, "أُنس — استماع وقراءة القرآن الكريم")?;
                }
            }
            Ok("تم إنشاء الاختصارات وتسجيل البرنامج في النظام".to_string())
        }
        4 => {
            if !app_exe.exists() {
                return Err("ملف البرنامج غير موجود بعد التثبيت".to_string());
            }
            Ok(dir.to_string_lossy().into_owned())
        }
        _ => Err(format!("خطوة غير معروفة: {}", step)),
    }
}

pub fn run_uninstall_step(step: u8, remove_user_data: bool) -> Result<String, String> {
    let dir = install_dir()?;
    let app_exe = app_exe_path(&dir);

    match step {
        1 => {
            terminate_running_uns();
            Ok("تم إغلاق أي جلسة نشطة للبرنامج".to_string())
        }
        2 => {
            unregister_uninstall_entry();
            if let Some(lnk) = start_menu_shortcut_path() {
                let _ = fs::remove_file(lnk);
            }
            if let Some(lnk) = desktop_shortcut_path() {
                let _ = fs::remove_file(lnk);
            }
            Ok("تمت إزالة الاختصارات وتسجيل النظام".to_string())
        }
        3 => {
            if app_exe.exists() {
                fs::remove_file(&app_exe)
                    .map_err(|e| format!("تعذر حذف ملف البرنامج: {}", e))?;
            }
            if remove_user_data {
                if let Some(data_dir) = user_data_dir() {
                    if data_dir.exists() {
                        let _ = fs::remove_dir_all(data_dir);
                    }
                }
            }
            Ok("تمت إزالة ملفات «أُنس» بالكامل".to_string())
        }
        4 => Ok("اكتمل إلغاء التثبيت بنجاح".to_string()),
        _ => Err(format!("خطوة غير معروفة: {}", step)),
    }
}

pub fn schedule_self_cleanup_if_uninstaller() {
    let Ok(dir) = install_dir() else { return };
    let Ok(current) = std::env::current_exe() else { return };
    if current.starts_with(&dir) {
        let script = format!(
            "ping 127.0.0.1 -n 3 > nul & del /f /q \"{}\" & rmdir \"{}\"",
            current.to_string_lossy(),
            dir.to_string_lossy()
        );
        let _ = Command::new("cmd")
            .args(["/C", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_mode() {
        assert_eq!(detect_mode(&["app".into()], false), "install");
        assert_eq!(detect_mode(&["app".into()], true), "already_installed");
        assert_eq!(
            detect_mode(&["app".into(), "--uninstall".into()], true),
            "uninstall"
        );
    }

    #[test]
    fn test_escape_ps_single_quoted() {
        assert_eq!(
            escape_ps_single_quoted(r"C:\Users\O'Brien\Uns"),
            r"C:\Users\O''Brien\Uns"
        );
    }

    #[test]
    fn test_install_paths() {
        let dir = PathBuf::from(r"C:\Users\Test\AppData\Local\Uns");
        assert_eq!(
            app_exe_path(&dir),
            PathBuf::from(r"C:\Users\Test\AppData\Local\Uns\uns.exe")
        );
        assert_eq!(
            uninstaller_exe_path(&dir),
            PathBuf::from(r"C:\Users\Test\AppData\Local\Uns\uns-uninstall.exe")
        );
    }

    #[test]
    fn test_create_windows_shortcut_arabic_unicode() {
        let tmp_dir = std::env::temp_dir().join("uns_shortcut_unicode_test");
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();

        let fake_target = std::env::current_exe().unwrap();
        let lnk_path = tmp_dir.join("أُنس.lnk");
        create_windows_shortcut(&fake_target, &lnk_path, "أُنس — استماع وقراءة القرآن الكريم").unwrap();
        assert!(lnk_path.exists());
        assert!(fs::metadata(&lnk_path).unwrap().len() > 100);

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
