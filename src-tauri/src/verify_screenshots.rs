use crate::audio::sync::{ActiveSync, SyncKind};
use crate::gpu::renderer::{GpuCore, SwapChainTarget};
use crate::gpu::video_bg::VideoBgDecoder;
use crate::notch_win::DynamicIslandWindow;
use crate::ui;
use crate::ui::state_ui::{ActiveModal, AppUiState, AppView, DockPopover, HitId, HitZone, SettingsTab};
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Dxgi::DXGI_PRESENT;

pub(crate) struct VerifyContext<'a> {
    pub gpu: &'a mut GpuCore,
    pub main_target: &'a mut SwapChainTarget,
    pub state: &'a mut AppUiState,
    pub main_hits: &'a mut Vec<HitZone>,
    pub notch: &'a mut Option<DynamicIslandWindow>,
    pub notch_cls_name: &'static str,
    pub hinstance: HMODULE,
    pub main_hwnd: HWND,
    pub main_dpr: f32,
    pub video: &'a VideoBgDecoder,
    pub video_frame_seq: &'a mut u64,
}

impl<'a> VerifyContext<'a> {
    fn render_and_capture(&mut self, out_path: &Path) {
        *self.main_hits = ui::render_main_window(self.gpu, self.main_target, self.state, 0);
        let _ = self.gpu.capture_backbuffer_png(self.main_target, out_path);
        unsafe {
            let _ = self.main_target.swap_chain.Present(1, DXGI_PRESENT(0));
        }
    }

    fn resize_dip(&mut self, w_dip: f32, h_dip: f32) -> bool {
        let cw = (w_dip * self.main_dpr).round() as u32;
        let ch = (h_dip * self.main_dpr).round() as u32;
        self.gpu
            .resize_target(self.main_target, cw, ch, self.main_dpr, false, true)
            .is_ok()
    }
}

pub(crate) fn run_screenshot_verification(ctx: &mut VerifyContext<'_>, out_dir: &Path) {
    let _ = std::fs::create_dir_all(out_dir);

    // Prepare rich sample playback sync state for realistic screenshots
    ctx.state.persisted.last_surah = 18;
    ctx.state.reader_active_surah = 18;
    ctx.state.is_playing = true;
    ctx.state.position_secs = 842.0;
    ctx.state.duration_secs = 2933.0;
    ctx.state.persisted.repeat_mode = "auto_next".into();
    ctx.state.ab_loop = None;
    ctx.state.sync_engine.kind = SyncKind::Word;
    ctx.state.active_sync = Some(ActiveSync {
        ayah_num: 12,
        word_index: Some(4),
        ayah_progress: 0.45,
    });
    // Simulate pointer near Play/Dock + water ripples across ocean scene for home.png verification
    ctx.state.persisted.background_id = "underwater_photo_2".into();
    crate::apply_background_source(ctx.state, ctx.gpu, ctx.video);
    ctx.state.pointer_dip = [1124.0, 396.0];
    ctx.state.smooth_pointer_dip = ctx.state.pointer_dip;
    ctx.state.emit_water_ripple(460.0, 290.0, 1.15);
    ctx.state.emit_water_ripple(790.0, 420.0, 0.95);
    for r in &mut ctx.state.water_ripples {
        if r[3] > 0.01 {
            r[2] -= 0.28;
        }
    }
    for _ in 0..8 {
        *ctx.main_hits = ui::render_main_window(ctx.gpu, ctx.main_target, ctx.state, 0);
        let _ = ctx.state.step_magnetic_springs(0.016);
    }
    ctx.render_and_capture(&out_dir.join("home.png"));
    ctx.state.water_ripples = [[0.0, 0.0, -10.0, 0.0]; 8];

    // Repeat-One with A-B Loop & live Seek Hover Timestamp/Ayah Pill
    ctx.state.persisted.repeat_mode = "repeat_one".into();
    ctx.state.ab_loop = Some((600.0, Some(1350.0)));
    if let Some(hz) = ctx.main_hits.iter().find(|h| h.id == HitId::SeekSlider) {
        ctx.state.pointer_dip = [hz.x + hz.w * 0.48, hz.y + hz.h * 0.5];
    } else {
        ctx.state.pointer_dip = [640.0, 760.0];
    }
    ctx.state.smooth_pointer_dip = ctx.state.pointer_dip;
    ctx.render_and_capture(&out_dir.join("repeat_one_ab_loop.png"));

    // Repeat-Off state
    ctx.state.persisted.repeat_mode = "stop_end".into();
    ctx.state.ab_loop = None;
    ctx.state.pointer_dip = [-100.0, -100.0];
    ctx.state.smooth_pointer_dip = ctx.state.pointer_dip;
    ctx.render_and_capture(&out_dir.join("repeat_off.png"));

    // Show RepeatOne inside Dynamic Island capture as well
    ctx.state.persisted.repeat_mode = "repeat_one".into();

    // Dynamic Island collapsed & expanded (3 pages) screenshots directly from Composition swapchain!
    let had_notch = ctx.notch.is_some();
    let verify_notch = ctx.notch.take().or_else(|| {
        DynamicIslandWindow::create(
            ctx.notch_cls_name,
            ctx.hinstance,
            ctx.main_hwnd,
            ctx.gpu,
            ctx.main_dpr,
        )
        .ok()
    });
    if let Some(mut notch) = verify_notch {
        notch.visible = true;
        ctx.state.notch_expanded = false;
        ctx.state.notch_page = 0;
        ctx.state.notch_page_spring.value = 0.0;
        ctx.state.notch_page_spring.target = 0.0;
        for sp in [
            &mut ctx.state.notch_w_spring,
            &mut ctx.state.notch_h_spring,
            &mut ctx.state.notch_morph,
        ] {
            sp.value = 0.0;
            sp.target = 0.0;
            sp.velocity = 0.0;
        }
        notch.update_bounds_and_render_capture(
            ctx.gpu,
            ctx.main_hwnd,
            ctx.state,
            ctx.main_dpr,
            Some(&out_dir.join("notch_collapsed.png")),
        );

        ctx.state.notch_expanded = true;
        for sp in [
            &mut ctx.state.notch_w_spring,
            &mut ctx.state.notch_h_spring,
            &mut ctx.state.notch_morph,
        ] {
            sp.value = 1.0;
            sp.target = 1.0;
            sp.velocity = 0.0;
        }
        notch.update_bounds_and_render_capture(
            ctx.gpu,
            ctx.main_hwnd,
            ctx.state,
            ctx.main_dpr,
            Some(&out_dir.join("notch_expanded.png")),
        );

        ctx.state.notch_page = 1;
        ctx.state.notch_page_spring.value = 1.0;
        ctx.state.notch_page_spring.target = 1.0;
        notch.update_bounds_and_render_capture(
            ctx.gpu,
            ctx.main_hwnd,
            ctx.state,
            ctx.main_dpr,
            Some(&out_dir.join("notch_prayer.png")),
        );

        ctx.state.notch_page = 2;
        ctx.state.notch_page_spring.value = 2.0;
        ctx.state.notch_page_spring.target = 2.0;
        notch.update_bounds_and_render_capture(
            ctx.gpu,
            ctx.main_hwnd,
            ctx.state,
            ctx.main_dpr,
            Some(&out_dir.join("notch_ambience.png")),
        );

        ctx.state.notch_page = 0;
        ctx.state.notch_page_spring.value = 0.0;
        ctx.state.notch_page_spring.target = 0.0;
        if had_notch {
            *ctx.notch = Some(notch);
        }
    }

    // Reader screenshot
    ctx.state.view = AppView::Reader;
    ctx.state.reader_active_surah = 19;
    ctx.state.persisted.last_surah = 19;
    ctx.state.active_sync = Some(ActiveSync {
        ayah_num: 4,
        word_index: Some(3),
        ayah_progress: 0.55,
    });
    ctx.render_and_capture(&out_dir.join("reader.png"));

    // Sidebar open alongside Reader (proving push-aside prevents any text overlap!)
    ctx.state.sidebar_open = true;
    ctx.state.sidebar_anim.value = 1.0;
    ctx.state.sidebar_anim.target = 1.0;
    ctx.render_and_capture(&out_dir.join("sidebar_open.png"));
    ctx.state.sidebar_open = false;
    ctx.state.sidebar_anim.value = 0.0;
    ctx.state.sidebar_anim.target = 0.0;

    // Khatma & Hifz views (+ Progressive Word Hiding, Adhkar, and Share Ayah Card!)
    ctx.state.view = AppView::Khatma;
    ctx.render_and_capture(&out_dir.join("khatma.png"));
    ctx.state.view = AppView::Hifz;
    ctx.state.hifz.hide_mode = crate::audio::hifz::HifzHideMode::PartialWords;
    ctx.state.hifz.hide_ratio = 0.6;
    ctx.render_and_capture(&out_dir.join("hifz.png"));
    ctx.state.hifz.hide_mode = crate::audio::hifz::HifzHideMode::Off;
    ctx.state.view = AppView::Adhkar;
    ctx.render_and_capture(&out_dir.join("adhkar.png"));
    ctx.state.view = AppView::Reader;
    ctx.state.tafsir_surah = 18;
    ctx.state.tafsir_ayah = 10;
    ctx.state.active_modal = ActiveModal::ShareCard;
    ctx.render_and_capture(&out_dir.join("share_card.png"));
    ctx.state.active_modal = ActiveModal::None;

    // Prayer Horizon Dial screenshot
    ctx.state.view = AppView::Prayer;
    ctx.render_and_capture(&out_dir.join("prayer.png"));

    // Popover Surah Picker screenshot (proving subtitle strip hides & clean popover)
    ctx.state.view = AppView::Home;
    ctx.state.persisted.last_surah = 18;
    ctx.state.active_popover = DockPopover::SurahPicker;
    ctx.render_and_capture(&out_dir.join("popover_surahs.png"));
    ctx.state.active_popover = DockPopover::Volume;
    ctx.render_and_capture(&out_dir.join("popover_volume.png"));
    ctx.state.active_popover = DockPopover::AmbientMixer;
    ctx.render_and_capture(&out_dir.join("popover_ambient.png"));
    ctx.state.active_popover = DockPopover::DownloadManager;
    ctx.render_and_capture(&out_dir.join("popover_downloads.png"));
    ctx.state.active_popover = DockPopover::SleepTimer;
    ctx.render_and_capture(&out_dir.join("popover_sleep.png"));

    // Worst-case Reciter Styles popover (reciter with the highest variant count, >= 6 variants!)
    let saved_rec_id = ctx.state.persisted.last_reciter_id.clone();
    let max_var_rec_id = ctx
        .state
        .reciters
        .iter()
        .max_by_key(|r| {
            ctx.state
                .reciters
                .iter()
                .filter(|x| x.reciter_key == r.reciter_key)
                .count()
        })
        .map(|r| r.id.clone());
    if let Some(ref rid) = max_var_rec_id {
        ctx.state.persisted.last_reciter_id = rid.clone();
    }
    ctx.state.persisted.last_surah = 1;
    ctx.state.position_secs = 6.0;
    ctx.state.duration_secs = 8716.0;
    ctx.state.reciter_styles_scroll_y = 0.0;
    ctx.state.active_popover = DockPopover::ReciterStyles;
    ctx.render_and_capture(&out_dir.join("popover_variants_6.png"));
    ctx.state.active_popover = DockPopover::None;
    ctx.state.persisted.last_reciter_id = saved_rec_id.clone();
    ctx.state.persisted.last_surah = 18;
    ctx.state.position_secs = 842.0;
    ctx.state.duration_secs = 2933.0;

    // Long Ayah (Ayat Al-Kursi 2:255) Tafsir & Share Card screenshots
    ctx.state.view = AppView::Reader;
    ctx.state.tafsir_surah = 2;
    ctx.state.tafsir_ayah = 255;
    ctx.state.tafsir_scroll_y = 0.0;
    let long_tafsir = "الله الذي لا معبود بحق سواه، الحيّ حياةً كاملة دائمة، القيّوم القائم على تدبير خلقه كلّهم. لا تأخذه سنة ولا نوم، له ملك السماوات والأرض وما فيهما. ".repeat(8);
    ctx.state
        .tafsir_cache
        .entry(2)
        .or_default()
        .insert(255, long_tafsir);
    ctx.state.active_modal = ActiveModal::Tafsir;
    ctx.render_and_capture(&out_dir.join("tafsir_long_ayah.png"));
    ctx.state.active_modal = ActiveModal::ShareCard;
    ctx.render_and_capture(&out_dir.join("share_card_long_ayah.png"));
    ctx.state.active_modal = ActiveModal::None;
    ctx.state.view = AppView::Home;

    // Reciters Modal screenshot
    ctx.state.active_modal = ActiveModal::Reciters;
    ctx.render_and_capture(&out_dir.join("reciters_modal.png"));

    // Settings Modal screenshots (Themes tab, Backgrounds tab, Reading & Sync tab)
    ctx.state.active_modal = ActiveModal::Settings;
    ctx.state.settings_tab = SettingsTab::Themes;
    ctx.state.settings_scroll_y = 0.0;
    ctx.render_and_capture(&out_dir.join("settings.png"));

    ctx.state.settings_tab = SettingsTab::Backgrounds;
    ctx.state.settings_scroll_y = 0.0;
    let _ = ui::render_main_window(ctx.gpu, ctx.main_target, ctx.state, 0);
    let dl_thumbs = Instant::now() + Duration::from_millis(550);
    while Instant::now() < dl_thumbs {
        ctx.gpu.poll_decoded_thumbs();
        std::thread::sleep(Duration::from_millis(16));
    }
    ctx.render_and_capture(&out_dir.join("settings_backgrounds.png"));

    ctx.state.settings_tab = SettingsTab::ReadingSync;
    ctx.state.settings_scroll_y = 0.0;
    ctx.render_and_capture(&out_dir.join("settings_reading.png"));

    // Zen Fullscreen mode screenshot (verifying Ayah, word highlight, scrim, and mini HUD!)
    ctx.state.active_modal = ActiveModal::None;
    ctx.state.persisted.last_surah = 18;
    ctx.state.active_sync = Some(ActiveSync {
        ayah_num: 12,
        word_index: Some(4),
        ayah_progress: 0.45,
    });
    ctx.state.zen_mode = true;
    ctx.state.pointer_dip = [640.0, 360.0];
    ctx.state.zen_card_w = 0.0;
    ctx.state.zen_card_h = 0.0;
    ctx.state.zen_hud_until = Instant::now() + Duration::from_secs(5);
    ctx.render_and_capture(&out_dir.join("zen_fullscreen.png"));
    ctx.state.zen_mode = false;

    // Regression captures: Surah Al-A'raf 7:3 waqf mark (no dotted circle, no outer ring) & hero descender clearance
    let prev_breathe = ctx.state.persisted.breathing_focus_enabled;
    ctx.state.persisted.last_surah = 7;
    ctx.state.active_sync = Some(ActiveSync {
        ayah_num: 3,
        word_index: None,
        ayah_progress: 0.0,
    });
    ctx.state.persisted.breathing_focus_enabled = true;
    ctx.state.zen_mode = true;
    ctx.state.zen_card_w = 0.0;
    ctx.state.zen_card_h = 0.0;
    ctx.state.zen_hud_until = Instant::now() + Duration::from_secs(5);
    ctx.render_and_capture(&out_dir.join("zen_waqf_araf.png"));
    ctx.state.zen_mode = false;
    ctx.state.persisted.breathing_focus_enabled = prev_breathe;

    ctx.state.view = AppView::Home;
    ctx.render_and_capture(&out_dir.join("home_araf_check.png"));
    ctx.state.persisted.last_surah = 18;
    ctx.state.active_sync = Some(ActiveSync {
        ayah_num: 12,
        word_index: Some(4),
        ayah_progress: 0.45,
    });

    // Live Video Background frame verification screenshot (city_lighthouse_beam .mp4!)
    ctx.state.active_modal = ActiveModal::None;
    ctx.state.persisted.background_id = "city_lighthouse_beam".into();
    crate::apply_background_source(ctx.state, ctx.gpu, ctx.video);
    let dl_vid = Instant::now() + Duration::from_millis(1200);
    while Instant::now() < dl_vid {
        if ctx.video.frame_seq.load(std::sync::atomic::Ordering::Relaxed) >= 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let gpu_ref = &mut *ctx.gpu;
    ctx.video
        .read_latest_if_newer(ctx.video_frame_seq, |w, h, bgra| {
            gpu_ref.upload_bg_rgba(w, h, bgra);
            gpu_ref.set_bg_key_raw("__video_live__");
        });
    ctx.render_and_capture(&out_dir.join("video_bg_live.png"));
    ctx.video.set_source(None);
    ctx.state.persisted.background_id = "underwater_photo_2".into();
    crate::apply_background_source(ctx.state, ctx.gpu, ctx.video);

    // Vinyl Gold Theme & Emerald Island Theme screenshots
    ctx.state.active_modal = ActiveModal::None;
    ctx.state.persisted.ui_theme = "vinyl_studio".into();
    ctx.render_and_capture(&out_dir.join("theme_vinyl.png"));

    ctx.state.persisted.ui_theme = "island_split".into();
    ctx.render_and_capture(&out_dir.join("theme_emerald.png"));

    // 3D Vintage Mushaf & Help/FAQ Modal verification screenshots at 1280x800
    ctx.state.persisted.ui_theme = "liquid_glass".into();
    ctx.state.persisted.repeat_mode = "auto_next".into();
    if ctx.resize_dip(1280.0, 800.0) {
        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Mushaf3D;
        ctx.state.mushaf3d_page = 293;
        ctx.state.mushaf3d_flip.value = 0.0;
        ctx.state.mushaf3d_flip.target = 0.0;
        ctx.render_and_capture(&out_dir.join("mushaf_3d.png"));

        ctx.state.view = AppView::Home;
        ctx.state.active_modal = ActiveModal::HelpGuide;
        ctx.state.help_tab = 0;
        ctx.render_and_capture(&out_dir.join("help_guide.png"));
        ctx.state.help_tab = 4;
        ctx.state.help_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("help_support.png"));
        ctx.state.help_tab = 0;
        ctx.state.active_modal = ActiveModal::None;
    }

    // --- Expanded Resolution Matrix (1440x900, 1280x720, 880x600) ---
    ctx.state.pointer_dip = [-100.0, -100.0];
    ctx.state.smooth_pointer_dip = ctx.state.pointer_dip;

    // 1. 1440x900 (Full Desktop)
    if ctx.resize_dip(1440.0, 900.0) {
        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Home;
        ctx.state.persisted.last_surah = 18;
        ctx.state.active_sync = Some(ActiveSync {
            ayah_num: 12,
            word_index: Some(4),
            ayah_progress: 0.45,
        });
        ctx.render_and_capture(&out_dir.join("home_1440x900.png"));

        ctx.state.view = AppView::Reader;
        ctx.state.reader_active_surah = 18;
        ctx.state.reader_scroll_y = 0.0;
        ctx.state.active_sync = Some(ActiveSync {
            ayah_num: 1,
            word_index: Some(2),
            ayah_progress: 0.45,
        });
        ctx.render_and_capture(&out_dir.join("reader_1440x900.png"));

        ctx.state.view = AppView::Mushaf3D;
        ctx.state.mushaf3d_page = 293;
        ctx.render_and_capture(&out_dir.join("mushaf3d_1440x900.png"));

        ctx.state.view = AppView::Khatma;
        ctx.render_and_capture(&out_dir.join("khatma_1440x900.png"));

        ctx.state.view = AppView::Hifz;
        ctx.render_and_capture(&out_dir.join("hifz_1440x900.png"));

        ctx.state.view = AppView::Prayer;
        ctx.render_and_capture(&out_dir.join("prayer_1440x900.png"));

        ctx.state.view = AppView::Home;
        ctx.state.active_modal = ActiveModal::Settings;
        ctx.state.settings_tab = SettingsTab::ReadingSync;
        ctx.state.settings_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("settings_1440x900.png"));

        ctx.state.active_modal = ActiveModal::HelpGuide;
        ctx.state.help_tab = 0;
        ctx.state.help_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("help_1440x900.png"));

        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Home;
        ctx.state.sidebar_open = true;
        ctx.state.sidebar_anim.value = 1.0;
        ctx.state.sidebar_anim.target = 1.0;
        ctx.render_and_capture(&out_dir.join("sidebar_glass_check.png"));
        ctx.state.sidebar_open = false;
        ctx.state.sidebar_anim.value = 0.0;
        ctx.state.sidebar_anim.target = 0.0;

        ctx.state.active_modal = ActiveModal::None;
        ctx.state.zen_mode = true;
        ctx.state.zen_card_w = 0.0;
        ctx.state.zen_card_h = 0.0;
        ctx.state.zen_hud_until = Instant::now() + Duration::from_secs(5);
        ctx.render_and_capture(&out_dir.join("zen_1440x900.png"));
        ctx.state.zen_mode = false;
    }

    // 2. 1280x720 (HD Laptop)
    if ctx.resize_dip(1280.0, 720.0) {
        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Home;
        ctx.render_and_capture(&out_dir.join("home_1280x720.png"));

        ctx.state.view = AppView::Reader;
        ctx.state.reader_active_surah = 18;
        ctx.state.reader_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("reader_1280x720.png"));

        ctx.state.view = AppView::Mushaf3D;
        ctx.state.mushaf3d_page = 293;
        ctx.render_and_capture(&out_dir.join("mushaf3d_1280x720.png"));
    }

    // 3. 880x600 (Compact Minimum Window)
    if ctx.resize_dip(880.0, 600.0) {
        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Home;
        ctx.render_and_capture(&out_dir.join("compact_880x600.png"));

        ctx.state.view = AppView::Reader;
        ctx.state.reader_active_surah = 18;
        ctx.state.reader_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("reader_880x600.png"));

        ctx.state.view = AppView::Mushaf3D;
        ctx.state.mushaf3d_page = 293;
        ctx.render_and_capture(&out_dir.join("mushaf3d_880x600.png"));

        ctx.state.view = AppView::Hifz;
        ctx.render_and_capture(&out_dir.join("hifz_880x600.png"));

        ctx.state.view = AppView::Prayer;
        ctx.render_and_capture(&out_dir.join("prayer_880x600.png"));

        ctx.state.view = AppView::Home;
        ctx.state.active_modal = ActiveModal::Settings;
        ctx.state.settings_tab = SettingsTab::ReadingSync;
        ctx.state.settings_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("settings_880x600.png"));

        // Narrow Adhkar with Sidebar open (exercises pw < 640 responsive branch!)
        ctx.state.active_modal = ActiveModal::None;
        ctx.state.view = AppView::Adhkar;
        ctx.state.sidebar_open = true;
        ctx.state.sidebar_anim.value = 1.0;
        ctx.state.sidebar_anim.target = 1.0;
        ctx.render_and_capture(&out_dir.join("adhkar_880x600.png"));
        ctx.state.sidebar_open = false;
        ctx.state.sidebar_anim.value = 0.0;
        ctx.state.sidebar_anim.target = 0.0;

        // Narrow Reciters modal (2-column grid + scrollbar!)
        ctx.state.view = AppView::Home;
        ctx.state.active_modal = ActiveModal::Reciters;
        ctx.state.reciters_scroll_y = 0.0;
        ctx.render_and_capture(&out_dir.join("reciters_880x600.png"));
        ctx.state.active_modal = ActiveModal::None;

        // Worst-case Reciter Styles popover at minimum 880x600 window
        if let Some(ref rid) = max_var_rec_id {
            ctx.state.persisted.last_reciter_id = rid.clone();
        }
        ctx.state.persisted.last_surah = 1;
        ctx.state.position_secs = 6.0;
        ctx.state.duration_secs = 8716.0;
        ctx.state.reciter_styles_scroll_y = 0.0;
        ctx.state.active_popover = DockPopover::ReciterStyles;
        ctx.render_and_capture(&out_dir.join("popover_variants_880x600.png"));
        ctx.state.active_popover = DockPopover::None;
        ctx.state.persisted.last_reciter_id = saved_rec_id;
    }
}
