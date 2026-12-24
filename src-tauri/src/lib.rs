pub mod audio;
pub mod catalog;
pub mod data;
pub mod gpu;
pub mod notch_win;
pub mod storage;
pub mod ui;
pub mod updater;
pub(crate) mod verify_screenshots;

use crate::audio::ambient_sfx::{NativeAmbientAndSfx, SfxKind, AMBIENT_TRACKS};
use crate::audio::downloads::{
    inspect_cached_qc_sync_url, migrate_audio_folder, open_folder_in_explorer, pick_folder_dialog,
    pick_media_file_dialog, set_windows_autostart, spawn_catalog_fetch, spawn_download_all_tafsir,
    spawn_qa_surahs_fetch, spawn_resolve_audio_fallback, spawn_sync_fetch, spawn_tafsir_fetch,
    BackgroundEvent, DownloadManager,
};
use crate::audio::hifz::HifzAction;
use crate::audio::media_player::WinRtMediaController;
use crate::audio::vad::{load_cached_vad_timings, spawn_vad_analysis};
use crate::audio::{SmtcAction, SmtcController};
use crate::data::backgrounds_meta::{
    find_background, normalize_background_id, BgKind, BACKGROUND_CATEGORIES,
};
use crate::data::prayer::{compute_prayer_times_now, PRAYER_CITIES};
use crate::data::reciter_meta::{build_surah_urls, get_reciter_profile, parse_catalog_value};
use crate::data::{resolve_app_data_dir, resolve_assets_root, resolve_audio_root, to_arabic_digits};
use crate::gpu::renderer::{GpuCore, SwapChainTarget};
use crate::gpu::video_bg::VideoBgDecoder;
use crate::notch_win::{is_external_fullscreen, setup_process_group_and_aumid, DynamicIslandWindow};
use crate::storage::read_audio_master_sidecar;
use crate::ui::state_ui::{
    ActiveModal, AppUiState, AppView, DockPopover, HitId, HitZone, TextFocus,
};
use crate::ui::theme::ALL_THEME_KEYS;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::{PCWSTR, HSTRING};
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dxgi::DXGI_PRESENT;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, VK_BACK, VK_DOWN, VK_ESCAPE, VK_F11, VK_LEFT,
    VK_M, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect,
    GetWindowLongPtrW, IsIconic, LoadCursorW, LoadIconW, LoadImageW, MsgWaitForMultipleObjects,
    PeekMessageW, PostQuitMessage, RegisterClassExW, SendMessageW, SetCursor, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, CS_HREDRAW, CS_VREDRAW, GWLP_USERDATA, HICON,
    HWND_TOP, IDC_ARROW, IDC_HAND, IMAGE_ICON, LR_DEFAULTCOLOR, LR_LOADFROMFILE, MINMAXINFO, MSG,
    PM_REMOVE, QS_ALLINPUT, SWP_FRAMECHANGED, SWP_NOZORDER, SW_RESTORE, SW_SHOW, WINDOWPLACEMENT,
    WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_SETICON, WM_SIZE, WNDCLASSEXW,
    WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_NCHITTEST: u32 = 0x0084;

#[derive(Debug)]
enum WinMsg {
    MainResize(u32, u32),
    MainDpiChanged(u32),
    MouseMove { is_notch: bool, x: f32, y: f32 },
    MouseLeave { is_notch: bool },
    LButtonDown { is_notch: bool, x: f32, y: f32 },
    RButtonDown { is_notch: bool, x: f32, y: f32 },
    LButtonUp,
    MouseWheel { is_notch: bool, delta: i16 },
    KeyDown(u16),
    CharInput(char),
    CloseRequested,
}

struct WindowUserCtx {
    is_notch: bool,
    dpr: f32,
    pill_rect: [f32; 5],
    queue: *mut VecDeque<WinMsg>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveMasterSource {
    QuranCom,
    Mp3Quran,
    Generic,
}

struct AppHost {
    state: AppUiState,
    gpu: GpuCore,
    main_hwnd: HWND,
    main_target: SwapChainTarget,
    notch: Option<DynamicIslandWindow>,
    notch_cls_name: &'static str,
    hinstance: windows::Win32::Foundation::HMODULE,
    main_dpr: f32,
    main_hits: Vec<HitZone>,
    slider_rects: Vec<(HitId, f32, f32, f32, f32)>,
    media: WinRtMediaController,
    amb_sfx: NativeAmbientAndSfx,
    smtc: SmtcController,
    smtc_rx: Receiver<SmtcAction>,
    rt: Option<tokio::runtime::Runtime>,
    bg_tx: Sender<BackgroundEvent>,
    bg_rx: Receiver<BackgroundEvent>,
    load_generation: u64,
    active_master_source: ActiveMasterSource,
    active_local_mp3: Option<PathBuf>,
    cached_qc_json: Option<String>,
    cached_mp3q_timing: Option<serde_json::Value>,
    vad_cancel: Arc<AtomicBool>,
    video: VideoBgDecoder,
    video_frame_seq: u64,
    video_failed_seen: u64,
    saved_placement: Option<WINDOWPLACEMENT>,
    saved_style: isize,
    last_frame_at: Instant,
    last_fs_check: Instant,
    last_resume_save: Instant,
    auto_rotate_last: Instant,
    last_drag_seek_at: Instant,
    hifz_recorder: crate::audio::recorder::HifzRecorder,
}

pub fn run() {
    let mut cli_data_dir: Option<PathBuf> = None;
    let mut verify_dir: Option<PathBuf> = None;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--data-dir" && i + 1 < args.len() {
            cli_data_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--verify-dir" && i + 1 < args.len() {
            verify_dir = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--verify-screenshots" {
            if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                verify_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            } else {
                verify_dir = Some(PathBuf::from("./src-tauri/target/verify_screenshots"));
                i += 1;
            }
        } else {
            i += 1;
        }
    }

    let auto_temp_data_dir = if verify_dir.is_some() && cli_data_dir.is_none() {
        let tmp = std::env::temp_dir().join(format!("uns_verify_state_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        cli_data_dir = Some(tmp.clone());
        Some(tmp)
    } else {
        None
    };

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    setup_process_group_and_aumid();

    // Enforce single-instance Uns window when launched normally so Task Manager shows one unified entry
    let mut single_instance_mutex = if verify_dir.is_none() && cli_data_dir.is_none() {
        let m_name = HSTRING::from("Local\\UnsQuranSanctuary_SingleInstance_v2");
        let guard = unsafe { CreateMutexW(None, false, &m_name) }.ok();
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let cls_h = HSTRING::from("UnsMainWindowClass");
            if let Ok(existing) = unsafe { FindWindowW(&cls_h, None) } {
                if !existing.0.is_null() {
                    unsafe { show_and_focus_hwnd(existing); }
                }
            }
            if let Some(h) = guard {
                unsafe { let _ = CloseHandle(h); }
            }
            unsafe { CoUninitialize(); }
            return;
        }
        guard
    } else {
        None
    };

    let data_dir = resolve_app_data_dir(cli_data_dir);
    let assets_root = resolve_assets_root();
    let mut state = match AppUiState::load(data_dir, assets_root.clone()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Fatal init error: {e}");
            if let Some(h) = single_instance_mutex.take() {
                unsafe { let _ = CloseHandle(h); }
            }
            unsafe { CoUninitialize(); }
            return;
        }
    };

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio runtime");

    let mut gpu = GpuCore::new(&assets_root).expect("Direct3D 11 / Direct2D initialization failed");
    let media = WinRtMediaController::new(state.persisted.volume, state.persisted.speed)
        .expect("WinRT MediaPlayer initialization failed");
    let mut amb_sfx = NativeAmbientAndSfx::new(
        &assets_root,
        state.persisted.sfx_enabled,
        state.persisted.sfx_volume as f32,
    );
    // Restore any active ambient channel sliders persisted across sessions if any
    for tr in AMBIENT_TRACKS {
        if let Some(pos) = state.persisted.custom_positions.get(&format!("amb_{}", tr.id)) {
            if pos[0] > 0.02 {
                amb_sfx.set_level(tr.id, pos[0] as f32);
            }
        }
    }

    let hinstance = unsafe { GetModuleHandleW(None).unwrap() };
    let main_cls = "UnsMainWindowClass";
    let notch_cls = "UnsDynamicIslandClass";
    let (hicon_big, hicon_small) = load_app_icons(hinstance.into());
    register_wnd_class(hinstance.into(), main_cls, hicon_big, hicon_small);
    register_wnd_class(hinstance.into(), notch_cls, None, None);

    let init_w = 1180;
    let init_h = 760;
    let main_hwnd = unsafe {
        let cls_h = HSTRING::from(main_cls);
        let tit_h = HSTRING::from("أُنس | Uns");
        CreateWindowExW(
            WS_EX_APPWINDOW,
            &cls_h,
            &tit_h,
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            120,
            60,
            init_w,
            init_h,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .expect("Failed to create main Win32 window");
    unsafe {
        if let Some(hb) = hicon_big {
            let _ = SendMessageW(main_hwnd, WM_SETICON, Some(WPARAM(1)), Some(LPARAM(hb.0 as isize)));
        }
        if let Some(hs) = hicon_small {
            let _ = SendMessageW(main_hwnd, WM_SETICON, Some(WPARAM(0)), Some(LPARAM(hs.0 as isize)));
        }
    }

    let dpr = unsafe { GetDpiForWindow(main_hwnd) as f32 / 96.0 }.max(1.0);
    let sw_w_px = (init_w as f32 * dpr).round() as i32;
    let sw_h_px = (init_h as f32 * dpr).round() as i32;
    let (mon_x, mon_y) = center_window_coords(main_hwnd, sw_w_px, sw_h_px);
    unsafe {
        let _ = SetWindowPos(main_hwnd, None, mon_x, mon_y, sw_w_px, sw_h_px, SWP_NOZORDER);
        let _ = ShowWindow(main_hwnd, SW_SHOW);
    }

    let mut rc = RECT::default();
    unsafe { let _ = GetClientRect(main_hwnd, &mut rc); }
    let cw = (rc.right - rc.left).max(1) as u32;
    let ch = (rc.bottom - rc.top).max(1) as u32;
    let main_target = gpu.create_hwnd_target(main_hwnd, cw, ch, dpr).expect("SwapChain failed");

    let notch = if state.persisted.notch_enabled {
        DynamicIslandWindow::create(notch_cls, hinstance, main_hwnd, &gpu, dpr).ok()
    } else {
        None
    };

    let (bg_tx, bg_rx) = channel::<BackgroundEvent>();
    let (smtc_tx, smtc_rx) = channel::<SmtcAction>();
    let mut smtc = SmtcController::default();
    smtc.init(main_hwnd.0 as isize, smtc_tx);

    // Kick off initial background catalog load (`load_current_surah` starts sync fetch below)
    spawn_catalog_fetch(&rt, state.data_dir.clone(), bg_tx.clone());
    if verify_dir.is_none() {
        let is_portable = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("portable.flag").exists()))
            .unwrap_or(false);
        updater::spawn_update_check(&rt, state.data_dir.clone(), is_portable, false, bg_tx.clone());
    }

    let video = VideoBgDecoder::new();
    apply_background_source(&mut state, &mut gpu, &video);

    let mut queue: VecDeque<WinMsg> = VecDeque::with_capacity(64);
    let mut main_user = Box::new(WindowUserCtx {
        is_notch: false,
        dpr,
        pill_rect: [0.0; 5],
        queue: &mut queue as *mut _,
    });
    unsafe {
        SetWindowLongPtrW(main_hwnd, GWLP_USERDATA, (&mut *main_user as *mut WindowUserCtx) as isize);
    }
    let mut notch_user = Box::new(WindowUserCtx {
        is_notch: true,
        dpr,
        pill_rect: notch
            .as_ref()
            .map(|n| n.live_pill_rect)
            .unwrap_or([106.0, 6.0, 256.0, 34.0, 17.0]),
        queue: &mut queue as *mut _,
    });
    if let Some(n) = notch.as_ref() {
        unsafe {
            SetWindowLongPtrW(n.hwnd, GWLP_USERDATA, (&mut *notch_user as *mut WindowUserCtx) as isize);
        }
    }

    let mut host = AppHost {
        state,
        gpu,
        main_hwnd,
        main_target,
        notch,
        notch_cls_name: notch_cls,
        hinstance,
        main_dpr: dpr,
        main_hits: Vec::new(),
        slider_rects: Vec::new(),
        media,
        amb_sfx,
        smtc,
        smtc_rx,
        rt: Some(rt),
        bg_tx,
        bg_rx,
        load_generation: 0,
        active_master_source: ActiveMasterSource::Generic,
        active_local_mp3: None,
        cached_qc_json: None,
        cached_mp3q_timing: None,
        vad_cancel: Arc::new(AtomicBool::new(false)),
        video,
        video_frame_seq: 0,
        video_failed_seen: 0,
        saved_placement: None,
        saved_style: 0,
        last_frame_at: Instant::now(),
        last_fs_check: Instant::now(),
        last_resume_save: Instant::now(),
        auto_rotate_last: Instant::now(),
        last_drag_seek_at: Instant::now(),
        hifz_recorder: crate::audio::recorder::HifzRecorder::new(),
    };

    // Load initial track paused cleanly at saved resume position
    host.load_current_surah(false, Some(host.state.persisted.last_position_secs));

    if let Some(out_dir) = verify_dir {
        {
            let mut vctx = verify_screenshots::VerifyContext {
                gpu: &mut host.gpu,
                main_target: &mut host.main_target,
                state: &mut host.state,
                main_hits: &mut host.main_hits,
                notch: &mut host.notch,
                notch_cls_name: host.notch_cls_name,
                hinstance: host.hinstance,
                main_hwnd: host.main_hwnd,
                main_dpr: host.main_dpr,
                video: &host.video,
                video_frame_seq: &mut host.video_frame_seq,
            };
            verify_screenshots::run_screenshot_verification(&mut vctx, &out_dir);
        }
        host.video.set_source(None);
        if let Some(mut n) = host.notch.take() {
            unsafe { n.destroy_windows(); }
        }
        unsafe { let _ = DestroyWindow(host.main_hwnd); }
        if let Some(h) = single_instance_mutex.take() {
            unsafe { let _ = CloseHandle(h); }
        }
        host.vad_cancel.store(true, Ordering::Relaxed);
        if let Some(rt) = host.rt.take() {
            rt.shutdown_timeout(Duration::from_millis(80));
        }
        drop(host);
        drop(main_user);
        drop(notch_user);
        if let Some(tmp_dir) = auto_temp_data_dir {
            let _ = std::fs::remove_dir_all(tmp_dir);
        }
        unsafe { CoUninitialize(); }
        return;
    }

    let mut running = true;
    while running {
        let mut msg = MSG::default();
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() } {
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
                running = false;
                break;
            }
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if !running {
            break;
        }

        let mut latest_resize: Option<(u32, u32)> = None;
        let mut latest_move_main: Option<(f32, f32)> = None;
        let mut latest_move_notch: Option<(f32, f32)> = None;
        while let Some(ev) = queue.pop_front() {
            match ev {
                WinMsg::CloseRequested => {
                    running = false;
                    break;
                }
                WinMsg::MainResize(w_px, h_px) => {
                    latest_resize = Some((w_px, h_px));
                }
                WinMsg::MainDpiChanged(new_dpi) => {
                    host.main_dpr = (new_dpi as f32 / 96.0).max(1.0);
                    main_user.dpr = host.main_dpr;
                    notch_user.dpr = host.main_dpr;
                }
                WinMsg::MouseMove { is_notch, x, y } => {
                    if is_notch {
                        latest_move_notch = Some((x, y));
                    } else {
                        latest_move_main = Some((x, y));
                    }
                }
                WinMsg::MouseLeave { is_notch } => {
                    if is_notch {
                        latest_move_notch = None;
                        host.state.notch_hover = false;
                        host.state.notch_hover_enter_at = None;
                        let dragging_notch = matches!(host.state.dragging_slider, Some(HitId::NotchSeekSlider));
                        if host.state.notch_expanded && !host.state.notch_pinned && !dragging_notch {
                            host.state.notch_leave_at = Some(Instant::now());
                        }
                    } else {
                        latest_move_main = None;
                        host.state.hover_tooltip = None;
                    }
                }
                WinMsg::LButtonDown { is_notch, x, y } => {
                    if is_notch {
                        if let Some((mx, my)) = latest_move_notch.take() {
                            host.on_mouse_move(true, mx, my);
                        }
                    } else if let Some((mx, my)) = latest_move_main.take() {
                        host.on_mouse_move(false, mx, my);
                    }
                    host.on_mouse_down(is_notch, x, y);
                }
                WinMsg::RButtonDown { is_notch, x, y } => {
                    host.on_right_mouse_down(is_notch, x, y);
                }
                WinMsg::LButtonUp => {
                    unsafe { let _ = ReleaseCapture(); }
                    if matches!(host.state.dragging_slider, Some(HitId::SeekSlider | HitId::NotchSeekSlider)) {
                        let final_pos = host.state.position_secs;
                        host.seek_to(final_pos);
                    }
                    host.state.dragging_slider = None;
                }
                WinMsg::MouseWheel { is_notch, delta } => {
                    host.on_mouse_wheel(is_notch, delta);
                }
                WinMsg::KeyDown(vk) => {
                    host.on_key_down(vk);
                }
                WinMsg::CharInput(ch) => {
                    host.on_char_input(ch);
                }
            }
        }
        if !running {
            break;
        }
        if let Some((w_px, h_px)) = latest_resize {
            let _ = host.gpu.resize_target(
                &mut host.main_target,
                w_px,
                h_px,
                host.main_dpr,
                false,
                true,
            );
        }
        if let Some((mx, my)) = latest_move_main {
            host.on_mouse_move(false, mx, my);
        }
        if let Some((mx, my)) = latest_move_notch {
            host.on_mouse_move(true, mx, my);
        }

        // Attach GWLP_USERDATA if user toggled Dynamic Island back ON
        if host.state.persisted.notch_enabled {
            if let Some(n) = host.notch.as_ref() {
                unsafe {
                    if GetWindowLongPtrW(n.hwnd, GWLP_USERDATA) == 0 {
                        SetWindowLongPtrW(
                            n.hwnd,
                            GWLP_USERDATA,
                            (&mut *notch_user as *mut WindowUserCtx) as isize,
                        );
                    }
                }
            }
        }

        let needs_anim = host.tick_frame();
        let (main_minimized, notch_animated) = host.render_frame(&mut notch_user.pill_rect);

        // Save state safely when dirty
        host.state.flush_state_if_needed(false);

        // Energy-efficient waiting: throttle minimized playback at ~25 Hz (unless notch animates) or sleep on idle
        if main_minimized && !notch_animated {
            unsafe {
                MsgWaitForMultipleObjects(None, false, 40, QS_ALLINPUT);
            }
        } else if !needs_anim {
            unsafe {
                MsgWaitForMultipleObjects(None, false, 60, QS_ALLINPUT);
            }
        }
    }

    host.video.set_source(None);
    host.state.flush_state_if_needed(true);
    if let Some(mut n) = host.notch.take() {
        unsafe { n.destroy_windows(); }
    }
    if let Some(h) = single_instance_mutex.take() {
        unsafe { let _ = CloseHandle(h); }
    }
    host.vad_cancel.store(true, Ordering::Relaxed);
    if let Some(rt) = host.rt.take() {
        rt.shutdown_timeout(Duration::from_millis(80));
    }
    drop(host);
    drop(main_user);
    drop(notch_user);
    unsafe { CoUninitialize(); }
}

impl AppHost {
    fn rt(&self) -> &tokio::runtime::Runtime {
        self.rt.as_ref().expect("tokio runtime active")
    }

    fn tick_frame(&mut self) -> bool {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_at).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame_at = now;

        let mut active_anim = false;

        // 1. Background async results (Catalog, Sync, Tafsir, Downloads)
        while let Ok(ev) = self.bg_rx.try_recv() {
            active_anim = true;
            match ev {
                BackgroundEvent::CatalogLoaded(val) => {
                    let parsed = parse_catalog_value(val);
                    if !parsed.is_empty() {
                        let prev_rec = self.state.current_reciter().clone();
                        self.state.reciters = parsed;
                        self.state.persisted.last_reciter_id =
                            crate::data::reciter_meta::normalize_legacy_reciter_id(
                                &self.state.persisted.last_reciter_id,
                            );
                        self.state.rebuild_coverflow();
                        let cur = self.state.current_reciter().clone();
                        if cur.id != prev_rec.id
                            || cur.server != prev_rec.server
                            || cur.quran_com_id != prev_rec.quran_com_id
                            || cur.timing_id != prev_rec.timing_id
                        {
                            let mut seek_pos = self.state.position_secs;
                            if !cur.surahs.is_empty()
                                && !cur.surahs.contains(&self.state.persisted.last_surah)
                            {
                                self.state.persisted.last_surah = cur.surahs[0];
                                self.state.mark_dirty();
                                seek_pos = 0.0;
                            }
                            if let Some(qa) = cur.qa_qari_id {
                                if cur.qa_file_map.is_none() {
                                    spawn_qa_surahs_fetch(
                                        self.rt(),
                                        self.state.data_dir.clone(),
                                        cur.id.clone(),
                                        qa,
                                        self.bg_tx.clone(),
                                    );
                                }
                            }
                            self.load_current_surah(
                                self.state.is_playing || self.state.is_buffering,
                                Some(seek_pos),
                            );
                        } else if cur.quran_com_id.is_some() || cur.timing_id.is_some() {
                            let s_num = self.state.persisted.last_surah;
                            let ayahs_len = self.state.quran.surah_by_number(s_num).ayahs.len();
                            spawn_sync_fetch(
                                self.rt(),
                                self.load_generation,
                                self.state.data_dir.clone(),
                                cur.id.clone(),
                                cur.quran_com_id,
                                cur.timing_id,
                                s_num,
                                ayahs_len,
                                self.bg_tx.clone(),
                            );
                        }
                    }
                }
                BackgroundEvent::QaSurahsLoaded(rid, map) => {
                    if let Some(r) = self.state.reciters.iter_mut().find(|r| r.id == rid) {
                        let mut avail: Vec<u16> = map.keys().copied().collect();
                        avail.sort_unstable();
                        r.qa_file_map = Some(map);
                        if !avail.is_empty() {
                            r.surahs = avail;
                        }
                    }
                    if rid == self.state.persisted.last_reciter_id {
                        let cur_s = self.state.persisted.last_surah;
                        let rec = self.state.current_reciter().clone();
                        if !rec.surahs.is_empty() && !rec.surahs.contains(&cur_s) {
                            let target_s = rec.surahs[0];
                            self.state.persisted.last_surah = target_s;
                            self.state.mark_dirty();
                            self.load_current_surah(self.state.is_playing || self.state.is_buffering, Some(0.0));
                        } else if rec.qa_file_map.as_ref().is_some_and(|m| m.contains_key(&cur_s)) {
                            for u in build_surah_urls(&rec, cur_s) {
                                self.media.append_fallback_url(u);
                            }
                            if !self.state.is_playing && self.state.is_buffering {
                                self.load_current_surah(true, Some(self.state.position_secs));
                            }
                        }
                    }
                }
                BackgroundEvent::SyncDataLoaded {
                    load_generation,
                    reciter_id,
                    surah,
                    word_json,
                    timing_val,
                } => {
                    if load_generation == self.load_generation
                        && reciter_id == self.state.persisted.last_reciter_id
                        && surah == self.state.persisted.last_surah
                    {
                        self.cached_qc_json = word_json.clone();
                        self.cached_mp3q_timing = timing_val.clone();

                        let surah_ref = self.state.quran.surah_by_number(surah).clone();
                        let ayahs_len = surah_ref.ayahs.len();

                        let mut applied_tier = false;
                        match self.active_master_source {
                            ActiveMasterSource::QuranCom => {
                                if let Some(raw) = word_json.as_deref() {
                                    let mut candidate = crate::audio::sync::SyncEngine::new();
                                    if candidate.load_quran_com_json(raw)
                                        && candidate.validate_word_sync_matches_surah(ayahs_len)
                                    {
                                        self.state.sync_engine = candidate;
                                        applied_tier = true;
                                    }
                                }
                            }
                            ActiveMasterSource::Mp3Quran => {
                                // Do NOT hot-swap URL mid-playback; newly fetched qc JSON is cached for next play.
                                if let Some(v) = &timing_val {
                                    let mut candidate = crate::audio::sync::SyncEngine::new();
                                    if candidate.load_mp3quran_timings(v) {
                                        let mismatch = self.state.has_exact_duration
                                            && candidate.check_ayah_timing_duration_mismatch(
                                                self.state.duration_secs * 1000.0,
                                            );
                                        if mismatch {
                                            eprintln!(
                                                "[Uns] MP3Quran timing mismatch on {reciter_id}:{surah}; falling back from Tier 2"
                                            );
                                        } else {
                                            self.state.sync_engine = candidate;
                                            applied_tier = true;
                                        }
                                    }
                                }
                            }
                            ActiveMasterSource::Generic => {}
                        }

                        if !applied_tier {
                            if let Some(vad_timings) =
                                load_cached_vad_timings(&self.state.data_dir, &reciter_id, surah)
                            {
                                self.state.sync_engine.load_vad_timings(&vad_timings);
                                applied_tier = true;
                            } else if let Some(local_mp3) = self.active_local_mp3.clone() {
                                spawn_vad_analysis(
                                    self.rt(),
                                    self.load_generation,
                                    self.state.data_dir.clone(),
                                    reciter_id.clone(),
                                    surah,
                                    local_mp3,
                                    surah_ref.ayahs.clone(),
                                    Arc::clone(&self.vad_cancel),
                                    self.bg_tx.clone(),
                                );
                            }
                        }

                        if !applied_tier {
                            let dur = self
                                .state
                                .duration_secs
                                .max(self.estimate_surah_duration_secs(surah));
                            self.state.sync_engine.clear();
                            self.state
                                .sync_engine
                                .build_estimated_timings(surah, &surah_ref.ayahs, dur);
                        }

                        if !self.state.has_exact_duration {
                            if let Some(sd) = self.state.sync_engine.total_duration_secs() {
                                self.state.duration_secs = sd.max(self.state.position_secs + 1.0);
                                self.state.has_exact_duration = true;
                            }
                        }
                        if self.state.hifz.active && self.state.hifz.surah == surah {
                            self.state
                                .hifz
                                .update_timings(self.state.sync_engine.to_ayah_timings());
                        }
                        if self.state.pending_hifz_start {
                            self.state.pending_hifz_start = false;
                            let timings = self.state.sync_engine.to_ayah_timings();
                            if let Some(seek_ms) = self.state.hifz.start(timings) {
                                self.seek_to(seek_ms / 1000.0);
                                self.play_recitation();
                            } else {
                                self.state.show_toast("هذا القارئ لا يدعم توقيت الآيات لهذه السورة بعد — تم تشغيل السورة");
                                self.play_recitation();
                            }
                        } else if let Some(target_ayah) = self.state.pending_khatma_seek_ayah.take() {
                            let timings = self.state.sync_engine.to_ayah_timings();
                            if let Some(t) = timings.into_iter().find(|t| t.ayah == target_ayah) {
                                self.seek_to(t.start_time / 1000.0);
                            }
                            self.play_recitation();
                        }
                        let actual_d = if self.state.has_exact_duration {
                            Some(self.state.duration_secs)
                        } else {
                            None
                        };
                        self.state.active_sync = self.state.sync_engine.evaluate_scaled(
                            self.state.persisted.last_surah,
                            self.state.position_secs,
                            self.state.persisted.sync_offset_ms,
                            actual_d,
                        );
                        if let Some(n) = self.notch.as_mut() {
                            n.dirty = true;
                        }
                    }
                }
                BackgroundEvent::VadReady {
                    load_generation,
                    reciter_id,
                    surah,
                    timings,
                } => {
                    if load_generation == self.load_generation
                        && reciter_id == self.state.persisted.last_reciter_id
                        && surah == self.state.persisted.last_surah
                        && !matches!(
                            self.state.sync_engine.kind,
                            crate::audio::sync::SyncKind::Word | crate::audio::sync::SyncKind::Ayah
                        )
                    {
                        if self.state.sync_engine.load_vad_timings(&timings) {
                            if self.state.hifz.active && self.state.hifz.surah == surah {
                                self.state
                                    .hifz
                                    .update_timings(self.state.sync_engine.to_ayah_timings());
                            }
                            let actual_d = if self.state.has_exact_duration {
                                Some(self.state.duration_secs)
                            } else {
                                None
                            };
                            self.state.active_sync = self.state.sync_engine.evaluate_scaled(
                                surah,
                                self.state.position_secs,
                                self.state.persisted.sync_offset_ms,
                                actual_d,
                            );
                            if let Some(n) = self.notch.as_mut() {
                                n.dirty = true;
                            }
                        }
                    }
                }
                BackgroundEvent::ResolvedAudioReady {
                    load_generation,
                    reciter_id,
                    surah,
                    local_path,
                } => {
                    if load_generation == self.load_generation
                        && reciter_id == self.state.persisted.last_reciter_id
                        && surah == self.state.persisted.last_surah
                    {
                        self.active_local_mp3 = Some(local_path.clone());
                        let local_str = local_path.to_string_lossy().into_owned();
                        self.media
                            .switch_primary_url(local_str, self.state.position_secs, true);
                        if self.state.sync_engine.kind == crate::audio::sync::SyncKind::Estimated {
                            let surah_ref = self.state.quran.surah_by_number(surah).clone();
                            spawn_vad_analysis(
                                self.rt(),
                                self.load_generation,
                                self.state.data_dir.clone(),
                                reciter_id,
                                surah,
                                local_path,
                                surah_ref.ayahs,
                                Arc::clone(&self.vad_cancel),
                                self.bg_tx.clone(),
                            );
                        }
                    }
                }
                BackgroundEvent::ResolvedAudioFailed {
                    load_generation,
                    reciter_id,
                    surah,
                } => {
                    if load_generation == self.load_generation
                        && reciter_id == self.state.persisted.last_reciter_id
                        && surah == self.state.persisted.last_surah
                    {
                        self.media.mark_all_failed();
                        self.state.is_playing = false;
                        self.state.is_buffering = false;
                        self.state.show_toast("تعذر تشغيل التلاوة من الخادم الحالي لهذا القارئ. جرّب قارئًا آخر.");
                    }
                }
                BackgroundEvent::TafsirLoaded(surah, list) => {
                    self.state.tafsir_failed_surahs.remove(&surah);
                    let map = list.into_iter().collect();
                    self.state.tafsir_cache.insert(surah, map);
                    self.state.tafsir_cached_count = DownloadManager::count_cached_tafsir(&self.state.data_dir);
                }
                BackgroundEvent::TafsirLoadFailed(surah) => {
                    self.state.tafsir_failed_surahs.insert(surah);
                }
                BackgroundEvent::TafsirBatchProgress(done, tot) => {
                    self.state.tafsir_cached_count = DownloadManager::count_cached_tafsir(&self.state.data_dir);
                    if done >= tot {
                        self.state.tafsir_batch_progress = None;
                        self.state.show_toast("تم تحميل التفسير الميسر كاملًا (١١٤ سورة) ✓");
                    } else {
                        self.state.tafsir_batch_progress = Some((done, tot));
                    }
                }
                BackgroundEvent::DownloadUpdate(prog) => {
                    let k = DownloadManager::key(&prog.reciter_id, prog.surah);
                    let status = prog.status.clone();
                    let s_num = prog.surah;
                    let r_id = prog.reciter_id.clone();
                    if status == "completed" {
                        self.state.downloads.states.remove(&k);
                        if r_id == self.state.persisted.last_reciter_id {
                            self.state.cached_surahs.insert(s_num);
                        }
                        self.state.show_toast(format!("تم تحميل سورة {} للأوفلاين ✓", to_arabic_digits(&s_num.to_string())));
                    } else if status == "cancelled" {
                        self.state.downloads.states.remove(&k);
                    } else {
                        self.state.downloads.states.insert(k, prog);
                    }
                }
                BackgroundEvent::UpdateCheckResult { manual, result } => {
                    self.state.update_checking = false;
                    match result {
                        Ok(Some(info)) => {
                            let tag = info.tag_name.clone();
                            let ver = info.version.clone();
                            self.state.available_update = Some(info);
                            self.state.update_status_msg = Some(format!("تحديث جديد متاح: الإصدار {tag}"));
                            if manual {
                                if self.state.persisted.dismissed_update_version.as_deref() == Some(ver.as_str()) {
                                    self.state.persisted.dismissed_update_version = None;
                                    self.state.mark_dirty();
                                }
                                self.state.show_toast(format!("يتوفر تحديث جديد لأُنس ({tag})"));
                            }
                        }
                        Ok(None) => {
                            self.state.available_update = None;
                            self.state.update_status_msg = Some("أنت على أحدث إصدار من أُنس ✓".into());
                            if manual {
                                self.state.show_toast("أنت على أحدث إصدار من أُنس ✓");
                            }
                        }
                        Err(_) => {
                            if manual {
                                self.state.update_status_msg = Some("تعذر التحقق — تأكد من اتصال الإنترنت".into());
                                self.state.show_toast("تعذر التحقق من التحديثات — تأكد من الاتصال بالإنترنت");
                            }
                        }
                    }
                }
                BackgroundEvent::Toast(msg) => self.state.show_toast(msg),
            }
        }

        // 2. SMTC Hardware Media Keys
        while let Ok(act) = self.smtc_rx.try_recv() {
            active_anim = true;
            match act {
                SmtcAction::Play => self.play_recitation(),
                SmtcAction::Pause => self.pause_all_playback(),
                SmtcAction::Toggle => self.toggle_play_pause(),
                SmtcAction::Next => self.step_surah(1),
                SmtcAction::Prev => self.step_surah(-1),
            }
        }
        if self.hifz_recorder.poll_playback() {
            self.state.hifz_playing_rec = false;
        }

        // 3. Springs, Magnetic Proximity Physics, Async Thumbnails & Smooth Pointer Glide
        if let Some(enter_at) = self.state.notch_hover_enter_at {
            if !self.state.notch_expanded {
                if enter_at.elapsed() >= Duration::from_millis(110) {
                    self.state.notch_expanded = true;
                    self.state.notch_w_spring.target = 1.0;
                    self.state.notch_h_spring.target = 1.0;
                    self.state.notch_morph.target = 1.0;
                    self.state.notch_hover_enter_at = None;
                    if let Some(n) = self.notch.as_mut() {
                        n.dirty = true;
                    }
                } else {
                    active_anim = true;
                }
            }
        }
        if let Some(leave_at) = self.state.notch_leave_at {
            let dragging_notch = matches!(self.state.dragging_slider, Some(HitId::NotchSeekSlider));
            if self.state.notch_expanded && !self.state.notch_pinned && !dragging_notch {
                if leave_at.elapsed() >= Duration::from_millis(300) {
                    self.state.notch_expanded = false;
                    self.state.notch_w_spring.target = 0.0;
                    self.state.notch_h_spring.target = 0.0;
                    self.state.notch_morph.target = 0.0;
                    self.state.notch_leave_at = None;
                    if let Some(n) = self.notch.as_mut() {
                        n.dirty = true;
                    }
                } else {
                    active_anim = true;
                }
            } else {
                self.state.notch_leave_at = None;
            }
        }
        self.state.notch_page_spring.target = self.state.notch_page as f32;

        if self.state.sidebar_anim.step(dt) { active_anim = true; }
        if self.state.mushaf3d_flip.step(dt) { active_anim = true; }
        if self.state.coverflow_pos.step(dt) { active_anim = true; }
        let nw_m = self.state.notch_w_spring.step(dt);
        let nh_m = self.state.notch_h_spring.step(dt);
        let np_m = self.state.notch_page_spring.step(dt);
        if self.state.notch_morph.step(dt) || nw_m || nh_m || np_m {
            active_anim = true;
            if let Some(n) = self.notch.as_mut() { n.dirty = true; }
        }
        if self.state.step_magnetic_springs(dt) { active_anim = true; }
        if let Some(n) = self.notch.as_mut() {
            if n.step_springs(dt, self.state.persisted.low_ram_mode) {
                active_anim = true;
            }
        }
        if self.gpu.poll_decoded_thumbs() { active_anim = true; }
        let p_alpha = (dt * 18.0).clamp(0.0, 1.0);
        self.state.smooth_pointer_dip[0] += (self.state.pointer_dip[0] - self.state.smooth_pointer_dip[0]) * p_alpha;
        self.state.smooth_pointer_dip[1] += (self.state.pointer_dip[1] - self.state.smooth_pointer_dip[1]) * p_alpha;
        if (Instant::now() < self.state.interaction_wake_until || self.state.zen_mode)
            && !self.state.persisted.low_ram_mode
        {
            active_anim = true;
        }

        // 4. Video Backdrop frame upload (only runs when video playing & not Low-RAM & not minimized)
        if self.video.take_decode_failed(&mut self.video_failed_seen) {
            if self.state.persisted.background_id == "custom" {
                self.video.set_source(None);
                self.state.persisted.background_id = "space_jwst_nebula".into();
                self.state.bg_needs_reload = true;
                self.state.mark_dirty();
                self.state.show_toast("تعذر تشغيل الفيديو المخصص — جرّب صيغة MP4 (H.264) أو صورة");
            } else {
                self.advance_auto_rotate_background(true);
            }
            active_anim = true;
        }
        if self.state.bg_needs_reload {
            self.gpu.set_bg_key_raw("__bg_reloading__");
            apply_background_source(&mut self.state, &mut self.gpu, &self.video);
            self.video_frame_seq = self.video.frame_seq.load(std::sync::atomic::Ordering::Relaxed);
            self.state.bg_needs_reload = false;
            active_anim = true;
        }
        let minimized = unsafe { windows::Win32::UI::WindowsAndMessaging::IsIconic(self.main_hwnd).as_bool() };
        self.video.set_paused(minimized || self.state.persisted.low_ram_mode);
        if self.video.has_source() && !self.state.persisted.low_ram_mode {
            let gpu_ref = &mut self.gpu;
            self.video.read_latest_if_newer(&mut self.video_frame_seq, |w, h, bgra| {
                gpu_ref.upload_bg_rgba(w, h, bgra);
                gpu_ref.set_bg_key_raw("__video_live__");
                active_anim = true;
            });
            if self.video.is_playing.load(std::sync::atomic::Ordering::Relaxed) {
                active_anim = true;
            }
        }

        // 5. Auto-rotate background (now reliably cycles both videos & photos cleanly!)
        if self.state.persisted.auto_rotate_bg {
            let secs = self.state.persisted.auto_rotate_secs.max(15) as f32;
            if self.auto_rotate_last.elapsed().as_secs_f32() >= secs {
                self.auto_rotate_last = Instant::now();
                self.advance_auto_rotate_background(false);
                active_anim = true;
            }
        }

        // 6. Media Player Poll + Word/Ayah Sync + Hifz Loop + Sleep Timer + SMTC
        let snap = self.media.poll();
        if self.media.is_radio_active() {
            self.state.radio_active = true;
            self.state.radio_buffering = snap.buffering;
            self.state.is_playing = snap.playing;
            self.state.is_buffering = snap.buffering;
        } else {
            if snap.radio_failed {
                self.state.radio_buffering = false;
                self.state.show_toast("تعذر الاتصال ببث إذاعة القرآن الكريم حاليًا");
            }
            self.state.radio_active = false;
            self.state.is_playing = snap.playing;
            self.state.is_buffering = snap.buffering;
            if snap.duration_secs > 1.0 {
                let dur_changed = !self.state.has_exact_duration
                    || (self.state.duration_secs - snap.duration_secs).abs() > 1.5;
                self.state.duration_secs = snap.duration_secs;
                self.state.has_exact_duration = true;
                if dur_changed && self.state.sync_engine.kind == crate::audio::sync::SyncKind::Estimated {
                    let surah_n = self.state.persisted.last_surah;
                    let surah_ref = self.state.quran.surah_by_number(surah_n).clone();
                    self.state.sync_engine.build_estimated_timings(surah_n, &surah_ref.ayahs, snap.duration_secs);
                    if self.state.hifz.active && self.state.hifz.surah == surah_n {
                        self.state.hifz.update_timings(self.state.sync_engine.to_ayah_timings());
                    }
                } else if dur_changed
                    && self.state.sync_engine.kind == crate::audio::sync::SyncKind::Ayah
                    && self.state.sync_engine.check_ayah_timing_duration_mismatch(snap.duration_secs * 1000.0)
                {
                    let surah_n = self.state.persisted.last_surah;
                    eprintln!(
                        "[Uns] Ayah timing mismatch ({:.1}s vs {:?}s) on surah {surah_n} — demoting Tier 2",
                        snap.duration_secs,
                        self.state.sync_engine.total_duration_secs()
                    );
                    let surah_ref = self.state.quran.surah_by_number(surah_n).clone();
                    self.state.sync_engine.clear();
                    self.state.sync_engine.build_estimated_timings(surah_n, &surah_ref.ayahs, snap.duration_secs);
                    if let Some(local_mp3) = self.active_local_mp3.clone() {
                        spawn_vad_analysis(
                            self.rt(),
                            self.load_generation,
                            self.state.data_dir.clone(),
                            self.state.persisted.last_reciter_id.clone(),
                            surah_n,
                            local_mp3,
                            surah_ref.ayahs,
                            Arc::clone(&self.vad_cancel),
                            self.bg_tx.clone(),
                        );
                    }
                }
            } else if snap.playing && snap.position_secs + 2.0 > self.state.duration_secs {
                self.state.duration_secs = snap.position_secs + 15.0;
            }
            if !self.state.dragging_slider.as_ref().is_some_and(|h| matches!(h, HitId::SeekSlider | HitId::NotchSeekSlider)) {
                self.state.position_secs = snap.position_secs;
            }
            let actual_d = if self.state.has_exact_duration { Some(self.state.duration_secs) } else { None };
            if snap.playing {
                if let Some((a_secs, Some(b_secs))) = self.state.ab_loop {
                    if snap.position_secs >= b_secs && b_secs > a_secs + 0.5 {
                        self.seek_to(a_secs);
                    }
                }
                active_anim = true;
                self.state.active_sync = self.state.sync_engine.evaluate_scaled(
                    self.state.persisted.last_surah,
                    snap.position_secs,
                    self.state.persisted.sync_offset_ms,
                    actual_d,
                );

                match self.state.hifz.tick(snap.position_secs * 1000.0 + self.state.persisted.sync_offset_ms as f64) {
                    HifzAction::None => {}
                    HifzAction::SeekMs(ms) => self.media.seek_secs(ms / 1000.0),
                    HifzAction::PauseAudio => self.media.pause(),
                    HifzAction::ResumeAndSeekMs(ms) => {
                        self.media.seek_secs(ms / 1000.0);
                        self.media.play();
                    }
                }

                if self.last_resume_save.elapsed().as_secs_f32() >= 5.0 {
                    self.last_resume_save = Instant::now();
                    let k = format!("{}:{}", self.state.persisted.last_reciter_id, self.state.persisted.last_surah);
                    self.state.persisted.last_position_secs = snap.position_secs;
                    self.state.persisted.track_resume.insert(k, snap.position_secs);
                    self.state.mark_dirty();
                }
            } else if self.state.active_sync.is_none() {
                self.state.active_sync = self.state.sync_engine.evaluate_scaled(
                    self.state.persisted.last_surah,
                    self.state.position_secs,
                    self.state.persisted.sync_offset_ms,
                    actual_d,
                );
            }
            if snap.ended_flag {
                if self.state.sleep_stop_end_of_surah {
                    self.state.sleep_stop_end_of_surah = false;
                    self.pause_all_playback();
                    self.state.show_toast("انتهت السورة وتم تفعيل مؤقت النوم");
                } else {
                    match self.state.persisted.repeat_mode.as_str() {
                        "repeat_one" => self.load_current_surah(true, Some(0.0)),
                        "stop_end" => self.pause_all_playback(),
                        _ => self.step_surah(1),
                    }
                }
            } else if snap.failed_flag {
                if self.media.try_fallback_mirror() {
                    // If we failed over from QuranCom master to an MP3Quran mirror, re-pair sync immediately
                    if self.active_master_source == ActiveMasterSource::QuranCom {
                        let rec = self.state.current_reciter().clone();
                        let surah_n = self.state.persisted.last_surah;
                        let surah_ref = self.state.quran.surah_by_number(surah_n).clone();
                        self.active_master_source = if rec.timing_id.is_some() {
                            ActiveMasterSource::Mp3Quran
                        } else {
                            ActiveMasterSource::Generic
                        };
                        self.state.sync_engine.clear();
                        let mut paired = false;
                        if self.active_master_source == ActiveMasterSource::Mp3Quran {
                            if let Some(v) = &self.cached_mp3q_timing {
                                paired = self.state.sync_engine.load_mp3quran_timings(v);
                            }
                        }
                        if !paired {
                            let dur = self.state.duration_secs.max(self.estimate_surah_duration_secs(surah_n));
                            self.state.sync_engine.build_estimated_timings(surah_n, &surah_ref.ayahs, dur);
                        }
                    }
                } else {
                    let urls = self.media.candidate_urls().to_vec();
                    let rid = self.state.persisted.last_reciter_id.clone();
                    let surah = self.state.persisted.last_surah;
                    let data_dir = self.state.data_dir.clone();
                    let tx = self.bg_tx.clone();
                    let load_gen = self.load_generation;
                    if let Some(rt) = self.rt.as_ref() {
                        spawn_resolve_audio_fallback(rt, load_gen, data_dir, rid, surah, urls, tx);
                        self.state.is_buffering = true;
                    } else {
                        self.state.show_toast("تعذر تشغيل التلاوة من الخادم الحالي. جرّب قارئًا آخر.");
                    }
                }
            }
        }

        // Sleep Timer Countdown & Gentle 12s Fade
        if let Some(end) = self.state.sleep_end_at {
            let rem = end.saturating_duration_since(now).as_secs_f32();
            if rem <= 0.0 {
                self.state.sleep_end_at = None;
                self.pause_all_playback();
                self.amb_sfx.mute_all();
                self.media.set_volume(self.state.persisted.volume);
                self.amb_sfx.set_fade_ratio(1.0);
                self.state.show_toast("انتهى مؤقت النوم — تصبح على خير");
            } else if rem < 12.0 {
                let ratio = (rem / 12.0).clamp(0.05, 1.0);
                self.media.set_volume(self.state.persisted.volume * ratio as f64);
                self.amb_sfx.set_fade_ratio(ratio);
            }
        }

        // Prayer Times Refresh (every 30s)
        if self.state.prayer_last_refresh.elapsed().as_secs_f32() >= 30.0 {
            self.state.prayer_last_refresh = Instant::now();
            self.state.prayer_times = compute_prayer_times_now(&self.state.persisted.prayer_city);
        }

        // SMTC Lock Screen Media Update
        let cur_rec = self.state.current_reciter();
        let cur_surah = self.state.quran.surah_by_number(self.state.persisted.last_surah);
        let cover_abs = if self.state.persisted.lock_screen_controls_enabled {
            let prof = get_reciter_profile(cur_rec);
            prof.photo_rel.map(|rel| self.state.assets_root.join(rel).to_string_lossy().into_owned())
        } else {
            None
        };
        self.smtc.update(
            self.state.persisted.lock_screen_controls_enabled,
            self.state.is_playing,
            &cur_surah.name,
            &cur_rec.name,
            cover_abs,
            self.state.position_secs,
            self.state.duration_secs,
        );

        // External Fullscreen Watcher for Dynamic Island
        if let Some(notch) = self.notch.as_mut() {
            if self.last_fs_check.elapsed().as_millis() >= 650 {
                self.last_fs_check = Instant::now();
                self.state.notch_external_fs = is_external_fullscreen(self.main_hwnd, Some(notch.hwnd));
            }
            let should_show = self.state.persisted.notch_enabled
                && !self.state.zen_mode
                && !(self.state.persisted.notch_autohide && self.state.notch_external_fs);
            notch.set_visible(should_show);
        }

        active_anim
    }

    fn render_frame(&mut self, notch_pill_rect: &mut [f32; 5]) -> (bool, bool) {
        let main_minimized = unsafe { IsIconic(self.main_hwnd).as_bool() };
        if !main_minimized {
            self.main_hits = ui::render_main_window(&mut self.gpu, &self.main_target, &mut self.state, 0);
            // Capture slider bounds so drag interactions can interpolate horizontally smoothly
            self.slider_rects.clear();
            for hz in &self.main_hits {
                if matches!(
                    hz.id,
                    HitId::SeekSlider
                        | HitId::VolumeSlider
                        | HitId::AmbientSlider(_)
                        | HitId::SettingsGlassSlider
                        | HitId::SettingsBrightnessSlider
                        | HitId::SettingsFontSlider
                        | HitId::SettingsSyncOffsetSlider
                        | HitId::SettingsSfxVolumeSlider
                        | HitId::Scrollbar(_)
                ) {
                    self.slider_rects.push((hz.id.clone(), hz.x, hz.y, hz.w, hz.h));
                }
            }
            unsafe { let _ = self.main_target.swap_chain.Present(1, DXGI_PRESENT(0)); }
        }

        let mut notch_animated = false;
        if let Some(mut notch) = self.notch.take() {
            let morph_moving = (self.state.notch_morph.value - self.state.notch_morph.target).abs() > 0.001
                || self.state.notch_morph.velocity.abs() > 0.005
                || (self.state.notch_w_spring.value - self.state.notch_w_spring.target).abs() > 0.001
                || self.state.notch_w_spring.velocity.abs() > 0.005
                || (self.state.notch_h_spring.value - self.state.notch_h_spring.target).abs() > 0.001
                || self.state.notch_h_spring.velocity.abs() > 0.005
                || (self.state.notch_page_spring.value - self.state.notch_page_spring.target).abs() > 0.002;
            let play_due = self.state.is_playing
                && !self.state.persisted.low_ram_mode
                && notch.last_render_at.elapsed() >= Duration::from_millis(33);
            let idle_due = notch.last_render_at.elapsed() >= Duration::from_secs(15);
            if notch.visible {
                if notch.dirty || morph_moving || self.state.notch_hover || play_due || idle_due {
                    notch.update_bounds_and_render(&mut self.gpu, self.main_hwnd, &mut self.state, self.main_dpr);
                    notch_animated = morph_moving || play_due || self.state.notch_hover;
                }
                *notch_pill_rect = notch.live_pill_rect;
                self.slider_rects
                    .retain(|(hid, _, _, _, _)| !matches!(hid, HitId::NotchSeekSlider));
                for hz in &notch.hits {
                    if matches!(hz.id, HitId::NotchSeekSlider) {
                        self.slider_rects.push((hz.id.clone(), hz.x, hz.y, hz.w, hz.h));
                    }
                }
            }
            self.notch = Some(notch);
        }
        if main_minimized && notch_animated {
            std::thread::sleep(Duration::from_millis(15));
        }
        (main_minimized, notch_animated)
    }

    fn find_hit<'a>(hits: &'a [HitZone], x: f32, y: f32) -> Option<&'a HitZone> {
        hits.iter()
            .rev()
            .find(|h| x >= h.x && x <= h.x + h.w && y >= h.y && y <= h.y + h.h)
    }

    fn on_mouse_move(&mut self, is_notch: bool, x: f32, y: f32) {
        if is_notch {
            let mut cx = x;
            let mut cursor_id = IDC_ARROW;
            if let Some(n) = self.notch.as_mut() {
                cx = n.client_to_canvas_x(x);
                n.pointer_dip = [cx, y];
                n.dirty = true;
                self.state.notch_hover = true;
                self.state.notch_leave_at = None;
                if !self.state.notch_expanded && Instant::now() >= n.collapse_cooldown_until {
                    self.state.notch_hover_enter_at.get_or_insert_with(Instant::now);
                }
                if Self::find_hit(&n.hits, cx, y).is_some_and(|h| h.is_pointer) {
                    cursor_id = IDC_HAND;
                }
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: n.hwnd,
                    dwHoverTime: 0,
                };
                unsafe { let _ = TrackMouseEvent(&mut tme); }
            }
            unsafe {
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    SetCursor(Some(cur));
                }
            }
            if let Some(drag) = self.state.dragging_slider.clone() {
                self.apply_slider_drag(drag, cx, y);
            }
            return;
        }

        self.state.pointer_dip = [x, y];
        if self.state.zen_mode {
            self.state.zen_hud_until = Instant::now() + Duration::from_millis(3200);
            self.state.interaction_wake_until = self.state.zen_hud_until;
        }
        if !self.state.persisted.low_ram_mode {
            self.state.interaction_wake_until = Instant::now() + Duration::from_millis(950);
            let dx = x - self.state.last_ripple_emit_pos[0];
            let dy = y - self.state.last_ripple_emit_pos[1];
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= 20.0 && self.state.last_ripple_emit_at.elapsed().as_millis() >= 30 {
                let strength = (dist / 52.0).clamp(0.48, 1.08);
                self.state.emit_water_ripple(x, y, strength);
                self.state.last_ripple_emit_pos = [x, y];
                self.state.last_ripple_emit_at = Instant::now();
            }
        }
        let mut tme = TRACKMOUSEEVENT {
            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: self.main_hwnd,
            dwHoverTime: 0,
        };
        unsafe { let _ = TrackMouseEvent(&mut tme); }

        if let Some(drag) = self.state.dragging_slider.clone() {
            self.apply_slider_drag(drag, x, y);
            return;
        }

        if let Some(hit) = Self::find_hit(&self.main_hits, x, y).cloned() {
            let cursor_id = if hit.is_pointer { IDC_HAND } else { IDC_ARROW };
            unsafe {
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    SetCursor(Some(cur));
                }
            }
            self.state.hover_tooltip = hit.tooltip.map(|t| (t, [x, y]));
        } else {
            unsafe {
                if let Ok(cur) = LoadCursorW(None, IDC_ARROW) {
                    SetCursor(Some(cur));
                }
            }
            self.state.hover_tooltip = None;
        }
    }

    fn apply_slider_drag(&mut self, id: HitId, x: f32, y: f32) {
        let Some(&(_, sx, sy, sw, sh)) = self.slider_rects.iter().find(|(hid, _, _, _, _)| hid == &id) else {
            return;
        };
        let norm = if matches!(id, HitId::VolumeSlider) {
            (1.0 - ((y - sy) / sh.max(1.0))).clamp(0.0, 1.0)
        } else {
            ((x - sx) / sw.max(1.0)).clamp(0.0, 1.0)
        };
        match id {
            HitId::SeekSlider | HitId::NotchSeekSlider => {
                if !self.media.is_radio_active() {
                    let dur = self.state.duration_secs.max(1.0);
                    let target = (norm as f64 * dur).clamp(0.0, dur);
                    let actual_d = if self.state.has_exact_duration { Some(self.state.duration_secs) } else { None };
                    self.state.position_secs = target;
                    self.state.persisted.last_position_secs = target;
                    self.state.active_sync = self.state.sync_engine.evaluate_scaled(
                        self.state.persisted.last_surah,
                        target,
                        self.state.persisted.sync_offset_ms,
                        actual_d,
                    );
                    self.state.mark_dirty();
                    if let Some(n) = self.notch.as_mut() {
                        n.dirty = true;
                    }
                    if self.last_drag_seek_at.elapsed().as_millis() >= 200 {
                        self.media.seek_secs(target);
                        self.last_drag_seek_at = Instant::now();
                    }
                }
            }
            HitId::VolumeSlider => {
                self.state.muted = norm <= 0.01;
                self.state.persisted.volume = norm as f64;
                if norm > 0.05 {
                    self.state.last_unmuted_vol = norm as f64;
                }
                self.media.set_volume(norm as f64);
                self.state.mark_dirty();
            }
            HitId::AmbientSlider(idx) => {
                if let Some(tr) = AMBIENT_TRACKS.get(idx) {
                    self.amb_sfx.set_level(tr.id, norm);
                    self.state.persisted.custom_positions.insert(format!("amb_{}", tr.id), [norm as f64, 0.0]);
                    self.state.mark_dirty();
                }
            }
            HitId::SettingsGlassSlider => {
                self.state.persisted.glass_intensity = norm as f64;
                self.state.mark_dirty();
            }
            HitId::SettingsBrightnessSlider => {
                self.state.persisted.bg_brightness = 0.4 + norm as f64 * 0.75;
                self.state.mark_dirty();
            }
            HitId::SettingsFontSlider => {
                self.state.persisted.font_scale = 0.75 + norm as f64 * 0.90;
                self.state.mark_dirty();
            }
            HitId::SettingsSyncOffsetSlider => {
                self.state.persisted.sync_offset_ms = ((norm - 0.5) * 3000.0).round() as i32;
                self.state.mark_dirty();
            }
            HitId::SettingsSfxVolumeSlider => {
                self.state.persisted.sfx_volume = norm as f64;
                self.amb_sfx.sfx_volume = norm;
                self.state.mark_dirty();
            }
            HitId::Scrollbar(area) => {
                let max_scroll = match area {
                    crate::ui::state_ui::ScrollArea::Sidebar => self.state.sidebar_max_scroll,
                    crate::ui::state_ui::ScrollArea::Khatma => self.state.khatma_max_scroll,
                    crate::ui::state_ui::ScrollArea::Reciters => self.state.reciters_max_scroll,
                    crate::ui::state_ui::ScrollArea::Help => self.state.help_max_scroll,
                    crate::ui::state_ui::ScrollArea::Reader => self.state.reader_max_scroll,
                    crate::ui::state_ui::ScrollArea::Settings => self.state.settings_max_scroll,
                    crate::ui::state_ui::ScrollArea::Adhkar => self.state.adhkar_max_scroll,
                    crate::ui::state_ui::ScrollArea::SurahPicker => self.state.surah_picker_max_scroll,
                    crate::ui::state_ui::ScrollArea::Downloads => self.state.dl_max_scroll,
                    crate::ui::state_ui::ScrollArea::ReciterStyles => self.state.reciter_styles_max_scroll,
                    crate::ui::state_ui::ScrollArea::Tafsir => self.state.tafsir_max_scroll,
                    crate::ui::state_ui::ScrollArea::Playlists => self.state.playlist_max_scroll,
                };
                if max_scroll > 0.0 {
                    let ratio = (sh / (sh + max_scroll)).clamp(0.12, 0.86);
                    let th = (sh * ratio).max(28.0).min(sh);
                    let travel = (sh - th).max(1.0);
                    let frac = ((y - sy - th * 0.5) / travel).clamp(0.0, 1.0);
                    let target = frac * max_scroll;
                    match area {
                        crate::ui::state_ui::ScrollArea::Sidebar => self.state.sidebar_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Khatma => self.state.khatma_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Reciters => self.state.reciters_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Help => self.state.help_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Reader => {
                            self.state.reader_scroll_y = target;
                            if self.state.is_playing {
                                self.state.reader_detached = true;
                            }
                        }
                        crate::ui::state_ui::ScrollArea::Settings => self.state.settings_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Adhkar => self.state.adhkar_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::SurahPicker => self.state.surah_picker_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Downloads => self.state.dl_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::ReciterStyles => self.state.reciter_styles_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Tafsir => self.state.tafsir_scroll_y = target,
                        crate::ui::state_ui::ScrollArea::Playlists => self.state.playlist_scroll_y = target,
                    }
                }
            }
            _ => {}
        }
    }

    fn on_mouse_down(&mut self, is_notch: bool, x: f32, y: f32) {
        let eval_x = if is_notch {
            self.notch.as_ref().map(|n| n.client_to_canvas_x(x)).unwrap_or(x)
        } else {
            x
        };
        if !is_notch && !self.state.persisted.low_ram_mode {
            self.state.emit_water_ripple(eval_x, y, 1.35);
        }
        let hit_opt = if is_notch {
            self.notch.as_ref().and_then(|n| Self::find_hit(&n.hits, eval_x, y).cloned())
        } else {
            Self::find_hit(&self.main_hits, eval_x, y).cloned()
        };
        let Some(hit) = hit_opt else {
            self.state.text_focus = TextFocus::None;
            if !is_notch && self.state.active_popover != DockPopover::None {
                self.state.active_popover = DockPopover::None;
            }
            return;
        };

        if is_notch {
            if let Some(n) = self.notch.as_mut() {
                n.trigger_press_impulse(&hit.id, self.state.persisted.low_ram_mode);
            }
        } else {
            self.state.trigger_press_impulse(&hit.id);
        }

        if matches!(
            hit.id,
            HitId::SeekSlider
                | HitId::NotchSeekSlider
                | HitId::VolumeSlider
                | HitId::AmbientSlider(_)
                | HitId::SettingsGlassSlider
                | HitId::SettingsBrightnessSlider
                | HitId::SettingsFontSlider
                | HitId::SettingsSyncOffsetSlider
                | HitId::SettingsSfxVolumeSlider
                | HitId::Scrollbar(_)
        ) {
            if matches!(hit.id, HitId::NotchSeekSlider) {
                if let Some(n) = self.notch.as_ref() {
                    unsafe { SetCapture(n.hwnd); }
                }
            } else {
                unsafe { SetCapture(self.main_hwnd); }
            }
            self.state.dragging_slider = Some(hit.id.clone());
            self.apply_slider_drag(hit.id, eval_x, y);
            return;
        }

        if !matches!(hit.id, HitId::FocusInput(_)) {
            self.state.text_focus = TextFocus::None;
        }
        self.handle_action(hit.id, eval_x, y);
    }

    fn on_right_mouse_down(&mut self, is_notch: bool, x: f32, y: f32) {
        if self.media.is_radio_active() {
            return;
        }
        let eval_x = if is_notch {
            self.notch.as_ref().map(|n| n.client_to_canvas_x(x)).unwrap_or(x)
        } else {
            x
        };
        let target_id = if is_notch { HitId::NotchSeekSlider } else { HitId::SeekSlider };
        let Some(&(_, sx, sy, sw, sh)) = self
            .slider_rects
            .iter()
            .find(|(hid, _, _, _, _)| hid == &target_id)
        else {
            return;
        };
        if eval_x < sx - 8.0 || eval_x > sx + sw + 8.0 || y < sy - 6.0 || y > sy + sh + 6.0 {
            return;
        }
        let dur = self.state.duration_secs.max(1.0);
        let clicked_secs = (((eval_x - sx) / sw.max(1.0)).clamp(0.0, 1.0) as f64) * dur;
        match self.state.ab_loop {
            None => {
                self.state.ab_loop = Some((clicked_secs, None));
                self.state.show_toast("تكرار مقطع: تم تحديد البداية (أ) — اضغط كليك يمين لتحديد النهاية (ب)");
            }
            Some((a_s, None)) => {
                let (lo, hi) = if clicked_secs >= a_s + 1.0 {
                    (a_s, clicked_secs)
                } else if a_s >= clicked_secs + 1.0 {
                    (clicked_secs, a_s)
                } else {
                    (a_s, (a_s + 5.0).min(dur.max(5.0)))
                };
                self.state.ab_loop = Some((lo, Some(hi)));
                self.seek_to(lo);
                self.state.show_toast("تم تفعيل تكرار المقطع (أ–ب) — كليك يمين لإلغائه");
            }
            Some((_, Some(_))) => {
                self.state.ab_loop = None;
                self.state.show_toast("تم إلغاء تكرار المقطع (أ–ب)");
            }
        }
        if let Some(n) = self.notch.as_mut() {
            n.dirty = true;
        }
    }

    fn start_surah_download(&mut self, s: u16) {
        let rec = self.state.current_reciter().clone();
        let fallback_urls = build_surah_urls(&rec, s);
        let ayahs_count = self.state.quran.surah_by_number(s).ayahs.len();
        let rt = self.rt.as_ref().expect("tokio runtime active");
        self.state.downloads.spawn_download_resolved(
            rt,
            self.state.data_dir.clone(),
            self.state.persisted.custom_download_dir.clone(),
            rec.id,
            rec.quran_com_id,
            rec.timing_id,
            s,
            ayahs_count,
            fallback_urls,
            self.bg_tx.clone(),
        );
    }

    fn handle_action(&mut self, id: HitId, x: f32, y: f32) {
        let playing = self.state.is_playing;
        match id {
            HitId::None | HitId::WindowBg => {}
            HitId::FocusInput(tf) => {
                self.state.text_focus = tf;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::SwitchView(v) => {
                self.state.view = v;
                if self.state.active_modal == ActiveModal::Settings || self.state.active_modal == ActiveModal::HelpGuide {
                    self.state.active_modal = ActiveModal::None;
                }
                self.state.active_popover = DockPopover::None;
                if v == AppView::Reader {
                    self.state.reader_active_surah = self.state.persisted.last_surah;
                    self.state.reader_scroll_y = 0.0;
                    self.state.pending_reader_scroll_ayah = None;
                    self.state.reader_detached = false;
                } else if v == AppView::Mushaf3D {
                    self.state.mushaf3d_page = crate::ui::mushaf3d_view::first_page_for_surah(
                        &self.state.quran,
                        self.state.persisted.last_surah,
                    );
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::ToggleSidebar => {
                self.state.sidebar_open = !self.state.sidebar_open;
                self.state.sidebar_anim.target = if self.state.sidebar_open { 1.0 } else { 0.0 };
                if self.state.sidebar_open && self.state.active_modal == ActiveModal::Settings {
                    self.state.active_modal = ActiveModal::None;
                }
                self.amb_sfx.play_sfx(if self.state.sidebar_open { SfxKind::Open } else { SfxKind::Close }, playing);
            }
            HitId::OpenSettings => {
                let closing = self.state.active_modal == ActiveModal::Settings;
                self.state.active_modal = if closing { ActiveModal::None } else { ActiveModal::Settings };
                if !closing {
                    self.state.sidebar_open = false;
                    self.state.sidebar_anim.target = 0.0;
                }
                self.state.active_popover = DockPopover::None;
                self.amb_sfx.play_sfx(if closing { SfxKind::Close } else { SfxKind::Open }, playing);
            }
            HitId::OpenRecitersModal => {
                self.state.active_modal = ActiveModal::Reciters;
                self.state.active_popover = DockPopover::None;
                self.amb_sfx.play_sfx(SfxKind::Open, playing);
            }
            HitId::CloseModal => {
                self.state.active_modal = ActiveModal::None;
                self.amb_sfx.play_sfx(SfxKind::Close, playing);
            }
            HitId::ToggleZenMode => {
                self.toggle_fullscreen_zen();
            }
            HitId::PinSurah(snum) => {
                self.select_surah(snum, true);
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::SidebarTabBtn(tab) => {
                self.state.sidebar_tab = tab;
                self.state.sidebar_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::SidebarSurah(snum, _) | HitId::DockSurahPick(snum) | HitId::SelectPlaylistSurah(snum) => {
                self.select_surah(snum, true);
                self.state.active_popover = DockPopover::None;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::ToggleFavSurah(target_s) => {
                self.state.toggle_fav_surah(target_s);
                self.amb_sfx.play_sfx(SfxKind::Complete, playing);
            }
            HitId::ReaderToggleFav => {
                let target_s = self.state.reader_active_surah;
                self.state.toggle_fav_surah(target_s);
                self.amb_sfx.play_sfx(SfxKind::Complete, playing);
            }
            HitId::SelectPlaylist(idx) => {
                if let Some(pl) = self.state.persisted.playlists.get(idx) {
                    if let Some(&first) = pl.surahs.first() {
                        self.select_surah(first, true);
                    }
                }
            }
            HitId::CoverflowPrev => {
                if self.state.coverflow_index > 0 {
                    let prev = self.state.coverflow_index - 1;
                    self.state.set_coverflow_target(prev);
                    self.amb_sfx.play_sfx(SfxKind::Card, playing);
                }
            }
            HitId::CoverflowNext => {
                if self.state.coverflow_index + 1 < self.state.coverflow_list.len() {
                    let next = self.state.coverflow_index + 1;
                    self.state.set_coverflow_target(next);
                    self.amb_sfx.play_sfx(SfxKind::Card, playing);
                }
            }
            HitId::CoverflowDot(idx) => {
                self.state.set_coverflow_target(idx);
                self.amb_sfx.play_sfx(SfxKind::Card, playing);
            }
            HitId::CoverflowCard(idx) => {
                if let Some(r) = self.state.coverflow_list.get(idx).cloned() {
                    if self.state.coverflow_index != idx {
                        self.state.set_coverflow_target(idx);
                    }
                    self.select_reciter(&r.id, true);
                    self.amb_sfx.play_sfx(SfxKind::Card, playing);
                }
            }
            HitId::FridayListen => self.select_surah(18, true),
            HitId::FridayRead => {
                self.state.reader_active_surah = 18;
                self.state.reader_scroll_y = 0.0;
                self.state.pending_reader_scroll_ayah = None;
                self.state.view = AppView::Reader;
            }
            HitId::ReaderAddToPlaylist => {
                self.state.playlist_scroll_y = 0.0;
                self.state.active_modal = ActiveModal::Playlist;
                self.amb_sfx.play_sfx(SfxKind::Open, playing);
            }
            HitId::ReaderToggleMode => {
                self.state.reader_verse_by_verse = !self.state.reader_verse_by_verse;
                self.state.reader_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::ReaderFontDec => {
                self.state.persisted.font_scale = (self.state.persisted.font_scale - 0.08).clamp(0.75, 1.65);
                self.state.mark_dirty();
            }
            HitId::ReaderFontInc => {
                self.state.persisted.font_scale = (self.state.persisted.font_scale + 0.08).clamp(0.75, 1.65);
                self.state.mark_dirty();
            }
            HitId::ReaderPrevSurah => {
                if self.state.reader_active_surah > 1 {
                    self.state.reader_active_surah -= 1;
                    self.state.reader_scroll_y = 0.0;
                    self.state.pending_reader_scroll_ayah = None;
                }
            }
            HitId::ReaderNextSurah => {
                if self.state.reader_active_surah < 114 {
                    self.state.reader_active_surah += 1;
                    self.state.reader_scroll_y = 0.0;
                    self.state.pending_reader_scroll_ayah = None;
                }
            }
            HitId::ReaderReturnToReciter => {
                self.state.reader_active_surah = self.state.persisted.last_surah;
                self.state.reader_detached = false;
                self.state.reader_scroll_y = 0.0;
                self.state.pending_reader_scroll_ayah = None;
            }
            HitId::ReaderTextCanvas => {
                if let Some(&(_, _, _, _, ay)) = self
                    .state
                    .reader_click_ayahs
                    .iter()
                    .find(|&&(ax, ay, aw, ah, _)| x >= ax && x <= ax + aw && y >= ay && y <= ay + ah)
                {
                    self.state.tafsir_surah = self.state.reader_active_surah;
                    self.state.tafsir_ayah = ay;
                    self.state.tafsir_scroll_y = 0.0;
                    self.state.active_modal = ActiveModal::Tafsir;
                    if !self.state.tafsir_cache.contains_key(&self.state.tafsir_surah) {
                        self.state.tafsir_failed_surahs.remove(&self.state.tafsir_surah);
                        spawn_tafsir_fetch(self.rt(), self.state.data_dir.clone(), self.state.tafsir_surah, self.bg_tx.clone());
                    }
                    self.amb_sfx.play_sfx(SfxKind::Open, playing);
                }
            }
            HitId::TogglePopover(p) => {
                self.state.active_popover = if self.state.active_popover == p { DockPopover::None } else { p };
                if self.state.active_popover == DockPopover::ReciterStyles {
                    self.state.reciter_styles_scroll_y = 0.0;
                }
                self.amb_sfx.play_sfx(if self.state.active_popover == DockPopover::None { SfxKind::Close } else { SfxKind::Open }, playing);
            }
            HitId::ClosePopover => {
                self.state.active_popover = DockPopover::None;
                self.amb_sfx.play_sfx(SfxKind::Close, playing);
            }
            HitId::DockVariantPick(rid) => {
                self.select_reciter(&rid, true);
                self.state.active_popover = DockPopover::None;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::ReciterPick(rid) => {
                self.select_reciter(&rid, true);
                self.state.active_modal = ActiveModal::None;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::AmbientMuteAll | HitId::NotchAmbMuteAll => {
                self.amb_sfx.mute_all();
                for tr in AMBIENT_TRACKS {
                    self.state.persisted.custom_positions.remove(&format!("amb_{}", tr.id));
                }
                self.state.mark_dirty();
            }
            HitId::SleepPreset(mins) => {
                if mins == 0 {
                    self.state.sleep_end_at = None;
                    self.state.sleep_stop_end_of_surah = false;
                    self.media.set_volume(self.state.persisted.volume);
                    self.amb_sfx.set_fade_ratio(1.0);
                    self.state.show_toast("تم إلغاء مؤقت النوم");
                } else if mins == 999 {
                    self.state.sleep_end_at = None;
                    self.state.sleep_stop_end_of_surah = true;
                    self.state.show_toast("سيتوقف الصوت عند نهاية السورة الحالية");
                } else {
                    self.state.sleep_stop_end_of_surah = false;
                    self.state.sleep_total_secs = mins as f32 * 60.0;
                    self.state.sleep_end_at = Some(Instant::now() + Duration::from_secs(mins as u64 * 60));
                    self.state.show_toast(format!("مؤقت النوم: {} دقيقة", to_arabic_digits(&mins.to_string())));
                }
                self.state.active_popover = DockPopover::None;
            }
            HitId::DownloadStart(s) => {
                self.start_surah_download(s);
            }
            HitId::HifzDownloadSurah => {
                let s = self.state.hifz.surah;
                self.start_surah_download(s);
            }
            HitId::DownloadPause(snum) => {
                self.state.downloads.pause(&self.state.persisted.last_reciter_id, snum);
            }
            HitId::DownloadCancel(snum) => {
                self.state.downloads.cancel(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref(), &self.state.persisted.last_reciter_id, snum);
            }
            HitId::DownloadDelete(snum) => {
                DownloadManager::delete_cached(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref(), &self.state.persisted.last_reciter_id, snum);
                self.state.cached_surahs.remove(&snum);
            }
            HitId::DownloadOpenFolder | HitId::SettingsOpenDownloadDir => {
                let (root, _) = resolve_audio_root(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref());
                open_folder_in_explorer(&root);
            }
            HitId::DownloadPickFolder | HitId::SettingsPickDownloadDir => {
                if let Some(chosen) = pick_folder_dialog(self.main_hwnd, "اختر مجلد حفظ التلاوات الأوفلاين (أُنس)") {
                    let (old_root, _) = resolve_audio_root(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref());
                    migrate_audio_folder(&old_root, &chosen);
                    self.state.persisted.custom_download_dir = Some(chosen.to_string_lossy().into_owned());
                    self.state.cached_surahs = DownloadManager::list_cached_surahs(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref(), &self.state.persisted.last_reciter_id);
                    self.state.mark_dirty();
                    self.state.show_toast("تم تحديث مجلد التحميلات ✓");
                }
            }
            HitId::SettingsResetDownloadDir => {
                let (old_root, _) = resolve_audio_root(&self.state.data_dir, self.state.persisted.custom_download_dir.as_deref());
                let def = self.state.data_dir.join("audio_cache");
                let _ = std::fs::create_dir_all(&def);
                migrate_audio_folder(&old_root, &def);
                self.state.persisted.custom_download_dir = None;
                self.state.cached_surahs = DownloadManager::list_cached_surahs(&self.state.data_dir, None, &self.state.persisted.last_reciter_id);
                self.state.mark_dirty();
                self.state.show_toast("تمت استعادة المجلد الافتراضي للتحميلات");
            }
            HitId::RepeatCycle => {
                self.state.persisted.repeat_mode = match self.state.persisted.repeat_mode.as_str() {
                    "auto_next" => "repeat_one".into(),
                    "repeat_one" => "stop_end".into(),
                    _ => "auto_next".into(),
                };
                let toast = match self.state.persisted.repeat_mode.as_str() {
                    "repeat_one" => "وضع التشغيل: تكرار السورة الحالية (١)",
                    "stop_end" => "وضع التشغيل: التوقف عند نهاية السورة",
                    _ => "وضع التشغيل: الانتقال التلقائي للسورة التالية",
                };
                self.state.show_toast(toast);
                self.state.mark_dirty();
                if let Some(n) = self.notch.as_mut() {
                    n.dirty = true;
                }
                self.amb_sfx.play_sfx(SfxKind::ToggleOn, playing);
            }
            HitId::PrevSurah => self.step_surah(-1),
            HitId::NextSurah => self.step_surah(1),
            HitId::SeekBack10 => self.seek_to(self.state.position_secs - 10.0),
            HitId::SeekFwd10 => self.seek_to(self.state.position_secs + 10.0),
            HitId::PlayPause => self.toggle_play_pause(),
            HitId::ToggleRadio | HitId::NotchRadio => {
                if self.media.is_radio_active() {
                    self.media.stop_radio();
                    self.state.radio_active = false;
                    self.state.radio_buffering = false;
                } else {
                    self.media.start_radio();
                    self.state.radio_active = true;
                    self.state.radio_buffering = true;
                }
            }
            HitId::CycleSpeed => {
                let next = match (self.state.persisted.speed * 100.0).round() as i32 {
                    100 => 1.25,
                    125 => 1.5,
                    150 => 0.75,
                    _ => 1.0,
                };
                self.state.persisted.speed = next;
                self.media.set_speed(next);
                self.state.mark_dirty();
            }
            HitId::ToggleMute => {
                self.state.muted = !self.state.muted;
                if self.state.muted {
                    self.state.last_unmuted_vol = self.state.persisted.volume.max(0.15);
                    self.media.set_volume(0.0);
                } else {
                    self.state.persisted.volume = self.state.last_unmuted_vol;
                    self.media.set_volume(self.state.persisted.volume);
                }
            }
            HitId::KhatmaDaysPreset(d) => self.state.khatma_selected_days = d,
            HitId::KhatmaModeToggle => self.state.khatma_mode_read = !self.state.khatma_mode_read,
            HitId::KhatmaCreateOrReset => {
                let days = self.state.khatma_selected_days;
                self.state.create_khatma_plan(days);
                self.state.show_toast("تم إنشاء خطة الختمة اليومية ✓");
            }
            HitId::KhatmaToggleDayDone(d) => {
                if self.state.persisted.khatma.is_none() {
                    let days = self.state.khatma_selected_days;
                    self.state.create_khatma_plan(days);
                }
                if let Some(k) = self.state.persisted.khatma.as_mut() {
                    if let Some(pos) = k.done_days.iter().position(|&x| x == d) {
                        k.done_days.remove(pos);
                    } else {
                        k.done_days.push(d);
                        let today = crate::data::khatma::today_epoch_day();
                        let goal = self.state.persisted.daily_wird_goal_ayahs;
                        let (ns, nld, nt, ntd) = crate::data::adhkar::update_daily_streak_and_wird(
                            today,
                            self.state.persisted.daily_streak_count,
                            self.state.persisted.daily_streak_last_day,
                            self.state.persisted.daily_ayahs_read_today,
                            self.state.persisted.daily_ayahs_date,
                            goal.max(10),
                            goal,
                        );
                        self.state.persisted.daily_streak_count = ns;
                        self.state.persisted.daily_streak_last_day = nld;
                        self.state.persisted.daily_ayahs_read_today = nt;
                        self.state.persisted.daily_ayahs_date = ntd;
                    }
                    self.state.mark_dirty();
                }
            }
            HitId::KhatmaStartWird(snum, ayah) => {
                self.state.reader_scroll_y = 0.0;
                if self.state.khatma_mode_read {
                    self.state.reader_active_surah = snum;
                    self.state.pending_reader_scroll_ayah = Some(ayah.max(1));
                    self.state.view = AppView::Reader;
                } else if self.state.persisted.last_surah == snum {
                    self.state.pending_khatma_seek_ayah = None;
                    let timings = self.state.sync_engine.to_ayah_timings();
                    if let Some(t) = timings.into_iter().find(|t| t.ayah == ayah) {
                        self.seek_to(t.start_time / 1000.0);
                        self.play_recitation();
                    } else {
                        if self.state.sync_engine.kind == crate::audio::sync::SyncKind::None {
                            self.state.pending_khatma_seek_ayah = Some(ayah);
                        }
                        self.play_recitation();
                    }
                } else {
                    self.select_surah(snum, false);
                    let rec = self.state.current_reciter();
                    if rec.quran_com_id.is_none() && rec.timing_id.is_none() {
                        self.state.pending_khatma_seek_ayah = None;
                        let timings = self.state.sync_engine.to_ayah_timings();
                        if let Some(t) = timings.into_iter().find(|t| t.ayah == ayah) {
                            self.seek_to(t.start_time / 1000.0);
                        }
                        self.play_recitation();
                    } else {
                        self.state.pending_khatma_seek_ayah = Some(ayah);
                    }
                }
            }
            HitId::HifzSurahStep(delta) => {
                let s = ((self.state.hifz.surah as i16 + delta - 1).rem_euclid(114) + 1) as u16;
                self.state.hifz.surah = s;
                let max_a = self.state.quran.surah_by_number(s).ayahs.len() as u16;
                self.state.hifz.from_ayah = 1;
                self.state.hifz.to_ayah = max_a.min(7);
                self.state.hifz_from_text = "1".into();
                self.state.hifz_to_text = max_a.min(7).to_string();
            }
            HitId::HifzRepeatCycle => {
                self.state.hifz.ayah_repeat = match self.state.hifz.ayah_repeat { 1 => 3, 3 => 5, 5 => 7, 7 => 10, _ => 1 };
            }
            HitId::HifzPauseCycle => {
                self.state.hifz.pause_seconds = match self.state.hifz.pause_seconds { 0 => 2, 2 => 4, _ => 0 };
            }
            HitId::HifzStart => {
                let from_a = parse_arabic_or_ascii_u16(&self.state.hifz_from_text).unwrap_or(1).max(1);
                let to_a = parse_arabic_or_ascii_u16(&self.state.hifz_to_text).unwrap_or(7).max(from_a);
                let s = self.state.hifz.surah;
                let rep = self.state.hifz.ayah_repeat;
                let pause = self.state.hifz.pause_seconds;
                self.state.hifz.configure(s, from_a, to_a, rep, pause);
                let need_surah_switch = self.state.persisted.last_surah != s;
                if need_surah_switch {
                    self.select_surah(s, false);
                }
                let rec = self.state.current_reciter();
                if need_surah_switch && (rec.quran_com_id.is_some() || rec.timing_id.is_some()) {
                    self.state.pending_hifz_start = true;
                } else {
                    self.state.pending_hifz_start = false;
                    let timings = self.state.sync_engine.to_ayah_timings();
                    if let Some(seek_ms) = self.state.hifz.start(timings) {
                        self.seek_to(seek_ms / 1000.0);
                        self.play_recitation();
                    } else {
                        self.state.show_toast("هذا القارئ لا يدعم توقيت الآيات لهذه السورة بعد — تم تشغيل السورة");
                        self.play_recitation();
                    }
                }
            }
            HitId::HifzStop => {
                self.state.pending_hifz_start = false;
                self.state.hifz.stop();
            }
            HitId::HifzToggleHide => {
                self.state.hifz.cycle_hide_mode();
            }
            HitId::HifzHideRatioCycle => {
                self.state.hifz.cycle_hide_ratio();
            }
            HitId::HifzRecordToggle => {
                if self.hifz_recorder.is_recording {
                    match self.hifz_recorder.stop() {
                        Ok(Some(_)) => {
                            self.state.hifz_recording = false;
                            self.state.hifz_has_recording = true;
                            self.state.show_toast("تم حفظ تسجيلك للمقارنة ✓");
                        }
                        Ok(None) => {
                            self.state.hifz_recording = false;
                        }
                        Err(e) => {
                            self.state.hifz_recording = false;
                            self.state.show_toast(e);
                        }
                    }
                } else {
                    self.pause_all_playback();
                    let ay = if self.state.hifz.active {
                        self.state.hifz.current_ayah
                    } else {
                        parse_arabic_or_ascii_u16(&self.state.hifz_from_text).unwrap_or(self.state.hifz.from_ayah).max(1)
                    };
                    let path = crate::audio::recorder::recording_path(&self.state.data_dir, self.state.hifz.surah, ay);
                    match self.hifz_recorder.start(path) {
                        Ok(()) => {
                            self.state.hifz_recording = true;
                            self.state.hifz_playing_rec = false;
                            self.state.show_toast("بدأ التسجيل — اتلُ الآية ثم اضغط إيقاف");
                        }
                        Err(e) => {
                            self.state.hifz_recording = false;
                            self.state.show_toast(e);
                        }
                    }
                }
            }
            HitId::HifzPlayRecording => {
                if self.hifz_recorder.is_playing_back {
                    self.hifz_recorder.stop_playback();
                    self.state.hifz_playing_rec = false;
                } else {
                    self.pause_all_playback();
                    let ay = if self.state.hifz.active {
                        self.state.hifz.current_ayah
                    } else {
                        parse_arabic_or_ascii_u16(&self.state.hifz_from_text).unwrap_or(self.state.hifz.from_ayah).max(1)
                    };
                    let path = crate::audio::recorder::recording_path(&self.state.data_dir, self.state.hifz.surah, ay);
                    match self.hifz_recorder.play_recording(&path) {
                        Ok(()) => {
                            self.state.hifz_playing_rec = true;
                            self.state.show_toast("جاري تشغيل تسجيلك للمقارنة");
                        }
                        Err(e) => {
                            self.state.hifz_playing_rec = false;
                            self.state.show_toast(e);
                        }
                    }
                }
            }
            HitId::AdhkarCategory(cat) => {
                self.state.adhkar_category = cat;
                self.state.adhkar_scroll_y = 0.0;
            }
            HitId::AdhkarTap(id) => {
                let target = crate::data::adhkar::ADHKAR_LIST
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| d.target_count)
                    .unwrap_or(1);
                let entry = self.state.adhkar_counts.entry(id).or_insert(0);
                if *entry < target {
                    *entry += 1;
                    if *entry == target {
                        self.amb_sfx.play_sfx(SfxKind::Complete, playing);
                        let today = crate::data::khatma::today_epoch_day();
                        let goal = self.state.persisted.daily_wird_goal_ayahs;
                        let (ns, nld, nt, ntd) = crate::data::adhkar::update_daily_streak_and_wird(
                            today,
                            self.state.persisted.daily_streak_count,
                            self.state.persisted.daily_streak_last_day,
                            self.state.persisted.daily_ayahs_read_today,
                            self.state.persisted.daily_ayahs_date,
                            1,
                            goal,
                        );
                        self.state.persisted.daily_streak_count = ns;
                        self.state.persisted.daily_streak_last_day = nld;
                        self.state.persisted.daily_ayahs_read_today = nt;
                        self.state.persisted.daily_ayahs_date = ntd;
                        self.state.mark_dirty();
                    } else {
                        self.amb_sfx.play_sfx(SfxKind::Tap, playing);
                    }
                }
            }
            HitId::AdhkarResetCategory => {
                let cat = self.state.adhkar_category;
                for item in crate::data::adhkar::items_for_category(cat) {
                    self.state.adhkar_counts.remove(item.id);
                }
                self.state.show_toast("تم تصفير عدّاد القسم");
            }
            HitId::WirdGoalCycle => {
                self.state.persisted.daily_wird_goal_ayahs = match self.state.persisted.daily_wird_goal_ayahs {
                    10 => 20,
                    20 => 40,
                    40 => 100,
                    _ => 10,
                };
                self.state.mark_dirty();
            }
            HitId::HifzMarkMemorized => {
                let s = self.state.hifz.surah;
                let from_a = parse_arabic_or_ascii_u16(&self.state.hifz_from_text).unwrap_or(1).max(1);
                let to_a = parse_arabic_or_ascii_u16(&self.state.hifz_to_text).unwrap_or(7).max(from_a);
                self.state.persisted.hifz_memorized.entry(s).or_default().push([from_a, to_a]);
                self.state.mark_dirty();
                self.amb_sfx.play_sfx(SfxKind::Complete, playing);
                self.state.show_toast("تم تسجيل المقطع في سجل المحفوظات ✓");
            }
            HitId::HifzSpeed(sp) => {
                let spd = sp as f64 / 100.0;
                self.state.persisted.speed = spd;
                self.media.set_speed(spd);
                self.state.mark_dirty();
            }
            HitId::PrayerCityStep(delta) => {
                let cur_idx = PRAYER_CITIES.iter().position(|c| c.id == self.state.persisted.prayer_city).unwrap_or(0) as i16;
                let next_idx = (cur_idx + delta).rem_euclid(PRAYER_CITIES.len() as i16) as usize;
                self.state.persisted.prayer_city = PRAYER_CITIES[next_idx].id.into();
                self.state.prayer_times = compute_prayer_times_now(&self.state.persisted.prayer_city);
                self.state.prayer_selected_idx = self.state.prayer_times.next_index;
                self.state.mark_dirty();
            }
            HitId::PrayerCitySelect(idx) => {
                if let Some(c) = PRAYER_CITIES.get(idx) {
                    self.state.persisted.prayer_city = c.id.into();
                    self.state.prayer_times = compute_prayer_times_now(c.id);
                    self.state.mark_dirty();
                }
            }
            HitId::PrayerNode(idx) => self.state.prayer_selected_idx = idx.min(5),
            HitId::ReciterTypeFilter(idx) => {
                let keys = ["all", "murattal", "mujawwad", "muallim", "taraweeh", "special", "word_sync", "sync", "fav"];
                self.state.reciter_type_filter = keys.get(idx).copied().unwrap_or("all");
                self.state.reciters_scroll_y = 0.0;
            }
            HitId::ReciterRiwayaCycle => {
                let rws = [
                    "all", "حفص عن عاصم", "ورش عن نافع", "قالون عن نافع", "الدوري عن أبي عمرو",
                    "السوسي عن أبي عمرو", "شعبة عن عاصم", "خلف عن حمزة",
                ];
                let pos = rws.iter().position(|&x| x == self.state.reciter_riwaya_filter).unwrap_or(0);
                self.state.reciter_riwaya_filter = rws[(pos + 1) % rws.len()].into();
                self.state.reciters_scroll_y = 0.0;
            }
            HitId::ReciterEraFilter(idx) => {
                let eras = ["all", "classic", "2000s", "modern", "recent"];
                self.state.reciter_era_filter = eras.get(idx).copied().unwrap_or("all");
                self.state.reciters_scroll_y = 0.0;
            }
            HitId::ReciterFullOnlyToggle => {
                self.state.reciter_full_only = !self.state.reciter_full_only;
                self.state.reciters_scroll_y = 0.0;
            }
            HitId::ReciterFavToggle(rid) => {
                self.state.toggle_fav_reciter(&rid);
                self.amb_sfx.play_sfx(SfxKind::Complete, playing);
            }
            HitId::SettingsUploadCustomBg => {
                if let Some(src_path) = pick_media_file_dialog(self.main_hwnd) {
                    let ext = src_path.extension().and_then(|s| s.to_str()).unwrap_or("jpg").to_ascii_lowercase();
                    let is_vid = ext == "mp4" || ext == "webm";
                    let bg_dir = self.state.data_dir.join("backgrounds");
                    let _ = std::fs::create_dir_all(&bg_dir);
                    // Release any lock on a previous custom video before copying/cleaning up
                    self.video.set_source(None);
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let dst = bg_dir.join(format!("custom_{stamp}.{ext}"));
                    match std::fs::copy(&src_path, &dst) {
                        Ok(_) => {
                            if let Ok(entries) = std::fs::read_dir(&bg_dir) {
                                for e in entries.flatten() {
                                    let p = e.path();
                                    if p != dst {
                                        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                                        if name.starts_with("custom.") || name.starts_with("custom_") {
                                            let _ = std::fs::remove_file(&p);
                                        }
                                    }
                                }
                            }
                            self.state.persisted.custom_background_path = Some(dst.to_string_lossy().into_owned());
                            self.state.persisted.background_id = "custom".into();
                            self.state.bg_needs_reload = true;
                            self.state.mark_dirty();
                            if is_vid && self.state.persisted.low_ram_mode {
                                self.state.show_toast("تم حفظ الفيديو — أوقف وضع توفير الرامات لتشغيله");
                            } else {
                                self.state.show_toast("تم تعيين الخلفية المخصصة ✓");
                            }
                        }
                        Err(_) => {
                            self.state.show_toast("تعذر نسخ الملف المحدد — تأكد من الصلاحيات والمساحة");
                        }
                    }
                }
            }
            HitId::SettingsBgMediaFilter(idx) => {
                self.state.persisted.auto_rotate_media = match idx { 1 => "videos", 2 => "photos", _ => "all" }.into();
                self.state.settings_scroll_y = 0.0;
                self.auto_rotate_last = Instant::now();
                self.state.mark_dirty();
            }
            HitId::SettingsAutoRotateToggle => {
                self.state.persisted.auto_rotate_bg = !self.state.persisted.auto_rotate_bg;
                self.auto_rotate_last = Instant::now();
                if self.state.persisted.auto_rotate_bg && self.state.persisted.low_ram_mode {
                    self.state.show_toast("وضع توفير الرامات مفعّل — ستُعرض صور الخلفيات فقط حتى إيقافه");
                }
                self.state.mark_dirty();
            }
            HitId::SettingsAutoRotateInterval(secs) => {
                self.state.persisted.auto_rotate_secs = secs;
                self.auto_rotate_last = Instant::now();
                self.state.mark_dirty();
            }
            HitId::SettingsBgRotateNow => {
                self.auto_rotate_last = Instant::now();
                self.advance_auto_rotate_background(false);
                self.amb_sfx.play_sfx(SfxKind::Card, playing);
            }
            HitId::SettingsBgCategory(idx) => {
                self.state.bg_category_filter = BACKGROUND_CATEGORIES.get(idx).map(|c| c.id).unwrap_or("all");
                self.state.settings_scroll_y = 0.0;
            }
            HitId::SettingsSwitchTab(tab) => {
                self.state.settings_tab = tab;
                self.state.settings_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::SettingsBgPreset(bg_id) => {
                let preset = find_background(&bg_id);
                self.state.persisted.background_id = bg_id;
                self.auto_rotate_last = Instant::now();
                self.state.bg_needs_reload = true;
                self.state.mark_dirty();
                if preset.kind == BgKind::Video && self.state.persisted.low_ram_mode {
                    self.state.show_toast("وضع توفير الرامات مفعّل — ستُعرض صورة المشهد بدل الفيديو");
                }
            }
            HitId::SettingsThemeSwatch(tid) => {
                self.state.persisted.ui_theme = tid.clone();
                self.state.mark_dirty();
                if let Some((_, lbl)) = ALL_THEME_KEYS.iter().find(|(k, _)| *k == tid) {
                    self.state.show_toast(format!("تم تفعيل المظهر: {lbl}"));
                }
            }
            HitId::SettingsSyncOffsetNudge(delta) => {
                self.state.persisted.sync_offset_ms = (self.state.persisted.sync_offset_ms + delta).clamp(-1500, 1500);
                self.state.mark_dirty();
            }
            HitId::SettingsSyncOffsetReset => {
                self.state.persisted.sync_offset_ms = 75;
                self.state.mark_dirty();
            }
            HitId::SettingsSubtitleToggle => {
                self.state.persisted.show_subtitle_ayah = !self.state.persisted.show_subtitle_ayah;
                self.state.mark_dirty();
            }
            HitId::SettingsZenSyncToggle => {
                self.state.persisted.zen_sync_controls_enabled = !self.state.persisted.zen_sync_controls_enabled;
                self.state.mark_dirty();
            }
            HitId::SettingsDownloadAllTafsir => {
                spawn_download_all_tafsir(self.rt(), self.state.data_dir.clone(), self.bg_tx.clone());
                self.state.show_toast("بدأ تحميل التفسير الميسر كاملًا...");
            }
            HitId::SettingsSfxToggle => {
                self.state.persisted.sfx_enabled = !self.state.persisted.sfx_enabled;
                self.amb_sfx.sfx_enabled = self.state.persisted.sfx_enabled;
                self.state.mark_dirty();
            }
            HitId::SettingsNotchToggle => {
                self.state.persisted.notch_enabled = !self.state.persisted.notch_enabled;
                if self.state.persisted.notch_enabled {
                    if self.notch.is_none() {
                        self.notch = DynamicIslandWindow::create(self.notch_cls_name, self.hinstance, self.main_hwnd, &self.gpu, self.main_dpr).ok();
                    }
                } else {
                    self.notch = None; // Drops and calls DestroyWindow immediately!
                }
                self.state.mark_dirty();
            }
            HitId::SettingsNotchAutohideToggle => {
                self.state.persisted.notch_autohide = !self.state.persisted.notch_autohide;
                self.state.mark_dirty();
            }
            HitId::SettingsLockMediaToggle => {
                self.state.persisted.lock_screen_controls_enabled = !self.state.persisted.lock_screen_controls_enabled;
                self.state.mark_dirty();
            }
            HitId::SettingsOpenAmbientLock => {
                self.state.active_modal = ActiveModal::AmbientLock;
            }
            HitId::CloseAmbientLock => {
                self.state.active_modal = ActiveModal::None;
            }
            HitId::SettingsBreathingToggle => {
                self.state.persisted.breathing_focus_enabled = !self.state.persisted.breathing_focus_enabled;
                self.state.mark_dirty();
            }
            HitId::SettingsProgressRingToggle => {
                self.state.persisted.ayah_progress_ring_enabled = !self.state.persisted.ayah_progress_ring_enabled;
                self.state.mark_dirty();
            }
            HitId::SettingsLowRamToggle => {
                self.state.persisted.low_ram_mode = !self.state.persisted.low_ram_mode;
                if self.state.persisted.low_ram_mode {
                    self.gpu.clear_thumb_cache();
                }
                self.state.bg_needs_reload = true;
                self.state.mark_dirty();
                self.state.show_toast(if self.state.persisted.low_ram_mode {
                    "تم تفعيل وضع توفير الرامات ✓"
                } else {
                    "تم إيقاف وضع توفير الرامات — استعادة الخلفية الحية"
                });
            }
            HitId::SettingsAutostartToggle => {
                let target = !self.state.autostart_enabled;
                if let Ok(actual) = set_windows_autostart(target) {
                    self.state.autostart_enabled = actual;
                }
            }
            HitId::SettingsResetPositions => {
                self.state.persisted.custom_positions.retain(|k, _| k.starts_with("amb_"));
                self.state.mark_dirty();
            }
            HitId::TafsirListenFromHere => {
                let s = self.state.tafsir_surah;
                let ay = self.state.tafsir_ayah;
                self.state.active_modal = ActiveModal::None;
                if self.state.persisted.last_surah != s {
                    self.select_surah(s, true);
                } else {
                    self.play_recitation();
                }
                if let Some(t) = self.state.sync_engine.word_ayahs.iter().find(|x| x.ayah_num == ay).map(|x| x.timestamp_from)
                    .or_else(|| self.state.sync_engine.ayah_timings.iter().find(|x| x.ayah == ay).map(|x| x.start_time))
                {
                    self.media.seek_secs(t / 1000.0);
                }
            }
            HitId::TafsirBookmark => {
                let bm = format!("{}:{}", self.state.tafsir_surah, self.state.tafsir_ayah);
                self.state.persisted.colored_bookmarks.insert(bm.clone(), "gold".into());
                if !self.state.persisted.bookmarks.contains(&bm) {
                    self.state.persisted.bookmarks.push(bm);
                }
                self.state.mark_dirty();
                self.state.show_toast("تم حفظ العلامة المرجعية الذهبية ✓");
            }
            HitId::TafsirBookmarkColor(color_key) => {
                let bm = format!("{}:{}", self.state.tafsir_surah, self.state.tafsir_ayah);
                self.state.persisted.colored_bookmarks.insert(bm.clone(), color_key.into());
                if !self.state.persisted.bookmarks.contains(&bm) {
                    self.state.persisted.bookmarks.push(bm);
                }
                self.state.mark_dirty();
                self.amb_sfx.play_sfx(SfxKind::Complete, playing);
                self.state.show_toast("تم حفظ العلامة المرجعية الملوّنة ✓");
            }
            HitId::TafsirRemoveBookmark => {
                let bm = format!("{}:{}", self.state.tafsir_surah, self.state.tafsir_ayah);
                self.state.persisted.colored_bookmarks.remove(&bm);
                self.state.persisted.bookmarks.retain(|b| b != &bm);
                self.state.mark_dirty();
                self.state.show_toast("تمت إزالة العلامة المرجعية");
            }
            HitId::TafsirOpenShareCard => {
                self.state.active_modal = ActiveModal::ShareCard;
            }
            HitId::TafsirCopyAyah | HitId::ShareCardCopyText => {
                let s = self.state.quran.surah_by_number(self.state.tafsir_surah);
                if let Some(ay) = s.ayahs.iter().find(|a| a.n == self.state.tafsir_ayah) {
                    let txt = format!(
                        "{} ﴿{}﴾ — {} ({})",
                        crate::data::quran::QuranDataset::format_ayah_text(s.n, ay),
                        to_arabic_digits(&ay.n.to_string()),
                        crate::data::quran::clean_surah_title(&s.name),
                        to_arabic_digits(&s.n.to_string())
                    );
                    if updater::copy_text_to_clipboard(&txt) {
                        self.state.show_toast("تم نسخ الآية للحافظة ✓");
                    }
                }
            }
            HitId::ShareCardStyle(style_id) => {
                self.state.share_card_style = style_id;
            }
            HitId::ShareCardExportPng => {
                let s = self.state.quran.surah_by_number(self.state.tafsir_surah).clone();
                if let Some(ay) = s.ayahs.iter().find(|a| a.n == self.state.tafsir_ayah) {
                    let ay_txt = crate::data::quran::QuranDataset::format_ayah_text(s.n, ay);
                    let out = crate::ui::share_card::default_share_output_path(s.n, ay.n);
                    match crate::ui::share_card::export_ayah_card_png(
                        &mut self.gpu,
                        &s.name,
                        s.n,
                        ay.n,
                        &ay_txt,
                        self.state.share_card_style,
                        &out,
                    ) {
                        Ok(saved) => {
                            if let Some(dir) = saved.parent() {
                                open_folder_in_explorer(dir);
                            }
                            self.amb_sfx.play_sfx(SfxKind::Complete, playing);
                            self.state.show_toast("تم حفظ بطاقة الآية في Pictures/Uns-Cards ✓");
                        }
                        Err(e) => self.state.show_toast(e),
                    }
                }
            }
            HitId::CreatePlaylist => {
                let nm = self.state.new_playlist_name.clone();
                if self.state.create_playlist(&nm) {
                    self.state.new_playlist_name.clear();
                }
            }
            HitId::ToggleSurahInPlaylist(idx) => {
                let snum = self.state.reader_active_surah;
                if let Some(pl) = self.state.persisted.playlists.get_mut(idx) {
                    if let Some(p) = pl.surahs.iter().position(|&s| s == snum) {
                        pl.surahs.remove(p);
                    } else {
                        pl.surahs.push(snum);
                    }
                    self.state.mark_dirty();
                }
            }
            HitId::NotchToggleExpand => {
                self.state.notch_expanded = !self.state.notch_expanded;
                self.state.notch_hover_enter_at = None;
                self.state.notch_leave_at = None;
                let t = if self.state.notch_expanded { 1.0 } else { 0.0 };
                self.state.notch_w_spring.target = t;
                self.state.notch_h_spring.target = t;
                self.state.notch_morph.target = t;
                if let Some(n) = self.notch.as_mut() { n.dirty = true; }
            }
            HitId::NotchCollapse => {
                self.state.notch_pinned = false;
                self.state.notch_expanded = false;
                self.state.notch_hover = false;
                self.state.notch_hover_enter_at = None;
                self.state.notch_leave_at = None;
                self.state.notch_w_spring.target = 0.0;
                self.state.notch_h_spring.target = 0.0;
                self.state.notch_morph.target = 0.0;
                if let Some(n) = self.notch.as_mut() {
                    n.collapse_cooldown_until = Instant::now() + Duration::from_millis(650);
                    n.dirty = true;
                }
            }
            HitId::NotchTogglePin => {
                self.state.notch_pinned = !self.state.notch_pinned;
                if let Some(n) = self.notch.as_mut() { n.dirty = true; }
            }
            HitId::NotchOpenApp => {
                unsafe { show_and_focus_hwnd(self.main_hwnd); }
            }
            HitId::NotchOpenReader => {
                self.state.reader_active_surah = self.state.persisted.last_surah;
                self.state.pending_reader_scroll_ayah = None;
                self.state.view = AppView::Reader;
                unsafe { show_and_focus_hwnd(self.main_hwnd); }
            }
            HitId::NotchOpenPrayer => {
                if self.state.active_modal == ActiveModal::Settings {
                    self.state.active_modal = ActiveModal::None;
                }
                self.state.active_popover = DockPopover::None;
                self.state.view = AppView::Prayer;
                unsafe { show_and_focus_hwnd(self.main_hwnd); }
            }
            HitId::NotchGotoPage(p) => {
                self.state.notch_page = p.min(2);
                if let Some(n) = self.notch.as_mut() { n.dirty = true; }
            }
            HitId::NotchAmbToggle(amb_id) => {
                let key = format!("amb_{amb_id}");
                let cur = self.state.persisted.custom_positions.get(&key).map(|p| p[0]).unwrap_or(0.0);
                let next = if cur > 0.05 { 0.0 } else { 0.55 };
                self.amb_sfx.set_level(amb_id, next as f32);
                self.state.persisted.custom_positions.insert(key, [next, 0.0]);
                self.state.mark_dirty();
                if let Some(n) = self.notch.as_mut() { n.dirty = true; }
            }
            HitId::NotchZen => self.toggle_fullscreen_zen(),
            HitId::OpenHelpGuide => {
                self.state.active_modal = ActiveModal::HelpGuide;
                self.state.active_popover = DockPopover::None;
                self.state.help_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Open, playing);
            }
            HitId::OpenHelpSupport => {
                self.state.active_modal = ActiveModal::HelpGuide;
                self.state.active_popover = DockPopover::None;
                self.state.help_tab = 4;
                self.state.help_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Open, playing);
            }
            HitId::HelpTabSelect(idx) => {
                self.state.help_tab = idx.min(4);
                self.state.help_scroll_y = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::CopySupport(idx) => {
                let entry: Option<(&str, &str)> = match idx {
                    0 => Some(("01023662469", "تم نسخ رقم فودافون كاش ✓")),
                    1 => Some((updater::INSTAPAY_SUPPORT_URL, "تم نسخ رابط InstaPay ✓")),
                    2 => Some(("0xc06a83bdc96a836441de5bd10a61937e120c2e6e", "تم نسخ عنوان USDT (BEP20) ✓")),
                    3 => Some(("0xc06a83bdc96a836441de5bd10a61937e120c2e6e", "تم نسخ عنوان ETH ✓")),
                    4 => Some(("bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds", "تم نسخ عنوان BTC ✓")),
                    _ => None,
                };
                if let Some((val, msg)) = entry {
                    if updater::copy_text_to_clipboard(val) {
                        self.state.show_toast(msg);
                    } else {
                        self.state.show_toast("تعذر النسخ إلى الحافظة");
                    }
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::OpenSupportLink => {
                if updater::open_support_url() {
                    self.state.show_toast("جاري فتح رابط InstaPay...");
                } else {
                    self.state.show_toast("تعذر فتح الرابط");
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::UpdateDownload => {
                if let Some(ref info) = self.state.available_update {
                    if updater::open_url_in_browser(&info.download_url) {
                        self.state.show_toast("جاري فتح رابط تحميل التحديث...");
                    } else {
                        self.state.show_toast("تعذر فتح رابط التحميل");
                    }
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::UpdateOpenNotes => {
                if let Some(ref info) = self.state.available_update {
                    if updater::open_url_in_browser(&info.release_url) {
                        self.state.show_toast("جاري فتح صفحة الإصدار على GitHub...");
                    }
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::UpdateDismiss => {
                if let Some(ref info) = self.state.available_update {
                    self.state.persisted.dismissed_update_version = Some(info.version.clone());
                    self.state.mark_dirty();
                }
                self.amb_sfx.play_sfx(SfxKind::Close, playing);
            }
            HitId::SettingsCheckUpdates => {
                if !self.state.update_checking {
                    if let Some(ref rt) = self.rt {
                        self.state.update_checking = true;
                        self.state.update_status_msg = Some("جاري التحقق من أحدث إصدار على GitHub...".into());
                        let is_portable = std::env::current_exe()
                            .ok()
                            .and_then(|p| p.parent().map(|d| d.join("portable.flag").exists()))
                            .unwrap_or(false);
                        updater::spawn_update_check(
                            rt,
                            self.state.data_dir.clone(),
                            is_portable,
                            true,
                            self.bg_tx.clone(),
                        );
                    }
                }
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            HitId::Mushaf3dPrevPage => {
                if self.state.mushaf3d_page > 1 {
                    self.state.mushaf3d_page = self.state.mushaf3d_page.saturating_sub(2).max(1);
                    self.state.mushaf3d_flip_dir = -1;
                    self.state.mushaf3d_flip.value = 1.0;
                    self.state.mushaf3d_flip.target = 0.0;
                    self.amb_sfx.play_sfx(SfxKind::Card, playing);
                }
            }
            HitId::Mushaf3dNextPage => {
                if self.state.mushaf3d_page < 603 {
                    self.state.mushaf3d_page = (self.state.mushaf3d_page + 2).min(603);
                    self.state.mushaf3d_flip_dir = 1;
                    self.state.mushaf3d_flip.value = 1.0;
                    self.state.mushaf3d_flip.target = 0.0;
                    self.amb_sfx.play_sfx(SfxKind::Card, playing);
                }
            }
            HitId::Mushaf3dGotoPage(p) => {
                self.state.mushaf3d_page = p.clamp(1, 604);
                self.amb_sfx.play_sfx(SfxKind::Card, playing);
            }
            HitId::Mushaf3dStepJuz(d) => {
                let (cur_j, _, _) = crate::ui::mushaf3d_view::page_juz_and_surah(&self.state.quran, self.state.mushaf3d_page);
                let next_j = ((cur_j as i16 + d - 1).rem_euclid(30) + 1) as u16;
                self.state.mushaf3d_page = crate::ui::mushaf3d_view::first_page_for_juz(&self.state.quran, next_j);
                self.state.mushaf3d_flip_dir = if d >= 0 { 1 } else { -1 };
                self.state.mushaf3d_flip.value = 1.0;
                self.state.mushaf3d_flip.target = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Card, playing);
            }
            HitId::Mushaf3dStepSurah(d) => {
                let (_, cur_s, _) = crate::ui::mushaf3d_view::page_juz_and_surah(&self.state.quran, self.state.mushaf3d_page);
                let next_s = ((cur_s as i16 + d - 1).rem_euclid(114) + 1) as u16;
                self.state.mushaf3d_page = crate::ui::mushaf3d_view::first_page_for_surah(&self.state.quran, next_s);
                self.state.mushaf3d_flip_dir = if d >= 0 { 1 } else { -1 };
                self.state.mushaf3d_flip.value = 1.0;
                self.state.mushaf3d_flip.target = 0.0;
                self.amb_sfx.play_sfx(SfxKind::Card, playing);
            }
            HitId::Mushaf3dCycleLight => {
                self.state.mushaf3d_light_mode = (self.state.mushaf3d_light_mode + 1) % 3;
                self.amb_sfx.play_sfx(SfxKind::Tap, playing);
            }
            _ => {}
        }
    }

    fn on_mouse_wheel(&mut self, is_notch: bool, delta: i16) {
        if is_notch {
            if self.state.notch_expanded {
                if delta > 0 {
                    self.state.notch_page = (self.state.notch_page + 2) % 3;
                } else {
                    self.state.notch_page = (self.state.notch_page + 1) % 3;
                }
                if let Some(n) = self.notch.as_mut() { n.dirty = true; }
            }
            return;
        }
        let step = if delta > 0 { -54.0 } else { 54.0 };
        match self.state.active_modal {
            ActiveModal::Settings => {
                self.state.settings_scroll_y = (self.state.settings_scroll_y + step).clamp(0.0, self.state.settings_max_scroll.max(0.0));
                return;
            }
            ActiveModal::Reciters => {
                self.state.reciters_scroll_y = (self.state.reciters_scroll_y + step).clamp(0.0, self.state.reciters_max_scroll.max(0.0));
                return;
            }
            ActiveModal::HelpGuide => {
                self.state.help_scroll_y = (self.state.help_scroll_y + step).clamp(0.0, self.state.help_max_scroll.max(0.0));
                return;
            }
            ActiveModal::Tafsir => {
                self.state.tafsir_scroll_y = (self.state.tafsir_scroll_y + step).clamp(0.0, self.state.tafsir_max_scroll.max(0.0));
                return;
            }
            ActiveModal::Playlist => {
                self.state.playlist_scroll_y = (self.state.playlist_scroll_y + step).clamp(0.0, self.state.playlist_max_scroll.max(0.0));
                return;
            }
            _ => {}
        }
        match self.state.active_popover {
            DockPopover::Volume => {
                let cur = if self.state.muted { 0.0 } else { self.state.persisted.volume };
                let next = (cur + if delta > 0 { 0.05 } else { -0.05 }).clamp(0.0, 1.0);
                self.state.muted = next <= 0.01;
                self.state.persisted.volume = next;
                if next > 0.05 {
                    self.state.last_unmuted_vol = next;
                }
                self.media.set_volume(next);
                self.state.mark_dirty();
                return;
            }
            DockPopover::SurahPicker => {
                self.state.surah_picker_scroll_y = (self.state.surah_picker_scroll_y + step).clamp(0.0, self.state.surah_picker_max_scroll.max(0.0));
                return;
            }
            DockPopover::DownloadManager => {
                self.state.dl_scroll_y = (self.state.dl_scroll_y + step).clamp(0.0, self.state.dl_max_scroll.max(0.0));
                return;
            }
            DockPopover::ReciterStyles => {
                self.state.reciter_styles_scroll_y = (self.state.reciter_styles_scroll_y + step).clamp(0.0, self.state.reciter_styles_max_scroll.max(0.0));
                return;
            }
            _ => {}
        }
        let win_w_dip = self.main_target.width as f32 / self.main_target.dpr.max(0.5);
        if self.state.sidebar_open && self.state.pointer_dip[0] > (win_w_dip - 360.0) {
            self.state.sidebar_scroll_y = (self.state.sidebar_scroll_y + step).clamp(0.0, self.state.sidebar_max_scroll.max(0.0));
            return;
        }
        match self.state.view {
            AppView::Reader => {
                self.state.reader_scroll_y = (self.state.reader_scroll_y + step).clamp(0.0, self.state.reader_max_scroll.max(0.0));
                if self.state.is_playing {
                    self.state.reader_detached = true;
                }
            }
            AppView::Khatma => {
                self.state.khatma_scroll_y = (self.state.khatma_scroll_y + step).clamp(0.0, self.state.khatma_max_scroll.max(0.0));
            }
            AppView::Adhkar => {
                self.state.adhkar_scroll_y = (self.state.adhkar_scroll_y + step).clamp(0.0, self.state.adhkar_max_scroll.max(0.0));
            }
            AppView::Home => {
                if delta > 0 && self.state.coverflow_index + 1 < self.state.coverflow_list.len() {
                    let n = self.state.coverflow_index + 1;
                    self.state.set_coverflow_target(n);
                } else if delta < 0 && self.state.coverflow_index > 0 {
                    let p = self.state.coverflow_index - 1;
                    self.state.set_coverflow_target(p);
                }
            }
            _ => {}
        }
    }

    fn on_key_down(&mut self, vk: u16) {
        if vk == VK_ESCAPE.0 {
            if self.state.is_text_input_focused() {
                self.state.text_focus = TextFocus::None;
                return;
            }
            if self.state.active_modal != ActiveModal::None {
                self.state.active_modal = ActiveModal::None;
                return;
            }
            if self.state.active_popover != DockPopover::None {
                self.state.active_popover = DockPopover::None;
                return;
            }
            if self.state.zen_mode {
                self.toggle_fullscreen_zen();
                return;
            }
        }
        if vk == VK_BACK.0 && self.state.is_text_input_focused() {
            self.state.backspace_focused();
            return;
        }
        if vk == VK_RETURN.0 && self.state.text_focus == TextFocus::NewPlaylistName {
            let nm = self.state.new_playlist_name.clone();
            if self.state.create_playlist(&nm) {
                self.state.new_playlist_name.clear();
            }
            return;
        }
        if vk == VK_F11.0 {
            self.toggle_fullscreen_zen();
            return;
        }
        if self.state.is_text_input_focused() {
            return;
        }
        if vk == VK_SPACE.0 {
            self.toggle_play_pause();
        } else if vk == VK_LEFT.0 {
            if self.state.view == AppView::Mushaf3D && self.state.active_modal == ActiveModal::None {
                self.handle_action(HitId::Mushaf3dNextPage, 0.0, 0.0);
            } else {
                self.seek_to(self.state.position_secs - 10.0);
            }
        } else if vk == VK_RIGHT.0 {
            if self.state.view == AppView::Mushaf3D && self.state.active_modal == ActiveModal::None {
                self.handle_action(HitId::Mushaf3dPrevPage, 0.0, 0.0);
            } else {
                self.seek_to(self.state.position_secs + 10.0);
            }
        } else if vk == VK_UP.0 {
            let v = (self.state.persisted.volume + 0.06).min(1.0);
            self.state.muted = false;
            self.state.persisted.volume = v;
            self.media.set_volume(v);
            self.state.mark_dirty();
        } else if vk == VK_DOWN.0 {
            let v = (self.state.persisted.volume - 0.06).max(0.0);
            self.state.persisted.volume = v;
            self.media.set_volume(v);
            self.state.mark_dirty();
        } else if vk == VK_M.0 {
            self.handle_action(HitId::ToggleMute, 0.0, 0.0);
        }
    }

    fn on_char_input(&mut self, ch: char) {
        if self.state.is_text_input_focused() {
            self.state.push_char_to_focused(ch);
        }
    }

    fn advance_auto_rotate_background(&mut self, videos_only_on_fail: bool) {
        let media = if videos_only_on_fail {
            "videos"
        } else if self.state.persisted.low_ram_mode {
            "photos"
        } else {
            &self.state.persisted.auto_rotate_media
        };
        let list = crate::data::backgrounds_meta::filter_backgrounds("all", media);
        if !list.is_empty() {
            let cur_id = normalize_background_id(&self.state.persisted.background_id);
            let pos = list.iter().position(|b| b.id == cur_id).unwrap_or(0);
            let next = list[(pos + 1) % list.len()];
            self.state.persisted.background_id = next.id.to_string();
            self.state.bg_needs_reload = true;
            self.state.mark_dirty();
        }
    }

    fn select_surah(&mut self, surah: u16, autoplay: bool) {
        self.state.pending_hifz_start = false;
        self.state.pending_khatma_seek_ayah = None;
        let mut target_s = surah.clamp(1, 114);
        let cur_rec = self.state.current_reciter().clone();
        if !cur_rec.surahs.is_empty() && !cur_rec.surahs.contains(&target_s) {
            if let Some(alt) = self
                .state
                .reciters
                .iter()
                .find(|r| r.reciter_key == cur_rec.reciter_key && (r.surahs.is_empty() || r.surahs.contains(&target_s)))
            {
                self.state.persisted.last_reciter_id = alt.id.clone();
            } else {
                let nearest = *cur_rec
                    .surahs
                    .iter()
                    .min_by_key(|&&n| (n as i32 - target_s as i32).abs())
                    .unwrap_or(&cur_rec.surahs[0]);
                self.state.show_toast(format!(
                    "هذا القارئ سجّل {} سورة فقط — تم الانتقال لأقرب سورة متاحة",
                    to_arabic_digits(&cur_rec.surahs.len().to_string())
                ));
                target_s = nearest;
            }
        }
        self.state.persisted.last_surah = target_s;
        self.state.reader_active_surah = self.state.persisted.last_surah;
        self.state.reader_detached = false;
        let k = format!("{}:{}", self.state.persisted.last_reciter_id, self.state.persisted.last_surah);
        let resume = self.state.persisted.track_resume.get(&k).copied().unwrap_or(0.0);
        self.state.mark_dirty();
        self.load_current_surah(autoplay, Some(resume));
    }

    fn select_reciter(&mut self, id: &str, autoplay: bool) {
        self.state.pending_hifz_start = false;
        self.state.pending_khatma_seek_ayah = None;
        self.state.persisted.last_reciter_id = id.to_string();
        self.state.cached_surahs = DownloadManager::list_cached_surahs(
            &self.state.data_dir,
            self.state.persisted.custom_download_dir.as_deref(),
            id,
        );
        let rec = self.state.current_reciter().clone();
        if !rec.surahs.is_empty() && !rec.surahs.contains(&self.state.persisted.last_surah) {
            self.state.persisted.last_surah = rec.surahs[0];
        }
        if let Some(qa) = rec.qa_qari_id {
            if rec.qa_file_map.is_none() {
                spawn_qa_surahs_fetch(self.rt(), self.state.data_dir.clone(), rec.id.clone(), qa, self.bg_tx.clone());
            }
        }
        self.state.mark_dirty();
        self.load_current_surah(autoplay, Some(0.0));
    }

    fn estimate_surah_duration_secs(&self, surah: u16) -> f64 {
        let s = self.state.quran.surah_by_number(surah);
        let chars: usize = s.ayahs.iter().map(|a| a.t.chars().count()).sum();
        (chars as f64 * 0.13 + s.ayahs.len() as f64 * 0.95).clamp(15.0, 18_000.0)
    }

    fn seek_to(&mut self, target_secs: f64) {
        if self.media.is_radio_active() {
            return;
        }
        let max_d = self.state.duration_secs.max(10.0);
        let clamped = target_secs.clamp(0.0, max_d);
        let actual_d = if self.state.has_exact_duration { Some(self.state.duration_secs) } else { None };
        self.state.position_secs = clamped;
        self.state.persisted.last_position_secs = clamped;
        self.state.active_sync = self.state.sync_engine.evaluate_scaled(
            self.state.persisted.last_surah,
            clamped,
            self.state.persisted.sync_offset_ms,
            actual_d,
        );
        self.media.seek_secs(clamped);
        self.state.mark_dirty();
        if let Some(n) = self.notch.as_mut() {
            n.dirty = true;
        }
    }

    fn load_current_surah(&mut self, autoplay: bool, seek: Option<f64>) {
        self.load_generation += 1;
        self.vad_cancel.store(true, Ordering::Relaxed);
        self.vad_cancel = Arc::new(AtomicBool::new(false));
        self.cached_qc_json = None;
        self.cached_mp3q_timing = None;
        self.active_local_mp3 = None;

        let rec = self.state.current_reciter().clone();
        let surah = self.state.persisted.last_surah;
        self.state.sync_engine.clear();
        let init_pos = seek.unwrap_or(0.0).max(0.0);
        self.state.position_secs = init_pos;
        self.state.persisted.last_position_secs = init_pos;
        let est_dur = self.estimate_surah_duration_secs(surah).max(init_pos + 10.0);
        self.state.duration_secs = est_dur;
        self.state.has_exact_duration = false;
        self.state.ab_loop = None;

        let surah_ref = self.state.quran.surah_by_number(surah).clone();
        let ayahs_len = surah_ref.ayahs.len();

        let mut urls = Vec::new();
        let mut need_vad_local: Option<PathBuf> = None;

        if let Some(local) = DownloadManager::cached_audio_path(
            &self.state.data_dir,
            self.state.persisted.custom_download_dir.as_deref(),
            &rec.id,
            surah,
        ) {
            let (audio_root, _) = resolve_audio_root(
                &self.state.data_dir,
                self.state.persisted.custom_download_dir.as_deref(),
            );
            let sidecar = read_audio_master_sidecar(&audio_root, &rec.id, surah);
            self.active_local_mp3 = Some(local.clone());
            self.active_master_source = if sidecar.as_ref().is_some_and(|s| s.source == "quran_com") {
                ActiveMasterSource::QuranCom
            } else if sidecar.as_ref().is_some_and(|s| s.source == "mp3quran")
                || (sidecar.is_none() && rec.timing_id.is_some())
            {
                ActiveMasterSource::Mp3Quran
            } else {
                ActiveMasterSource::Generic
            };
            if self.active_master_source == ActiveMasterSource::Generic {
                need_vad_local = Some(local.clone());
            }
            urls.push(local.to_string_lossy().into_owned());
        } else {
            // Non-blocking pre-resolve: start QuranCom ONLY if qc cache is already valid on disk;
            // otherwise start Mp3Quran (rec.server) immediately while tokio::spawn fetches qc + ayat_timing.
            if let Some((qc_raw, qc_url)) = rec.quran_com_id.and_then(|qid| {
                inspect_cached_qc_sync_url(&self.state.data_dir, qid, surah, ayahs_len)
            }) {
                self.active_master_source = ActiveMasterSource::QuranCom;
                self.cached_qc_json = Some(qc_raw.clone());
                let _ = self.state.sync_engine.load_quran_com_json(&qc_raw);
                if let Some(sd) = self.state.sync_engine.total_duration_secs() {
                    self.state.duration_secs = sd.max(init_pos + 1.0);
                    self.state.has_exact_duration = true;
                }
                urls.push(qc_url);
            } else {
                self.active_master_source = if rec.timing_id.is_some() {
                    ActiveMasterSource::Mp3Quran
                } else {
                    ActiveMasterSource::Generic
                };
            }
        }

        if self.state.sync_engine.kind == crate::audio::sync::SyncKind::None {
            if self.active_master_source == ActiveMasterSource::Generic {
                if let Some(vad_timings) = load_cached_vad_timings(&self.state.data_dir, &rec.id, surah) {
                    self.state.sync_engine.load_vad_timings(&vad_timings);
                }
            }
        }
        if self.state.sync_engine.kind == crate::audio::sync::SyncKind::None {
            // Populate immediate estimated timings so synchronized Ayat show on screen immediately
            self.state.sync_engine.build_estimated_timings(surah, &surah_ref.ayahs, est_dur);
        }
        self.state.active_sync = self.state.sync_engine.evaluate_scaled(
            surah,
            init_pos,
            self.state.persisted.sync_offset_ms,
            None,
        );

        if let Some(local_mp3) = need_vad_local {
            if self.state.sync_engine.kind != crate::audio::sync::SyncKind::Vad {
                spawn_vad_analysis(
                    self.rt(),
                    self.load_generation,
                    self.state.data_dir.clone(),
                    rec.id.clone(),
                    surah,
                    local_mp3,
                    surah_ref.ayahs.clone(),
                    Arc::clone(&self.vad_cancel),
                    self.bg_tx.clone(),
                );
            }
        }

        if rec.quran_com_id.is_some() || rec.timing_id.is_some() {
            spawn_sync_fetch(
                self.rt(),
                self.load_generation,
                self.state.data_dir.clone(),
                rec.id.clone(),
                rec.quran_com_id,
                rec.timing_id,
                surah,
                ayahs_len,
                self.bg_tx.clone(),
            );
        }

        for u in build_surah_urls(&rec, surah) {
            if !urls.contains(&u) {
                urls.push(u);
            }
        }
        // Add same-reciter sibling servers for this surah as last-resort fallback mirrors
        for alt in &self.state.reciters {
            if alt.reciter_key == rec.reciter_key && alt.id != rec.id && (alt.surahs.is_empty() || alt.surahs.contains(&surah)) {
                for u in build_surah_urls(alt, surah) {
                    if !urls.contains(&u) {
                        urls.push(u);
                    }
                }
            }
        }
        self.media.load_track(urls, autoplay, init_pos);
    }

    fn step_surah(&mut self, delta: i16) {
        let next = ((self.state.persisted.last_surah as i16 + delta - 1).rem_euclid(114) + 1) as u16;
        self.select_surah(next, true);
    }

    fn play_recitation(&mut self) {
        if !self.media.has_candidates() {
            self.load_current_surah(true, Some(self.state.position_secs));
        } else {
            self.media.play();
        }
    }

    fn pause_all_playback(&mut self) {
        self.media.stop_radio();
        self.media.pause();
        self.state.radio_active = false;
        self.state.radio_buffering = false;
        self.state.is_playing = false;
    }

    fn toggle_play_pause(&mut self) {
        if self.state.is_playing || self.state.radio_active {
            self.pause_all_playback();
        } else {
            self.play_recitation();
        }
    }

    fn toggle_fullscreen_zen(&mut self) {
        self.state.zen_mode = !self.state.zen_mode;
        if self.state.zen_mode {
            self.state.zen_hud_until = Instant::now() + Duration::from_secs(4);
            self.state.interaction_wake_until = self.state.zen_hud_until;
            self.state.zen_card_w = 0.0;
            self.state.zen_card_h = 0.0;
            self.state.active_modal = ActiveModal::None;
            self.state.active_popover = DockPopover::None;
            self.state.text_focus = TextFocus::None;
        }
        unsafe {
            let gwl_style = windows::Win32::UI::WindowsAndMessaging::GWL_STYLE;
            if self.state.zen_mode {
                show_and_focus_hwnd(self.main_hwnd);
                let mut wp = WINDOWPLACEMENT {
                    length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                    ..Default::default()
                };
                let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowPlacement(self.main_hwnd, &mut wp);
                self.saved_placement = Some(wp);
                self.saved_style = windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(self.main_hwnd, gwl_style);
                let pop = self.saved_style & !(WS_OVERLAPPEDWINDOW.0 as isize);
                SetWindowLongPtrW(self.main_hwnd, gwl_style, pop);
                let hmon = windows::Win32::Graphics::Gdi::MonitorFromWindow(self.main_hwnd, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST);
                let mut mi = windows::Win32::Graphics::Gdi::MONITORINFO { cbSize: std::mem::size_of::<windows::Win32::Graphics::Gdi::MONITORINFO>() as u32, ..Default::default() };
                if windows::Win32::Graphics::Gdi::GetMonitorInfoW(hmon, &mut mi).as_bool() {
                    let _ = SetWindowPos(
                        self.main_hwnd,
                        Some(HWND_TOP),
                        mi.rcMonitor.left,
                        mi.rcMonitor.top,
                        mi.rcMonitor.right - mi.rcMonitor.left,
                        mi.rcMonitor.bottom - mi.rcMonitor.top,
                        SWP_FRAMECHANGED,
                    );
                }
            } else {
                if self.saved_style != 0 {
                    SetWindowLongPtrW(self.main_hwnd, gwl_style, self.saved_style);
                }
                if let Some(wp) = self.saved_placement.take() {
                    let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowPlacement(self.main_hwnd, &wp);
                }
                let _ = SetWindowPos(self.main_hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOZORDER | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE);
            }
        }
    }
}

pub(crate) fn apply_background_source(state: &mut AppUiState, gpu: &mut GpuCore, video: &VideoBgDecoder) {
    let clean_id = normalize_background_id(&state.persisted.background_id).to_string();
    if clean_id == "custom" {
        if let Some(custom_p) = state.persisted.custom_background_path.clone() {
            let p = PathBuf::from(&custom_p);
            let is_vid = custom_p.to_ascii_lowercase().ends_with(".mp4") || custom_p.to_ascii_lowercase().ends_with(".webm");
            if is_vid && !state.persisted.low_ram_mode && p.exists() {
                gpu.set_bg_key_raw(&format!("custom_video:{custom_p}"));
                video.set_source(Some(p));
                return;
            } else if !is_vid && p.exists() {
                video.set_source(None);
                let ok = gpu.load_bg_photo_if_needed(&format!("custom_photo:{custom_p}"), &p);
                if ok {
                    return;
                }
                state.show_toast("تعذر قراءة الصورة المخصصة — جرّب JPG أو PNG أو WebP");
            } else if is_vid && state.persisted.low_ram_mode && p.exists() {
                video.set_source(None);
            } else {
                video.set_source(None);
                state.show_toast("ملف الخلفية المخصصة غير موجود");
            }
        }
    }
    let preset = find_background(&clean_id);
    if preset.kind == BgKind::Video && !state.persisted.low_ram_mode {
        let vp = state.assets_root.join(preset.src);
        let tp = state.assets_root.join(preset.thumb);
        if tp.exists() {
            let _ = gpu.load_bg_photo_if_needed(preset.thumb, &tp);
        }
        if vp.exists() {
            video.set_source(Some(vp));
            return;
        }
    }
    video.set_source(None);
    let tp = state.assets_root.join(preset.thumb);
    if !gpu.load_bg_photo_if_needed(preset.thumb, &tp) {
        let fallback_p = state.assets_root.join("assets/backgrounds/mountains.jpg");
        if fallback_p.exists() {
            let _ = gpu.load_bg_photo_if_needed("fallback_mountains", &fallback_p);
        }
    }
}

fn load_app_icons(hinstance: windows::Win32::Foundation::HINSTANCE) -> (Option<HICON>, Option<HICON>) {
    let mut big: Option<HICON> = None;
    let mut small: Option<HICON> = None;
    // Try embedded PE Win32 icon resource IDs emitted by tauri_winres (typically 1 or 32512)
    for res_id in [1usize, 32512usize] {
        if big.is_none() {
            big = unsafe {
                LoadImageW(Some(hinstance), PCWSTR(res_id as *const u16), IMAGE_ICON, 48, 48, LR_DEFAULTCOLOR)
                    .ok()
                    .map(|h| HICON(h.0))
            };
        }
        if small.is_none() {
            small = unsafe {
                LoadImageW(Some(hinstance), PCWSTR(res_id as *const u16), IMAGE_ICON, 16, 16, LR_DEFAULTCOLOR)
                    .ok()
                    .map(|h| HICON(h.0))
            };
        }
    }
    if big.is_none() || small.is_none() {
        let mut icon_candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                icon_candidates.push(dir.join("icons").join("icon.ico"));
                icon_candidates.push(dir.join("resources").join("icons").join("icon.ico"));
            }
        }
        icon_candidates.push(resolve_assets_root().join("..").join("src-tauri").join("icons").join("icon.ico"));
        for ico_p in icon_candidates {
            if ico_p.exists() {
                let hp = HSTRING::from(ico_p.as_os_str());
                if big.is_none() {
                    big = unsafe {
                        LoadImageW(None, &hp, IMAGE_ICON, 48, 48, LR_LOADFROMFILE)
                            .ok()
                            .map(|h| HICON(h.0))
                    };
                }
                if small.is_none() {
                    small = unsafe {
                        LoadImageW(None, &hp, IMAGE_ICON, 16, 16, LR_LOADFROMFILE)
                            .ok()
                            .map(|h| HICON(h.0))
                    };
                }
                if big.is_some() && small.is_some() {
                    break;
                }
            }
        }
    }
    if big.is_none() {
        big = unsafe { LoadIconW(None, windows::Win32::UI::WindowsAndMessaging::IDI_APPLICATION).ok() };
    }
    if small.is_none() {
        small = big;
    }
    (big, small)
}

fn register_wnd_class(
    hinstance: windows::Win32::Foundation::HINSTANCE,
    name: &str,
    hicon_big: Option<HICON>,
    hicon_small: Option<HICON>,
) {
    let cls_h = HSTRING::from(name);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance,
        hIcon: hicon_big.unwrap_or_default(),
        hIconSm: hicon_small.unwrap_or_default(),
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        lpszClassName: PCWSTR(cls_h.as_ptr()),
        ..Default::default()
    };
    unsafe { RegisterClassExW(&wc); }
}

fn center_window_coords(hwnd: HWND, w_px: i32, h_px: i32) -> (i32, i32) {
    unsafe {
        let hmon = windows::Win32::Graphics::Gdi::MonitorFromWindow(hwnd, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST);
        let mut mi = windows::Win32::Graphics::Gdi::MONITORINFO {
            cbSize: std::mem::size_of::<windows::Win32::Graphics::Gdi::MONITORINFO>() as u32,
            ..Default::default()
        };
        if windows::Win32::Graphics::Gdi::GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let ww = mi.rcWork.right - mi.rcWork.left;
            let wh = mi.rcWork.bottom - mi.rcWork.top;
            return (
                mi.rcWork.left + ((ww - w_px) / 2).max(0),
                mi.rcWork.top + ((wh - h_px) / 2).max(0),
            );
        }
    }
    (100, 60)
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let ptr = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    if ptr != 0 {
        let uctx = unsafe { &mut *(ptr as *mut WindowUserCtx) };
        let queue = unsafe { &mut *uctx.queue };
        let dpr = uctx.dpr.max(0.5);
        match msg {
            WM_NCHITTEST => {
                if uctx.is_notch {
                    let mut pt = POINT {
                        x: (lparam.0 & 0xFFFF) as i16 as i32,
                        y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
                    };
                    unsafe { let _ = ScreenToClient(hwnd, &mut pt); }
                    let px = pt.x as f32 / dpr;
                    let py = pt.y as f32 / dpr;
                    let r = uctx.pill_rect;
                    if crate::notch_win::point_in_rounded_rect(
                        px,
                        py,
                        r[0] - 2.0,
                        r[1] - 2.0,
                        r[2] + 4.0,
                        r[3] + 4.0,
                        r[4] + 2.0,
                    ) {
                        return LRESULT(1); // HTCLIENT
                    } else {
                        return LRESULT(-1); // HTTRANSPARENT
                    }
                }
            }
            WM_SIZE => {
                let w = (lparam.0 & 0xFFFF) as u32;
                let h = ((lparam.0 >> 16) & 0xFFFF) as u32;
                if !uctx.is_notch && w > 0 && h > 0 {
                    queue.push_back(WinMsg::MainResize(w, h));
                }
            }
            WM_DPICHANGED => {
                if !uctx.is_notch {
                    let dpi = (wparam.0 & 0xFFFF) as u32;
                    queue.push_back(WinMsg::MainDpiChanged(dpi));
                }
            }
            WM_GETMINMAXINFO => {
                if !uctx.is_notch && lparam.0 != 0 {
                    let mmi = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
                    mmi.ptMinTrackSize = POINT {
                        x: (860.0 * dpr).round() as i32,
                        y: (580.0 * dpr).round() as i32,
                    };
                }
            }
            WM_MOUSEMOVE => {
                let x = (lparam.0 & 0xFFFF) as i16 as f32 / dpr;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / dpr;
                queue.push_back(WinMsg::MouseMove { is_notch: uctx.is_notch, x, y });
            }
            WM_MOUSELEAVE => {
                queue.push_back(WinMsg::MouseLeave { is_notch: uctx.is_notch });
            }
            WM_LBUTTONDOWN => {
                let x = (lparam.0 & 0xFFFF) as i16 as f32 / dpr;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / dpr;
                queue.push_back(WinMsg::LButtonDown { is_notch: uctx.is_notch, x, y });
            }
            WM_RBUTTONDOWN => {
                let x = (lparam.0 & 0xFFFF) as i16 as f32 / dpr;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32 / dpr;
                queue.push_back(WinMsg::RButtonDown { is_notch: uctx.is_notch, x, y });
            }
            WM_LBUTTONUP => {
                queue.push_back(WinMsg::LButtonUp);
            }
            WM_MOUSEWHEEL => {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as i16;
                queue.push_back(WinMsg::MouseWheel { is_notch: uctx.is_notch, delta });
            }
            WM_KEYDOWN => {
                queue.push_back(WinMsg::KeyDown((wparam.0 & 0xFFFF) as u16));
            }
            WM_CHAR => {
                if let Some(ch) = char::from_u32((wparam.0 & 0xFFFF) as u32) {
                    queue.push_back(WinMsg::CharInput(ch));
                }
            }
            WM_CLOSE => {
                if uctx.is_notch {
                    return LRESULT(0);
                }
            }
            WM_DESTROY => {
                if !uctx.is_notch {
                    queue.push_back(WinMsg::CloseRequested);
                    unsafe { PostQuitMessage(0); }
                }
                unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0); }
            }
            _ => {}
        }
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe fn show_and_focus_hwnd(hwnd: HWND) {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

fn parse_arabic_or_ascii_u16(input: &str) -> Option<u16> {
    let norm: String = input
        .trim()
        .chars()
        .map(|c| match c {
            '٠'..='٩' => char::from_u32('0' as u32 + (c as u32 - '٠' as u32)).unwrap_or(c),
            _ => c,
        })
        .collect();
    norm.parse::<u16>().ok()
}
