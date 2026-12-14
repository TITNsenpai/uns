fn main() {
    println!("cargo:rerun-if-changed=src/gpu/shaders.hlsl");
    println!("cargo:rerun-if-changed=icons/icon.ico");

    #[cfg(target_os = "windows")]
    {
        if std::path::Path::new("icons/icon.ico").exists() {
            let mut res = tauri_winres::WindowsResource::new();
            res.set_icon("icons/icon.ico");
            if let Err(err) = res.compile() {
                println!("cargo:warning=winres icon compile skipped: {err}");
            }
        }
        compile_hlsl_shaders();
    }
}

#[cfg(target_os = "windows")]
fn compile_hlsl_shaders() {
    let fxc = find_fxc().expect("Could not locate Windows SDK fxc.exe for HLSL precompilation");
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let specs = [
        ("FullscreenVS", "vs_5_0", "fullscreen_vs.cso"),
        ("ScenePS", "ps_5_0", "scene_ps.cso"),
        ("BlurH_PS", "ps_5_0", "blur_h_ps.cso"),
        ("BlurV_PS", "ps_5_0", "blur_v_ps.cso"),
        ("GlassPS", "ps_5_0", "glass_ps.cso"),
    ];
    for (entry, profile, filename) in specs {
        let out_cso = out_dir.join(filename);
        let output = std::process::Command::new(&fxc)
            .args([
                "/nologo",
                "/O1",
                "/T",
                profile,
                "/E",
                entry,
                "/Fo",
                out_cso.to_str().unwrap(),
                "src/gpu/shaders.hlsl",
            ])
            .output()
            .unwrap_or_else(|e| panic!("Failed running fxc for {entry}: {e}"));
        if !output.status.success() {
            panic!(
                "fxc failed for {entry} ({profile}):\n{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn find_fxc() -> Option<std::path::PathBuf> {
    let direct = std::path::Path::new(
        r"C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\fxc.exe",
    );
    if direct.exists() {
        return Some(direct.to_path_buf());
    }
    let kits_bin = std::path::Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut candidates = Vec::new();
    if let Ok(rd) = std::fs::read_dir(kits_bin) {
        for ent in rd.flatten() {
            let p = ent.path().join("x64").join("fxc.exe");
            if p.exists() {
                candidates.push(p);
            }
        }
    }
    candidates.sort();
    candidates.pop()
}
