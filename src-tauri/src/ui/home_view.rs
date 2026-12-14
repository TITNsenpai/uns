use crate::data::reciter_meta::get_reciter_profile;
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::gpu::GlassLensSpec;
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{AppUiState, HitId};
use crate::ui::widgets::DrawCtx;

pub fn draw_home_view(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    let cur_rec = state.current_reciter();
    let cur_surah = state.quran.surah_by_number(state.persisted.last_surah);

    let avail_h = (h - 218.0).max(260.0);
    let h_scale = (avail_h / 435.0).clamp(0.72, 1.0);
    let w_scale = ((w - 130.0) / 760.0).clamp(0.76, 1.0);
    let ui_scale = h_scale.min(w_scale);
    let total_stage_h = 438.0 * ui_scale;
    let stage_top = (64.0 + ((avail_h - total_stage_h) * 0.36).max(0.0)).min(92.0);

    // 1. Mindful Tag Pill ("خشوع وتدبّر")
    let tag_w = 104.0 * ui_scale.max(0.88);
    let tag_h = 26.0 * ui_scale.max(0.88);
    let tag_x = (w - tag_w) * 0.5;
    ctx.draw_panel_surface(tag_x, stage_top, tag_w, tag_h, tag_h * 0.5, 12.0, 0.14, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        ctx.gpu.draw_text("خشوع وتدبّر", tag_x, stage_top, tag_w, tag_h, FontRole::CairoSemiBold, 11.5 * ui_scale.max(0.88), ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    }

    // 2. Large Glowing Amiri Quran Surah Hero Title + Subtitle
    let title_y = stage_top + tag_h + 2.0 * ui_scale;
    let sub_y = title_y + 52.0 * ui_scale + 4.0 * ui_scale;
    if !ctx.pass_lenses_only {
        ctx.gpu.draw_text_glow(
            &cur_surah.name,
            70.0,
            title_y,
            w - 140.0,
            54.0 * ui_scale,
            FontRole::AmiriQuran,
            42.0 * ui_scale,
            ctx.theme.text_primary,
            HAlign::Center,
            VAlign::Center,
        );
        let sub = format!("{} — {}", cur_rec.name, cur_rec.style);
        ctx.gpu.draw_text(
            &sub,
            80.0,
            sub_y,
            w - 160.0,
            22.0 * ui_scale,
            FontRole::CairoSemiBold,
            (13.0 * ui_scale).max(10.5),
            ctx.theme.text_secondary,
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );
    }

    // 3. Optional Friday Al-Kahf Banner
    let cards_top = if state.is_friday {
        let fw = 400.0 * ui_scale.max(0.85);
        let fx = (w - fw) * 0.5;
        let fy = sub_y + 24.0 * ui_scale + 4.0 * ui_scale;
        ctx.draw_panel_surface(fx, fy, fw, 38.0 * ui_scale, 18.0, 14.0, 0.16, 1.0, [-1e4, -1e4, 1e4, 1e4]);
        if !ctx.pass_lenses_only {
            ctx.gpu.draw_text("سنن يوم الجمعة • سورة الكهف", fx + 144.0, fy, fw - 158.0, 38.0 * ui_scale, FontRole::CairoSemiBold, 12.0 * ui_scale.max(0.88), ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            ctx.draw_pill(HitId::FridayListen, fx + 78.0, fy + 6.0, 58.0, 26.0 * ui_scale.max(0.88), "استمع", false, true, 11.0, None);
            ctx.draw_pill(HitId::FridayRead, fx + 12.0, fy + 6.0, 58.0, 26.0 * ui_scale.max(0.88), "اقرأ", false, false, 11.0, None);
        }
        fy + 44.0 * ui_scale
    } else {
        sub_y + 24.0 * ui_scale + 10.0 * ui_scale
    };

    // 4. 5-Card Spring Coverflow Carousel (matches docs/screenshots/home-liquid-glass.png!)
    let total = state.coverflow_list.len();
    if total == 0 {
        return;
    }
    let center_pos = state.coverflow_pos.value;
    let center_i = center_pos.round().clamp(0.0, (total - 1) as f32) as isize;
    let base_w = 204.0 * ui_scale;
    let base_h = 222.0 * ui_scale;
    let card_cy = cards_top + base_h * 0.52;

    // Paint back-to-front by distance |delta| so front center card always sits visually on top
    let mut order: Vec<isize> = (-2..=2).collect();
    order.sort_by(|a, b| b.abs().cmp(&a.abs()));

    for rel in order {
        let idx = center_i + rel;
        if idx < 0 || idx >= total as isize {
            continue;
        }
        let rec = &state.coverflow_list[idx as usize];
        let delta = idx as f32 - center_pos;
        let abs_d = delta.abs();
        let scale = (1.0 - abs_d * 0.145).clamp(0.68, 1.0);
        let cw = base_w * scale;
        let ch = base_h * scale;
        let offset_x = delta * (156.0 * ui_scale);
        let cx = w * 0.5 + offset_x - cw * 0.5;
        let cy = card_cy - ch * 0.5 + abs_d * 9.0 * ui_scale;
        let opacity = (1.0 - abs_d * 0.16).clamp(0.54, 1.0);
        let is_center = abs_d < 0.45;
        let is_current = rec.reciter_key == cur_rec.reciter_key;
        let radius = 24.0 * scale;

        if ctx.pass_lenses_only {
            ctx.lenses.push(GlassLensSpec::new(
                cx,
                cy,
                cw,
                ch,
                radius,
                18.0 * scale,
                if is_center { 0.16 } else { 0.10 },
                opacity,
            ));
            continue;
        }

        // Subtle glass veil + rim on overlapping card so depth between stacked cards reads clearly
        let mut fill = ctx.theme.surface_panel;
        fill[3] = if is_center { 0.24 } else { 0.18 * opacity };
        ctx.gpu.fill_rounded(cx, cy, cw, ch, radius, fill);
        let mut rim = if is_current && is_center { ctx.theme.accent } else { ctx.theme.border_subtle };
        rim[3] = if is_center { 0.46 } else { 0.22 * opacity };
        ctx.gpu.stroke_rounded(cx, cy, cw, ch, radius, if is_current && is_center { 1.4 } else { 1.0 }, rim);

        let prof = get_reciter_profile(rec);
        let s = ui_scale * scale;
        let av_r = 26.0 * s;
        let av_cy = cy + 14.0 * s + av_r;
        ctx.gpu.draw_circle_avatar(
            prof.photo_rel,
            cx + cw * 0.5,
            av_cy,
            av_r,
            if is_current { ctx.theme.accent } else { ctx.theme.border_subtle },
            1.6 * s,
        );

        let name_y = av_cy + av_r + 6.0 * s;
        let name_h = 22.0 * s;
        ctx.gpu.draw_text(
            &rec.name,
            cx + 10.0 * s,
            name_y,
            cw - 20.0 * s,
            name_h,
            FontRole::CairoBold,
            (15.0 * s).max(10.0),
            [ctx.theme.text_primary[0], ctx.theme.text_primary[1], ctx.theme.text_primary[2], opacity],
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );

        let prof_title_y = name_y + name_h;
        let prof_title_h = 17.0 * s;
        ctx.gpu.draw_text(
            &prof.title,
            cx + 10.0 * s,
            prof_title_y,
            cw - 20.0 * s,
            prof_title_h,
            FontRole::CairoSemiBold,
            (11.0 * s).max(8.2),
            [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.92 * opacity],
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );

        let btn_w = (104.0 * s).max(74.0);
        let btn_h = (26.0 * s).max(20.0);
        let btn_x = cx + (cw - btn_w) * 0.5;
        let btn_y = cy + ch - btn_h - 12.0 * s;
        let bio_y = prof_title_y + prof_title_h + 3.0 * s;
        let bio_h = (btn_y - 6.0 * s - bio_y).max(0.0);
        if bio_h >= 12.0 {
            ctx.gpu.push_clip(cx + 12.0 * s, bio_y, cw - 24.0 * s, bio_h);
            ctx.gpu.draw_text(
                &prof.bio,
                cx + 12.0 * s,
                bio_y,
                cw - 24.0 * s,
                bio_h,
                FontRole::CairoRegular,
                (9.6 * s).max(8.0),
                [ctx.theme.text_secondary[0], ctx.theme.text_secondary[1], ctx.theme.text_secondary[2], 0.85 * opacity],
                HAlign::Center,
                VAlign::Top,
                true,
                true,
            );
            ctx.gpu.pop_clip();
        }

        let cta_lbl = if is_current {
            if state.is_playing { "يتلو الآن" } else { "القارئ المختار" }
        } else {
            "اختيار"
        };
        ctx.draw_pill(
            HitId::CoverflowCard(idx as usize),
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            cta_lbl,
            false,
            is_current,
            (11.5 * s).max(9.0),
            None,
        );
        ctx.add_hit(HitId::CoverflowCard(idx as usize), cx, cy, cw, ch, None, true);
    }

    // 5. Bottom Coverflow Pager Pill (< dots counter >)
    let pag_w = 228.0 * ui_scale.max(0.90);
    let pag_h = 32.0 * ui_scale.max(0.90);
    let pag_x = (w - pag_w) * 0.5;
    let pag_y = card_cy + base_h * 0.5 + 12.0 * ui_scale;
    ctx.draw_panel_surface(pag_x, pag_y, pag_w, pag_h, 17.0, 14.0, 0.14, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        // Right chevron (prev in RTL)
        let r_cx = pag_x + pag_w - 19.0;
        let (ptx, pty, psc, _) = ctx.eval_magnetic(&HitId::CoverflowPrev, r_cx - 12.0, pag_y + 5.0, 24.0, 24.0, 3.0, 0.14);
        let p_anim = ctx.current_icon_anim(&HitId::CoverflowPrev, false);
        ctx.gpu.fill_circle(r_cx + ptx, pag_y + 17.0 + pty, 12.0 * psc, ctx.theme.pill_fill);
        draw_icon_animated(ctx.gpu, IconKind::ChevronRight, r_cx + ptx * 1.2, pag_y + 17.0 + pty * 1.2, 12.0 * psc, ctx.theme.text_primary, p_anim);
        ctx.add_hit(HitId::CoverflowPrev, r_cx - 12.0, pag_y + 5.0, 24.0, 24.0, Some("القارئ السابق"), true);

        // Counter on left of dots
        let cnt_txt = format!(
            "{} من {}",
            to_arabic_digits(&(state.coverflow_index + 1).to_string()),
            to_arabic_digits(&total.to_string())
        );
        ctx.gpu.draw_text(&cnt_txt, pag_x + 34.0, pag_y, 64.0, pag_h, FontRole::CairoSemiBold, 11.0, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);

        // Dots window
        let max_dots = total.min(6);
        let start_d = state.coverflow_index.saturating_sub(2).min(total.saturating_sub(max_dots));
        for d in 0..max_dots {
            let real_i = start_d + d;
            let active = real_i == state.coverflow_index;
            let dx = pag_x + 106.0 + d as f32 * 13.0;
            let dy = pag_y + 17.0;
            if active {
                ctx.gpu.fill_rounded(dx - 6.0, dy - 3.0, 14.0, 6.0, 3.0, ctx.theme.cta_fill);
            } else {
                ctx.gpu.fill_circle(dx, dy, 3.0, [1.0, 1.0, 1.0, 0.35]);
            }
            ctx.add_hit(HitId::CoverflowDot(real_i), dx - 6.0, dy - 8.0, 14.0, 16.0, None, true);
        }

        // Left chevron (next in RTL)
        let l_cx = pag_x + 19.0;
        let (ntx, nty, nsc, _) = ctx.eval_magnetic(&HitId::CoverflowNext, l_cx - 12.0, pag_y + 5.0, 24.0, 24.0, 3.0, 0.14);
        let n_anim = ctx.current_icon_anim(&HitId::CoverflowNext, false);
        ctx.gpu.fill_circle(l_cx + ntx, pag_y + 17.0 + nty, 12.0 * nsc, ctx.theme.pill_fill);
        draw_icon_animated(ctx.gpu, IconKind::ChevronLeft, l_cx + ntx * 1.2, pag_y + 17.0 + nty * 1.2, 12.0 * nsc, ctx.theme.text_primary, n_anim);
        ctx.add_hit(HitId::CoverflowNext, l_cx - 12.0, pag_y + 5.0, 24.0, 24.0, Some("القارئ التالي"), true);
    }
}
