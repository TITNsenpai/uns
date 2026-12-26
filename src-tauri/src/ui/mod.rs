pub mod adhkar_view;
pub mod chrome;
pub mod features_view;
pub mod help_modal;
pub mod home_view;
pub mod icons;
pub mod mushaf3d_view;
pub mod reader_view;
pub mod settings_modal;
pub mod share_card;
pub mod state_ui;
pub mod theme;
pub mod widgets;

use crate::data::backgrounds_meta::find_background;
use crate::gpu::renderer::{GlassConstants, GpuCore, SceneConstants, SwapChainTarget};
use crate::ui::state_ui::{ActiveModal, AppUiState, AppView, HitZone};
use crate::ui::theme::palette_for;
use crate::ui::widgets::DrawCtx;

pub fn update_banner_offset(state: &AppUiState) -> f32 {
    if state.active_modal != ActiveModal::None {
        return 0.0;
    }
    let Some(ref upd) = state.available_update else {
        return 0.0;
    };
    let dismissed = state.persisted.dismissed_update_version.as_deref() == Some(upd.version.as_str());
    if dismissed { 0.0 } else { 34.0 }
}

pub fn sync_kind_badge(kind: crate::audio::sync::SyncKind) -> Option<&'static str> {
    match kind {
        crate::audio::sync::SyncKind::Word => Some("تزامن كلمة بكلمة"),
        crate::audio::sync::SyncKind::Ayah => Some("تتبع الآيات"),
        crate::audio::sync::SyncKind::Vad => Some("تتبع صوتي ذكي"),
        crate::audio::sync::SyncKind::Estimated => Some("تتبع تقديري"),
        crate::audio::sync::SyncKind::None => None,
    }
}

pub fn render_main_window(
    gpu: &mut GpuCore,
    target: &SwapChainTarget,
    state: &mut AppUiState,
    scene_mode_override: i32,
) -> Vec<HitZone> {
    let w = target.width as f32 / target.dpr.max(0.5);
    let h = target.height as f32 / target.dpr.max(0.5);
    let pal = palette_for(&state.persisted.ui_theme);
    let is_glass = pal.id == theme::UiThemeId::LiquidGlass;
    let time_sec = state.start_instant.elapsed().as_secs_f32();
    let pointer = state.pointer_dip;

    state.frame_counter = state.frame_counter.wrapping_add(1);
    let mut mag_springs = std::mem::take(&mut state.mag_springs);

    // Pass 1: Collect Liquid Glass lenses without drawing D2D yet
    let mut lens_ctx = DrawCtx {
        gpu,
        theme: pal,
        lenses: Vec::with_capacity(48),
        hits: Vec::new(),
        mag_springs,
        frame_counter: state.frame_counter,
        low_ram_mode: state.persisted.low_ram_mode,
        pointer,
        time_sec,
        is_glass_mode: is_glass,
        pass_lenses_only: true,
    };
    draw_all_layers(&mut lens_ctx, state, w, h);
    let lenses = lens_ctx.lenses;
    mag_springs = lens_ctx.mag_springs;

    let preset = find_background(&state.persisted.background_id);
    let scene_cb = SceneConstants {
        res_dip: [w, h],
        img_size: gpu.bg_size,
        dpr: target.dpr,
        time: time_sec,
        pointer_dip: state.smooth_pointer_dip,
        brightness: state.persisted.bg_brightness as f32,
        scene_mode: scene_mode_override,
        low_ram: if state.persisted.low_ram_mode { 1 } else { 0 },
        _pad: 0.0,
        ripples: state.water_ripples,
    };
    let glass_cb = GlassConstants {
        pixel_res: [target.width as f32, target.height as f32],
        dpr_glass: target.dpr,
        glass_intensity: state.persisted.glass_intensity as f32,
        pointer_glass: state.smooth_pointer_dip,
        blur_scale: if state.persisted.low_ram_mode || !is_glass { 0.0 } else { 1.0 },
        lens_count: lenses.len().min(64) as i32,
        theme_tint: pal.glass_tint,
        theme_rim: pal.glass_rim,
        ..Default::default()
    };
    let _ = preset;

    gpu.render_liquid_glass_pass(target, scene_cb, glass_cb, &lenses);

    // Pass 2: Crisp Direct2D + DirectWrite vector overlay directly over GPU backbuffer
    gpu.begin_d2d(target, false);
    gpu.set_identity_transform();
    let mut draw_ctx = DrawCtx {
        gpu,
        theme: pal,
        lenses: Vec::new(),
        hits: Vec::with_capacity(140),
        mag_springs,
        frame_counter: state.frame_counter,
        low_ram_mode: state.persisted.low_ram_mode,
        pointer,
        time_sec,
        is_glass_mode: is_glass,
        pass_lenses_only: false,
    };
    draw_all_layers(&mut draw_ctx, state, w, h);
    let hits = draw_ctx.hits;
    state.mag_springs = draw_ctx.mag_springs;
    gpu.end_d2d();

    hits
}

fn draw_all_layers(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let settings_open = state.active_modal == ActiveModal::Settings;
    let inline_tafsir = state.active_modal == ActiveModal::Tafsir
        && state.view == AppView::Reader
        && !state.sidebar_open
        && w >= 1060.0;
    let blocking_modal = state.active_modal != ActiveModal::None && !settings_open && !inline_tafsir;
    // When sidebar drawer opens from the right (w - 82 - 330 = w - 412), shrink stage width to prevent any overlap
    let stage_w = (w - state.sidebar_anim.value * 412.0).max(440.0).min(w);

    if !state.zen_mode && !blocking_modal {
        if settings_open {
            settings_modal::draw_settings_modal(ctx, state, stage_w, h);
        } else {
            match state.view {
                AppView::Home => home_view::draw_home_view(ctx, state, stage_w, h),
                AppView::Reader => reader_view::draw_reader_view(ctx, state, stage_w, h),
                AppView::Mushaf3D => mushaf3d_view::draw_mushaf3d_view(ctx, state, stage_w, h),
                AppView::Khatma => features_view::draw_khatma_view(ctx, state, stage_w, h),
                AppView::Hifz => features_view::draw_hifz_view(ctx, state, stage_w, h),
                AppView::Adhkar => adhkar_view::draw_adhkar_view(ctx, state, stage_w, h),
                AppView::Prayer => features_view::draw_prayer_view(ctx, state, stage_w, h),
            }
        }
        features_view::draw_sidebar_drawer(ctx, state, w, h);
    }

    if !blocking_modal {
        chrome::draw_chrome_and_dock(ctx, state, w, h);
    }

    match state.active_modal {
        ActiveModal::None | ActiveModal::Settings => {}
        ActiveModal::Reciters => features_view::draw_reciters_modal(ctx, state, w, h),
        ActiveModal::Tafsir if !inline_tafsir => reader_view::draw_tafsir_modal(ctx, state, w, h),
        ActiveModal::Tafsir => {}
        ActiveModal::Playlist => reader_view::draw_playlist_modal(ctx, state, w, h),
        ActiveModal::AmbientLock => settings_modal::draw_ambient_lock_screen(ctx, state, w, h),
        ActiveModal::HelpGuide => help_modal::draw_help_guide_modal(ctx, state, w, h),
        ActiveModal::ShareCard => share_card::draw_share_card_modal(ctx, state, w, h),
    }
}
