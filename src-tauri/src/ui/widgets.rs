use crate::gpu::renderer::GpuCore;
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::gpu::GlassLensSpec;
use crate::ui::state_ui::{HitId, HitZone, MagneticSpring};
use crate::ui::theme::ThemePalette;
use std::collections::HashMap;

pub struct DrawCtx<'a> {
    pub gpu: &'a mut GpuCore,
    pub theme: ThemePalette,
    pub lenses: Vec<GlassLensSpec>,
    pub hits: Vec<HitZone>,
    pub mag_springs: HashMap<HitId, MagneticSpring>,
    pub frame_counter: u64,
    pub low_ram_mode: bool,
    pub pointer: [f32; 2],
    pub time_sec: f32,
    pub is_glass_mode: bool,
    pub pass_lenses_only: bool,
}

impl<'a> DrawCtx<'a> {
    pub fn push_lens(&mut self, spec: GlassLensSpec) {
        if self.pass_lenses_only {
            self.lenses.push(spec);
        }
    }

    pub fn eval_magnetic(
        &mut self,
        id: &HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        pull_px: f32,
        max_scale_boost: f32,
    ) -> (f32, f32, f32, f32) {
        if self.low_ram_mode {
            return (0.0, 0.0, 1.0, 0.0);
        }
        if self.pass_lenses_only {
            return self
                .mag_springs
                .get(id)
                .map(|s| (s.tx, s.ty, s.scale, s.glow))
                .unwrap_or((0.0, 0.0, 1.0, 0.0));
        }

        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let dx = self.pointer[0] - cx;
        let dy = self.pointer[1] - cy;
        let dist = (dx * dx + dy * dy).sqrt();
        let reach = w.max(h) * 0.5 + 118.0;
        let inside = self.pointer[0] >= x - 6.0
            && self.pointer[0] <= x + w + 6.0
            && self.pointer[1] >= y - 6.0
            && self.pointer[1] <= y + h + 6.0;

        let (t_tx, t_ty, t_scale, t_glow) = if dist < reach {
            let prox = (1.0 - dist / reach).powf(1.45);
            let boost = if inside { 1.0 } else { prox * 0.78 };
            let nx = (dx / (w * 0.5 + 48.0)).clamp(-1.0, 1.0);
            let ny = (dy / (h * 0.5 + 48.0)).clamp(-1.0, 1.0);
            (
                nx * pull_px * boost,
                ny * pull_px * boost,
                1.0 + max_scale_boost * (if inside { 1.0 } else { prox * 0.68 }),
                if inside { 1.0 } else { prox * 0.85 },
            )
        } else {
            (0.0, 0.0, 1.0, 0.0)
        };

        let s = self.mag_springs.entry(id.clone()).or_default();
        s.target_tx = t_tx;
        s.target_ty = t_ty;
        s.target_scale = t_scale;
        s.target_glow = t_glow;
        s.seen_frame = self.frame_counter;
        (s.tx, s.ty, s.scale, s.glow)
    }

    pub fn eval_icon_anim(
        &mut self,
        id: &HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        active: bool,
    ) -> crate::ui::icons::IconAnim {
        let _ = self.eval_magnetic(id, x, y, w, h, 3.5, 0.12);
        self.current_icon_anim(id, active)
    }

    pub fn current_icon_anim(&self, id: &HitId, active: bool) -> crate::ui::icons::IconAnim {
        let (hover, impulse) = self
            .mag_springs
            .get(id)
            .map(|s| (s.anim_hover, s.impulse))
            .unwrap_or((0.0, 0.0));
        crate::ui::icons::IconAnim {
            hover,
            impulse,
            active,
            time: self.time_sec,
        }
    }

    pub fn add_hit(&mut self, id: HitId, x: f32, y: f32, w: f32, h: f32, tooltip: Option<&str>, is_pointer: bool) {
        if !self.pass_lenses_only {
            self.hits.push(HitZone {
                id,
                x,
                y,
                w,
                h,
                tooltip: tooltip.map(str::to_string),
                is_pointer,
            });
        }
    }

    pub fn is_hovered(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let [px, py] = self.pointer;
        px >= x && px <= x + w && py >= y && py <= y + h
    }

    pub fn draw_panel_surface(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, bezel: f32, tint: f32, op: f32, clip: [f32; 4]) {
        if self.pass_lenses_only {
            self.lenses.push(GlassLensSpec::new(x, y, w, h, r, bezel, tint, op).clipped(clip));
        } else if !self.is_glass_mode {
            // Non-glass themes render their matte fill & rim hairline via D2D.
            // In Liquid Glass mode, GlassPS owns the uniform body tint & rounded ~2px crystal bevel (zero double border).
            let mut fill = self.theme.surface_panel;
            fill[3] = (fill[3] * 0.36).min(0.88) * op;
            self.gpu.fill_rounded(x, y, w, h, r, fill);
            let mut rim = self.theme.border_subtle;
            rim[3] *= op;
            self.gpu.stroke_rounded(x, y, w, h, r, 1.0, rim);
        }
    }

    pub fn draw_pill(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        active: bool,
        cta: bool,
        size: f32,
        tooltip: Option<&str>,
    ) {
        if self.pass_lenses_only {
            return;
        }
        let (tx, ty, scale, glow) = self.eval_magnetic(&id, x, y, w, h, 4.2, 0.055);
        let hovered = self.is_hovered(x, y, w, h);
        let sw = w * scale;
        let sh = h * scale;
        let dx = x + (w - sw) * 0.5 + tx;
        let dy = y + (h - sh) * 0.5 + ty;
        let r = sh * 0.5;
        let (fill, ink, mut border) = if cta {
            (self.theme.cta_fill, self.theme.cta_ink, self.theme.cta_fill)
        } else if active {
            if self.is_glass_mode {
                ([1.0, 1.0, 1.0, 0.22], self.theme.text_primary, [1.0, 1.0, 1.0, 0.34])
            } else {
                ([self.theme.accent[0], self.theme.accent[1], self.theme.accent[2], 0.24], self.theme.text_primary, [self.theme.accent[0], self.theme.accent[1], self.theme.accent[2], 0.62])
            }
        } else if hovered {
            (self.theme.pill_hover, self.theme.text_primary, self.theme.border_subtle)
        } else if self.is_glass_mode {
            ([1.0, 1.0, 1.0, 0.07], self.theme.text_primary, [1.0, 1.0, 1.0, 0.0])
        } else {
            (self.theme.pill_fill, self.theme.text_primary, self.theme.border_subtle)
        };
        if glow > 0.05 && !cta {
            border[3] = (border[3] + glow * 0.35).min(0.95);
        }
        self.gpu.fill_rounded(dx, dy, sw, sh, r, fill);
        if !self.is_glass_mode || cta || active || hovered || glow > 0.15 {
            let sw_stroke = if self.is_glass_mode && active && !cta {
                0.85
            } else if glow > 0.25 {
                1.25
            } else {
                1.0
            };
            self.gpu.stroke_rounded(dx, dy, sw, sh, r, sw_stroke, border);
        }
        let is_rtl = label.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
        self.gpu.draw_text(
            label,
            dx + 6.0 + tx * 0.16,
            dy + ty * 0.16,
            sw - 12.0,
            sh,
            FontRole::CairoSemiBold,
            size * (1.0 + (scale - 1.0) * 0.45),
            ink,
            HAlign::Center,
            VAlign::Center,
            false,
            is_rtl,
        );
        self.add_hit(id, x, y, w, h, tooltip, true);
    }

    pub fn draw_switch(&mut self, id: HitId, x: f32, y: f32, checked: bool, tooltip: Option<&str>) {
        if self.pass_lenses_only {
            return;
        }
        let w = 44.0;
        let h = 24.0;
        let track_col = if checked {
            self.theme.accent
        } else {
            [1.0, 1.0, 1.0, 0.22]
        };
        self.gpu.fill_rounded(x, y, w, h, h * 0.5, track_col);
        self.gpu.stroke_rounded(x, y, w, h, h * 0.5, 1.0, self.theme.border_subtle);
        let thumb_cx = if checked { x + w - 12.0 } else { x + 12.0 };
        self.gpu.fill_circle(thumb_cx, y + 12.0, 9.0, [1.0, 1.0, 1.0, 0.98]);
        self.add_hit(id, x, y, w, h, tooltip, true);
    }

    pub fn draw_slider(&mut self, id: HitId, x: f32, y: f32, w: f32, norm_val: f32, tooltip: Option<&str>) {
        if self.pass_lenses_only {
            return;
        }
        let n = norm_val.clamp(0.0, 1.0);
        let h = 20.0;
        let cy = y + h * 0.5;
        let hovered = self.is_hovered(x - 4.0, y, w + 8.0, h);
        self.gpu.fill_rounded(x, cy - 2.5, w, 5.0, 2.5, [1.0, 1.0, 1.0, 0.22]);
        let fill_w = (w * n).max(5.0);
        self.gpu.fill_rounded(x, cy - 2.5, fill_w, 5.0, 2.5, self.theme.cta_fill);
        let kx = x + w * n;
        let kr = if hovered { 6.8 } else { 5.5 };
        self.gpu.fill_circle(kx, cy, kr, [1.0, 1.0, 1.0, 0.98]);
        self.add_hit(id, x - 4.0, y, w + 8.0, h, tooltip, true);
    }

    pub fn draw_seek_slider(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        state: &crate::ui::state_ui::AppUiState,
        show_hover_preview: bool,
        preview_offset_y: Option<f32>,
    ) {
        if self.pass_lenses_only {
            return;
        }
        let h = 22.0;
        let cy = y + 9.0;
        let dragging = state.dragging_slider.as_ref() == Some(&id);
        let hovered = dragging || self.is_hovered(x - 6.0, y - 2.0, w + 12.0, h + 4.0);
        let dur = state.duration_secs.max(1.0);
        let n = if state.radio_active {
            1.0
        } else if state.duration_secs > 0.5 {
            (state.position_secs / dur).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let th = if hovered { 7.0 } else { 5.4 };
        self.gpu.fill_rounded(x, cy - th * 0.5, w, th, th * 0.5, [1.0, 1.0, 1.0, 0.26]);

        let hover_n = ((self.pointer[0] - x) / w.max(1.0)).clamp(0.0, 1.0);
        if hovered && !state.radio_active && hover_n > n {
            self.gpu.fill_rounded(x, cy - th * 0.5, (w * hover_n).max(th), th, th * 0.5, [1.0, 1.0, 1.0, 0.16]);
        }

        if state.radio_active {
            let pulse = 0.58 + 0.28 * (self.time_sec * 3.0).sin().abs();
            self.gpu.fill_rounded(x, cy - th * 0.5, w, th, th * 0.5, [self.theme.accent[0], self.theme.accent[1], self.theme.accent[2], pulse]);
        } else if n > 0.002 {
            let fill_w = (w * n).max(th);
            self.gpu.fill_rounded(x, cy - th * 0.5, fill_w, th, th * 0.5, self.theme.accent);
        }

        if !state.radio_active {
            if let Some((a_s, b_opt)) = state.ab_loop {
                let an = (a_s / dur).clamp(0.0, 1.0) as f32;
                let ax = x + w * an;
                if let Some(b_s) = b_opt {
                    let bn = (b_s / dur).clamp(0.0, 1.0) as f32;
                    let bx = x + w * bn;
                    let seg_x = ax.min(bx);
                    let seg_w = (bx - ax).abs().max(4.0);
                    self.gpu.fill_rounded(
                        seg_x,
                        cy - th * 0.5 - 1.0,
                        seg_w,
                        th + 2.0,
                        (th + 2.0) * 0.5,
                        [self.theme.gold[0], self.theme.gold[1], self.theme.gold[2], 0.78],
                    );
                    self.gpu.fill_rounded(bx - 1.5, cy - 7.5, 3.0, 15.0, 1.5, self.theme.gold);
                }
                self.gpu.fill_rounded(ax - 1.5, cy - 7.5, 3.0, 15.0, 1.5, self.theme.gold);
            }

            let kx = x + w * n;
            if hovered {
                self.gpu.fill_circle(
                    kx,
                    cy,
                    10.5,
                    [self.theme.accent[0], self.theme.accent[1], self.theme.accent[2], 0.30],
                );
            }
            let kr = if dragging { 7.8 } else if hovered { 7.0 } else { 5.8 };
            self.gpu.fill_circle(kx, cy, kr, [1.0, 1.0, 1.0, 0.98]);

            if show_hover_preview && hovered {
                let preview_n = if dragging { n } else { hover_n };
                let preview_secs = preview_n as f64 * dur;
                let ts = crate::data::to_arabic_digits(&crate::ui::state_ui::format_mm_ss(preview_secs));
                let sync_ayah = state
                    .sync_engine
                    .evaluate(
                        state.persisted.last_surah,
                        preview_secs,
                        state.persisted.sync_offset_ms,
                    )
                    .map(|s| s.ayah_num)
                    .filter(|&n| n > 0);
                let (label, label_rtl) = if let Some(ay_n) = sync_ayah {
                    (
                        format!("\u{2066}{ts}\u{2069} • آية {}", crate::data::to_arabic_digits(&ay_n.to_string())),
                        true,
                    )
                } else {
                    (format!("\u{200E}{ts}"), false)
                };
                let pw = (label.chars().count() as f32 * 6.8 + 20.0).clamp(54.0, 140.0);
                let px = (x + w * preview_n - pw * 0.5).clamp(x, (x + w - pw).max(x));
                let py = (y + preview_offset_y.unwrap_or(18.0)).max(4.0);
                let ph = 19.0;
                self.gpu.fill_rounded(px, py, pw, ph, ph * 0.5, [0.04, 0.08, 0.14, 0.96]);
                self.gpu.stroke_rounded(px, py, pw, ph, ph * 0.5, 0.9, self.theme.accent);
                self.gpu.draw_text(
                    &label,
                    px + 4.0,
                    py,
                    pw - 8.0,
                    ph,
                    FontRole::CairoSemiBold,
                    10.6,
                    self.theme.text_primary,
                    HAlign::Center,
                    VAlign::Center,
                    false,
                    label_rtl,
                );
            }
        }
        self.add_hit(id, x, y - 2.0, w, h + 4.0, None, !state.radio_active);
    }

    pub fn draw_vertical_slider(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        norm_val: f32,
        tooltip: Option<&str>,
    ) {
        if self.pass_lenses_only {
            return;
        }
        let n = norm_val.clamp(0.0, 1.0);
        let cx = x + w * 0.5;
        let hovered = self.is_hovered(x, y - 6.0, w, h + 12.0);
        self.gpu.fill_rounded(cx - 3.0, y, 6.0, h, 3.0, [1.0, 1.0, 1.0, 0.20]);
        if n > 0.005 {
            let fill_h = (h * n).max(6.0);
            let fill_y = y + h - fill_h;
            self.gpu.fill_rounded(cx - 3.0, fill_y, 6.0, fill_h, 3.0, self.theme.cta_fill);
        }
        let ky = y + h * (1.0 - n);
        let kr = if hovered { 7.2 } else { 5.8 };
        self.gpu.fill_circle(cx, ky, kr, [1.0, 1.0, 1.0, 0.98]);
        self.add_hit(id, x, y, w, h, tooltip, true);
    }

    pub fn draw_search_input(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        text: &str,
        placeholder: &str,
        focused: bool,
    ) {
        self.draw_input_box(id, x, y, w, h, text, placeholder, focused, true);
    }

    pub fn draw_plain_input(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        text: &str,
        placeholder: &str,
        focused: bool,
    ) {
        self.draw_input_box(id, x, y, w, h, text, placeholder, focused, false);
    }

    fn draw_input_box(
        &mut self,
        id: HitId,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        text: &str,
        placeholder: &str,
        focused: bool,
        with_search_icon: bool,
    ) {
        if self.pass_lenses_only {
            return;
        }
        let r = h * 0.5;
        let bg = if self.is_glass_mode {
            [1.0, 1.0, 1.0, if focused { 0.13 } else { 0.07 }]
        } else if focused {
            [0.08, 0.14, 0.22, 0.94]
        } else {
            [0.06, 0.10, 0.17, 0.88]
        };
        let rim = if self.is_glass_mode {
            [1.0, 1.0, 1.0, if focused { 0.38 } else { 0.13 }]
        } else if focused {
            self.theme.accent
        } else {
            self.theme.border_subtle
        };
        self.gpu.fill_rounded(x, y, w, h, r, bg);
        self.gpu.stroke_rounded(x, y, w, h, r, if self.is_glass_mode { 0.8 } else { 1.0 }, rim);
        let right_pad = if with_search_icon {
            let s_anim = self.eval_icon_anim(&id, x, y, w, h, focused);
            let ico_col = if focused { self.theme.accent } else { self.theme.text_secondary };
            crate::ui::icons::draw_icon_animated(self.gpu, crate::ui::icons::IconKind::Search, x + w - 18.0, y + h * 0.5, 14.5, ico_col, s_anim);
            46.0
        } else {
            24.0
        };

        let show = if text.is_empty() { placeholder } else { text };
        let col = if text.is_empty() { self.theme.text_secondary } else { self.theme.text_primary };
        let shown_text = if focused && ((self.time_sec * 2.0) as i32 % 2 == 0) {
            format!("{text}|")
        } else {
            show.to_string()
        };
        let render_str = if focused && text.is_empty() { "|" } else if focused { &shown_text } else { show };
        self.gpu.draw_text(
            render_str,
            x + 12.0,
            y,
            (w - right_pad).max(20.0),
            h,
            FontRole::CairoRegular,
            13.0,
            col,
            if with_search_icon { HAlign::Right } else { HAlign::Center },
            VAlign::Center,
            false,
            true,
        );
        self.add_hit(id, x, y, w, h, None, true);
    }

    pub fn draw_scrollbar(
        &mut self,
        area: crate::ui::state_ui::ScrollArea,
        x: f32,
        y: f32,
        h: f32,
        scroll_y: f32,
        max_scroll: f32,
    ) {
        if self.pass_lenses_only || max_scroll <= 4.0 || h <= 40.0 {
            return;
        }
        let hit_x = x - 6.0;
        let hit_w = 16.5;
        let hovered = self.is_hovered(hit_x, y, hit_w, h);
        let track_w = if hovered { 6.5 } else { 4.5 };
        let draw_x = if hovered { x - 1.0 } else { x };
        self.gpu
            .fill_rounded(draw_x, y, track_w, h, track_w * 0.5, [1.0, 1.0, 1.0, if hovered { 0.16 } else { 0.08 }]);
        let ratio = (h / (h + max_scroll)).clamp(0.12, 0.86);
        let th = (h * ratio).max(28.0).min(h);
        let frac = (scroll_y / max_scroll).clamp(0.0, 1.0);
        let ty = y + (h - th) * frac;
        self.gpu.fill_rounded(
            draw_x,
            ty,
            track_w,
            th,
            track_w * 0.5,
            [
                self.theme.accent[0],
                self.theme.accent[1],
                self.theme.accent[2],
                if hovered { 0.92 } else { 0.65 },
            ],
        );
        self.add_hit(
            crate::ui::state_ui::HitId::Scrollbar(area),
            hit_x,
            y,
            hit_w,
            h,
            Some("اسحب للتنقل السريع في القائمة"),
            true,
        );
    }
}

/// Computes the exact `(start_u16, len_u16)` range in `ayah_clean` for a 1-based `word_index`
/// matching `tokenize_ayah_words` without assuming single-space separation.
pub fn word_u16_range(ayah_clean: &str, target_word_idx: u16) -> Option<(u32, u32)> {
    let mut word_idx: u16 = 0;
    let mut u16_pos: u32 = 0;
    let mut tok_start_u16: Option<u32> = None;
    let mut tok_start_byte: usize = 0;

    for (bi, ch) in ayah_clean.char_indices() {
        let ch_u16 = ch.len_utf16() as u32;
        if ch.is_whitespace() {
            if let Some(s_u16) = tok_start_u16.take() {
                let raw = &ayah_clean[tok_start_byte..bi];
                if !raw.chars().all(|c| matches!(c, '\u{06D6}'..='\u{06ED}')) {
                    word_idx = word_idx.saturating_add(1);
                    if word_idx == target_word_idx {
                        return Some((s_u16, u16_pos - s_u16));
                    }
                }
            }
        } else if tok_start_u16.is_none() {
            tok_start_u16 = Some(u16_pos);
            tok_start_byte = bi;
        }
        u16_pos += ch_u16;
    }

    if let Some(s_u16) = tok_start_u16 {
        let raw = &ayah_clean[tok_start_byte..];
        if !raw.chars().all(|c| matches!(c, '\u{06D6}'..='\u{06ED}')) {
            word_idx = word_idx.saturating_add(1);
            if word_idx == target_word_idx {
                return Some((s_u16, u16_pos - s_u16));
            }
        }
    }
    None
}
