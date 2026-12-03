mod ops;

use ops::{
    app_exe_path, detect_mode, install_dir, run_install_step, run_uninstall_step,
    schedule_self_cleanup_if_uninstaller, InstallOptions, InstallerInitInfo,
};
use std::process::Command;
use tauri::AppHandle;

#[tauri::command]
fn get_installer_info() -> Result<InstallerInitInfo, String> {
    let dir = install_dir()?;
    let installed = app_exe_path(&dir).exists();
    let args: Vec<String> = std::env::args().collect();
    let mode = detect_mode(&args, installed);
    Ok(InstallerInitInfo {
        mode,
        install_dir: dir.to_string_lossy().into_owned(),
        is_installed: installed,
        version: "0.1.0".to_string(),
    })
}

#[tauri::command]
async fn execute_install_step(step: u8, options: InstallOptions) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run_install_step(step, &options))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn execute_uninstall_step(step: u8, remove_user_data: bool) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || run_uninstall_step(step, remove_user_data))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn launch_installed_app(app: AppHandle) -> Result<(), String> {
    let dir = install_dir()?;
    let exe = app_exe_path(&dir);
    if !exe.exists() {
        return Err("تعذر العثور على ملف البرنامج المثبت".to_string());
    }
    Command::new(&exe)
        .current_dir(&dir)
        .spawn()
        .map_err(|e| format!("تعذر تشغيل البرنامج: {}", e))?;
    app.exit(0);
    Ok(())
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
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_installer_info,
            execute_install_step,
            execute_uninstall_step,
            launch_installed_app,
            close_installer
        ])
        .run(tauri::generate_context!())
        .expect("error while running uns setup");
}
