use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use windows::core::{Interface, PCWSTR, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_BREAKAWAY_OK,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellLinkW, SHChangeNotify,
    SetCurrentProcessExplicitAppUserModelID, ShellExecuteW, ShellLink, FOS_FORCEFILESYSTEM,
    FOS_PICKFOLDERS, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
pub const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const UNINSTALL_REG_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Uns";
const PKG_MAGIC: &[u8; 8] = b"UNSPKG22";

static LAST_EXTRACTED_KB: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallerInitInfo {
    pub mode: String,
    pub install_dir: String,
    pub is_installed: bool,
    pub version: String,
    pub free_space_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickedFolderInfo {
    pub install_dir: String,
    pub is_installed: bool,
    pub free_space_gb: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallOptions {
    pub install_dir: Option<String>,
    pub desktop_shortcut: bool,
    pub start_menu_shortcut: bool,
}

pub fn setup_installer_job_and_aumid() {
    static JOB: OnceLock<isize> = OnceLock::new();
    unsafe {
        let aumid: Vec<u16> = "com.uns.setup\0".encode_utf16().collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(aumid.as_ptr()));
        JOB.get_or_init(|| {
            if let Ok(job) = CreateJobObjectW(None, None) {
                let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                info.BasicLimitInformation.LimitFlags =
                    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK;
                let _ = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                let _ = AssignProcessToJobObject(job, GetCurrentProcess());
                job.0 as isize
            } else {
                0
            }
        });
    }
}

pub fn default_install_dir() -> Result<PathBuf, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey_with_flags(UNINSTALL_REG_SUBKEY, KEY_READ) {
        if let Ok(loc) = key.get_value::<String, _>("InstallLocation") {
            let trimmed = loc.trim();
            if !trimmed.is_empty() {
                return Ok(PathBuf::from(trimmed));
            }
        }
    }
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| "LOCALAPPDATA environment variable is not set".to_string())?;
    Ok(PathBuf::from(local_app_data).join("Uns"))
}

pub fn resolve_target_install_dir(explicit: Option<&str>) -> Result<PathBuf, String> {
    if let Some(raw) = explicit {
        let t = raw.trim();
        if !t.is_empty() {
            return Ok(PathBuf::from(t));
        }
    }
    default_install_dir()
}

pub fn query_free_disk_gb(path: &Path) -> f64 {
    let mut probe = Some(path);
    while let Some(p) = probe {
        if p.exists() {
            let h = HSTRING::from(p.as_os_str());
            let mut free_caller = 0u64;
            let mut total = 0u64;
            let mut total_free = 0u64;
            if unsafe {
                GetDiskFreeSpaceExW(
                    &h,
                    Some(&mut free_caller),
                    Some(&mut total),
                    Some(&mut total_free),
                )
            }
            .is_ok()
            {
                return (free_caller as f64 / (1024.0 * 1024.0 * 1024.0) * 10.0).round() / 10.0;
            }
            break;
        }
        probe = p.parent();
    }
    0.0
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

fn is_uns_process_running() -> bool {
    let Ok(out) = Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq uns.exe", "/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    String::from_utf8_lossy(&out.stdout)
        .to_ascii_lowercase()
        .contains("uns.exe")
}

pub fn terminate_running_uns() {
    let kill_out = Command::new("taskkill")
        .args(["/IM", "uns.exe", "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let killed_any = kill_out.as_ref().is_ok_and(|o| o.status.success());
    if !killed_any && !is_uns_process_running() {
        return;
    }
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(80));
        if !is_uns_process_running() {
            std::thread::sleep(std::time::Duration::from_millis(60));
            break;
        }
    }
}

pub fn pick_install_folder_dialog(owner_hwnd: Option<isize>) -> Option<PathBuf> {
    unsafe {
        let co_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninit = co_hr.is_ok();
        let res = (|| -> Option<PathBuf> {
            let dlg: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            if let Ok(mut opts) = dlg.GetOptions() {
                opts |= FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM;
                let _ = dlg.SetOptions(opts);
            }
            let title: Vec<u16> = "اختر مجلد تثبيت برنامج أُنس\0".encode_utf16().collect();
            let _ = dlg.SetTitle(PCWSTR(title.as_ptr()));
            let owner = owner_hwnd
                .filter(|&h| h != 0)
                .map(|h| HWND(h as *mut c_void));
            if dlg.Show(owner).is_err() {
                return None;
            }
            let item = dlg.GetResult().ok()?;
            let pw = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let len = (0..).take_while(|&i| *pw.0.add(i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(pw.0, len));
            CoTaskMemFree(Some(pw.0 as *const _));
            let picked = PathBuf::from(s);
            if picked.file_name().and_then(|n| n.to_str()).unwrap_or("") != "Uns" {
                Some(picked.join("Uns"))
            } else {
                Some(picked)
            }
        })();
        if should_uninit {
            CoUninitialize();
        }
        res
    }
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
    total_size_kb: u32,
) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey_with_flags(UNINSTALL_REG_SUBKEY, KEY_WRITE)
        .map_err(|e| format!("Registry error: {}", e))?;

    let uninstall_cmd = format!("\"{}\" --uninstall", uninstaller_exe.to_string_lossy());
    key.set_value("DisplayName", &"أُنس | Uns")
        .map_err(|e| e.to_string())?;
    key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"))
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
    key.set_value("EstimatedSize", &total_size_kb.max(4096))
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn unregister_uninstall_entry() {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let _ = hkcu.delete_subkey_all(UNINSTALL_REG_SUBKEY);
}

fn read_trailer_offset(exe_path: &Path) -> Option<u64> {
    let mut f = File::open(exe_path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 16 {
        return None;
    }
    f.seek(SeekFrom::End(-16)).ok()?;
    let mut tail = [0u8; 16];
    f.read_exact(&mut tail).ok()?;
    if &tail[8..16] != PKG_MAGIC {
        return None;
    }
    let off = u64::from_le_bytes(tail[0..8].try_into().ok()?);
    if off < len - 16 {
        Some(off)
    } else {
        None
    }
}

fn collect_files_recursive(root: &Path, cur: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(cur) else {
        return;
    };
    let mut ents: Vec<_> = rd.flatten().collect();
    ents.sort_by_key(|e| e.file_name());
    for ent in ents {
        let p = ent.path();
        let Ok(rel) = p.strip_prefix(root) else {
            continue;
        };
        if p.is_dir() {
            collect_files_recursive(root, &p, prefix, out);
        } else if p.is_file() {
            let rel_s = format!("{}/{}", prefix, rel.to_string_lossy().replace('\\', "/"));
            out.push((rel_s, p));
        }
    }
}

fn should_gzip_rel(rel: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    low.ends_with(".exe") || low.ends_with(".json")
}

fn canonical_compare_path(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        let parent_dir = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        if let Ok(canon_parent) = fs::canonicalize(parent_dir) {
            return canon_parent.join(name);
        }
    }
    path.to_path_buf()
}

/// Packs `stub_exe` + `uns_release_exe` + runtime `src_root` resources into a self-extracting single-file `output_exe`.
pub fn pack_payload_exe(
    stub_exe: &Path,
    output_exe: &Path,
    uns_release_exe: &Path,
    src_root: &Path,
) -> Result<usize, String> {
    if !stub_exe.exists() {
        return Err(format!("Stub exe missing: {}", stub_exe.display()));
    }
    if !uns_release_exe.exists() {
        return Err(format!("uns release exe missing: {}", uns_release_exe.display()));
    }
    let stub_canon = canonical_compare_path(stub_exe);
    let out_canon = canonical_compare_path(output_exe);
    if stub_canon
        .to_string_lossy()
        .eq_ignore_ascii_case(&out_canon.to_string_lossy())
    {
        return Err(format!(
            "Output exe cannot match running stub exe (stub_exe == output_exe): {}",
            output_exe.display()
        ));
    }
    let stub_end = read_trailer_offset(stub_exe)
        .unwrap_or_else(|| fs::metadata(stub_exe).map(|m| m.len()).unwrap_or(0));

    let mut entries: Vec<(String, PathBuf)> = vec![("uns.exe".into(), uns_release_exe.to_path_buf())];
    let quran_json = src_root.join("data").join("quran.json");
    if quran_json.exists() {
        entries.push(("resources/data/quran.json".into(), quran_json));
    }
    for sub in ["fonts", "reciters", "sfx", "ambient", "backgrounds"] {
        let d = src_root.join("assets").join(sub);
        if d.exists() {
            collect_files_recursive(src_root, &d, "resources", &mut entries);
        }
    }

    if let Some(parent) = output_exe.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp_out = output_exe.with_extension("exe.tmp");
    {
        let mut stub_f = BufReader::new(File::open(stub_exe).map_err(|e| e.to_string())?);
        let mut out_f = BufWriter::new(File::create(&tmp_out).map_err(|e| e.to_string())?);

        let mut rem = stub_end;
        let mut buf = [0u8; 65536];
        while rem > 0 {
            let chunk = (rem.min(buf.len() as u64)) as usize;
            stub_f.read_exact(&mut buf[..chunk]).map_err(|e| e.to_string())?;
            out_f.write_all(&buf[..chunk]).map_err(|e| e.to_string())?;
            rem -= chunk as u64;
        }

        let payload_start = stub_end;
        let count = entries.len() as u32;
        out_f.write_all(&count.to_le_bytes()).map_err(|e| e.to_string())?;

        for (rel, path) in &entries {
            let rel_bytes = rel.as_bytes();
            let rel_len = u16::try_from(rel_bytes.len()).map_err(|_| "Path too long")?;
            out_f.write_all(&rel_len.to_le_bytes()).map_err(|e| e.to_string())?;
            out_f.write_all(rel_bytes).map_err(|e| e.to_string())?;

            let compress = should_gzip_rel(rel);
            let flag: u8 = if compress { 1 } else { 0 };
            out_f.write_all(&[flag]).map_err(|e| e.to_string())?;

            if compress {
                let raw = fs::read(path).map_err(|e| e.to_string())?;
                let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
                enc.write_all(&raw).map_err(|e| e.to_string())?;
                let gz = enc.finish().map_err(|e| e.to_string())?;
                out_f.write_all(&(gz.len() as u64).to_le_bytes()).map_err(|e| e.to_string())?;
                out_f.write_all(&gz).map_err(|e| e.to_string())?;
            } else {
                let flen = fs::metadata(path).map_err(|e| e.to_string())?.len();
                out_f.write_all(&flen.to_le_bytes()).map_err(|e| e.to_string())?;
                let mut inf = BufReader::new(File::open(path).map_err(|e| e.to_string())?);
                std::io::copy(&mut inf, &mut out_f).map_err(|e| e.to_string())?;
            }
        }

        out_f.write_all(&payload_start.to_le_bytes()).map_err(|e| e.to_string())?;
        out_f.write_all(PKG_MAGIC).map_err(|e| e.to_string())?;
        out_f.flush().map_err(|e| e.to_string())?;
    }

    if output_exe.exists() {
        let _ = fs::remove_file(output_exe);
    }
    fs::rename(&tmp_out, output_exe).map_err(|e| e.to_string())?;
    Ok(entries.len())
}

fn extract_packed_payload(
    packed_exe: &Path,
    payload_start: u64,
    install_dir: &Path,
    on_progress: &mut dyn FnMut(u8, &str),
) -> Result<u64, String> {
    let mut f = BufReader::new(File::open(packed_exe).map_err(|e| e.to_string())?);
    f.seek(SeekFrom::Start(payload_start)).map_err(|e| e.to_string())?;

    let mut cbuf = [0u8; 4];
    f.read_exact(&mut cbuf).map_err(|e| e.to_string())?;
    let count = u32::from_le_bytes(cbuf) as usize;
    let mut total_written = 0u64;

    for i in 0..count {
        let mut lbuf = [0u8; 2];
        f.read_exact(&mut lbuf).map_err(|e| e.to_string())?;
        let rlen = u16::from_le_bytes(lbuf) as usize;
        let mut rbytes = vec![0u8; rlen];
        f.read_exact(&mut rbytes).map_err(|e| e.to_string())?;
        let rel = String::from_utf8(rbytes).map_err(|e| e.to_string())?;

        let mut fbuf = [0u8; 1];
        f.read_exact(&mut fbuf).map_err(|e| e.to_string())?;
        let compressed = fbuf[0] == 1;

        let mut sbuf = [0u8; 8];
        f.read_exact(&mut sbuf).map_err(|e| e.to_string())?;
        let data_len = u64::from_le_bytes(sbuf);

        let clean_rel = rel.trim_start_matches('/');
        if clean_rel.contains("..") {
            return Err(format!("Unsafe archive entry: {clean_rel}"));
        }
        let target_path = install_dir.join(clean_rel.replace('/', "\\"));
        if let Some(p) = target_path.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }

        if compressed {
            let mut comp = vec![0u8; data_len as usize];
            f.read_exact(&mut comp).map_err(|e| e.to_string())?;
            let mut dec = GzDecoder::new(&comp[..]);
            let mut out = BufWriter::new(File::create(&target_path).map_err(|e| e.to_string())?);
            let n = std::io::copy(&mut dec, &mut out).map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
            total_written += n;
        } else {
            let mut out = BufWriter::new(File::create(&target_path).map_err(|e| e.to_string())?);
            let mut rem = data_len;
            let mut buf = [0u8; 65536];
            while rem > 0 {
                let k = (rem.min(buf.len() as u64)) as usize;
                f.read_exact(&mut buf[..k]).map_err(|e| e.to_string())?;
                out.write_all(&buf[..k]).map_err(|e| e.to_string())?;
                rem -= k as u64;
                total_written += k as u64;
            }
            out.flush().map_err(|e| e.to_string())?;
        }

        if i == 0 || (i + 1) % 4 == 0 || i + 1 == count {
            let pct = (20.0 + 36.0 * ((i + 1) as f32 / count.max(1) as f32)).round() as u8;
            let status = if i < 2 {
                "نسخ المحرك الأصيل والمصحف الشريف...".to_string()
            } else {
                format!("تثبيت المشاهد الحية والصوتيات ({} / {})...", i + 1, count)
            };
            on_progress(pct, &status);
        }
    }
    Ok(total_written)
}

fn copy_dev_tree_fallback(install_dir: &Path, on_progress: &mut dyn FnMut(u8, &str)) -> Result<u64, String> {
    let cur = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut uns_src = None;
    let mut src_root = None;
    let mut probe = cur.parent();
    while let Some(d) = probe {
        let cand_exe = d.join("src-tauri").join("target").join("release").join("uns.exe");
        let cand_src = d.join("src");
        if cand_exe.exists() && cand_src.join("data").join("quran.json").exists() {
            uns_src = Some(cand_exe);
            src_root = Some(cand_src);
            break;
        }
        probe = d.parent();
    }
    let Some(u_exe) = uns_src else {
        return Err("ملف التثبيت لا يحتوي على حزمة البيانات المدمجة (--pack مطلوب للإصدار المستقل)".into());
    };
    let s_root = src_root.unwrap();
    let dst_exe = app_exe_path(install_dir);
    fs::copy(&u_exe, &dst_exe).map_err(|e| format!("تعذر نسخ uns.exe: {e}"))?;
    let mut total = fs::metadata(&dst_exe).map(|m| m.len()).unwrap_or(0);

    let mut files = Vec::new();
    let qj = s_root.join("data").join("quran.json");
    if qj.exists() {
        files.push(("resources/data/quran.json".into(), qj));
    }
    for sub in ["fonts", "reciters", "sfx", "ambient", "backgrounds"] {
        let d = s_root.join("assets").join(sub);
        if d.exists() {
            collect_files_recursive(&s_root, &d, "resources", &mut files);
        }
    }
    let tot = files.len().max(1);
    for (idx, (rel, src)) in files.iter().enumerate() {
        let dst = install_dir.join(rel.replace('/', "\\"));
        if let Some(p) = dst.parent() {
            let _ = fs::create_dir_all(p);
        }
        if fs::copy(src, &dst).is_ok() {
            total += fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
        }
        if (idx + 1) % 4 == 0 || idx + 1 == tot {
            let pct = (20.0 + 36.0 * ((idx + 1) as f32 / tot as f32)).round() as u8;
            on_progress(pct, &format!("تثبيت المشاهد الحية والصوتيات ({} / {})...", idx + 1, tot));
        }
    }
    Ok(total)
}

fn write_clean_uninstaller_stub(current_exe: &Path, uninstaller_exe: &Path, stub_len: Option<u64>) {
    if current_exe == uninstaller_exe {
        return;
    }
    match stub_len {
        Some(end) => {
            if let (Ok(mut inf), Ok(mut outf)) = (File::open(current_exe), File::create(uninstaller_exe)) {
                let mut rem = end;
                let mut buf = [0u8; 65536];
                while rem > 0 {
                    let k = (rem.min(buf.len() as u64)) as usize;
                    if inf.read_exact(&mut buf[..k]).is_err() || outf.write_all(&buf[..k]).is_err() {
                        break;
                    }
                    rem -= k as u64;
                }
            }
        }
        None => {
            let _ = fs::copy(current_exe, uninstaller_exe);
        }
    }
}

pub fn run_install_step_tauri(
    step: u8,
    options: &InstallOptions,
    on_progress: &mut dyn FnMut(u8, &str),
) -> Result<String, String> {
    let dir = resolve_target_install_dir(options.install_dir.as_deref())?;
    let app_exe = app_exe_path(&dir);
    let uninstaller_exe = uninstaller_exe_path(&dir);

    match step {
        1 => {
            terminate_running_uns();
            fs::create_dir_all(&dir).map_err(|e| format!("تعذر إنشاء مجلد التثبيت: {e}"))?;
            let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let payload_off = read_trailer_offset(&cur_exe);
            write_clean_uninstaller_stub(&cur_exe, &uninstaller_exe, payload_off);
            Ok("تم تهيئة بيئة التشغيل والمجلدات".to_string())
        }
        2 => {
            let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let payload_off = read_trailer_offset(&cur_exe);
            let total_bytes = match payload_off {
                Some(off) => extract_packed_payload(&cur_exe, off, &dir, on_progress)?,
                None => copy_dev_tree_fallback(&dir, on_progress)?,
            };
            LAST_EXTRACTED_KB.store(total_bytes / 1024, Ordering::Relaxed);
            Ok("تم تثبيت المحرك والمشاهد الحية".to_string())
        }
        3 => {
            let kb = LAST_EXTRACTED_KB.load(Ordering::Relaxed) as u32;
            register_uninstall_entry(&dir, &app_exe, &uninstaller_exe, kb)?;
            if options.start_menu_shortcut {
                if let Some(lnk) = start_menu_shortcut_path() {
                    create_windows_shortcut(&app_exe, &lnk, "أُنس — خلوة القرآن الكريم")?;
                }
            }
            if options.desktop_shortcut {
                if let Some(lnk) = desktop_shortcut_path() {
                    create_windows_shortcut(&app_exe, &lnk, "أُنس — خلوة القرآن الكريم")?;
                }
            }
            unsafe {
                SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            }
            Ok("تم إنشاء الاختصارات وتسجيل النظام".to_string())
        }
        4 => {
            if !app_exe.exists() {
                return Err("ملف uns.exe غير موجود بعد التثبيت".to_string());
            }
            Ok("الصفحات مضيئة وأُنس جاهز للتشغيل ✓".to_string())
        }
        _ => Err("Invalid install step".to_string()),
    }
}

pub fn run_uninstall_step(
    step: u8,
    explicit_dir: Option<&str>,
    remove_user_data: bool,
) -> Result<String, String> {
    let dir = resolve_target_install_dir(explicit_dir)?;
    let app_exe = app_exe_path(&dir);

    match step {
        1 => {
            terminate_running_uns();
            Ok("تم إغلاق أي جلسة نشطة للبرنامج".to_string())
        }
        2 => {
            if let Some(lnk) = start_menu_shortcut_path() {
                let _ = fs::remove_file(lnk);
            }
            if let Some(lnk) = desktop_shortcut_path() {
                let _ = fs::remove_file(lnk);
            }
            Ok("تمت إزالة الاختصارات بنجاح".to_string())
        }
        3 => {
            if app_exe.exists() {
                fs::remove_file(&app_exe).map_err(|e| format!("تعذر حذف uns.exe: {e}"))?;
            }
            let res_dir = dir.join("resources");
            if res_dir.exists() {
                let _ = fs::remove_dir_all(&res_dir);
            }
            if remove_user_data {
                if let Some(data_dir) = user_data_dir() {
                    if data_dir.exists() {
                        let _ = fs::remove_dir_all(data_dir);
                    }
                }
            }
            Ok("تم حذف ملفات «أُنس» المثبتة".to_string())
        }
        4 => {
            unregister_uninstall_entry();
            unsafe {
                SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
            }
            Ok("اكتمل التنظيف النهائي ✓".to_string())
        }
        _ => Err("Invalid uninstall step".to_string()),
    }
}

pub fn schedule_self_cleanup_if_uninstaller() {
    let Ok(current) = std::env::current_exe() else { return };
    let is_named_uninstaller =
        current.file_name().and_then(|n| n.to_str()) == Some("uns-uninstall.exe");
    let in_install_dir = default_install_dir()
        .map(|dir| current.starts_with(&dir))
        .unwrap_or(false);
    if let Some(parent) = current.parent() {
        if is_named_uninstaller || in_install_dir {
            let script = format!(
                "ping 127.0.0.1 -n 3 > nul & del /f /q \"{}\" & rmdir \"{}\"",
                current.to_string_lossy(),
                parent.to_string_lossy()
            );
            let work_dir = std::env::temp_dir();
            if Command::new("cmd")
                .args(["/C", &script])
                .current_dir(&work_dir)
                .creation_flags(
                    CREATE_NO_WINDOW | CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP,
                )
                .spawn()
                .is_err()
            {
                let _ = Command::new("cmd")
                    .args(["/C", &script])
                    .current_dir(&work_dir)
                    .creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP)
                    .spawn();
            }
        }
    }
}

/// Spawns the installed `uns.exe` broken away from the installer's Job Object so exiting
/// `uns-setup.exe` (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) does not terminate the newly opened app.
pub fn spawn_installed_app_detached(exe: &Path, dir: &Path) -> Result<(), String> {
    if !exe.exists() {
        return Err("تعذر العثور على ملف البرنامج المثبت".to_string());
    }
    if Command::new(exe)
        .current_dir(dir)
        .creation_flags(CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .is_ok()
    {
        return Ok(());
    }

    let op_h = HSTRING::from("open");
    let exe_h = HSTRING::from(exe.as_os_str());
    let dir_h = HSTRING::from(dir.as_os_str());
    let shell_res = unsafe {
        ShellExecuteW(
            None,
            &op_h,
            &exe_h,
            PCWSTR::null(),
            &dir_h,
            SW_SHOWNORMAL,
        )
    };
    if (shell_res.0 as isize) > 32 {
        return Ok(());
    }

    Command::new(exe)
        .current_dir(dir)
        .creation_flags(CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("تعذر تشغيل البرنامج: {}", e))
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
        let tmp_dir = std::env::temp_dir().join("uns_shortcut_unicode_test_v22");
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).unwrap();

        let fake_target = std::env::current_exe().unwrap();
        let lnk_path = tmp_dir.join("أُنس.lnk");
        create_windows_shortcut(&fake_target, &lnk_path, "أُنس — خلوة القرآن الكريم").unwrap();
        assert!(lnk_path.exists());
        assert!(fs::metadata(&lnk_path).unwrap().len() > 100);

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_pack_and_extract_roundtrip() {
        let tmp = std::env::temp_dir().join("uns_pack_roundtrip_v22");
        let _ = fs::remove_dir_all(&tmp);
        let src_root = tmp.join("src");
        fs::create_dir_all(src_root.join("data")).unwrap();
        fs::create_dir_all(src_root.join("assets").join("fonts")).unwrap();
        fs::write(src_root.join("data").join("quran.json"), b"{\"surahs\":[1,2,3]}").unwrap();
        fs::write(src_root.join("assets").join("fonts").join("test.ttf"), b"TTFDATA123456").unwrap();

        let fake_stub = tmp.join("stub.exe");
        let fake_uns = tmp.join("uns.exe");
        let packed = tmp.join("packed.exe");
        let extracted = tmp.join("extracted");
        fs::write(&fake_stub, b"STUBHEADER_BINARY_DATA").unwrap();
        fs::write(&fake_uns, b"UNS_MAIN_BINARY_PAYLOAD").unwrap();

        let n = pack_payload_exe(&fake_stub, &packed, &fake_uns, &src_root).unwrap();
        assert_eq!(n, 3);
        let off = read_trailer_offset(&packed).unwrap();
        assert_eq!(off, 22);

        let mut last_pct = 0;
        extract_packed_payload(&packed, off, &extracted, &mut |pct, _| {
            last_pct = pct;
        })
        .unwrap();
        assert!(last_pct >= 50);
        assert_eq!(fs::read(extracted.join("uns.exe")).unwrap(), b"UNS_MAIN_BINARY_PAYLOAD");
        assert_eq!(
            fs::read(extracted.join("resources").join("data").join("quran.json")).unwrap(),
            b"{\"surahs\":[1,2,3]}"
        );
        assert_eq!(
            fs::read(extracted.join("resources").join("assets").join("fonts").join("test.ttf")).unwrap(),
            b"TTFDATA123456"
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_job_breakaway_flags() {
        assert_ne!(
            (JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK).0,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE.0
        );
        assert_ne!(
            CREATE_BREAKAWAY_FROM_JOB & CREATE_NEW_PROCESS_GROUP,
            CREATE_BREAKAWAY_FROM_JOB
        );
        let missing = PathBuf::from(r"C:\__uns_nonexistent_dir__\uns.exe");
        let err = spawn_installed_app_detached(&missing, Path::new(r"C:\")).unwrap_err();
        assert!(err.contains("تعذر"));
    }

    #[test]
    fn test_pack_payload_exe_self_overwrite_guard() {
        let tmp = std::env::temp_dir().join(format!("uns_pack_guard_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let src_root = tmp.join("src");
        fs::create_dir_all(src_root.join("data")).unwrap();
        fs::write(src_root.join("data").join("quran.json"), b"{}").unwrap();

        let stub = tmp.join("stub.exe");
        let uns = tmp.join("uns.exe");
        fs::write(&stub, b"ORIGINAL_STUB_BYTES").unwrap();
        fs::write(&uns, b"UNS_BYTES").unwrap();

        // Direct self-overwrite must fail cleanly without modifying stub
        let err = pack_payload_exe(&stub, &stub, &uns, &src_root).unwrap_err();
        assert!(err.contains("stub_exe == output_exe"));
        assert_eq!(fs::read(&stub).unwrap(), b"ORIGINAL_STUB_BYTES");

        // Dot-segment / case-equivalent path must also be blocked
        let equiv_out = tmp.join(".").join("STUB.EXE");
        let err2 = pack_payload_exe(&stub, &equiv_out, &uns, &src_root).unwrap_err();
        assert!(err2.contains("stub_exe == output_exe"));
        assert_eq!(fs::read(&stub).unwrap(), b"ORIGINAL_STUB_BYTES");

        // Corrupted/non-magic trailer must be rejected by read_trailer_offset
        let bad = tmp.join("bad.exe");
        fs::write(&bad, b"0123456789ABCDEFNOTMAGIC").unwrap();
        assert!(read_trailer_offset(&bad).is_none());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_run_uninstall_step_order_resilience() {
        let tmp = std::env::temp_dir().join(format!("uns_uninstall_step_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let res_dir = tmp.join("resources").join("data");
        fs::create_dir_all(&res_dir).unwrap();
        let app_exe = app_exe_path(&tmp);
        fs::write(&app_exe, b"FAKE_UNS_EXE").unwrap();
        fs::write(res_dir.join("quran.json"), b"{}").unwrap();

        let dir_str = tmp.to_string_lossy().into_owned();
        // Step 3 must remove uns.exe and resources/ even when no HKCU uninstall key exists
        // (`remove_user_data = false` preserves user data).
        let msg = run_uninstall_step(3, Some(&dir_str), false).unwrap();
        assert!(msg.contains("حذف"));
        assert!(!app_exe.exists());
        assert!(!tmp.join("resources").exists());

        // Idempotent re-run of Step 3 when files are already gone succeeds cleanly
        assert!(run_uninstall_step(3, Some(&dir_str), false).is_ok());

        // Invalid step returns Err
        assert!(run_uninstall_step(99, Some(&dir_str), false).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_breakaway_flags_and_self_cleanup_noop() {
        let flags = CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP;
        assert_eq!(CREATE_BREAKAWAY_FROM_JOB, 0x0100_0000);
        assert_eq!(CREATE_NEW_PROCESS_GROUP, 0x0000_0200);
        assert_eq!(CREATE_NO_WINDOW, 0x0800_0000);
        assert_ne!(flags & CREATE_BREAKAWAY_FROM_JOB, 0);
        assert_ne!(flags & CREATE_NEW_PROCESS_GROUP, 0);

        // Under test runner executable (neither uns-uninstall.exe nor inside install dir),
        // schedule_self_cleanup_if_uninstaller must be a safe no-op.
        schedule_self_cleanup_if_uninstaller();
    }
}
