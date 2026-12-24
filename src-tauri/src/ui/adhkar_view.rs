use crate::data::adhkar::{items_for_category, DhikrCategory};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::state_ui::{ActiveModal, AppUiState, DockPopover, HitId, ScrollArea};
use crate::ui::widgets::DrawCtx;

fn subtitle_is_visible(state: &AppUiState) -> bool {
    state.persisted.show_subtitle_ayah
        && state.active_modal == ActiveModal::None
        && state.active_popover == DockPopover::None
        && state.active_sync.is_some()
}

pub fn draw_adhkar_view(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let pw = if w < 680.0 {
        (w - 32.0).clamp(400.0, 920.0)
    } else {
        (w - 176.0).clamp(520.0, 920.0)
    };
    let py = 68.0 + crate::ui::update_banner_offset(state);
    let bot_limit = if subtitle_is_visible(state) { h - 160.0 } else { h - 114.0 };
    let ph = (bot_limit - py).clamp(280.0, 600.0);
    let px = (w - pw) * 0.5;
    let pad = 24.0;
    let narrow = pw < 640.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only {
        return;
    }

    // Header + Daily Streak & Wird Goal summary
    let streak = state.persisted.daily_streak_count;
    let today = crate::data::khatma::today_epoch_day();
    let ayahs_today = if state.persisted.daily_ayahs_date == today {
        state.persisted.daily_ayahs_read_today
    } else {
        0
    };
    let goal = state.persisted.daily_wird_goal_ayahs.max(1);
    let streak_str = format!(
        "الاستمرارية: {} يوم • الورد: {} من {} آية",
        to_arabic_digits(&streak.to_string()),
        to_arabic_digits(&ayahs_today.to_string()),
        to_arabic_digits(&goal.to_string())
    );
    let tabs: [(DhikrCategory, &str); 3] = [
        (DhikrCategory::Morning, "أذكار الصباح"),
        (DhikrCategory::Evening, "أذكار المساء"),
        (DhikrCategory::AfterPrayer, "بعد الصلاة"),
    ];
    let list_top = if narrow {
        ctx.gpu.draw_text(
            "أذكار المسلم والورد اليومي",
            px + pad,
            py + 12.0,
            pw - pad * 2.0,
            26.0,
            FontRole::CairoBold,
            17.5,
            ctx.theme.text_primary,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        let pill_w = (pw - pad * 2.0).min(300.0);
        let pill_x = px + pw - pad - pill_w;
        ctx.gpu.fill_rounded(pill_x, py + 42.0, pill_w, 26.0, 13.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.14]);
        ctx.gpu.stroke_rounded(pill_x, py + 42.0, pill_w, 26.0, 13.0, 0.85, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.36]);
        ctx.gpu.draw_text(&streak_str, pill_x + 8.0, py + 42.0, pill_w - 16.0, 26.0, FontRole::CairoSemiBold, 10.4, ctx.theme.gold, HAlign::Center, VAlign::Center, false, true);

        let gap = 6.0;
        let tw = ((pw - pad * 2.0 - gap * 2.0) / 3.0).clamp(78.0, 114.0);
        let mut tx = px + pw - pad;
        for (cat, lbl) in tabs {
            tx -= tw;
            ctx.draw_pill(HitId::AdhkarCategory(cat), tx, py + 76.0, tw, 26.0, lbl, state.adhkar_category == cat, false, 10.2, None);
            tx -= gap;
        }
        let cw_goal = ((pw - pad * 2.0 - 8.0) * 0.54).clamp(108.0, 138.0);
        let cw_rst = ((pw - pad * 2.0 - 8.0) * 0.46).clamp(84.0, 110.0);
        ctx.draw_pill(HitId::AdhkarResetCategory, px + pad, py + 108.0, cw_rst, 26.0, "تصفير العداد", false, false, 10.2, None);
        ctx.draw_pill(HitId::WirdGoalCycle, px + pad + cw_rst + 8.0, py + 108.0, cw_goal, 26.0, &format!("هدف: {} آية", to_arabic_digits(&goal.to_string())), false, false, 10.2, Some("تغيير هدف الورد اليومي"));
        py + 144.0
    } else {
        ctx.gpu.draw_text(
            "أذكار المسلم والورد اليومي",
            px + pw - pad - 280.0,
            py + 14.0,
            280.0,
            28.0,
            FontRole::CairoBold,
            19.0,
            ctx.theme.text_primary,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        let pill_w = 270.0f32.min((pw - pad * 2.0 - 292.0).max(200.0));
        ctx.gpu.fill_rounded(px + pad, py + 15.0, pill_w, 28.0, 14.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.14]);
        ctx.gpu.stroke_rounded(px + pad, py + 15.0, pill_w, 28.0, 14.0, 0.85, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.36]);
        ctx.gpu.draw_text(&streak_str, px + pad + 8.0, py + 15.0, pill_w - 16.0, 28.0, FontRole::CairoSemiBold, 10.8, ctx.theme.gold, HAlign::Center, VAlign::Center, false, true);

        let ty = py + 52.0;
        let mut tx = px + pw - pad;
        for (cat, lbl) in tabs {
            let bw = 104.0;
            tx -= bw;
            ctx.draw_pill(HitId::AdhkarCategory(cat), tx, ty, bw, 28.0, lbl, state.adhkar_category == cat, false, 11.0, None);
            tx -= 8.0;
        }
        ctx.draw_pill(HitId::AdhkarResetCategory, px + pad, ty, 88.0, 28.0, "تصفير العداد", false, false, 10.6, None);
        ctx.draw_pill(HitId::WirdGoalCycle, px + pad + 96.0, ty, 118.0, 28.0, &format!("هدف: {} آية", to_arabic_digits(&goal.to_string())), false, false, 10.5, Some("تغيير هدف الورد اليومي"));
        ty + 42.0
    };

    let list_h = (ph - (list_top - py) - 18.0).max(100.0);
    ctx.gpu.push_clip(px + 20.0, list_top, (pw - 36.0).max(160.0), list_h);

    let items = items_for_category(state.adhkar_category);
    let card_w = pw - pad * 2.0 - 12.0;
    let body_w = (card_w - 110.0).max(160.0);
    let start_y = list_top + 4.0 - state.adhkar_scroll_y;
    let mut cy = start_y;

    for item in items {
        let count = state.adhkar_counts.get(item.id).copied().unwrap_or(0);
        let done = count >= item.target_count;
        let frac = (count as f32 / item.target_count.max(1) as f32).clamp(0.0, 1.0);
        let mh = ctx
            .gpu
            .typo
            .create_layout(
                item.text,
                FontRole::AmiriQuran,
                16.5,
                HAlign::Right,
                VAlign::Top,
                true,
                true,
                body_w,
                500.0,
            )
            .as_ref()
            .map(|l| TypographyEngine::measure_layout(l).1)
            .unwrap_or(46.0);
        let ch = (mh + 62.0).max(96.0);

        if cy + ch >= list_top && cy <= list_top + list_h {
            let cx = px + pad + 10.0;
            let bg = if done {
                [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.16]
            } else {
                ctx.theme.pill_fill
            };
            ctx.gpu.fill_rounded(cx, cy, card_w, ch, 16.0, bg);
            if frac > 0.01 {
                ctx.gpu.fill_rounded(cx + 8.0, cy + ch - 6.0, ((card_w - 16.0) * frac).max(6.0), 3.0, 1.5, if done { ctx.theme.gold } else { ctx.theme.accent });
            }
            ctx.gpu.stroke_rounded(
                cx,
                cy,
                card_w,
                ch,
                16.0,
                if done { 1.0 } else { 0.8 },
                if done { ctx.theme.gold } else { ctx.theme.border_subtle },
            );

            ctx.gpu.draw_text(
                item.title,
                cx + 106.0,
                cy + 9.0,
                body_w - 10.0,
                22.0,
                FontRole::CairoBold,
                12.8,
                ctx.theme.gold,
                HAlign::Right,
                VAlign::Center,
                false,
                true,
            );
            ctx.gpu.draw_text(
                item.text,
                cx + 100.0,
                cy + 32.0,
                body_w,
                mh + 6.0,
                FontRole::AmiriQuran,
                16.5,
                ctx.theme.text_primary,
                HAlign::Right,
                VAlign::Top,
                true,
                true,
            );
            ctx.gpu.draw_text(
                item.benefit,
                cx + 100.0,
                cy + ch - 26.0,
                body_w,
                18.0,
                FontRole::CairoRegular,
                10.2,
                ctx.theme.text_secondary,
                HAlign::Right,
                VAlign::Center,
                false,
                true,
            );

            // Tap-to-count pill on left side (Arabic-native reading order: zero BIDI flip!)
            let pill_lbl = if done {
                "تم ✓".to_string()
            } else {
                format!(
                    "{} من {}",
                    to_arabic_digits(&count.to_string()),
                    to_arabic_digits(&item.target_count.to_string())
                )
            };
            ctx.draw_pill(
                HitId::AdhkarTap(item.id),
                cx + 14.0,
                cy + (ch - 36.0) * 0.5,
                74.0,
                36.0,
                &pill_lbl,
                done,
                !done,
                11.8,
                Some("اضغط للتسبيح والعد"),
            );
        }
        cy += ch + 10.0;
    }

    let content_h = (cy + 14.0) - start_y;
    state.adhkar_max_scroll = (content_h - list_h).max(0.0);
    state.adhkar_scroll_y = state.adhkar_scroll_y.clamp(0.0, state.adhkar_max_scroll);
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(
        ScrollArea::Adhkar,
        px + 10.0,
        list_top + 4.0,
        list_h - 8.0,
        state.adhkar_scroll_y,
        state.adhkar_max_scroll,
    );
}
