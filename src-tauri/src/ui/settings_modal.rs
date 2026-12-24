use crate::data::backgrounds_meta::{filter_backgrounds, BgKind, BACKGROUND_CATEGORIES};
use crate::data::quran::QuranDataset;
use crate::data::{resolve_audio_root, to_arabic_digits};
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{AppUiState, HitId, SettingsTab};
use crate::ui::theme::{palette_for, ALL_THEME_KEYS};
use crate::ui::widgets::DrawCtx;

pub fn draw_settings_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    // Same center-stage sanctuary geometry as Reader & Khatma so top capsule, right glass rail & bottom dock remain live!
    let pw = (w - 112.0).clamp(520.0, 880.0).min((w - 24.0).max(320.0));
    let ph = ((h - 182.0).min(h * 0.84)).max(320.0);
    let px = (((w - 58.0) - pw) * 0.5 + 10.0)
        .max(12.0)
        .min((w - pw - 12.0).max(12.0));
    let py = 68.0;
    let mx = px;
    let my = py;
    let mw = pw;
    let mh = ph;

    ctx.draw_panel_surface(mx, my, mw, mh, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only {
        return;
    }

    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    // 1. Inner Translucent Navigation Rail matching Main App Sanctuary style
    let rail_w = if mw < 640.0 {
        152.0
    } else if mw < 760.0 {
        176.0
    } else {
        208.0
    };
    let rail_x = mx + mw - rail_w;
    ctx.gpu.push_clip(rail_x, my, rail_w, mh);
    ctx.gpu.fill_rounded(rail_x, my, rail_w, mh, ctx.theme.corner_radius, [1.0, 1.0, 1.0, if ctx.is_glass_mode { 0.04 } else { 0.08 }]);
    ctx.gpu.pop_clip();
    ctx.gpu.draw_line(rail_x, my + 16.0, rail_x, my + mh - 16.0, 1.0, ctx.theme.border_subtle);

    ctx.gpu.draw_text(
        "إعدادات أُنس",
        rail_x + 14.0,
        my + 18.0,
        rail_w - 30.0,
        26.0,
        FontRole::CairoBold,
        17.0,
        ctx.theme.text_primary,
        HAlign::Right,
        VAlign::Center,
        false,
        true,
    );
    ctx.gpu.draw_text(
        "تخصيص المظهر والأداء",
        rail_x + 14.0,
        my + 44.0,
        rail_w - 30.0,
        18.0,
        FontRole::CairoRegular,
        10.8,
        ctx.theme.text_secondary,
        HAlign::Right,
        VAlign::Center,
        false,
        true,
    );

    let tabs: [(SettingsTab, IconKind, &str); 5] = [
        (SettingsTab::Themes, IconKind::Moon, "المظهر والثيمات"),
        (SettingsTab::Backgrounds, IconKind::Leaf, "المشاهد والخلفيات"),
        (SettingsTab::ReadingSync, IconKind::Book, "القراءة والتزامن"),
        (SettingsTab::AudioStorage, IconKind::Download, "الصوت والتخزين"),
        (SettingsTab::SystemPerf, IconKind::Settings, "النظام والأداء"),
    ];
    let mut ty = my + 78.0;
    for (tab, icon, label) in tabs {
        let active = state.settings_tab == tab;
        let hit = HitId::SettingsSwitchTab(tab);
        let bx = rail_x + 12.0;
        let bw = rail_w - 24.0;
        let bh = 40.0;
        let hovered = ctx.is_hovered(bx, ty, bw, bh);
        let fill = if active {
            ctx.theme.cta_fill
        } else if hovered {
            ctx.theme.pill_hover
        } else {
            ctx.theme.pill_fill
        };
        let rim = if active { ctx.theme.cta_fill } else { ctx.theme.border_subtle };
        ctx.gpu.fill_rounded(bx, ty, bw, bh, 10.0, fill);
        ctx.gpu.stroke_rounded(bx, ty, bw, bh, 10.0, 0.8, rim);
        let ico_anim = ctx.eval_icon_anim(&hit, bx, ty, bw, bh, active);
        let ico_col = if active { ctx.theme.cta_ink } else { ctx.theme.text_secondary };
        let txt_col = if active { ctx.theme.cta_ink } else { ctx.theme.text_primary };
        draw_icon_animated(ctx.gpu, icon, bx + bw - 22.0, ty + bh * 0.5, 15.5, ico_col, ico_anim);
        ctx.gpu.draw_text(
            label,
            bx + 10.0,
            ty,
            bw - 46.0,
            bh,
            if active { FontRole::CairoBold } else { FontRole::CairoSemiBold },
            12.0,
            txt_col,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(hit, bx, ty, bw, bh, None, true);
        ty += 47.0;
    }

    // Quiet plain version caption inside Sidebar Rail
    let ver_ar = to_arabic_digits(env!("CARGO_PKG_VERSION"));
    let ver_note = if state.persisted.low_ram_mode {
        format!("أُنس {ver_ar} • وضع الذاكرة الخفيف")
    } else {
        format!("أُنس {ver_ar}")
    };
    ctx.gpu.draw_text(
        &ver_note,
        rail_x + 14.0,
        my + mh - 42.0,
        rail_w - 28.0,
        24.0,
        FontRole::CairoRegular,
        10.5,
        ctx.theme.text_secondary,
        HAlign::Center,
        VAlign::Center,
        false,
        true,
    );

    // 2. Left Content Pane
    let pane_x = mx + 16.0;
    let pane_w = rail_x - mx - 30.0;
    let (tab_title, tab_sub) = match state.settings_tab {
        SettingsTab::Themes => ("المظهر والزجاج السائل", "اختر من ٨ ثيمات واضبط الشفافية وإضاءة الخلفية"),
        SettingsTab::Backgrounds => ("معرض المشاهد والخلفيات", "صور HD ومشاهد فيديو حية خالية من العلامات المائية"),
        SettingsTab::ReadingSync => ("القراءة والتزامن الصوتي", "معاينة حية لحجم الخط القرآني ومعايرة تتبع الآيات"),
        SettingsTab::AudioStorage => ("الصوت والمكتبة الأوفلاين", "مؤثرات الواجهة وتنزيل التفسير ومجلد التلاوات"),
        SettingsTab::SystemPerf => ("النظام والأداء والاختصارات", "استهلاك الذاكرة والجزيرة التفاعلية واختصارات لوحة المفاتيح"),
    };

    // Close X button top-left of content pane (mirrors Reader/Khatma header tool style)
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, pane_x, my + 16.0, 32.0, 32.0, false);
    ctx.gpu.fill_circle(pane_x + 16.0, my + 32.0, 15.0, ctx.theme.pill_fill);
    ctx.gpu.stroke_circle(pane_x + 16.0, my + 32.0, 15.0, 0.8, ctx.theme.border_subtle);
    draw_icon_animated(ctx.gpu, IconKind::Close, pane_x + 16.0, my + 32.0, 13.5, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, pane_x, my + 16.0, 32.0, 32.0, Some("إغلاق الإعدادات"), true);

    ctx.gpu.draw_text(tab_title, pane_x + 40.0, my + 14.0, pane_w - 44.0, 24.0, FontRole::CairoBold, 16.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text(tab_sub, pane_x + 40.0, my + 38.0, pane_w - 44.0, 18.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_line(pane_x, my + 62.0, pane_x + pane_w, my + 62.0, 1.0, ctx.theme.border_subtle);

    let sy = my + 70.0;
    let sh = mh - 84.0;
    let ix = pane_x + 12.0; // leave 12px on far left for crisp scrollbar
    let iw = pane_w - 14.0;
    ctx.gpu.push_clip(pane_x, sy, pane_w, sh);

    let start_y = sy + 6.0 - state.settings_scroll_y;
    let mut cy = start_y;

    match state.settings_tab {
        SettingsTab::Themes => {
            cy = sub_head(ctx, ix, cy, iw, "الثيمات المعمارية", sy, sh);
            let cols = if iw < 420.0 {
                1usize
            } else if iw < 540.0 {
                2usize
            } else {
                4usize
            };
            let gap = 10.0;
            let cw = (iw - gap * (cols as f32 - 1.0)) / cols as f32;
            let ch = 70.0;
            for (i, (tid, lbl)) in ALL_THEME_KEYS.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let bx = ix + (cols - 1 - col) as f32 * (cw + gap);
                let by = cy + row as f32 * (ch + 10.0);
                let act = state.persisted.ui_theme == *tid;
                let pal = palette_for(tid);
                if by + ch >= sy && by <= sy + sh {
                    let hovered = ctx.is_hovered(bx, by, cw, ch);
                    let card_bg = if act {
                        [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.16]
                    } else if hovered {
                        ctx.theme.pill_hover
                    } else {
                        ctx.theme.pill_fill
                    };
                    ctx.gpu.fill_rounded(bx, by, cw, ch, 12.0, card_bg);
                    ctx.gpu.stroke_rounded(bx, by, cw, ch, 12.0, if act { 1.2 } else { 0.8 }, if act { ctx.theme.accent } else { ctx.theme.border_subtle });

                    // Mini theme preview swatches top-right
                    ctx.gpu.fill_rounded(bx + cw - 54.0, by + 10.0, 44.0, 22.0, 11.0, [pal.glass_tint[0], pal.glass_tint[1], pal.glass_tint[2], 0.88]);
                    ctx.gpu.stroke_rounded(bx + cw - 54.0, by + 10.0, 44.0, 22.0, 11.0, 0.8, [1.0, 1.0, 1.0, 0.24]);
                    ctx.gpu.fill_circle(bx + cw - 22.0, by + 21.0, 6.5, pal.swatch_a);
                    ctx.gpu.fill_circle(bx + cw - 36.0, by + 21.0, 5.5, pal.gold);

                    if act {
                        let chk_anim = ctx.current_icon_anim(&HitId::SettingsThemeSwatch(tid.to_string()), true);
                        ctx.gpu.fill_circle(bx + 18.0, by + 21.0, 9.0, ctx.theme.accent);
                        draw_icon_animated(ctx.gpu, IconKind::Check, bx + 18.0, by + 21.0, 11.0, ctx.theme.cta_ink, chk_anim);
                    }
                    ctx.gpu.draw_text(lbl, bx + 8.0, by + 37.0, cw - 16.0, 24.0, FontRole::CairoSemiBold, 10.6, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                    ctx.add_hit(HitId::SettingsThemeSwatch(tid.to_string()), bx, by, cw, ch, None, true);
                }
            }
            let theme_rows = (ALL_THEME_KEYS.len() + cols - 1) / cols;
            cy += theme_rows as f32 * (ch + 10.0) + 10.0;

            cy = sub_head(ctx, ix, cy, iw, "الزجاج السائل والإضاءة", sy, sh);
            let g_pct = format!("{}٪", to_arabic_digits(&(state.persisted.glass_intensity * 100.0).round().to_string()));
            let br_norm = ((state.persisted.bg_brightness as f32 - 0.4) / 0.75).clamp(0.0, 1.0);
            let b_pct = format!("{}٪", to_arabic_digits(&(state.persisted.bg_brightness * 100.0).round().to_string()));
            if iw < 440.0 {
                if cy + 78.0 >= sy && cy <= sy + sh {
                    draw_slider_card(ctx, ix, cy, iw, "شدة الانكسار والشفافية", &g_pct, state.persisted.glass_intensity as f32, HitId::SettingsGlassSlider);
                }
                if cy + 160.0 >= sy && cy + 82.0 <= sy + sh {
                    draw_slider_card(ctx, ix, cy + 82.0, iw, "إضاءة وسطوع الخلفية", &b_pct, br_norm, HitId::SettingsBrightnessSlider);
                }
                cy += 170.0;
            } else {
                let card_w = (iw - 12.0) * 0.5;
                if cy + 78.0 >= sy && cy <= sy + sh {
                    draw_slider_card(ctx, ix + card_w + 12.0, cy, card_w, "شدة الانكسار والشفافية", &g_pct, state.persisted.glass_intensity as f32, HitId::SettingsGlassSlider);
                    draw_slider_card(ctx, ix, cy, card_w, "إضاءة وسطوع الخلفية", &b_pct, br_norm, HitId::SettingsBrightnessSlider);
                }
                cy += 88.0;
            }

            cy = sub_head(ctx, ix, cy, iw, "اللمسات التفاعلية", sy, sh);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "هالة التنفس والسكينة في وضع الشاشة الكاملة", state.persisted.breathing_focus_enabled, HitId::SettingsBreathingToggle);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "مؤشر تقدم السورة العلوي في شريط المشغل", state.persisted.ayah_progress_ring_enabled, HitId::SettingsProgressRingToggle);
        }
        SettingsTab::Backgrounds => {
            // Top Controls Card: Media filter + Auto-rotate + Upload button
            let mf = state.persisted.auto_rotate_media.as_str();
            let vid_cnt = filter_backgrounds(state.bg_category_filter, "videos").len();
            let pho_cnt = filter_backgrounds(state.bg_category_filter, "photos").len();
            let all_cnt = vid_cnt + pho_cnt;
            let wrap_bg_hdr = iw < 470.0;
            let hdr_card_h = if wrap_bg_hdr { 114.0 } else { 80.0 };
            if cy + hdr_card_h + 4.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, hdr_card_h, 16.0, ctx.theme.pill_fill);
                ctx.gpu.stroke_rounded(ix, cy, iw, hdr_card_h, 16.0, 0.8, ctx.theme.border_subtle);

                if wrap_bg_hdr {
                    let fp_w = ((iw - 36.0) / 3.0).clamp(74.0, 102.0);
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(0), ix + iw - 12.0 - fp_w, cy + 10.0, fp_w, 26.0, &format!("الكل ({})", to_arabic_digits(&all_cnt.to_string())), mf == "all", false, 10.0, None);
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(1), ix + iw - 12.0 - fp_w * 2.0 - 6.0, cy + 10.0, fp_w, 26.0, &format!("فيديو حي ({})", to_arabic_digits(&vid_cnt.to_string())), mf == "videos", false, 10.0, None);
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(2), ix + iw - 12.0 - fp_w * 3.0 - 12.0, cy + 10.0, fp_w, 26.0, &format!("صور HD ({})", to_arabic_digits(&pho_cnt.to_string())), mf == "photos", false, 10.0, None);

                    ctx.draw_pill(HitId::SettingsUploadCustomBg, ix + iw - 154.0, cy + 44.0, 142.0, 26.0, "+ رفع صورة أو فيديو", false, true, 10.5, None);

                    ctx.draw_pill(HitId::SettingsAutoRotateToggle, ix + iw - 140.0, cy + 78.0, 128.0, 26.0, "التغيير التلقائي", state.persisted.auto_rotate_bg, false, 10.2, None);
                    let mut ax = ix + iw - 144.0;
                    for (secs, lbl) in [(30u32, "٣٠ ث"), (60, "١ د"), (300, "٥ د"), (900, "١٥ د")] {
                        ax -= 42.0;
                        ctx.draw_pill(HitId::SettingsAutoRotateInterval(secs), ax, cy + 78.0, 38.0, 26.0, lbl, state.persisted.auto_rotate_secs == secs, false, 9.8, None);
                        ax -= 4.0;
                    }
                    ctx.draw_pill(HitId::SettingsBgRotateNow, ix + 12.0, cy + 78.0, 72.0, 26.0, "التالي ↻", false, false, 9.8, Some("تبديل الخلفية فورًا"));
                } else {
                    // Row 1: Media Filter Pills (Right) + Upload CTA (Left)
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(0), ix + iw - 102.0, cy + 10.0, 90.0, 26.0, &format!("الكل ({})", to_arabic_digits(&all_cnt.to_string())), mf == "all", false, 10.5, None);
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(1), ix + iw - 208.0, cy + 10.0, 100.0, 26.0, &format!("فيديو حي ({})", to_arabic_digits(&vid_cnt.to_string())), mf == "videos", false, 10.5, None);
                    ctx.draw_pill(HitId::SettingsBgMediaFilter(2), ix + iw - 310.0, cy + 10.0, 96.0, 26.0, &format!("صور HD ({})", to_arabic_digits(&pho_cnt.to_string())), mf == "photos", false, 10.5, None);
                    ctx.draw_pill(HitId::SettingsUploadCustomBg, ix + 12.0, cy + 10.0, 142.0, 26.0, "+ رفع صورة أو فيديو", false, true, 10.8, None);

                    // Row 2: Auto-rotate toggle & interval pills & instant cycle button
                    ctx.draw_pill(HitId::SettingsAutoRotateToggle, ix + iw - 150.0, cy + 44.0, 138.0, 26.0, "التغيير التلقائي", state.persisted.auto_rotate_bg, false, 10.5, None);
                    let mut ax = ix + iw - 156.0;
                    for (secs, lbl) in [(30u32, "٣٠ ث"), (60, "١ د"), (300, "٥ د"), (900, "١٥ د")] {
                        ax -= 48.0;
                        ctx.draw_pill(HitId::SettingsAutoRotateInterval(secs), ax, cy + 44.0, 44.0, 26.0, lbl, state.persisted.auto_rotate_secs == secs, false, 10.2, None);
                        ax -= 4.0;
                    }
                    ctx.draw_pill(HitId::SettingsBgRotateNow, ix + 12.0, cy + 44.0, 96.0, 26.0, "تبديل الآن ↻", false, false, 10.5, Some("تجربة الخلفية التالية فورًا"));
                }
            }
            cy += hdr_card_h + 10.0;

            // Category Pills (wrapped cleanly)
            let mut cx_cat = ix + iw;
            let mut cat_y = cy;
            for (idx, cat) in BACKGROUND_CATEGORIES.iter().enumerate() {
                let bw = (cat.label.chars().count() as f32 * 6.5 + 22.0).clamp(54.0, 134.0);
                if cx_cat - bw < ix {
                    cx_cat = ix + iw;
                    cat_y += 30.0;
                }
                cx_cat -= bw;
                if cat_y + 24.0 >= sy && cat_y <= sy + sh {
                    ctx.draw_pill(HitId::SettingsBgCategory(idx), cx_cat, cat_y, bw, 24.0, cat.label, state.bg_category_filter == cat.id, false, 10.2, None);
                }
                cx_cat -= 6.0;
            }
            cy = cat_y + 34.0;

            // Responsive 2-or-3-Column HD Thumbnail Grid
            let presets = filter_backgrounds(state.bg_category_filter, &state.persisted.auto_rotate_media);
            let cols = if iw < 380.0 { 2usize } else { 3usize };
            let tc_w = (iw - 10.0 * (cols as f32 - 1.0)) / cols as f32;
            let tc_h = 112.0;
            for (i, bg) in presets.iter().enumerate() {
                let col = i % cols;
                let row = i / cols;
                let bx = ix + (cols - 1 - col) as f32 * (tc_w + 10.0);
                let by = cy + row as f32 * (tc_h + 10.0);
                if by + tc_h >= sy && by <= sy + sh {
                    let act = state.persisted.background_id == bg.id;
                    ctx.gpu.draw_thumb_rounded(bg.thumb, bx, by, tc_w, tc_h, 14.0);
                    ctx.gpu.fill_rounded(bx + 5.0, by + tc_h - 31.0, tc_w - 10.0, 26.0, 9.0, [0.03, 0.06, 0.11, 0.84]);
                    ctx.gpu.draw_text(bg.label, bx + 11.0, by + tc_h - 31.0, tc_w - 22.0, 26.0, FontRole::CairoSemiBold, 10.8, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);

                    let badge_col = if bg.kind == BgKind::Video { ctx.theme.gold } else { ctx.theme.accent };
                    ctx.gpu.fill_rounded(bx + 8.0, by + 8.0, 62.0, 20.0, 10.0, [0.04, 0.08, 0.14, 0.84]);
                    ctx.gpu.draw_text(bg.badge, bx + 8.0, by + 8.0, 62.0, 20.0, FontRole::CairoSemiBold, 9.5, badge_col, HAlign::Center, VAlign::Center, false, true);
                    if act {
                        ctx.gpu.stroke_rounded(bx, by, tc_w, tc_h, 14.0, 2.2, ctx.theme.accent);
                        ctx.gpu.fill_circle(bx + tc_w - 18.0, by + 18.0, 9.5, ctx.theme.accent);
                        let chk_anim = ctx.current_icon_anim(&HitId::SettingsBgPreset(bg.id.to_string()), true);
                        draw_icon_animated(ctx.gpu, IconKind::Check, bx + tc_w - 18.0, by + 18.0, 11.0, ctx.theme.cta_ink, chk_anim);
                    }
                    ctx.add_hit(HitId::SettingsBgPreset(bg.id.to_string()), bx, by, tc_w, tc_h, None, true);
                }
            }
            let rows = (presets.len() + cols - 1) / cols;
            cy += rows as f32 * (tc_h + 10.0) + 8.0;
        }
        SettingsTab::ReadingSync => {
            // Live Font Preview Card
            let stack_font = iw < 480.0;
            let f_card_h = if stack_font { 184.0 } else { 152.0 };
            if cy + f_card_h + 10.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, f_card_h, 18.0, [1.0, 1.0, 1.0, 0.05]);
                ctx.gpu.stroke_rounded(ix, cy, iw, f_card_h, 18.0, 0.9, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.30]);
                let preview_sz = (26.0 * state.persisted.font_scale as f32).clamp(18.0, 40.0);
                ctx.gpu.draw_text("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ ﴿١﴾", ix + 20.0, cy + 14.0, iw - 40.0, 68.0, FontRole::AmiriQuran, preview_sz, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
                ctx.gpu.draw_line(ix + 18.0, cy + 92.0, ix + iw - 18.0, cy + 92.0, 1.0, [1.0, 1.0, 1.0, 0.08]);

                let fnt_norm = ((state.persisted.font_scale as f32 - 0.75) / 0.90).clamp(0.0, 1.0);
                let fnt_pct = format!("{}٪", to_arabic_digits(&(state.persisted.font_scale * 100.0).round().to_string()));
                if stack_font {
                    ctx.gpu.draw_text("حجم الخط القرآني في المصحف وملء الشاشة", ix + 14.0, cy + 98.0, iw - 28.0, 26.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                    let row_y = cy + 134.0;
                    ctx.draw_pill(HitId::ReaderFontDec, ix + 14.0, row_y + 2.0, 34.0, 28.0, "أ-", false, false, 11.5, None);
                    ctx.draw_pill(HitId::ReaderFontInc, ix + 52.0, row_y + 2.0, 34.0, 28.0, "أ+", false, false, 11.5, None);
                    ctx.gpu.draw_text(&fnt_pct, ix + 90.0, row_y, 44.0, 32.0, FontRole::CairoSemiBold, 11.5, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
                    ctx.draw_slider(HitId::SettingsFontSlider, ix + 140.0, row_y + 7.0, (iw - 156.0).max(80.0), fnt_norm, None);
                } else {
                    ctx.gpu.draw_text("حجم الخط القرآني في المصحف وملء الشاشة", ix + 280.0, cy + 104.0, iw - 296.0, 32.0, FontRole::CairoSemiBold, 12.2, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                    ctx.draw_pill(HitId::ReaderFontDec, ix + 14.0, cy + 106.0, 34.0, 28.0, "أ-", false, false, 11.5, None);
                    ctx.draw_pill(HitId::ReaderFontInc, ix + 52.0, cy + 106.0, 34.0, 28.0, "أ+", false, false, 11.5, None);
                    ctx.draw_slider(HitId::SettingsFontSlider, ix + 148.0, cy + 111.0, 122.0, fnt_norm, None);
                    ctx.gpu.draw_text(&fnt_pct, ix + 92.0, cy + 104.0, 48.0, 32.0, FontRole::CairoSemiBold, 11.5, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
                }
            }
            cy += f_card_h + 12.0;

            // Sync Calibration Card (-1500..+1500ms, step 25ms, default 75ms)
            if cy + 114.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, 106.0, 18.0, ctx.theme.pill_fill);
                let ms = state.persisted.sync_offset_ms;
                let sign = if ms > 0 { "+" } else if ms < 0 { "-" } else { "" };
                let ms_lbl = format!("\u{200E}{}{} م.ث", sign, to_arabic_digits(&ms.abs().to_string()));
                ctx.gpu.draw_text("معايرة تزامن الكلمات والآيات (-١٥٠٠ .. +١٥٠٠ م.ث)", ix + 112.0, cy + 10.0, (iw - 126.0).max(80.0), 24.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(&ms_lbl, ix + 14.0, cy + 10.0, 92.0, 24.0, FontRole::CairoBold, 12.5, ctx.theme.gold, HAlign::Left, VAlign::Center, false, false);
                let sync_norm = ((state.persisted.sync_offset_ms as f32 + 1500.0) / 3000.0).clamp(0.0, 1.0);
                ctx.draw_slider(HitId::SettingsSyncOffsetSlider, ix + 18.0, cy + 42.0, iw - 36.0, sync_norm, Some("اسحب للمعايرة بين -١٥٠٠ و +١٥٠٠ م.ث"));
                let btn_y = cy + 68.0;
                let gap = 6.0;
                let bw_sm = ((iw - 24.0 - gap * 4.0) / 5.4).clamp(44.0, 68.0);
                let bw_rst = (iw - 24.0 - gap * 4.0 - bw_sm * 4.0).clamp(84.0, 134.0);
                let mut rx = ix + iw - 12.0;
                rx -= bw_sm;
                ctx.draw_pill(HitId::SettingsSyncOffsetNudge(-100), rx, btn_y, bw_sm, 26.0, "\u{2066}-١٠٠\u{2069}", false, false, 10.2, Some("تقديم ١٠٠ م.ث"));
                rx -= bw_sm + gap;
                ctx.draw_pill(HitId::SettingsSyncOffsetNudge(-25), rx, btn_y, bw_sm, 26.0, "\u{2066}-٢٥\u{2069}", false, false, 10.2, Some("تقديم ٢٥ م.ث"));
                rx -= bw_rst + gap;
                ctx.draw_pill(HitId::SettingsSyncOffsetReset, rx, btn_y, bw_rst, 26.0, "افتراضي (٧٥ م.ث)", state.persisted.sync_offset_ms == 75, false, 10.0, Some("استعادة ٧٥ م.ث"));
                rx -= bw_sm + gap;
                ctx.draw_pill(HitId::SettingsSyncOffsetNudge(25), rx, btn_y, bw_sm, 26.0, "\u{2066}+٢٥\u{2069}", false, false, 10.2, Some("تأخير ٢٥ م.ث"));
                rx -= bw_sm + gap;
                ctx.draw_pill(HitId::SettingsSyncOffsetNudge(100), rx.max(ix + 12.0), btn_y, bw_sm, 26.0, "\u{2066}+١٠٠\u{2069}", false, false, 10.2, Some("تأخير ١٠٠ م.ث"));
            }
            cy += 118.0;

            cy = sub_head(ctx, ix, cy, iw, "خيارات عرض التزامن", sy, sh);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "شريط الآية المتزامنة أسفل الرئيسية والقارئ", state.persisted.show_subtitle_ayah, HitId::SettingsSubtitleToggle);
        }
        SettingsTab::AudioStorage => {
            cy = sub_head(ctx, ix, cy, iw, "الصوت والمؤثرات التفاعلية", sy, sh);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "مؤثرات صوتية خفيفة للواجهة (قطرات الماء)", state.persisted.sfx_enabled, HitId::SettingsSfxToggle);
            let sfx_pct = format!("{}٪", to_arabic_digits(&(state.persisted.sfx_volume * 100.0).round().to_string()));
            cy = slider_row(ctx, ix, cy, iw, sy, sh, "مستوى صوت مؤثرات الواجهة", state.persisted.sfx_volume as f32, &sfx_pct, HitId::SettingsSfxVolumeSlider);

            cy = sub_head(ctx, ix, cy + 8.0, iw, "مكتبة التفسير الميسر بدون إنترنت", sy, sh);
            if cy + 86.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, 78.0, 16.0, ctx.theme.pill_fill);
                let t_lbl = if let Some((done, tot)) = state.tafsir_batch_progress {
                    format!("جاري تحميل التفسير... {} من {}", to_arabic_digits(&done.to_string()), to_arabic_digits(&tot.to_string()))
                } else {
                    format!("السور المحفوظة حاليًا: {} من ١١٤ سورة", to_arabic_digits(&state.tafsir_cached_count.to_string()))
                };
                ctx.gpu.draw_text(&t_lbl, ix + 158.0, cy + 12.0, (iw - 176.0).max(80.0), 24.0, FontRole::CairoSemiBold, 12.2, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.draw_pill(HitId::SettingsDownloadAllTafsir, ix + 14.0, cy + 12.0, 134.0, 28.0, "تحميل التفسير كله", false, true, 11.0, None);
                let frac = (state.tafsir_cached_count as f32 / 114.0).clamp(0.0, 1.0);
                ctx.gpu.fill_rounded(ix + 16.0, cy + 52.0, iw - 32.0, 7.0, 3.5, [1.0, 1.0, 1.0, 0.14]);
                if frac > 0.005 {
                    ctx.gpu.fill_rounded(ix + 16.0, cy + 52.0, ((iw - 32.0) * frac).max(8.0), 7.0, 3.5, ctx.theme.accent);
                }
            }
            cy += 90.0;

            cy = sub_head(ctx, ix, cy, iw, "مجلد حفظ التلاوات للأوفلاين", sy, sh);
            let stack_dl = iw < 480.0;
            let dl_card_h = if stack_dl { 114.0 } else { 84.0 };
            if cy + dl_card_h + 6.0 >= sy && cy <= sy + sh {
                let (audio_dir, _) = resolve_audio_root(&state.data_dir, state.persisted.custom_download_dir.as_deref());
                let cached_lbl = format!("محفوظ حاليًا للقارئ النشط: {} سورة", to_arabic_digits(&state.cached_surahs.len().to_string()));
                ctx.gpu.fill_rounded(ix, cy, iw, dl_card_h, 16.0, ctx.theme.pill_fill);
                if stack_dl {
                    ctx.gpu.draw_text(&cached_lbl, ix + 14.0, cy + 10.0, iw - 28.0, 22.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                    ctx.gpu.draw_text(&audio_dir.to_string_lossy(), ix + 14.0, cy + 36.0, iw - 28.0, 24.0, FontRole::CairoRegular, 10.8, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, false);
                    ctx.draw_pill(HitId::SettingsPickDownloadDir, ix + 14.0, cy + 70.0, 76.0, 30.0, "تغيير...", false, false, 11.0, None);
                    ctx.draw_pill(HitId::SettingsOpenDownloadDir, ix + 96.0, cy + 70.0, 62.0, 30.0, "فتح", false, false, 11.0, None);
                    ctx.draw_pill(HitId::SettingsResetDownloadDir, ix + 164.0, cy + 70.0, 72.0, 30.0, "الافتراضي", false, false, 11.0, None);
                } else {
                    ctx.gpu.draw_text(&cached_lbl, ix + 244.0, cy + 12.0, iw - 262.0, 22.0, FontRole::CairoSemiBold, 12.2, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                    ctx.gpu.draw_text(&audio_dir.to_string_lossy(), ix + 244.0, cy + 40.0, iw - 262.0, 24.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, false);
                    ctx.draw_pill(HitId::SettingsPickDownloadDir, ix + 14.0, cy + 26.0, 76.0, 30.0, "تغيير...", false, false, 11.0, None);
                    ctx.draw_pill(HitId::SettingsOpenDownloadDir, ix + 96.0, cy + 26.0, 62.0, 30.0, "فتح", false, false, 11.0, None);
                    ctx.draw_pill(HitId::SettingsResetDownloadDir, ix + 164.0, cy + 26.0, 72.0, 30.0, "الافتراضي", false, false, 11.0, None);
                }
            }
            cy += dl_card_h + 12.0;

            cy = sub_head(ctx, ix, cy, iw, "فهرس القراء وإعادة الضبط", sy, sh);
            if cy + 48.0 >= sy && cy <= sy + sh {
                let rec_cnt_lbl = format!("فهرس القراء المتاح: {} قارئ ورواية", to_arabic_digits(&state.reciters.len().to_string()));
                ctx.gpu.fill_rounded(ix, cy, iw, 44.0, 14.0, ctx.theme.pill_fill);
                ctx.gpu.draw_text(&rec_cnt_lbl, ix + 174.0, cy, (iw - 190.0).max(80.0), 44.0, FontRole::CairoSemiBold, 11.8, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.draw_pill(HitId::SettingsResetPositions, ix + 12.0, cy + 8.0, 152.0, 28.0, "إعادة ضبط مواضع الواجهة", false, false, 10.5, None);
            }
            cy += 56.0;
        }
        SettingsTab::SystemPerf => {
            // Low-RAM Hero Card
            if cy + 72.0 >= sy && cy <= sy + sh {
                let bg = if state.persisted.low_ram_mode {
                    [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.18]
                } else {
                    ctx.theme.pill_fill
                };
                ctx.gpu.fill_rounded(ix, cy, iw, 64.0, 16.0, bg);
                ctx.gpu.stroke_rounded(ix, cy, iw, 64.0, 16.0, 1.0, if state.persisted.low_ram_mode { ctx.theme.accent } else { [1.0, 1.0, 1.0, 0.10] });
                ctx.gpu.draw_text("وضع توفير الرامات والأداء الخفيف", ix + 78.0, cy + 10.0, (iw - 96.0).max(80.0), 22.0, FontRole::CairoBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text("يوقف تشغيل الخلفيات المتحركة والانكسار المتعدد لتقليل استهلاك الذاكرة والطاقة لأدنى مستوى", ix + 78.0, cy + 32.0, (iw - 96.0).max(80.0), 26.0, FontRole::CairoRegular, 10.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, true, true);
                ctx.draw_switch(HitId::SettingsLowRamToggle, ix + 14.0, cy + 20.0, state.persisted.low_ram_mode, None);
            }
            cy += 74.0;

            cy = sub_head(ctx, ix, cy, iw, "تكامل Windows والجزيرة التفاعلية", sy, sh);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "الجزيرة التفاعلية أعلى الشاشة (Dynamic Island)", state.persisted.notch_enabled, HitId::SettingsNotchToggle);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "إخفاء الجزيرة تلقائيًا أثناء وضع ملء الشاشة", state.persisted.notch_autohide, HitId::SettingsNotchAutohideToggle);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "بطاقة أُنس على شاشة القفل (Windows SMTC)", state.persisted.lock_screen_controls_enabled, HitId::SettingsLockMediaToggle);
            cy = switch_row(ctx, ix, cy, iw, sy, sh, "تشغيل أُنس تلقائيًا عند فتح Windows", state.autostart_enabled, HitId::SettingsAutostartToggle);

            if cy + 48.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, 42.0, 14.0, ctx.theme.pill_fill);
                ctx.gpu.draw_text("شاشة السكينة والتوقف بتصميم أُنس", ix + 150.0, cy, (iw - 168.0).max(80.0), 42.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.draw_pill(HitId::SettingsOpenAmbientLock, ix + 12.0, cy + 7.0, 128.0, 28.0, "معاينة وتشغيل", false, true, 11.0, None);
            }
            cy += 50.0;

            cy = sub_head(ctx, ix, cy, iw, "تحديثات البرنامج (GitHub Releases)", sy, sh);
            let upd_h = if state.available_update.is_some() { 94.0 } else { 64.0 };
            if cy + upd_h + 8.0 >= sy && cy <= sy + sh {
                let has_upd = state.available_update.is_some();
                let u_bg = if has_upd {
                    [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.12]
                } else {
                    ctx.theme.pill_fill
                };
                let u_rim = if has_upd {
                    [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.45]
                } else {
                    ctx.theme.border_subtle
                };
                ctx.gpu.fill_rounded(ix, cy, iw, upd_h, 16.0, u_bg);
                ctx.gpu.stroke_rounded(ix, cy, iw, upd_h, 16.0, 1.0, u_rim);

                let cur_ver_lbl = format!("الإصدار الحالي: أُنس {}", to_arabic_digits(env!("CARGO_PKG_VERSION")));
                let check_lbl = if state.update_checking { "جاري الفحص..." } else { "التحقق الآن" };
                ctx.draw_pill(HitId::SettingsCheckUpdates, ix + 12.0, cy + 14.0, 114.0, 28.0, check_lbl, false, false, 10.8, None);
                ctx.gpu.draw_text(&cur_ver_lbl, ix + 136.0, cy + 10.0, (iw - 152.0).max(80.0), 20.0, FontRole::CairoBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);

                let status_line = if let Some(ref upd) = state.available_update {
                    format!("متاح الآن {} — {}", upd.tag_name, upd.notes_summary)
                } else if let Some(ref msg) = state.update_status_msg {
                    msg.clone()
                } else {
                    "يتم التحقق تلقائيًا من إصدارات GitHub الرسمية".to_string()
                };
                ctx.gpu.draw_text(&status_line, ix + 136.0, cy + 32.0, (iw - 152.0).max(80.0), 22.0, FontRole::CairoRegular, 10.5, if has_upd { ctx.theme.gold } else { ctx.theme.text_secondary }, HAlign::Right, VAlign::Center, false, true);

                if has_upd {
                    ctx.draw_pill(HitId::UpdateDownload, ix + iw - 140.0, cy + 58.0, 128.0, 26.0, "تحميل التحديث", false, true, 10.8, None);
                    ctx.draw_pill(HitId::UpdateOpenNotes, ix + iw - 234.0, cy + 58.0, 86.0, 26.0, "التفاصيل", false, false, 10.6, None);
                }
            }
            cy += upd_h + 12.0;

            if cy + 48.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, 42.0, 14.0, ctx.theme.pill_fill);
                ctx.gpu.draw_text("دليل التثبيت والنسخة المحمولة والأندرويد والأسئلة الشائعة", ix + 150.0, cy, (iw - 168.0).max(80.0), 42.0, FontRole::CairoSemiBold, 11.6, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.draw_pill(HitId::OpenHelpGuide, ix + 12.0, cy + 7.0, 128.0, 28.0, "دليل المساعدة ؟", false, false, 11.0, None);
            }
            cy += 50.0;

            if cy + 48.0 >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(ix, cy, iw, 42.0, 14.0, ctx.theme.pill_fill);
                ctx.gpu.draw_text("دعم استمرار تطوير أُنس (اختياري • مجاني ١٠٠٪ بلا إعلانات)", ix + 150.0, cy, (iw - 168.0).max(80.0), 42.0, FontRole::CairoSemiBold, 11.4, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.draw_pill(HitId::OpenHelpSupport, ix + 12.0, cy + 7.0, 128.0, 28.0, "وسائل الدعم", false, false, 11.0, None);
            }
            cy += 52.0;

            cy = sub_head(ctx, ix, cy, iw, "اختصارات لوحة المفاتيح والتحكم السريع", sy, sh);
            let shortcuts: [(&str, &str); 6] = [
                ("Space", "تشغيل / إيقاف التلاوة"),
                ("← / →", "رجوع أو تقديم ١٠ ثوانٍ"),
                ("↑ / ↓", "رفع أو خفض مستوى الصوت"),
                ("M", "كتم أو تشغيل الصوت"),
                ("F11 / Esc", "تفعيل أو خروج الشاشة الكاملة"),
                ("كليك يمين على الشريط", "تكرار مقطع محدد (أ–ب)"),
            ];
            let cols = if iw < 460.0 { 1usize } else { 2usize };
            let sc_w = if cols == 1 { iw } else { (iw - 10.0) * 0.5 };
            for (idx, (key_lbl, desc)) in shortcuts.iter().enumerate() {
                let col = idx % cols;
                let row = idx / cols;
                let bx = ix + (cols - 1 - col) as f32 * (sc_w + 10.0);
                let by = cy + row as f32 * 38.0;
                if by + 32.0 >= sy && by <= sy + sh {
                    let key_rtl = key_lbl.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
                    ctx.gpu.fill_rounded(bx, by, sc_w, 32.0, 10.0, [1.0, 1.0, 1.0, 0.04]);
                    ctx.gpu.fill_rounded(bx + 8.0, by + 5.0, 108.0, 22.0, 6.0, [1.0, 1.0, 1.0, 0.08]);
                    ctx.gpu.stroke_rounded(bx + 8.0, by + 5.0, 108.0, 22.0, 6.0, 0.8, ctx.theme.border_subtle);
                    ctx.gpu.draw_text(key_lbl, bx + 10.0, by + 5.0, 104.0, 22.0, FontRole::CairoSemiBold, 10.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, key_rtl);
                    ctx.gpu.draw_text(desc, bx + 122.0, by, (sc_w - 132.0).max(40.0), 32.0, FontRole::CairoRegular, 11.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                }
            }
            let sc_rows = (shortcuts.len() + cols - 1) / cols;
            cy += sc_rows as f32 * 38.0 + 8.0;
        }
    }

    let content_h = (cy + 14.0) - start_y;
    state.settings_max_scroll = (content_h - sh).max(0.0);
    state.settings_scroll_y = state.settings_scroll_y.clamp(0.0, state.settings_max_scroll);

    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Settings, pane_x + 2.0, sy + 4.0, sh - 8.0, state.settings_scroll_y, state.settings_max_scroll);
}

pub fn draw_ambient_lock_screen(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.02, 0.04, 0.08, 0.86]);
    }
    let cw = (w * 0.64).clamp(480.0, 760.0);
    let cx = (w - cw) * 0.5;
    let clock = crate::data::prayer::format_minutes_12h_ar(state.prayer_times.now_mins.round() as i32);
    if !ctx.pass_lenses_only {
        ctx.gpu.draw_text_glow(&clock, 0.0, 78.0, w, 72.0, FontRole::CairoBold, 56.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center);
    }

    let cy = 190.0;
    ctx.draw_panel_surface(cx, cy, cw, 220.0, 28.0, 24.0, 0.18, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        let cur_surah = state.quran.surah_by_number(state.persisted.last_surah);
        let cur_rec = state.current_reciter();
        let ay_txt = state
            .active_sync
            .and_then(|s| cur_surah.ayahs.iter().find(|a| a.n == s.ayah_num))
            .map(|a| QuranDataset::format_ayah_text(cur_surah.n, a))
            .unwrap_or_else(|| "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into());
        ctx.gpu.draw_text(&ay_txt, cx + 28.0, cy + 26.0, cw - 56.0, 100.0, FontRole::AmiriQuran, 26.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, true, true);
        ctx.gpu.draw_text(&format!("{} • {}", cur_surah.name, cur_rec.name), cx + 28.0, cy + 130.0, cw - 56.0, 26.0, FontRole::CairoSemiBold, 13.0, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);

        let mid = w * 0.5;
        ctx.draw_pill(HitId::PrevSurah, mid - 148.0, cy + 168.0, 86.0, 32.0, "السابقة", false, false, 12.0, None);
        ctx.draw_pill(HitId::PlayPause, mid - 54.0, cy + 168.0, 108.0, 32.0, if state.is_playing { "إيقاف" } else { "تشغيل" }, false, true, 12.0, None);
        ctx.draw_pill(HitId::NextSurah, mid + 62.0, cy + 168.0, 86.0, 32.0, "التالية", false, false, 12.0, None);
        ctx.draw_pill(HitId::CloseAmbientLock, (w - 220.0) * 0.5, cy + 252.0, 220.0, 36.0, "فتح البرنامج والعودة للواجهة", false, false, 12.5, None);
    }
}

fn sub_head(ctx: &mut DrawCtx<'_>, x: f32, y: f32, w: f32, title: &str, sy: f32, sh: f32) -> f32 {
    if y + 26.0 >= sy && y <= sy + sh {
        ctx.gpu.draw_text(title, x + 8.0, y, w - 16.0, 24.0, FontRole::CairoSemiBold, 11.8, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    }
    y + 30.0
}

fn draw_slider_card(ctx: &mut DrawCtx<'_>, x: f32, y: f32, w: f32, title: &str, val_txt: &str, norm: f32, hit: HitId) {
    ctx.gpu.fill_rounded(x, y, w, 74.0, 12.0, ctx.theme.pill_fill);
    ctx.gpu.stroke_rounded(x, y, w, 74.0, 12.0, 0.8, ctx.theme.border_subtle);
    ctx.gpu.draw_text(title, x + 64.0, y + 12.0, w - 78.0, 22.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text(val_txt, x + 14.0, y + 12.0, 44.0, 22.0, FontRole::CairoSemiBold, 11.5, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);
    ctx.draw_slider(hit, x + 16.0, y + 44.0, w - 32.0, norm, None);
}

fn switch_row(ctx: &mut DrawCtx<'_>, x: f32, y: f32, w: f32, sy: f32, sh: f32, label: &str, val: bool, hit: HitId) -> f32 {
    if y + 40.0 >= sy && y <= sy + sh {
        ctx.gpu.fill_rounded(x, y, w, 38.0, 12.0, ctx.theme.pill_fill);
        ctx.gpu.stroke_rounded(x, y, w, 38.0, 12.0, 0.8, ctx.theme.border_subtle);
        ctx.gpu.draw_text(label, x + 68.0, y, w - 84.0, 38.0, FontRole::CairoRegular, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
        ctx.draw_switch(hit, x + 12.0, y + 7.0, val, None);
    }
    y + 50.0
}

fn slider_row(ctx: &mut DrawCtx<'_>, x: f32, y: f32, w: f32, sy: f32, sh: f32, label: &str, norm: f32, val_text: &str, hit: HitId) -> f32 {
    if w < 440.0 {
        if y + 66.0 >= sy && y <= sy + sh {
            ctx.gpu.fill_rounded(x, y, w, 64.0, 12.0, ctx.theme.pill_fill);
            ctx.gpu.stroke_rounded(x, y, w, 64.0, 12.0, 0.8, ctx.theme.border_subtle);
            ctx.gpu.draw_text(label, x + 14.0, y + 6.0, w - 28.0, 22.0, FontRole::CairoRegular, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(val_text, x + 14.0, y + 32.0, 52.0, 24.0, FontRole::CairoSemiBold, 11.5, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);
            ctx.draw_slider(hit, x + 70.0, y + 34.0, (w - 86.0).max(80.0), norm, None);
        }
        y + 76.0
    } else {
        if y + 42.0 >= sy && y <= sy + sh {
            ctx.gpu.fill_rounded(x, y, w, 40.0, 12.0, ctx.theme.pill_fill);
            ctx.gpu.stroke_rounded(x, y, w, 40.0, 12.0, 0.8, ctx.theme.border_subtle);
            ctx.gpu.draw_text(label, x + 230.0, y, w - 246.0, 40.0, FontRole::CairoRegular, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(val_text, x + 14.0, y, 52.0, 40.0, FontRole::CairoSemiBold, 11.5, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);
            ctx.draw_slider(hit, x + 68.0, y + 10.0, 152.0, norm, None);
        }
        y + 52.0
    }
}
