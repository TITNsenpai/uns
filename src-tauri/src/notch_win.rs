use crate::data::prayer::format_countdown_ar;
use crate::data::quran::{clean_surah_title, QuranDataset};
use crate::data::reciter_meta::{get_reciter_profile, get_variant_short_label};
use crate::data::to_arabic_digits;
use crate::gpu::renderer::{GpuCore, SwapChainTarget};
use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{
    format_mm_ss, repeat_mode_visuals, step_spring_map, AppUiState, HitId, HitZone, MagneticSpring,
};
use crate::ui::theme::palette_for;
use crate::ui::widgets::{word_u16_range, DrawCtx};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use windows::core::{Interface, HSTRING};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::{IDXGIDevice, DXGI_PRESENT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetForegroundWindow, GetWindowRect, IsWindowVisible, SetWindowPos,
    ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

pub const NOTCH_MINIMAL_W: f32 = 142.0;
pub const NOTCH_MINIMAL_H: f32 = 24.0;
pub const NOTCH_COLLAPSED_W: f32 = 268.0;
pub const NOTCH_COLLAPSED_H: f32 = 34.0;
pub const NOTCH_EXPANDED_W: f32 = 436.0;
pub const NOTCH_EXPANDED_H: f32 = 242.0;
pub const NOTCH_FIXED_CANVAS_W: f32 = NOTCH_EXPANDED_W + 32.0;
pub const NOTCH_FIXED_CANVAS_H: f32 = NOTCH_EXPANDED_H + 28.0;

#[inline]
fn fade(mut col: [f32; 4], alpha: f32) -> [f32; 4] {
    col[3] *= alpha.clamp(0.0, 1.0);
    col
}

/// Signed-distance rounded-rectangle inclusion test for click-through `WM_NCHITTEST` (`HTCLIENT` vs `HTTRANSPARENT`).
pub fn point_in_rounded_rect(px: f32, py: f32, rx: f32, ry: f32, rw: f32, rh: f32, r: f32) -> bool {
    if rw <= 0.0 || rh <= 0.0 {
        return false;
    }
    let rad = r.clamp(0.0, rw.min(rh) * 0.5);
    let hw = rw * 0.5;
    let hh = rh * 0.5;
    let cx = rx + hw;
    let cy = ry + hh;
    let dx = (px - cx).abs();
    let dy = (py - cy).abs();
    if dx > hw || dy > hh {
        return false;
    }
    let ix = hw - rad;
    let iy = hh - rad;
    if dx <= ix || dy <= iy {
        return true;
    }
    let kx = dx - ix;
    let ky = dy - iy;
    kx * kx + ky * ky <= rad * rad
}

pub struct DynamicIslandWindow {
    pub hwnd: HWND,
    pub owner_hwnd: HWND,
    pub dcomp_dev: IDCompositionDevice,
    pub dcomp_target: IDCompositionTarget,
    pub dcomp_visual: IDCompositionVisual,
    pub sc_target: SwapChainTarget,
    pub hits: Vec<HitZone>,
    pub pointer_dip: [f32; 2],
    pub mag_springs: HashMap<HitId, MagneticSpring>,
    pub frame_counter: u64,
    pub cur_win_w_dip: f32,
    pub cur_win_h_dip: f32,
    pub live_pill_rect: [f32; 5],
    pub collapse_cooldown_until: Instant,
    pub last_render_at: Instant,
    pub dirty: bool,
    last_dpr: f32,
    pub visible: bool,
}

impl DynamicIslandWindow {
    pub fn create(
        class_name: &str,
        hinstance: windows::Win32::Foundation::HMODULE,
        main_hwnd: HWND,
        gpu: &GpuCore,
        dpr: f32,
    ) -> Result<Self, String> {
        let fixed_w_dip = NOTCH_FIXED_CANVAS_W;
        let fixed_h_dip = NOTCH_FIXED_CANVAS_H;
        let fixed_w_px = (fixed_w_dip * dpr).round().max(32.0) as u32;
        let fixed_h_px = (fixed_h_dip * dpr).round().max(32.0) as u32;
        let (x_px, y_px) = compute_top_center_xy(main_hwnd, fixed_w_px as i32);
        let cls_h = HSTRING::from(class_name);
        // Keep Dynamic Island popup untitled so Windows Task Manager never lists a second row under Uns
        let title_h = HSTRING::new();

        // Hidden, non-visible unowned dummy owner window so notch_hwnd has GW_OWNER != NULL
        // (preventing .NET/PowerShell Process.MainWindowHandle from picking notch_hwnd)
        // while keeping notch_hwnd independent of main_hwnd minimize state.
        let owner_hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                windows::core::w!("STATIC"),
                &title_h,
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(hinstance.into()),
                None,
            )
        }
        .map_err(|e| format!("CreateWindowExW notch owner failed: {e}"))?;

        let hwnd = match unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
                &cls_h,
                &title_h,
                WS_POPUP,
                x_px,
                y_px,
                fixed_w_px as i32,
                fixed_h_px as i32,
                Some(owner_hwnd),
                None,
                Some(hinstance.into()),
                None,
            )
        } {
            Ok(h) => h,
            Err(e) => {
                unsafe {
                    let _ = DestroyWindow(owner_hwnd);
                }
                return Err(format!("CreateWindowExW notch failed: {e}"));
            }
        };

        let dxgi_dev: IDXGIDevice = gpu.d3d_dev.cast().map_err(|e| format!("IDXGIDevice: {e}"))?;
        let dcomp_dev: IDCompositionDevice =
            unsafe { DCompositionCreateDevice(&dxgi_dev).map_err(|e| format!("DCompositionCreateDevice: {e}"))? };
        let dcomp_target = unsafe {
            dcomp_dev
                .CreateTargetForHwnd(hwnd, true)
                .map_err(|e| format!("CreateTargetForHwnd: {e}"))?
        };
        let dcomp_visual = unsafe {
            dcomp_dev
                .CreateVisual()
                .map_err(|e| format!("CreateVisual: {e}"))?
        };

        let sc_target = gpu.create_composition_target(fixed_w_px, fixed_h_px, dpr)?;
        let sc_unk: windows::core::IUnknown = sc_target.swap_chain.cast().map_err(|e| e.to_string())?;
        unsafe {
            dcomp_visual
                .SetContent(&sc_unk)
                .map_err(|e| format!("SetContent: {e}"))?;
            dcomp_visual
                .SetOffsetX2(0.0)
                .map_err(|e| format!("SetOffsetX: {e}"))?;
            dcomp_target
                .SetRoot(&dcomp_visual)
                .map_err(|e| format!("SetRoot: {e}"))?;
            dcomp_dev.Commit().map_err(|e| format!("Commit: {e}"))?;
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x_px,
                y_px,
                fixed_w_px as i32,
                fixed_h_px as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }

        let init_x = (fixed_w_dip - NOTCH_COLLAPSED_W) * 0.5;
        Ok(Self {
            hwnd,
            owner_hwnd,
            dcomp_dev,
            dcomp_target,
            dcomp_visual,
            sc_target,
            hits: Vec::new(),
            pointer_dip: [fixed_w_dip * 0.5, NOTCH_COLLAPSED_H * 0.5 + 6.0],
            mag_springs: HashMap::new(),
            frame_counter: 0,
            cur_win_w_dip: fixed_w_dip,
            cur_win_h_dip: fixed_h_dip,
            live_pill_rect: [init_x, 6.0, NOTCH_COLLAPSED_W, NOTCH_COLLAPSED_H, 17.0],
            collapse_cooldown_until: Instant::now(),
            last_render_at: Instant::now() - Duration::from_secs(2),
            dirty: true,
            last_dpr: dpr,
            visible: true,
        })
    }

    pub fn client_to_canvas_x(&self, client_x_dip: f32) -> f32 {
        client_x_dip
    }

    pub fn step_springs(&mut self, dt: f32, low_ram: bool) -> bool {
        let moved = step_spring_map(&mut self.mag_springs, self.frame_counter, dt, low_ram);
        if moved {
            self.dirty = true;
        }
        moved
    }

    pub fn trigger_press_impulse(&mut self, id: &HitId, low_ram: bool) {
        self.dirty = true;
        if low_ram {
            return;
        }
        let s = self.mag_springs.entry(id.clone()).or_default();
        s.scale = 0.90;
        s.vscale = -0.35;
        s.impulse = 1.0;
        s.v_impulse = 4.2;
    }

    pub fn set_visible(&mut self, vis: bool) {
        if self.visible == vis {
            return;
        }
        self.visible = vis;
        unsafe {
            if vis {
                let _ = SetWindowPos(
                    self.hwnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE
                        | SWP_SHOWWINDOW
                        | windows::Win32::UI::WindowsAndMessaging::SWP_NOMOVE
                        | windows::Win32::UI::WindowsAndMessaging::SWP_NOSIZE,
                );
            } else {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
        }
    }

    pub fn update_bounds_and_render(
        &mut self,
        gpu: &mut GpuCore,
        main_hwnd: HWND,
        state: &mut AppUiState,
        dpr: f32,
    ) {
        self.update_bounds_and_render_capture(gpu, main_hwnd, state, dpr, None);
    }

    pub fn update_bounds_and_render_capture(
        &mut self,
        gpu: &mut GpuCore,
        main_hwnd: HWND,
        state: &mut AppUiState,
        dpr: f32,
        capture_out: Option<&std::path::Path>,
    ) {
        if !self.visible {
            return;
        }
        let tw = state.notch_w_spring.value.clamp(-0.04, 1.06);
        let th = state.notch_h_spring.value.clamp(-0.04, 1.06);
        let is_minimal = !state.is_playing && !state.notch_hover && !state.notch_expanded;
        let base_w = if is_minimal { NOTCH_MINIMAL_W } else { NOTCH_COLLAPSED_W };
        let base_h = if is_minimal { NOTCH_MINIMAL_H } else { NOTCH_COLLAPSED_H };
        let cur_w = (base_w + (NOTCH_EXPANDED_W - base_w) * tw).clamp(NOTCH_MINIMAL_W, NOTCH_FIXED_CANVAS_W - 12.0);
        let cur_h = (base_h + (NOTCH_EXPANDED_H - base_h) * th).clamp(NOTCH_MINIMAL_H, NOTCH_FIXED_CANVAS_H - 12.0);

        let draw_w_dip = if capture_out.is_some() {
            let cw = cur_w + 18.0;
            let ch = cur_h + 18.0;
            let cw_px = (cw * dpr).round().max(32.0) as u32;
            let ch_px = (ch * dpr).round().max(32.0) as u32;
            if gpu.resize_target(&mut self.sc_target, cw_px, ch_px, dpr, true, false).is_ok() {
                let sc_unk: windows::core::IUnknown = self.sc_target.swap_chain.cast().unwrap();
                unsafe {
                    let _ = self.dcomp_visual.SetContent(&sc_unk);
                    let _ = self.dcomp_visual.SetOffsetX2(0.0);
                    let _ = self.dcomp_dev.Commit();
                }
            }
            cw
        } else {
            let dpr_changed = (dpr - self.last_dpr).abs() > 0.01;
            if dpr_changed {
                let fixed_w_px = (NOTCH_FIXED_CANVAS_W * dpr).round().max(32.0) as u32;
                let fixed_h_px = (NOTCH_FIXED_CANVAS_H * dpr).round().max(32.0) as u32;
                if gpu.resize_target(&mut self.sc_target, fixed_w_px, fixed_h_px, dpr, true, false).is_ok() {
                    let sc_unk: windows::core::IUnknown = self.sc_target.swap_chain.cast().unwrap();
                    unsafe {
                        let _ = self.dcomp_visual.SetContent(&sc_unk);
                        let _ = self.dcomp_visual.SetOffsetX2(0.0);
                    }
                }
                let (x_px, y_px) = compute_top_center_xy(main_hwnd, fixed_w_px as i32);
                unsafe {
                    let _ = SetWindowPos(
                        self.hwnd,
                        Some(HWND_TOPMOST),
                        x_px,
                        y_px,
                        fixed_w_px as i32,
                        fixed_h_px as i32,
                        SWP_NOACTIVATE,
                    );
                    let _ = self.dcomp_dev.Commit();
                }
                self.cur_win_w_dip = NOTCH_FIXED_CANVAS_W;
                self.cur_win_h_dip = NOTCH_FIXED_CANVAS_H;
                self.last_dpr = dpr;
            }
            NOTCH_FIXED_CANVAS_W
        };

        let pal = palette_for(&state.persisted.ui_theme);
        let time_sec = state.start_instant.elapsed().as_secs_f32();
        gpu.begin_d2d(&self.sc_target, true);
        gpu.set_identity_transform();

        self.frame_counter = self.frame_counter.wrapping_add(1);
        let mag_springs = std::mem::take(&mut self.mag_springs);
        let mut ctx = DrawCtx {
            gpu,
            theme: pal,
            lenses: Vec::new(),
            hits: Vec::with_capacity(32),
            mag_springs,
            frame_counter: self.frame_counter,
            low_ram_mode: state.persisted.low_ram_mode,
            pointer: self.pointer_dip,
            time_sec,
            is_glass_mode: true,
            pass_lenses_only: false,
        };
        let pill_rect = draw_notch_content(&mut ctx, state, draw_w_dip, cur_w, cur_h, th);
        self.live_pill_rect = pill_rect;
        self.hits = ctx.hits;
        self.mag_springs = ctx.mag_springs;
        gpu.end_d2d();

        if let Some(p) = capture_out {
            let _ = gpu.capture_backbuffer_png(&self.sc_target, p);
        }

        unsafe {
            let _ = self.sc_target.swap_chain.Present(0, DXGI_PRESENT(0));
            let _ = self.dcomp_dev.Commit();
        }
        self.last_render_at = Instant::now();
        self.dirty = false;
    }

    pub unsafe fn destroy_windows(&mut self) {
        if !self.hwnd.0.is_null() {
            unsafe {
                let _ = DestroyWindow(self.hwnd);
            }
            self.hwnd = HWND::default();
        }
        if !self.owner_hwnd.0.is_null() {
            unsafe {
                let _ = DestroyWindow(self.owner_hwnd);
            }
            self.owner_hwnd = HWND::default();
        }
    }
}

impl Drop for DynamicIslandWindow {
    fn drop(&mut self) {
        unsafe {
            self.destroy_windows();
        }
    }
}

fn draw_spectrum_bars(
    ctx: &mut DrawCtx<'_>,
    x: f32,
    cy: f32,
    count: usize,
    bar_w: f32,
    gap: f32,
    max_h: f32,
    playing: bool,
    low_ram: bool,
    col: [f32; 4],
) {
    let freqs = [5.1f32, 7.6, 6.2, 8.9, 5.7, 7.1];
    let phases = [0.2f32, 1.4, 2.7, 0.9, 3.3, 1.9];
    for i in 0..count {
        let f = freqs[i % freqs.len()];
        let ph = phases[i % phases.len()];
        let norm = if playing && !low_ram {
            let s1 = (ctx.time_sec * f + ph).sin() * 0.5 + 0.5;
            let s2 = (ctx.time_sec * (f * 1.47) + ph * 1.6).cos() * 0.5 + 0.5;
            (0.24 + 0.76 * (s1 * 0.62 + s2 * 0.38)).clamp(0.18, 1.0)
        } else if playing {
            [0.42, 0.78, 0.96, 0.62, 0.84, 0.48][i % 6]
        } else {
            0.22
        };
        let bh = (3.4 + norm * (max_h - 3.4)).max(3.4);
        let bx = x + i as f32 * (bar_w + gap);
        ctx.gpu.fill_rounded(bx, cy - bh * 0.5, bar_w, bh, bar_w * 0.5, col);
    }
}

fn draw_notch_content(
    ctx: &mut DrawCtx<'_>,
    state: &AppUiState,
    canvas_w: f32,
    pill_w: f32,
    pill_h: f32,
    morph_h: f32,
) -> [f32; 5] {
    let t_vis = morph_h.clamp(0.0, 1.0);
    let x = (canvas_w - pill_w) * 0.5;
    let y = 6.0;
    let radius = (17.0 + 9.0 * t_vis).min(pill_h * 0.5);

    // 3-step concentric soft drop shadow (clean depth, zero muddy single halo)
    ctx.gpu.fill_rounded(x - 4.0, y + 6.0, pill_w + 8.0, pill_h + 4.0, radius + 4.0, [0.0, 0.0, 0.0, 0.06]);
    ctx.gpu.fill_rounded(x - 2.0, y + 3.5, pill_w + 4.0, pill_h + 2.0, radius + 2.0, [0.0, 0.0, 0.0, 0.11]);
    ctx.gpu.fill_rounded(x - 1.0, y + 1.5, pill_w + 2.0, pill_h + 1.0, radius + 1.0, [0.0, 0.0, 0.0, 0.18]);

    // Deep OLED obsidian glass shell + neutral 1px hairline border
    ctx.gpu.fill_rounded(x, y, pill_w, pill_h, radius, [0.045, 0.058, 0.086, 0.96]);
    ctx.gpu.draw_line(
        x + radius * 0.65,
        y + 1.0,
        x + pill_w - radius * 0.65,
        y + 1.0,
        1.0,
        [1.0, 1.0, 1.0, 0.06],
    );
    ctx.gpu.stroke_rounded(x, y, pill_w, pill_h, radius, 1.0, [1.0, 1.0, 1.0, 0.14]);

    let collapsed_alpha = (1.0 - t_vis * 2.5).clamp(0.0, 1.0);
    let expanded_alpha = ((t_vis - 0.28) / 0.50).clamp(0.0, 1.0);

    if t_vis < 0.35 {
        ctx.add_hit(HitId::NotchToggleExpand, x, y, pill_w, pill_h, None, true);
    } else {
        ctx.add_hit(HitId::None, x, y, pill_w, pill_h, None, false);
    }

    let cur_rec = state.current_reciter();
    let prof = get_reciter_profile(cur_rec);
    let cur_surah = state.quran.surah_by_number(state.persisted.last_surah);
    let surah_clean = clean_surah_title(&cur_surah.name);

    ctx.gpu.push_clip(x + 2.0, y + 2.0, (pill_w - 4.0).max(40.0), (pill_h - 4.0).max(20.0));

    // --- 1. Minimal (142x24) or Collapsed Compact Pill (268x34) ---
    if collapsed_alpha > 0.02 {
        let minimal_pill = pill_w < 190.0;
        let bar_spec_col = fade([0.92, 0.78, 0.44, 0.95], collapsed_alpha);
        if minimal_pill && !state.is_playing {
            let np = &state.prayer_times.items[state.prayer_times.next_index];
            let min_txt = format!("أُنس • {}", np.label);
            ctx.gpu.draw_text(
                &min_txt,
                x + 22.0,
                y,
                pill_w - 34.0,
                pill_h,
                FontRole::CairoSemiBold,
                10.2,
                fade(ctx.theme.text_primary, collapsed_alpha),
                HAlign::Center,
                VAlign::Center,
                false,
                true,
            );
            ctx.gpu.fill_circle(x + 14.0, y + pill_h * 0.5, 2.6, bar_spec_col);
        } else {
            let rim_c = [1.0, 1.0, 1.0, 0.20 * collapsed_alpha];
            ctx.gpu.draw_circle_avatar(prof.photo_rel, x + pill_w - 19.0, y + pill_h * 0.5, 10.5, rim_c, 0.9);
            if state.is_playing {
                let compact_ayah = state
                    .active_sync
                    .filter(|s| s.ayah_num > 0)
                    .map(|s| format!("{} • آية {}", surah_clean, to_arabic_digits(&s.ayah_num.to_string())))
                    .unwrap_or_else(|| surah_clean.clone());
                ctx.gpu.draw_text(
                    &compact_ayah,
                    x + 86.0,
                    y,
                    pill_w - 122.0,
                    pill_h - 2.0,
                    FontRole::CairoSemiBold,
                    11.0,
                    fade(ctx.theme.text_primary, collapsed_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                draw_spectrum_bars(
                    ctx,
                    x + 54.0,
                    y + pill_h * 0.5,
                    5,
                    2.4,
                    2.2,
                    12.5,
                    true,
                    ctx.low_ram_mode,
                    bar_spec_col,
                );
                let time_ar = if state.radio_active {
                    "مباشر".to_string()
                } else {
                    to_arabic_digits(&format_mm_ss(state.position_secs))
                };
                ctx.gpu.draw_text(
                    &time_ar,
                    x + 10.0,
                    y,
                    40.0,
                    pill_h - 2.0,
                    FontRole::CairoSemiBold,
                    10.6,
                    fade(ctx.theme.text_secondary, collapsed_alpha),
                    HAlign::Left,
                    VAlign::Center,
                    false,
                    true,
                );

                // Micro bottom progress hairline when duration is known
                if !state.radio_active && state.duration_secs > 1.0 {
                    let frac = (state.position_secs / state.duration_secs).clamp(0.0, 1.0) as f32;
                    let track_w = (pill_w * 0.56).min(168.0);
                    let track_x = x + (pill_w - track_w) * 0.5;
                    let track_y = y + pill_h - 4.0;
                    ctx.gpu.fill_rounded(track_x, track_y, track_w, 2.0, 1.0, [1.0, 1.0, 1.0, 0.10 * collapsed_alpha]);
                    if frac > 0.01 {
                        ctx.gpu.fill_rounded(track_x, track_y, (track_w * frac).max(3.0), 2.0, 1.0, bar_spec_col);
                    }
                }
            } else {
                let np = &state.prayer_times.items[state.prayer_times.next_index];
                let idle_txt = format!("أُنس • {} بعد {}", np.label, format_countdown_ar(state.prayer_times.remaining_mins));
                ctx.gpu.draw_text(
                    &idle_txt,
                    x + 34.0,
                    y,
                    pill_w - 70.0,
                    pill_h,
                    FontRole::CairoSemiBold,
                    10.8,
                    fade(ctx.theme.text_primary, collapsed_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                ctx.gpu.fill_circle(x + 18.0, y + pill_h * 0.5, 3.0, bar_spec_col);
            }
        }
    }

    // --- 2. Expanded 3-Page Obsidian Sanctuary Island ---
    if expanded_alpha > 0.02 {
        // Unified Clean Header Row (y + 10..36)
        // Right: Inline 3-Tab Segmented Control (التلاوة | الصلوات | الأجواء)
        let seg_x = x + pill_w - 208.0;
        let seg_y = y + 10.0;
        let seg_w = 192.0;
        let seg_h = 26.0;
        ctx.gpu.fill_rounded(seg_x, seg_y, seg_w, seg_h, 9.0, [1.0, 1.0, 1.0, 0.055 * expanded_alpha]);
        ctx.gpu.stroke_rounded(seg_x, seg_y, seg_w, seg_h, 9.0, 0.8, [1.0, 1.0, 1.0, 0.09 * expanded_alpha]);
        let tab_names = ["التلاوة", "الصلوات", "الأجواء"];
        let tw = (seg_w - 8.0) / 3.0;
        for p in 0u8..3 {
            let tx = seg_x + seg_w - 4.0 - (p as f32 + 1.0) * tw;
            let ty = seg_y + 3.0;
            let act = state.notch_page == p;
            if act {
                ctx.gpu.fill_rounded(tx, ty, tw, 20.0, 6.5, [1.0, 1.0, 1.0, 0.14 * expanded_alpha]);
            }
            let col = if act {
                fade(ctx.theme.text_primary, expanded_alpha)
            } else {
                fade(ctx.theme.text_secondary, expanded_alpha)
            };
            ctx.gpu.draw_text(
                tab_names[p as usize],
                tx,
                ty,
                tw,
                20.0,
                if act { FontRole::CairoBold } else { FontRole::CairoSemiBold },
                10.2,
                col,
                HAlign::Center,
                VAlign::Center,
                false,
                true,
            );
            ctx.add_hit(HitId::NotchGotoPage(p), tx, seg_y, tw, seg_h, None, true);
        }

        // Left: Open App button + Pin + Collapse uniform 26px controls
        let open_hov = ctx.is_hovered(x + 14.0, y + 10.0, 62.0, 26.0);
        ctx.gpu.fill_rounded(
            x + 14.0,
            y + 10.0,
            62.0,
            26.0,
            8.0,
            [1.0, 1.0, 1.0, (if open_hov { 0.14 } else { 0.07 }) * expanded_alpha],
        );
        ctx.gpu.stroke_rounded(x + 14.0, y + 10.0, 62.0, 26.0, 8.0, 0.8, [1.0, 1.0, 1.0, 0.14 * expanded_alpha]);
        ctx.gpu.draw_text(
            "فتح أُنس",
            x + 14.0,
            y + 10.0,
            62.0,
            26.0,
            FontRole::CairoSemiBold,
            10.2,
            fade(ctx.theme.text_primary, expanded_alpha),
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::NotchOpenApp, x + 14.0, y + 10.0, 62.0, 26.0, Some("إظهار نافذة أُنس"), true);

        let (pin_tx, pin_ty, pin_sc, pin_gl) = ctx.eval_magnetic(&HitId::NotchTogglePin, x + 82.0, y + 10.0, 26.0, 26.0, 3.0, 0.12);
        let pin_anim = ctx.current_icon_anim(&HitId::NotchTogglePin, state.notch_pinned);
        let pin_bg = if state.notch_pinned {
            fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.24], expanded_alpha)
        } else {
            [1.0, 1.0, 1.0, (0.07 + pin_gl * 0.10) * expanded_alpha]
        };
        ctx.gpu.fill_rounded(x + 82.0 + pin_tx, y + 10.0 + pin_ty, 26.0 * pin_sc, 26.0 * pin_sc, 8.0, pin_bg);
        draw_icon_animated(
            ctx.gpu,
            IconKind::Pin,
            x + 95.0 + pin_tx * 1.15,
            y + 23.0 + pin_ty * 1.15,
            12.5 * pin_sc,
            fade(if state.notch_pinned { ctx.theme.accent } else { ctx.theme.text_primary }, expanded_alpha),
            pin_anim,
        );
        ctx.add_hit(HitId::NotchTogglePin, x + 82.0, y + 10.0, 26.0, 26.0, Some("تثبيت الجزيرة مفتوحة"), true);

        let (col_tx, col_ty, col_sc, col_gl) = ctx.eval_magnetic(&HitId::NotchCollapse, x + 114.0, y + 10.0, 26.0, 26.0, 3.0, 0.12);
        let col_anim = ctx.current_icon_anim(&HitId::NotchCollapse, false);
        ctx.gpu.fill_rounded(
            x + 114.0 + col_tx,
            y + 10.0 + col_ty,
            26.0 * col_sc,
            26.0 * col_sc,
            8.0,
            [1.0, 1.0, 1.0, (0.07 + col_gl * 0.10) * expanded_alpha],
        );
        draw_icon_animated(
            ctx.gpu,
            IconKind::ChevronUp,
            x + 127.0 + col_tx * 1.15,
            y + 23.0 + col_ty * 1.15,
            12.5 * col_sc,
            fade(ctx.theme.text_primary, expanded_alpha),
            col_anim,
        );
        ctx.add_hit(HitId::NotchCollapse, x + 114.0, y + 10.0, 26.0, 26.0, Some("تصغير الجزيرة"), true);

        // Smooth Horizontal Page Slide
        let slide_dx = (state.notch_page as f32 - state.notch_page_spring.value) * 42.0;
        let px = x + slide_dx;
        ctx.gpu.push_clip(x + 2.0, y + 40.0, (pill_w - 4.0).max(40.0), (pill_h - 44.0).max(40.0));

        match state.notch_page {
            0 => {
                // Hero Metadata Row (y + 46..94)
                let ayah_num = state.active_sync.map(|s| s.ayah_num).unwrap_or(1);
                ctx.gpu.draw_circle_avatar(
                    prof.photo_rel,
                    px + pill_w - 38.0,
                    y + 70.0,
                    22.0,
                    fade([1.0, 1.0, 1.0, 0.22], expanded_alpha),
                    1.0,
                );
                let title_line = if ayah_num == 0 {
                    format!("{} • البسملة", surah_clean)
                } else {
                    format!("{} • آية {}", surah_clean, to_arabic_digits(&ayah_num.to_string()))
                };
                let sub_line = format!("{} • {}", cur_rec.name, get_variant_short_label(cur_rec));
                let sync_badge = crate::ui::sync_kind_badge(state.sync_engine.kind);
                let sub_left = if sync_badge.is_some() { px + 162.0 } else { px + 58.0 };
                let sub_w = (px + pill_w - 68.0 - sub_left).max(80.0);
                ctx.gpu.draw_text(
                    &title_line,
                    px + 58.0,
                    y + 47.0,
                    pill_w - 126.0,
                    22.0,
                    FontRole::CairoBold,
                    13.5,
                    fade(ctx.theme.text_primary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                ctx.gpu.draw_text(
                    &sub_line,
                    sub_left,
                    y + 69.0,
                    sub_w,
                    18.0,
                    FontRole::CairoRegular,
                    10.6,
                    fade(ctx.theme.text_secondary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                if let Some(s_lbl) = sync_badge {
                    let sbx = px + 56.0;
                    let sby = y + 69.0;
                    ctx.gpu.fill_rounded(sbx, sby, 98.0, 18.0, 9.0, fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.18], expanded_alpha));
                    ctx.gpu.draw_text(
                        s_lbl,
                        sbx + 4.0,
                        sby,
                        90.0,
                        18.0,
                        FontRole::CairoSemiBold,
                        9.2,
                        fade(ctx.theme.accent, expanded_alpha),
                        HAlign::Center,
                        VAlign::Center,
                        false,
                        true,
                    );
                }
                draw_spectrum_bars(
                    ctx,
                    px + 18.0,
                    y + 70.0,
                    6,
                    2.6,
                    2.8,
                    18.0,
                    state.is_playing,
                    ctx.low_ram_mode,
                    fade([0.92, 0.78, 0.44, 0.94], expanded_alpha),
                );

                // Recessed Word-Synced Ayah Well (y + 102..148, 11px nested radius)
                let bx = px + 16.0;
                let by = y + 102.0;
                let bw = pill_w - 32.0;
                let bh = 46.0;
                ctx.gpu.fill_rounded(bx, by, bw, bh, 11.0, [1.0, 1.0, 1.0, 0.045 * expanded_alpha]);
                ctx.gpu.stroke_rounded(bx, by, bw, bh, 11.0, 0.8, [1.0, 1.0, 1.0, 0.085 * expanded_alpha]);
                let ay_clean = if ayah_num == 0 {
                    "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into()
                } else {
                    cur_surah
                        .ayahs
                        .iter()
                        .find(|a| a.n == ayah_num)
                        .map(|a| QuranDataset::format_ayah_text(cur_surah.n, a))
                        .unwrap_or_else(|| "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into())
                };
                let ay_full = if ayah_num == 0 {
                    ay_clean.clone()
                } else {
                    format!("{} ﴿{}﴾", ay_clean, to_arabic_digits(&ayah_num.to_string()))
                };
                let mut ay_font_sz = 17.0f32;
                let mut ay_overflows = false;
                for candidate in [17.0f32, 15.5, 14.0] {
                    ay_font_sz = candidate;
                    if let Some(m_layout) = ctx.gpu.typo.create_layout(
                        &ay_full,
                        FontRole::AmiriQuran,
                        candidate,
                        HAlign::Center,
                        VAlign::Top,
                        true,
                        true,
                        bw - 20.0,
                        160.0,
                    ) {
                        let (_, mh) = TypographyEngine::measure_layout(&m_layout);
                        ay_overflows = mh > bh - 4.0;
                        if mh <= bh - 6.0 {
                            break;
                        }
                    }
                }
                let ay_valign = if ay_overflows { VAlign::Top } else { VAlign::Center };
                ctx.gpu.push_clip(bx + 4.0, by + 2.0, bw - 8.0, bh - 4.0);
                if let Some(layout) = ctx.gpu.typo.create_layout(
                    &ay_full,
                    FontRole::AmiriQuran,
                    ay_font_sz,
                    HAlign::Center,
                    ay_valign,
                    true,
                    true,
                    bw - 20.0,
                    bh - 4.0,
                ) {
                    if let Some(w_idx) = state.active_sync.and_then(|s| s.word_index) {
                        if let Some((pos_u16, len_u16)) = word_u16_range(&ay_clean, w_idx) {
                            for wb in TypographyEngine::hit_test_range(&layout, pos_u16, len_u16) {
                                ctx.gpu.fill_rounded(
                                    bx + 10.0 + wb.left - 3.0,
                                    by + 2.0 + wb.top - 1.0,
                                    wb.width + 6.0,
                                    wb.height + 2.0,
                                    6.0,
                                    fade([0.92, 0.78, 0.44, 0.26], expanded_alpha),
                                );
                                ctx.gpu.fill_rounded(
                                    bx + 10.0 + wb.left - 1.0,
                                    by + 2.0 + wb.top + wb.height - 2.0,
                                    wb.width + 2.0,
                                    2.0,
                                    1.0,
                                    fade([0.92, 0.78, 0.44, 0.88], expanded_alpha),
                                );
                            }
                        }
                    }
                    if let Some(brush) = ctx.gpu.brush(fade(ctx.theme.text_primary, expanded_alpha)) {
                        unsafe {
                            ctx.gpu.d2d_rt.DrawTextLayout(
                                windows_numerics::Vector2 { X: bx + 10.0, Y: by + 2.0 },
                                &layout,
                                &brush,
                                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT
                                    | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                            );
                        }
                    }
                }
                ctx.gpu.pop_clip();
                ctx.add_hit(HitId::NotchOpenReader, bx, by, bw, bh, Some("فتح المصحف في أُنس"), true);

                // Full-Width Seek Bar Row with Arabic-Indic Tabular Timestamps (y + 156..174)
                let sy = y + 158.0;
                let (left_lbl, right_lbl, ts_rtl) = if state.radio_active {
                    ("بث مباشر".to_string(), "الآن".to_string(), true)
                } else {
                    let elap = format!("\u{200E}{}", to_arabic_digits(&format_mm_ss(state.position_secs)));
                    let rem = format!("\u{200E}-{}", to_arabic_digits(&format_mm_ss((state.duration_secs - state.position_secs).max(0.0))));
                    (rem, elap, false)
                };
                ctx.gpu.draw_text(
                    &left_lbl,
                    px + 16.0,
                    sy - 1.0,
                    50.0,
                    18.0,
                    FontRole::CairoSemiBold,
                    10.8,
                    fade(ctx.theme.text_secondary, expanded_alpha),
                    HAlign::Left,
                    VAlign::Center,
                    false,
                    ts_rtl,
                );
                if expanded_alpha > 0.45 {
                    ctx.draw_seek_slider(HitId::NotchSeekSlider, px + 72.0, sy, pill_w - 144.0, state, true, Some(-24.0));
                }
                ctx.gpu.draw_text(
                    &right_lbl,
                    px + pill_w - 66.0,
                    sy - 1.0,
                    50.0,
                    18.0,
                    FontRole::CairoSemiBold,
                    10.8,
                    fade(ctx.theme.text_secondary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    ts_rtl,
                );

                // Balanced 7-Control Magnetic Transport Row (y + 206)
                let ty = y + 206.0;
                let mid = px + pill_w * 0.5;
                for (bx_c, hit, ico, ico_sz) in [
                    (mid - 86.0, HitId::PrevSurah, IconKind::PrevTrack, 14.5),
                    (mid - 45.0, HitId::SeekBack10, IconKind::SeekBack10, 18.0),
                    (mid + 45.0, HitId::SeekFwd10, IconKind::SeekFwd10, 18.0),
                    (mid + 86.0, HitId::NextSurah, IconKind::NextTrack, 14.5),
                ] {
                    let (ntx, nty, nsc, ngl) = ctx.eval_magnetic(&hit, bx_c - 15.0, ty - 15.0, 30.0, 30.0, 4.0, 0.14);
                    let n_anim = ctx.current_icon_anim(&hit, false);
                    let fill = [1.0, 1.0, 1.0, (0.08 + ngl * 0.12) * expanded_alpha];
                    ctx.gpu.fill_circle(bx_c + ntx, ty + nty, 15.0 * nsc, fill);
                    draw_icon_animated(
                        ctx.gpu,
                        ico,
                        bx_c + ntx * 1.2,
                        ty + nty * 1.2,
                        ico_sz * nsc,
                        fade(ctx.theme.text_primary, expanded_alpha),
                        n_anim,
                    );
                    ctx.add_hit(hit, bx_c - 15.0, ty - 15.0, 30.0, 30.0, None, true);
                }

                let mute_x = mid - 130.0;
                let is_muted = state.muted || state.persisted.volume <= 0.01;
                let (mtx, mty, msc, mgl) = ctx.eval_magnetic(&HitId::ToggleMute, mute_x - 14.0, ty - 14.0, 28.0, 28.0, 3.5, 0.12);
                let m_anim = ctx.current_icon_anim(&HitId::ToggleMute, is_muted);
                let m_fill = if is_muted {
                    fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.24], expanded_alpha)
                } else {
                    [1.0, 1.0, 1.0, (0.07 + mgl * 0.12) * expanded_alpha]
                };
                ctx.gpu.fill_circle(mute_x + mtx, ty + mty, 14.0 * msc, m_fill);
                draw_icon_animated(
                    ctx.gpu,
                    if is_muted { IconKind::Mute } else { IconKind::Volume },
                    mute_x + mtx * 1.15,
                    ty + mty * 1.15,
                    13.5 * msc,
                    fade(if is_muted { ctx.theme.accent } else { ctx.theme.text_primary }, expanded_alpha),
                    m_anim,
                );
                ctx.add_hit(HitId::ToggleMute, mute_x - 14.0, ty - 14.0, 28.0, 28.0, Some("كتم أو تشغيل الصوت"), true);

                let rep_x = mid + 130.0;
                let (rep_ico, rep_act, rep_fill_base, rep_ink, rep_tip) =
                    repeat_mode_visuals(&state.persisted.repeat_mode, &ctx.theme);
                let (rtx, rty, rsc, rgl) = ctx.eval_magnetic(&HitId::RepeatCycle, rep_x - 14.0, ty - 14.0, 28.0, 28.0, 3.5, 0.12);
                let r_anim = ctx.current_icon_anim(&HitId::RepeatCycle, rep_act);
                let r_fill = if rep_act {
                    fade([rep_fill_base[0], rep_fill_base[1], rep_fill_base[2], (rep_fill_base[3] + rgl * 0.10).min(0.42)], expanded_alpha)
                } else {
                    [1.0, 1.0, 1.0, (0.07 + rgl * 0.12) * expanded_alpha]
                };
                ctx.gpu.fill_circle(rep_x + rtx, ty + rty, 14.0 * rsc, r_fill);
                if rep_act {
                    ctx.gpu.stroke_circle(rep_x + rtx, ty + rty, 14.0 * rsc, 0.9, fade([rep_ink[0], rep_ink[1], rep_ink[2], 0.48], expanded_alpha));
                }
                draw_icon_animated(
                    ctx.gpu,
                    rep_ico,
                    rep_x + rtx * 1.15,
                    ty + rty * 1.15,
                    14.0 * rsc,
                    fade(rep_ink, expanded_alpha),
                    r_anim,
                );
                ctx.add_hit(HitId::RepeatCycle, rep_x - 14.0, ty - 14.0, 28.0, 28.0, Some(rep_tip), true);

                let (ptx, pty, psc, _) = ctx.eval_magnetic(&HitId::PlayPause, mid - 19.0, ty - 19.0, 38.0, 38.0, 5.0, 0.14);
                let p_anim = ctx.current_icon_anim(&HitId::PlayPause, state.is_playing);
                ctx.gpu.fill_circle(mid + ptx, ty + pty, 19.0 * psc, fade(ctx.theme.cta_fill, expanded_alpha));
                draw_icon_animated(
                    ctx.gpu,
                    if state.is_playing { IconKind::Pause } else { IconKind::Play },
                    mid + ptx * 1.2,
                    ty + pty * 1.2,
                    16.5 * psc,
                    fade(ctx.theme.cta_ink, expanded_alpha),
                    p_anim,
                );
                ctx.add_hit(HitId::PlayPause, mid - 19.0, ty - 19.0, 38.0, 38.0, None, true);
            }
            1 => {
                // Page 1: Prayer Times Hero + 3x2 Grid
                let np = &state.prayer_times.items[state.prayer_times.next_index];
                let cd = format!("بعد {}", format_countdown_ar(state.prayer_times.remaining_mins));
                ctx.gpu.draw_text(
                    state.prayer_times.city.name,
                    px + pill_w - 180.0,
                    y + 48.0,
                    162.0,
                    18.0,
                    FontRole::CairoRegular,
                    10.8,
                    fade(ctx.theme.text_secondary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                ctx.gpu.draw_text(
                    &format!("{}  {}", np.label, to_arabic_digits(&np.formatted)),
                    px + pill_w - 246.0,
                    y + 66.0,
                    228.0,
                    26.0,
                    FontRole::CairoBold,
                    15.0,
                    fade(ctx.theme.text_primary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                ctx.gpu.fill_rounded(px + 18.0, y + 54.0, 118.0, 30.0, 9.0, [1.0, 1.0, 1.0, 0.08 * expanded_alpha]);
                ctx.gpu.stroke_rounded(px + 18.0, y + 54.0, 118.0, 30.0, 9.0, 0.8, [1.0, 1.0, 1.0, 0.14 * expanded_alpha]);
                ctx.gpu.draw_text(
                    &cd,
                    px + 18.0,
                    y + 54.0,
                    118.0,
                    30.0,
                    FontRole::CairoSemiBold,
                    11.0,
                    fade([0.92, 0.78, 0.44, 1.0], expanded_alpha),
                    HAlign::Center,
                    VAlign::Center,
                    false,
                    true,
                );

                let gw = (pill_w - 52.0) / 3.0;
                for (i, p) in state.prayer_times.items.iter().enumerate() {
                    let col = i % 3;
                    let row = i / 3;
                    let gx = px + pill_w - 18.0 - (col as f32 + 1.0) * gw - col as f32 * 8.0;
                    let gy = y + 102.0 + row as f32 * 60.0;
                    let act = i == state.prayer_times.next_index;
                    let bg = if act {
                        fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.18], expanded_alpha)
                    } else {
                        [1.0, 1.0, 1.0, 0.055 * expanded_alpha]
                    };
                    let rim = if act {
                        fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.48], expanded_alpha)
                    } else {
                        [1.0, 1.0, 1.0, 0.09 * expanded_alpha]
                    };
                    ctx.gpu.fill_rounded(gx, gy, gw, 52.0, 10.0, bg);
                    ctx.gpu.stroke_rounded(gx, gy, gw, 52.0, 10.0, 0.8, rim);
                    ctx.gpu.draw_text(
                        p.label,
                        gx,
                        gy + 6.0,
                        gw,
                        20.0,
                        FontRole::CairoSemiBold,
                        11.2,
                        fade(ctx.theme.text_primary, expanded_alpha),
                        HAlign::Center,
                        VAlign::Center,
                        false,
                        true,
                    );
                    ctx.gpu.draw_text(
                        &to_arabic_digits(&p.formatted),
                        gx,
                        gy + 26.0,
                        gw,
                        20.0,
                        FontRole::CairoRegular,
                        10.8,
                        fade(ctx.theme.text_secondary, expanded_alpha),
                        HAlign::Center,
                        VAlign::Center,
                        false,
                        true,
                    );
                }
                ctx.add_hit(
                    HitId::NotchOpenPrayer,
                    px + 14.0,
                    y + 46.0,
                    pill_w - 28.0,
                    pill_h - 56.0,
                    Some("فتح مواعيد الصلوات في أُنس"),
                    true,
                );
            }
            _ => {
                // Page 2: Ambience Presets (2x2) + 3 Quick Actions
                ctx.gpu.draw_text(
                    "أجواء التلاوة السريعة",
                    px + pill_w - 216.0,
                    y + 46.0,
                    198.0,
                    22.0,
                    FontRole::CairoSemiBold,
                    12.0,
                    fade(ctx.theme.text_primary, expanded_alpha),
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
                let chips: [(&'static str, &'static str); 4] = [
                    ("rain", "مطر ناعم"),
                    ("thunder", "رعد ومطر"),
                    ("wind", "نسيم الفجر"),
                    ("ocean", "أمواج البحر"),
                ];
                let cw = (pill_w - 44.0) * 0.5;
                for (i, (id, lbl)) in chips.into_iter().enumerate() {
                    let cx_p = px + 18.0 + (1 - (i % 2)) as f32 * (cw + 8.0);
                    let cy_p = y + 76.0 + (i / 2) as f32 * 50.0;
                    let lvl = state.persisted.custom_positions.get(&format!("amb_{id}")).map(|p| p[0]).unwrap_or(0.0);
                    let active = lvl > 0.05;
                    let fill = if active {
                        fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.20], expanded_alpha)
                    } else {
                        [1.0, 1.0, 1.0, 0.06 * expanded_alpha]
                    };
                    let rim = if active {
                        fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.50], expanded_alpha)
                    } else {
                        [1.0, 1.0, 1.0, 0.11 * expanded_alpha]
                    };
                    ctx.gpu.fill_rounded(cx_p, cy_p, cw, 40.0, 10.0, fill);
                    ctx.gpu.stroke_rounded(cx_p, cy_p, cw, 40.0, 10.0, 0.8, rim);
                    ctx.gpu.draw_text(
                        lbl,
                        cx_p + 12.0,
                        cy_p,
                        cw - 24.0,
                        40.0,
                        FontRole::CairoSemiBold,
                        11.5,
                        fade(ctx.theme.text_primary, expanded_alpha),
                        HAlign::Center,
                        VAlign::Center,
                        false,
                        true,
                    );
                    ctx.add_hit(HitId::NotchAmbToggle(id), cx_p, cy_p, cw, 40.0, None, true);
                }

                let bw = (pill_w - 48.0) / 3.0;
                let ay = y + 184.0;
                let actions: [(HitId, &str, bool); 3] = [
                    (HitId::NotchRadio, "إذاعة القاهرة", state.radio_active),
                    (HitId::NotchZen, "ملء الشاشة", state.zen_mode),
                    (HitId::NotchAmbMuteAll, "كتم الأجواء", false),
                ];
                for (i, (hid, lbl, act)) in actions.into_iter().enumerate() {
                    let ax = px + pill_w - 18.0 - (i as f32 + 1.0) * bw - i as f32 * 6.0;
                    let fill = if act {
                        fade([ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.22], expanded_alpha)
                    } else {
                        [1.0, 1.0, 1.0, 0.08 * expanded_alpha]
                    };
                    ctx.gpu.fill_rounded(ax, ay, bw, 34.0, 10.0, fill);
                    ctx.gpu.stroke_rounded(ax, ay, bw, 34.0, 10.0, 0.8, [1.0, 1.0, 1.0, 0.12 * expanded_alpha]);
                    ctx.gpu.draw_text(
                        lbl,
                        ax + 6.0,
                        ay,
                        bw - 12.0,
                        34.0,
                        FontRole::CairoSemiBold,
                        10.8,
                        fade(ctx.theme.text_primary, expanded_alpha),
                        HAlign::Center,
                        VAlign::Center,
                        false,
                        true,
                    );
                    ctx.add_hit(hid, ax, ay, bw, 34.0, None, true);
                }
            }
        }
        ctx.gpu.pop_clip();
    }

    ctx.gpu.pop_clip();
    [x, y, pill_w, pill_h, radius]
}

pub fn compute_top_center_xy(main_hwnd: HWND, win_w_px: i32) -> (i32, i32) {
    unsafe {
        let hmon = MonitorFromWindow(main_hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let mw = mi.rcMonitor.right - mi.rcMonitor.left;
            let x = mi.rcMonitor.left + ((mw - win_w_px) / 2).max(0);
            return (x, mi.rcMonitor.top);
        }
    }
    (500, 0)
}

pub fn setup_process_group_and_aumid() {
    use std::ffi::c_void;
    use std::sync::OnceLock;
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows::Win32::System::Threading::GetCurrentProcess;

    static JOB_HANDLE: OnceLock<isize> = OnceLock::new();
    unsafe {
        let aumid: Vec<u16> = "com.uns.app\0".encode_utf16().collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(windows::core::PCWSTR(aumid.as_ptr()));
        JOB_HANDLE.get_or_init(|| {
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

pub fn is_external_fullscreen(main_hwnd: HWND, notch_hwnd: Option<HWND>) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || !IsWindowVisible(fg).as_bool() {
            return false;
        }
        if fg == main_hwnd {
            return false;
        }
        if let Some(nh) = notch_hwnd {
            if fg == nh {
                return false;
            }
        }
        let mut wr = RECT::default();
        if GetWindowRect(fg, &mut wr).is_err() {
            return false;
        }
        let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
            return false;
        }
        let mw = mi.rcMonitor.right - mi.rcMonitor.left;
        let mh = mi.rcMonitor.bottom - mi.rcMonitor.top;
        let ww = wr.right - wr.left;
        let wh = wr.bottom - wr.top;
        ww >= mw && wh >= mh && wr.left <= mi.rcMonitor.left + 2 && wr.top <= mi.rcMonitor.top + 2
    }
}

#[cfg(test)]
mod tests {
    use super::point_in_rounded_rect;

    #[test]
    fn test_point_in_rounded_rect_sdf() {
        let (rx, ry, rw, rh, r) = (100.0, 6.0, 256.0, 34.0, 17.0);
        // Center is clearly inside
        assert!(point_in_rounded_rect(228.0, 23.0, rx, ry, rw, rh, r));
        // Straight inner edge away from corners is inside
        assert!(point_in_rounded_rect(228.0, 7.0, rx, ry, rw, rh, r));
        // Outer bounding corner outside the circular arc -> click-through (false / HTTRANSPARENT)
        assert!(!point_in_rounded_rect(101.0, 7.0, rx, ry, rw, rh, r));
        // Point just inside the circular corner arc -> HTCLIENT
        assert!(point_in_rounded_rect(117.0, 8.0, rx, ry, rw, rh, r));
        // Completely outside bounding box -> HTTRANSPARENT
        assert!(!point_in_rounded_rect(50.0, 23.0, rx, ry, rw, rh, r));
        assert!(!point_in_rounded_rect(228.0, 50.0, rx, ry, rw, rh, r));
    }
}
