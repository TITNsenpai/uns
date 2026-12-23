mod ops;

use ops::{
    app_exe_path, default_install_dir, detect_mode, pack_payload_exe, pick_install_folder_dialog,
    query_free_disk_gb, resolve_target_install_dir, run_install_step_tauri, run_uninstall_step,
    schedule_self_cleanup_if_uninstaller, setup_installer_job_and_aumid,
    spawn_installed_app_detached, InstallOptions, InstallerInitInfo, PickedFolderInfo,
};
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Window};

#[derive(Clone, Serialize)]
struct ProgressPayload {
    pct: u8,
    detail: String,
}

#[tauri::command]
fn get_installer_info() -> Result<InstallerInitInfo, String> {
    let dir = default_install_dir()?;
    let installed = app_exe_path(&dir).exists();
    let args: Vec<String> = std::env::args().collect();
    let mode = detect_mode(&args, installed);
    let free_space_gb = query_free_disk_gb(&dir);
    Ok(InstallerInitInfo {
        mode,
        install_dir: dir.to_string_lossy().into_owned(),
        is_installed: installed,
        version: env!("CARGO_PKG_VERSION").to_string(),
        free_space_gb,
    })
}

#[tauri::command]
fn pick_install_folder(window: Window) -> Option<PickedFolderInfo> {
    let owner_hwnd = window.hwnd().ok().map(|h| h.0 as isize);
    let picked = pick_install_folder_dialog(owner_hwnd)?;
    let installed = app_exe_path(&picked).exists();
    let free_space_gb = query_free_disk_gb(&picked);
    Some(PickedFolderInfo {
        install_dir: picked.to_string_lossy().into_owned(),
        is_installed: installed,
        free_space_gb,
    })
}

#[tauri::command]
async fn execute_install_step(
    app: AppHandle,
    step: u8,
    options: InstallOptions,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        run_install_step_tauri(step, &options, &mut |pct, detail| {
            let _ = app.emit(
                "install-progress",
                ProgressPayload {
                    pct,
                    detail: detail.to_string(),
                },
            );
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn execute_uninstall_step(
    step: u8,
    install_dir: Option<String>,
    remove_user_data: bool,
) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        run_uninstall_step(step, install_dir.as_deref(), remove_user_data)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn launch_installed_app(app: AppHandle, install_dir: Option<String>) -> Result<(), String> {
    let dir = resolve_target_install_dir(install_dir.as_deref())?;
    let exe = app_exe_path(&dir);
    spawn_installed_app_detached(&exe, &dir)?;
    std::thread::sleep(std::time::Duration::from_millis(180));
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn minimize_installer(window: Window) {
    let _ = window.minimize();
}

#[tauri::command]
fn drag_installer_window(window: Window) {
    let _ = window.start_dragging();
}

#[tauri::command]
fn close_installer(app: AppHandle, after_uninstall: bool) {
    if after_uninstall {
        schedule_self_cleanup_if_uninstaller();
    }
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--pack") {
        if args.len() >= pos + 4 {
            let cur = std::env::current_exe().expect("current_exe");
            let out_p = PathBuf::from(&args[pos + 1]);
            let uns_p = PathBuf::from(&args[pos + 2]);
            let src_p = PathBuf::from(&args[pos + 3]);
            match pack_payload_exe(&cur, &out_p, &uns_p, &src_p) {
                Ok(n) => {
                    println!("PACKED {n} entries -> {}", out_p.display());
                    return;
                }
                Err(e) => {
                    eprintln!("PACK_ERR: {e}");
                    std::process::exit(1);
                }
            }
        }
        std::process::exit(2);
    }

    setup_installer_job_and_aumid();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_installer_info,
            pick_install_folder,
            execute_install_step,
            execute_uninstall_step,
            launch_installed_app,
            minimize_installer,
            drag_installer_window,
            close_installer
        ])
        .run(tauri::generate_context!())
        .expect("error while running uns setup");
}
