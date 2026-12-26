use crate::data::khatma::format_wird_summary;
use crate::data::prayer::{format_countdown_ar, PRAYER_CITIES};
use crate::data::quran::{clean_surah_title, format_revelation_type, normalize_arabic, QuranDataset};
use crate::data::reciter_meta::{get_reciter_profile, get_variant_short_label};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::ui::icons::{draw_icon_animated, IconAnim, IconKind};
use crate::ui::state_ui::{ActiveModal, AppUiState, DockPopover, HitId, SidebarTab, TextFocus};
use crate::ui::sync_kind_badge;
use crate::ui::widgets::DrawCtx;

fn compute_qibla_deg(lat_deg: f64, lng_deg: f64) -> f32 {
    const KAABA_LAT: f64 = 21.4225;
    const KAABA_LNG: f64 = 39.8262;
    let lat1 = lat_deg.to_radians();
    let lat2 = KAABA_LAT.to_radians();
    let dlng = (KAABA_LNG - lng_deg).to_radians();
    let y = dlng.sin();
    let x = lat1.cos() * lat2.tan() - lat1.sin() * dlng.cos();
    let brng = y.atan2(x).to_degrees();
    ((brng + 360.0) % 360.0) as f32
}

fn subtitle_is_visible(state: &AppUiState) -> bool {
    state.persisted.show_subtitle_ayah
        && state.active_modal == ActiveModal::None
        && state.active_popover == DockPopover::None
        && (state.active_sync.is_some()
            || state
                .sync_engine
                .evaluate(
                    state.persisted.last_surah,
                    state.position_secs,
                    state.persisted.sync_offset_ms,
                )
                .is_some())
}

pub fn draw_sidebar_drawer(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let t = state.sidebar_anim.value;
    if t <= 0.02 {
        return;
    }
    let banner_off = crate::ui::update_banner_offset(state);
    let dw = 330.0;
    let dh = (h - 228.0 - banner_off).max(200.0);
    let dx = w - 82.0 - dw * t;
    let dy = 68.0 + banner_off;
    ctx.draw_panel_surface(dx, dy, dw, dh, 28.0, 26.0, 0.22, t, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.add_hit(HitId::None, dx, dy, dw, dh, None, false);

    // Tabs: السور (١١٤) | المفضلة | القوائم
    let tw = (dw - 36.0) / 3.0;
    let tabs = [
        (SidebarTab::AllSurahs, "السور (١١٤)"),
        (SidebarTab::Favorites, "المفضلة"),
        (SidebarTab::Playlists, "القوائم"),
    ];
    for (i, (tab, lbl)) in tabs.into_iter().enumerate() {
        let tx = dx + dw - 14.0 - (i as f32 + 1.0) * tw - i as f32 * 4.0;
        ctx.draw_pill(HitId::SidebarTabBtn(tab), tx, dy + 14.0, tw, 30.0, lbl, state.sidebar_tab == tab, false, 11.5, None);
    }

    ctx.draw_search_input(HitId::FocusInput(TextFocus::SidebarSearch), dx + 14.0, dy + 54.0, dw - 28.0, 34.0, &state.sidebar_query, "ابحث عن سورة أو آية...", state.text_focus == TextFocus::SidebarSearch);

    let list_y = dy + 98.0;
    let list_h = dh - 108.0;
    ctx.gpu.push_clip(dx + 8.0, list_y, dw - 16.0, list_h);
    let mut cy = list_y + 4.0 - state.sidebar_scroll_y;

    if state.sidebar_tab == SidebarTab::Playlists {
        for (idx, pl) in state.persisted.playlists.iter().enumerate() {
            if cy + 48.0 >= list_y && cy <= list_y + list_h {
                if !ctx.is_glass_mode || ctx.is_hovered(dx + 14.0, cy, dw - 28.0, 44.0) {
                    ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 44.0, 14.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.09] } else { ctx.theme.pill_fill });
                } else {
                    ctx.gpu.draw_line(dx + 22.0, cy + 46.0, dx + dw - 22.0, cy + 46.0, 0.7, [1.0, 1.0, 1.0, 0.06]);
                }
                ctx.gpu.draw_text(&pl.name, dx + 90.0, cy, dw - 114.0, 44.0, FontRole::CairoSemiBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(&format!("{} سورة", to_arabic_digits(&pl.surahs.len().to_string())), dx + 22.0, cy, 66.0, 44.0, FontRole::CairoRegular, 11.0, ctx.theme.accent, HAlign::Left, VAlign::Center, false, true);
                ctx.add_hit(HitId::SelectPlaylist(idx), dx + 14.0, cy, dw - 28.0, 44.0, None, true);
            }
            cy += 50.0;
            for &snum in &pl.surahs {
                if cy + 32.0 >= list_y && cy <= list_y + list_h {
                    let s = state.quran.surah_by_number(snum);
                    if !ctx.is_glass_mode || ctx.is_hovered(dx + 24.0, cy, dw - 48.0, 30.0) {
                        ctx.gpu.fill_rounded(dx + 24.0, cy, dw - 48.0, 30.0, 10.0, [1.0, 1.0, 1.0, 0.07]);
                    }
                    ctx.gpu.draw_text(&format!("{} • {}", to_arabic_digits(&s.n.to_string()), clean_surah_title(&s.name)), dx + 34.0, cy, dw - 68.0, 30.0, FontRole::CairoRegular, 12.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
                    ctx.add_hit(HitId::SelectPlaylistSurah(snum), dx + 24.0, cy, dw - 48.0, 30.0, None, true);
                }
                cy += 34.0;
            }
        }
    } else if !state.sidebar_search_hits.is_empty() && state.sidebar_query.trim().chars().count() >= 2 {
        for hit in &state.sidebar_search_hits {
            if cy + 56.0 >= list_y && cy <= list_y + list_h {
                if !ctx.is_glass_mode || ctx.is_hovered(dx + 14.0, cy, dw - 28.0, 52.0) {
                    ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 52.0, 14.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.09] } else { ctx.theme.pill_fill });
                } else {
                    ctx.gpu.draw_line(dx + 22.0, cy + 54.0, dx + dw - 22.0, cy + 54.0, 0.7, [1.0, 1.0, 1.0, 0.06]);
                }
                let hdr = format!("{} • آية {}", clean_surah_title(&hit.surah_name), to_arabic_digits(&hit.ayah_number.to_string()));
                ctx.gpu.draw_text(&hdr, dx + 24.0, cy + 4.0, dw - 48.0, 20.0, FontRole::CairoSemiBold, 11.5, ctx.theme.accent, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(&hit.text, dx + 24.0, cy + 24.0, dw - 48.0, 24.0, FontRole::AmiriQuran, 15.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.add_hit(HitId::SidebarSurah(hit.surah_number, hit.ayah_number), dx + 14.0, cy, dw - 28.0, 52.0, None, true);
            }
            cy += 58.0;
        }
    } else {
        let q = normalize_arabic(&state.sidebar_query);
        let items: Vec<_> = state
            .quran
            .surahs
            .iter()
            .filter(|s| state.sidebar_tab == SidebarTab::AllSurahs || state.persisted.favorites.contains(&s.n))
            .filter(|s| q.is_empty() || normalize_arabic(&s.name).contains(&q) || s.n.to_string() == q)
            .collect();

        for s in items {
            if cy + 44.0 >= list_y && cy <= list_y + list_h {
                let active = s.n == state.persisted.last_surah;
                let hovered = ctx.is_hovered(dx + 14.0, cy, dw - 28.0, 42.0);
                if ctx.is_glass_mode {
                    if active {
                        ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 42.0, 14.0, [1.0, 1.0, 1.0, 0.18]);
                    } else if hovered {
                        ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 42.0, 14.0, [1.0, 1.0, 1.0, 0.09]);
                    } else {
                        ctx.gpu.draw_line(dx + 24.0, cy + 44.5, dx + dw - 24.0, cy + 44.5, 0.7, [1.0, 1.0, 1.0, 0.06]);
                    }
                } else {
                    let fill = if active { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.24] } else if hovered { ctx.theme.pill_hover } else { ctx.theme.pill_fill };
                    ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 42.0, 13.0, fill);
                }
                let title = format!("{}  {}", to_arabic_digits(&s.n.to_string()), clean_surah_title(&s.name));
                let meta = format!("{} • {} آية", format_revelation_type(&s.rev_type), to_arabic_digits(&s.ayahs.len().to_string()));
                ctx.gpu.draw_text(&title, dx + 96.0, cy + 2.0, dw - 120.0, 22.0, FontRole::CairoSemiBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(&meta, dx + 96.0, cy + 22.0, dw - 120.0, 16.0, FontRole::CairoRegular, 10.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);

                let fav = state.persisted.favorites.contains(&s.n);
                let fav_id = HitId::ToggleFavSurah(s.n);
                let fav_anim = ctx.eval_icon_anim(&fav_id, dx + 16.0, cy + 7.0, 28.0, 28.0, fav);
                draw_icon_animated(ctx.gpu, IconKind::Heart, dx + 30.0, cy + 21.0, 14.0, if fav { [0.98, 0.44, 0.50, 1.0] } else { [1.0, 1.0, 1.0, 0.35] }, fav_anim);
                ctx.add_hit(fav_id, dx + 16.0, cy + 7.0, 28.0, 28.0, Some("تبديل المفضلة"), true);

                if state.cached_surahs.contains(&s.n) {
                    draw_icon_animated(ctx.gpu, IconKind::Check, dx + 56.0, cy + 21.0, 12.5, [0.35, 0.88, 0.55, 1.0], IconAnim { hover: 0.25, impulse: 0.0, active: true, time: ctx.time_sec });
                }
                ctx.add_hit(HitId::SidebarSurah(s.n, 1), dx + 46.0, cy, dw - 62.0, 42.0, None, true);
            }
            cy += 48.0;
        }
    }
    let content_h = (cy + 12.0) - (list_y + 4.0 - state.sidebar_scroll_y);
    state.sidebar_max_scroll = (content_h - list_h).max(0.0);
    state.sidebar_scroll_y = state.sidebar_scroll_y.clamp(0.0, state.sidebar_max_scroll);
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Sidebar, dx + 6.0, list_y + 4.0, list_h - 8.0, state.sidebar_scroll_y, state.sidebar_max_scroll);
}

pub fn draw_khatma_view(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let pw = if w < 680.0 {
        (w - 32.0).clamp(400.0, 920.0)
    } else {
        (w - 176.0).clamp(520.0, 920.0)
    };
    let py = 68.0 + crate::ui::update_banner_offset(state);
    let bot_limit = if subtitle_is_visible(state) { h - 160.0 } else { h - 114.0 };
    let ph = (bot_limit - py).clamp(300.0, 590.0);
    let px = (w - pw) * 0.5;
    let pad = 24.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.draw_text("خطة الختمة اليومية", px + pw - pad - 236.0, py + 16.0, 236.0, 30.0, FontRole::CairoBold, 19.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let schedule = state.current_khatma_schedule();
    let done_cnt = state.persisted.khatma.as_ref().map(|k| k.done_days.len()).unwrap_or(0);
    let meta = format!(
        "تم إنجاز {} من {} يوم • استمرارية {} ي • {} ص/يوم",
        to_arabic_digits(&done_cnt.to_string()),
        to_arabic_digits(&schedule.len().to_string()),
        to_arabic_digits(&state.persisted.daily_streak_count.to_string()),
        to_arabic_digits(&(604 / schedule.len().max(1)).to_string())
    );
    ctx.gpu.draw_text(&meta, px + pad, py + 19.0, (pw - pad * 2.0 - 246.0).max(140.0), 24.0, FontRole::CairoRegular, 12.0, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);

    // Row 2 Toolbar: Day presets + Mode + Create CTA (8px gutters)
    let day_opts: [u16; 5] = [7, 15, 30, 60, 90];
    let mut tx = px + pad;
    ctx.draw_pill(HitId::KhatmaCreateOrReset, tx, py + 56.0, 132.0, 28.0, "إنشاء / تجديد الخطة", false, true, 11.2, None);
    tx += 132.0 + 8.0;
    ctx.draw_pill(HitId::KhatmaModeToggle, tx, py + 56.0, 68.0, 28.0, if state.khatma_mode_read { "قراءة" } else { "استماع" }, false, false, 11.2, None);
    tx += 68.0 + 8.0;
    for d in day_opts {
        if tx + 48.0 <= px + pw - pad {
            ctx.draw_pill(HitId::KhatmaDaysPreset(d), tx, py + 56.0, 48.0, 28.0, &format!("{} ي", to_arabic_digits(&d.to_string())), state.khatma_selected_days == d, false, 10.8, None);
            tx += 56.0;
        }
    }

    let frac = (done_cnt as f32 / schedule.len().max(1) as f32).clamp(0.0, 1.0);
    ctx.gpu.fill_rounded(px + pad, py + 94.0, pw - pad * 2.0, 6.0, 3.0, [1.0, 1.0, 1.0, 0.12]);
    if frac > 0.005 {
        ctx.gpu.fill_rounded(px + pad, py + 94.0, ((pw - pad * 2.0) * frac).max(8.0), 6.0, 3.0, ctx.theme.gold);
    }

    let list_top = py + 110.0;
    let list_h = (ph - 126.0).max(80.0);
    ctx.gpu.push_clip(px + 14.0, list_top, pw - 28.0, list_h);
    let mut cy = list_top + 4.0 - state.khatma_scroll_y;
    let first_undone = schedule
        .iter()
        .find(|w| !state.persisted.khatma.as_ref().map(|k| k.done_days.contains(&w.day_index)).unwrap_or(false))
        .map(|w| w.day_index);
    for wird in &schedule {
        if cy + 52.0 >= list_top && cy <= list_top + list_h {
            let done = state.persisted.khatma.as_ref().map(|k| k.done_days.contains(&wird.day_index)).unwrap_or(false);
            let is_today = first_undone == Some(wird.day_index);
            let bg = if done {
                [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.16]
            } else if is_today {
                [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.15]
            } else {
                ctx.theme.pill_fill
            };
            ctx.gpu.fill_rounded(px + pad, cy, pw - pad * 2.0, 48.0, 14.0, bg);
            if is_today {
                ctx.gpu.stroke_rounded(px + pad, cy, pw - pad * 2.0, 48.0, 14.0, 1.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.65]);
            }
            let day_title = if is_today {
                format!("اليوم {} • ورد اليوم", to_arabic_digits(&(wird.day_index + 1).to_string()))
            } else {
                format!("اليوم {}", to_arabic_digits(&(wird.day_index + 1).to_string()))
            };
            ctx.gpu.draw_text(&day_title, px + pw - pad - 144.0, cy, 132.0, 48.0, FontRole::CairoBold, 12.5, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(&format_wird_summary(wird), px + pad + 164.0, cy, (pw - pad * 2.0 - 314.0).max(110.0), 48.0, FontRole::CairoRegular, 12.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            ctx.draw_pill(HitId::KhatmaStartWird(wird.start_surah, wird.start_ayah), px + pad + 76.0, cy + 10.0, 80.0, 28.0, "ابدأ الورد", false, true, 11.0, None);
            ctx.draw_pill(HitId::KhatmaToggleDayDone(wird.day_index), px + pad + 8.0, cy + 10.0, 60.0, 28.0, if done { "تم ✓" } else { "إنجاز" }, done, false, 11.0, None);
        }
        cy += 64.0;
    }
    let content_h = (cy + 8.0) - (list_top + 4.0 - state.khatma_scroll_y);
    state.khatma_max_scroll = (content_h - list_h).max(0.0);
    state.khatma_scroll_y = state.khatma_scroll_y.clamp(0.0, state.khatma_max_scroll);
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Khatma, px + 10.0, list_top + 4.0, list_h - 8.0, state.khatma_scroll_y, state.khatma_max_scroll);
}

pub fn draw_hifz_view(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    let pw = if w < 680.0 {
        (w - 32.0).clamp(400.0, 900.0)
    } else {
        (w - 176.0).clamp(520.0, 900.0)
    };
    let py = 68.0 + crate::ui::update_banner_offset(state);
    let bot_limit = if subtitle_is_visible(state) { h - 160.0 } else { h - 114.0 };
    let ph = (bot_limit - py).clamp(300.0, 560.0);
    let px = (w - pw) * 0.5;
    let pad = 24.0;
    let compact_h = ph < 390.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.draw_text("مُدرّب الحفظ والمراجعة", px + pw - pad - 254.0, py + 14.0, 254.0, 28.0, FontRole::CairoBold, if compact_h { 17.5 } else { 19.5 }, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    if !compact_h {
        ctx.gpu.draw_text("تكرار متقن لكل آية مع سكتة ترديد واختبار إخفاء النص", px + 188.0, py + 42.0, pw - pad - 188.0, 20.0, FontRole::CairoRegular, 11.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    }
    for (idx, (sp, lbl)) in [(75u8, "\u{200E}٠.٧٥×"), (100, "\u{200E}١×"), (125, "\u{200E}١.٢٥×")].into_iter().enumerate() {
        let act = ((state.persisted.speed * 100.0).round() as u8).abs_diff(sp) < 5;
        ctx.draw_pill(HitId::HifzSpeed(sp), px + pad + idx as f32 * 50.0, py + 16.0, 44.0, 28.0, lbl, act, false, 10.5, None);
    }

    // Part 1: Target Ayah Range & Repeat Picker (3 cards with 16px gutters)
    let gutter = 16.0;
    let card_w = (pw - pad * 2.0 - gutter * 2.0) / 3.0;
    let card_h = if compact_h { 64.0 } else { 72.0 };
    let row_y = py + if compact_h { 52.0 } else { 72.0 };

    // Card 1: Surah
    let hs = state.quran.surah_by_number(state.hifz.surah);
    let cx1 = px + pw - pad - card_w;
    ctx.gpu.fill_rounded(cx1, row_y, card_w, card_h, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("السورة المختارة", cx1 + 12.0, row_y + 6.0, card_w - 24.0, 18.0, FontRole::CairoRegular, 10.8, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let ctrl_y = row_y + card_h - 34.0;
    ctx.draw_pill(HitId::HifzSurahStep(-1), cx1 + 10.0, ctrl_y, 28.0, 26.0, "<", false, false, 12.0, None);
    ctx.gpu.draw_text(&clean_surah_title(&hs.name), cx1 + 42.0, ctrl_y, card_w - 84.0, 26.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.draw_pill(HitId::HifzSurahStep(1), cx1 + card_w - 38.0, ctrl_y, 28.0, 26.0, ">", false, false, 12.0, None);

    // Card 2: Ayah Range
    let cx2 = cx1 - card_w - gutter;
    ctx.gpu.fill_rounded(cx2, row_y, card_w, card_h, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("نطاق الآيات (من / إلى)", cx2 + 12.0, row_y + 6.0, card_w - 24.0, 18.0, FontRole::CairoRegular, 10.8, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let hifz_from_disp = to_arabic_digits(&state.hifz_from_text);
    let hifz_to_disp = to_arabic_digits(&state.hifz_to_text);
    let inp_w = ((card_w - 32.0) * 0.5).max(48.0);
    ctx.draw_plain_input(HitId::FocusInput(TextFocus::HifzFromAyah), cx2 + card_w - 12.0 - inp_w, ctrl_y - 1.0, inp_w, 28.0, &hifz_from_disp, "من", state.text_focus == TextFocus::HifzFromAyah);
    ctx.draw_plain_input(HitId::FocusInput(TextFocus::HifzToAyah), cx2 + 12.0, ctrl_y - 1.0, inp_w, 28.0, &hifz_to_disp, "إلى", state.text_focus == TextFocus::HifzToAyah);

    // Card 3: Repeat & Pause
    let cx3 = px + pad;
    ctx.gpu.fill_rounded(cx3, row_y, card_w, card_h, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("التكرار والسكتة", cx3 + 12.0, row_y + 6.0, card_w - 24.0, 18.0, FontRole::CairoRegular, 10.8, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let btn_w = ((card_w - 28.0) * 0.5).max(52.0);
    ctx.draw_pill(HitId::HifzRepeatCycle, cx3 + card_w - 10.0 - btn_w, ctrl_y, btn_w, 26.0, &format!("{}×", to_arabic_digits(&state.hifz.ayah_repeat.to_string())), false, false, 11.5, None);
    ctx.draw_pill(HitId::HifzPauseCycle, cx3 + 10.0, ctrl_y, btn_w, 26.0, &format!("سكتة {}ث", to_arabic_digits(&state.hifz.pause_seconds.to_string())), false, false, 11.0, None);

    // Part 2: Audio Repeat Controls Bar cleanly distributed across inner width
    let act_y = row_y + card_h + 12.0;
    let ab_gap = 10.0;
    let ab_w = ((pw - pad * 2.0 - ab_gap * 3.0) / 4.0).clamp(96.0, 168.0);
    let mut ax = px + pw - pad;
    ax -= ab_w;
    if state.hifz.active {
        ctx.draw_pill(HitId::HifzStop, ax, act_y, ab_w, 30.0, "إيقاف الحفظ", true, true, 11.2, None);
    } else {
        ctx.draw_pill(HitId::HifzStart, ax, act_y, ab_w, 30.0, "ابدأ جلسة الحفظ", false, true, 11.2, None);
    }
    ax -= ab_w + ab_gap;
    ctx.draw_pill(HitId::HifzToggleHide, ax, act_y, ab_w, 30.0, state.hifz.hide_mode.label_ar(), state.hifz.hide_mode != crate::audio::hifz::HifzHideMode::Off, false, 10.8, Some("تبديل: إظهار كامل ← تدريجي ← كامل"));
    ax -= ab_w + ab_gap;
    ctx.draw_pill(HitId::HifzMarkMemorized, ax, act_y, ab_w, 30.0, "حفظت المقطع", false, false, 11.0, None);
    ax -= ab_w + ab_gap;
    ctx.draw_pill(HitId::HifzDownloadSurah, ax.max(px + pad), act_y, ab_w, 30.0, "حمّل السورة", false, false, 11.0, None);

    // Part 3: Active Ayah Masked/Revealed Card (Amiri Quran, generous margins)
    let st_y = act_y + 42.0;
    let st_h = (ph - (st_y - py) - 20.0).max(96.0);
    ctx.gpu.fill_rounded(px + pad, st_y, pw - pad * 2.0, st_h, 20.0, [1.0, 1.0, 1.0, 0.06]);
    ctx.gpu.stroke_rounded(px + pad, st_y, pw - pad * 2.0, st_h, 20.0, 1.0, ctx.theme.border_subtle);

    let status_line = if state.hifz.active {
        format!(
            "الآية {} • التكرار {} من {}{}",
            to_arabic_digits(&state.hifz.current_ayah.to_string()),
            to_arabic_digits(&state.hifz.current_rep.to_string()),
            to_arabic_digits(&state.hifz.ayah_repeat.to_string()),
            if state.hifz.waiting_delay { " • ردد الآن..." } else { "" }
        )
    } else {
        "اختر المقطع واضغط «ابدأ جلسة الحفظ»".into()
    };
    let narrow_hifz = pw < 560.0;
    if let Some(s_lbl) = sync_kind_badge(state.sync_engine.kind) {
        if state.persisted.last_surah == state.hifz.surah && !narrow_hifz {
            let bx = px + pad + 14.0;
            let by = st_y + 12.0;
            ctx.gpu.fill_rounded(bx, by, 108.0, 22.0, 11.0, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.20]);
            ctx.gpu.draw_text(s_lbl, bx + 4.0, by, 100.0, 22.0, FontRole::CairoSemiBold, 10.0, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
        }
    }
    if narrow_hifz {
        ctx.gpu.draw_text(&status_line, px + pad + 18.0, st_y + 10.0, pw - pad * 2.0 - 36.0, 26.0, FontRole::CairoSemiBold, 11.6, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
    } else {
        ctx.gpu.draw_text(&status_line, px + pad + 128.0, st_y + 10.0, pw - pad * 2.0 - 256.0, 26.0, FontRole::CairoSemiBold, 12.5, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
    }

    let show_ayah_num = if state.hifz.active { state.hifz.current_ayah } else { state.hifz.from_ayah };
    let raw_verse = hs
        .ayahs
        .iter()
        .find(|a| a.n == show_ayah_num)
        .map(|a| format!("{} ﴿{}﴾", QuranDataset::format_ayah_text(hs.n, a), to_arabic_digits(&a.n.to_string())))
        .unwrap_or_else(|| "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into());
    let preview = crate::audio::hifz::format_ayah_for_hifz(
        &raw_verse,
        state.hifz.hide_mode,
        state.hifz.hide_ratio,
    );
    let ay_fs = if st_h < 140.0 { 22.0 } else { 27.0 };
    ctx.gpu.push_clip(px + pad + 12.0, st_y + 38.0, pw - pad * 2.0 - 24.0, (st_h - 86.0).max(36.0));
    ctx.gpu.draw_text(&preview, px + pad + 20.0, st_y + 40.0, pw - pad * 2.0 - 40.0, (st_h - 90.0).max(36.0), FontRole::AmiriQuran, ay_fs, ctx.theme.text_primary, HAlign::Center, VAlign::Center, true, true);
    ctx.gpu.pop_clip();

    // Voice Recording & Progressive Ratio Footer inside Hifz Ayah Card
    let ft_y = st_y + st_h - 40.0;
    let rec_lbl = if state.hifz_recording { "إيقاف التسجيل ●" } else { "سجّل تلاوتك للمقارنة" };
    let play_lbl = if state.hifz_playing_rec { "إيقاف تسجيلي" } else { "استمع لتسجيلي" };
    let show_ratio = state.hifz.hide_mode == crate::audio::hifz::HifzHideMode::PartialWords;
    let inner_ft_w = (pw - pad * 2.0 - 28.0).max(200.0);
    if show_ratio {
        let gap = 8.0;
        let rec_w = ((inner_ft_w - gap * 2.0) * 0.37).clamp(112.0, 152.0);
        let play_w = ((inner_ft_w - gap * 2.0) * 0.31).clamp(96.0, 118.0);
        let ratio_w = ((inner_ft_w - gap * 2.0) * 0.32).clamp(98.0, 128.0);
        let rec_x = px + pw - pad - 14.0 - rec_w;
        let play_x = rec_x - gap - play_w;
        ctx.draw_pill(HitId::HifzRecordToggle, rec_x, ft_y, rec_w, 28.0, rec_lbl, state.hifz_recording, state.hifz_recording, if narrow_hifz { 9.8 } else { 10.6 }, Some("تسجيل WAV محلي للمقارنة مع القارئ"));
        ctx.draw_pill(HitId::HifzPlayRecording, play_x, ft_y, play_w, 28.0, play_lbl, state.hifz_playing_rec, false, if narrow_hifz { 9.8 } else { 10.6 }, Some("مقارنة تلاوتك بتلاوة الشيخ"));
        let pct_lbl = format!("نسبة الإخفاء: {}٪", to_arabic_digits(&(state.hifz.hide_ratio * 100.0).round().to_string()));
        ctx.draw_pill(HitId::HifzHideRatioCycle, px + pad + 14.0, ft_y, ratio_w, 28.0, &pct_lbl, false, false, if narrow_hifz { 9.6 } else { 10.4 }, Some("تبديل نسبة إخفاء الكلمات"));
    } else {
        let rec_w = 152.0f32.min(inner_ft_w * 0.54);
        let play_w = 118.0f32.min(inner_ft_w * 0.42);
        let rec_x = px + pw - pad - 14.0 - rec_w;
        ctx.draw_pill(HitId::HifzRecordToggle, rec_x, ft_y, rec_w, 28.0, rec_lbl, state.hifz_recording, state.hifz_recording, 10.6, Some("تسجيل WAV محلي للمقارنة مع القارئ"));
        ctx.draw_pill(HitId::HifzPlayRecording, rec_x - 8.0 - play_w, ft_y, play_w, 28.0, play_lbl, state.hifz_playing_rec, false, 10.6, Some("مقارنة تلاوتك بتلاوة الشيخ"));
    }
}

pub fn draw_prayer_view(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    let pw = if w < 680.0 {
        (w - 32.0).clamp(400.0, 920.0)
    } else {
        (w - 176.0).clamp(520.0, 920.0)
    };
    let py = 68.0 + crate::ui::update_banner_offset(state);
    let bot_limit = if subtitle_is_visible(state) { h - 160.0 } else { h - 114.0 };
    let ph = (bot_limit - py).clamp(300.0, 580.0);
    let px = (w - pw) * 0.5;
    let pad = 24.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    let qibla_deg = compute_qibla_deg(state.prayer_times.city.lat, state.prayer_times.city.lng);
    let qibla_str = format!("القبلة {}°", to_arabic_digits(&(qibla_deg.round() as i32).to_string()));

    ctx.gpu.draw_text("مواعيد الصلوات والقبلة", px + pw - pad - 230.0, py + 14.0, 230.0, 28.0, FontRole::CairoBold, 19.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text("ساعة الأفق الفلكية واتجاه القبلة", px + pw - pad - 230.0, py + 42.0, 230.0, 18.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);

    // City selector, Qibla pill & live clock on top-left
    ctx.draw_pill(HitId::PrayerCityStep(-1), px + pad, py + 18.0, 28.0, 28.0, "<", false, false, 12.0, None);
    ctx.gpu.fill_rounded(px + pad + 34.0, py + 18.0, 144.0, 28.0, 14.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text(state.prayer_times.city.name, px + pad + 34.0, py + 18.0, 144.0, 28.0, FontRole::CairoSemiBold, 11.8, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.draw_pill(HitId::PrayerCityStep(1), px + pad + 184.0, py + 18.0, 28.0, 28.0, ">", false, false, 12.0, None);

    let clock_str = crate::data::prayer::format_minutes_12h_ar(state.prayer_times.now_mins.round() as i32);
    ctx.gpu.fill_rounded(px + pad + 218.0, py + 18.0, 86.0, 28.0, 14.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text(&clock_str, px + pad + 218.0, py + 18.0, 86.0, 28.0, FontRole::CairoBold, 11.5, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);

    if pw >= 680.0 {
        ctx.gpu.fill_rounded(px + pad + 310.0, py + 18.0, 86.0, 28.0, 14.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.16]);
        ctx.gpu.draw_text(&qibla_str, px + pad + 310.0, py + 18.0, 86.0, 28.0, FontRole::CairoSemiBold, 10.8, ctx.theme.gold, HAlign::Center, VAlign::Center, false, true);
    }

    let two_col = w >= 1100.0 && pw >= 760.0;
    let body_top = py + 72.0;
    let body_h = (ph - 88.0).max(180.0);

    if two_col {
        // Two-column balanced grid at >= 1100px:
        // Left column: Qibla & 24h Horizon Dial + Next Prayer Countdown Hero
        // Right column: 6 Daily Prayer Rows with clear spacing
        let gutter = 16.0;
        let col_w = (pw - pad * 2.0 - gutter) * 0.5;
        let left_x = px + pad;
        let right_x = left_x + col_w + gutter;

        ctx.gpu.fill_rounded(left_x, body_top, col_w, body_h, 18.0, [1.0, 1.0, 1.0, 0.04]);
        ctx.gpu.stroke_rounded(left_x, body_top, col_w, body_h, 18.0, 0.8, ctx.theme.border_subtle);

        let dial_cx = left_x + col_w * 0.5;
        let dial_r = ((body_h - 86.0).min(col_w - 88.0) * 0.5).clamp(72.0, 128.0);
        let dial_cy = body_top + body_h * 0.5;
        draw_horizon_and_qibla_dial(ctx, state, dial_cx, dial_cy, dial_r, qibla_deg);

        // Right column: 6 balanced Prayer Rows
        let row_gap = 10.0;
        let row_h = ((body_h - row_gap * 5.0) / 6.0).clamp(38.0, 66.0);
        for (idx, p) in state.prayer_times.items.iter().enumerate() {
            let ry = body_top + idx as f32 * (row_h + row_gap);
            let selected = idx == state.prayer_selected_idx;
            let is_next = idx == state.prayer_times.next_index;
            let fill = if selected {
                [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.22]
            } else if is_next {
                [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.14]
            } else {
                ctx.theme.pill_fill
            };
            ctx.gpu.fill_rounded(right_x, ry, col_w, row_h, 14.0, fill);
            if selected || is_next {
                ctx.gpu.stroke_rounded(right_x, ry, col_w, row_h, 14.0, 1.0, if selected { ctx.theme.accent } else { ctx.theme.gold });
            }
            ctx.gpu.draw_text(p.label, right_x + col_w - 110.0, ry + 4.0, 94.0, row_h * 0.52, FontRole::CairoBold, 14.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            if row_h >= 46.0 {
                ctx.gpu.draw_text(p.short_note, right_x + 116.0, ry + row_h * 0.48, col_w - 132.0, row_h * 0.45, FontRole::CairoRegular, 10.2, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
            }
            ctx.gpu.draw_text(&p.formatted, right_x + 14.0, ry, 96.0, row_h, FontRole::CairoBold, 13.5, if is_next { ctx.theme.gold } else { ctx.theme.accent }, HAlign::Left, VAlign::Center, false, true);
            ctx.add_hit(HitId::PrayerNode(idx), right_x, ry, col_w, row_h, None, true);
        }
    } else {
        // Compact layout (< 1100px, e.g., 880x600): Dial cleanly spaced above 6-prayer card strip
        let strip_h = 58.0;
        let strip_y = py + ph - pad - strip_h + 6.0;
        let dial_avail_h = (strip_y - 16.0 - body_top).max(120.0);
        let dial_cx = px + pw * 0.5;
        let dial_r = ((dial_avail_h - 48.0) * 0.5).clamp(54.0, 118.0);
        let dial_cy = body_top + dial_avail_h * 0.5;
        draw_horizon_and_qibla_dial(ctx, state, dial_cx, dial_cy, dial_r, qibla_deg);

        let cw = (pw - pad * 2.0 - 40.0) / 6.0;
        for (idx, p) in state.prayer_times.items.iter().enumerate() {
            let bx = px + pw - pad - (idx as f32 + 1.0) * cw - idx as f32 * 8.0;
            let selected = idx == state.prayer_selected_idx;
            let is_next = idx == state.prayer_times.next_index;
            let fill = if selected { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.25] } else { ctx.theme.pill_fill };
            ctx.gpu.fill_rounded(bx, strip_y, cw, strip_h, 14.0, fill);
            if is_next || selected {
                ctx.gpu.stroke_rounded(bx, strip_y, cw, strip_h, 14.0, 1.0, ctx.theme.accent);
            }
            ctx.gpu.draw_text(p.label, bx, strip_y + 6.0, cw, 22.0, FontRole::CairoBold, 12.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
            ctx.gpu.draw_text(&p.formatted, bx, strip_y + 28.0, cw, 22.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
            ctx.add_hit(HitId::PrayerNode(idx), bx, strip_y, cw, strip_h, None, true);
        }
    }

    let _ = PRAYER_CITIES;
}

fn draw_horizon_and_qibla_dial(
    ctx: &mut DrawCtx<'_>,
    state: &AppUiState,
    dial_cx: f32,
    dial_cy: f32,
    dial_r: f32,
    qibla_deg: f32,
) {
    ctx.gpu.stroke_circle(dial_cx, dial_cy, dial_r, 8.0, [1.0, 1.0, 1.0, 0.08]);
    ctx.gpu.stroke_circle(dial_cx, dial_cy, dial_r - 12.0, 1.0, ctx.theme.border_subtle);

    let now_deg = state.prayer_times.now_angle_deg as f32;
    ctx.gpu.draw_arc(dial_cx, dial_cy, dial_r, 0.0, now_deg.clamp(2.0, 359.0), 4.0, ctx.theme.accent);

    // Subtle Qibla compass marker on inner bezel
    let q_rad = (qibla_deg - 90.0).to_radians();
    let qx = dial_cx + (dial_r - 12.0) * q_rad.cos();
    let qy = dial_cy + (dial_r - 12.0) * q_rad.sin();
    ctx.gpu.fill_circle(qx, qy, 5.0, ctx.theme.gold);

    let label_off = (dial_r * 0.31).clamp(25.0, 32.0);
    for (idx, p) in state.prayer_times.items.iter().enumerate() {
        let ang = (p.angle_deg as f32 - 90.0).to_radians();
        let nx = dial_cx + dial_r * ang.cos();
        let ny = dial_cy + dial_r * ang.sin();
        let selected = idx == state.prayer_selected_idx;
        let is_next = idx == state.prayer_times.next_index;
        let nr = if selected { 11.0 } else if is_next { 9.0 } else { 7.0 };
        let col = if selected {
            ctx.theme.cta_fill
        } else if is_next {
            ctx.theme.accent
        } else if p.passed {
            [1.0, 1.0, 1.0, 0.35]
        } else {
            ctx.theme.gold
        };
        ctx.gpu.fill_circle(nx, ny, nr, col);
        let lx = dial_cx + (dial_r + label_off) * ang.cos() - 32.0;
        let ly = dial_cy + (dial_r + label_off) * ang.sin() - 10.0;
        ctx.gpu.draw_text(p.label, lx, ly, 64.0, 20.0, FontRole::CairoSemiBold, 10.5, if selected || is_next { ctx.theme.text_primary } else { ctx.theme.text_secondary }, HAlign::Center, VAlign::Center, false, true);
        ctx.add_hit(HitId::PrayerNode(idx), nx - 18.0, ny - 18.0, 36.0, 36.0, Some(p.label), true);
    }

    let sel_p = &state.prayer_times.items[state.prayer_selected_idx.min(5)];
    let cd_str = format!("الصلاة التالية بعد {}", format_countdown_ar(state.prayer_times.remaining_mins));
    let compact_dial = dial_r < 84.0;
    ctx.gpu.draw_text(sel_p.label, dial_cx - 80.0, dial_cy - if compact_dial { 40.0 } else { 52.0 }, 160.0, 24.0, FontRole::CairoBold, if compact_dial { 15.0 } else { 18.0 }, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
    ctx.gpu.draw_text(&sel_p.formatted, dial_cx - 90.0, dial_cy - if compact_dial { 16.0 } else { 22.0 }, 180.0, 30.0, FontRole::CairoBold, if compact_dial { 19.0 } else { 23.0 }, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.gpu.draw_text(&cd_str, dial_cx - 95.0, dial_cy + if compact_dial { 14.0 } else { 14.0 }, 190.0, 20.0, FontRole::CairoRegular, if compact_dial { 10.0 } else { 11.0 }, ctx.theme.gold, HAlign::Center, VAlign::Center, false, true);
    if !compact_dial {
        ctx.gpu.draw_text(sel_p.short_note, dial_cx - 100.0, dial_cy + 34.0, 200.0, 18.0, FontRole::CairoRegular, 9.8, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
    }
}

pub fn draw_reciters_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        if !ctx.is_glass_mode {
            ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.0, 0.0, 0.0, 0.45]);
        }
        ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    }
    let mw = (w - 130.0).clamp(640.0, 920.0);
    let mh = (h - 90.0).clamp(420.0, 650.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;
    ctx.draw_panel_surface(mx, my, mw, mh, 28.0, 28.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    let filtered_owned: Vec<_> = state.filter_reciters().into_iter().cloned().collect();
    let title = format!("القراء والروايات ({} تلاوة)", to_arabic_digits(&filtered_owned.len().to_string()));
    ctx.gpu.draw_text(&title, mx + 60.0, my + 16.0, mw - 84.0, 30.0, FontRole::CairoBold, 17.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 14.0, my + 15.0, 32.0, 32.0, false);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 30.0, my + 31.0, 15.0, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 14.0, my + 15.0, 32.0, 32.0, Some("إغلاق"), true);

    ctx.draw_search_input(HitId::FocusInput(TextFocus::ReciterSearch), mx + 22.0, my + 56.0, mw - 44.0, 34.0, &state.reciter_query, "ابحث باسم القارئ أو الرواية...", state.text_focus == TextFocus::ReciterSearch);

    // Filter Pills Row 1: Reading types + Sync + Fav
    let types: [(&str, &str); 9] = [
        ("all", "الكل"),
        ("murattal", "المرتل"),
        ("mujawwad", "المجود"),
        ("muallim", "المعلم"),
        ("taraweeh", "تراويح"),
        ("special", "نادرة"),
        ("word_sync", "كلمة بكلمة"),
        ("sync", "تتبع الآيات"),
        ("fav", "المفضلة"),
    ];
    let mut rx = mx + mw - 22.0;
    for (idx, (key, lbl)) in types.into_iter().enumerate() {
        let bw = (lbl.chars().count() as f32 * 6.0 + 18.0).clamp(48.0, 96.0);
        rx -= bw;
        if rx >= mx + 20.0 {
            ctx.draw_pill(HitId::ReciterTypeFilter(idx), rx, my + 98.0, bw, 26.0, lbl, state.reciter_type_filter == key, false, 10.2, None);
        }
        rx -= 5.0;
    }

    // Filter Toolbar Row 2: Riwaya cycler + Era pills + Full 114 toggle (bounded away from left pill)
    let rw_lbl = if state.reciter_riwaya_filter == "all" { "كل الروايات".into() } else { state.reciter_riwaya_filter.clone() };
    ctx.draw_pill(HitId::ReciterRiwayaCycle, mx + mw - 156.0, my + 132.0, 134.0, 26.0, &rw_lbl, state.reciter_riwaya_filter != "all", false, 10.2, Some("تبديل الرواية"));
    let eras: [(&str, &str); 5] = [
        ("all", "كل الأزمنة"),
        ("classic", "الزمن الذهبي"),
        ("2000s", "الألفينات"),
        ("modern", "الحديث"),
        ("recent", "المعاصر"),
    ];
    let mut ex = mx + mw - 162.0;
    for (idx, (key, lbl)) in eras.into_iter().enumerate() {
        let bw = (lbl.chars().count() as f32 * 6.0 + 18.0).clamp(58.0, 92.0);
        if ex - bw >= mx + 162.0 {
            ex -= bw;
            ctx.draw_pill(HitId::ReciterEraFilter(idx), ex, my + 132.0, bw, 26.0, lbl, state.reciter_era_filter == key, false, 10.2, None);
            ex -= 5.0;
        }
    }
    ctx.draw_pill(HitId::ReciterFullOnlyToggle, mx + 22.0, my + 132.0, 132.0, 26.0, "المصحف كامل (١١٤)", state.reciter_full_only, false, 10.2, None);

    // Virtualized 3-column Reciter Cards Grid (inset bottom above rounded modal corners)
    let gx = mx + 18.0;
    let gy = my + 168.0;
    let gw = mw - 36.0;
    let gh = mh - 188.0;
    ctx.gpu.push_clip(gx, gy, gw, gh);

    let cols = if gw < 680.0 { 2usize } else { 3usize };
    let col_w = (gw - (cols as f32 - 1.0) * 10.0) / cols as f32;
    let card_h = 84.0;
    let cur_id = state.current_reciter().id.clone();

    let rows = (filtered_owned.len() + cols - 1) / cols;
    let total_h = 4.0 + rows as f32 * (card_h + 10.0) + 12.0;
    state.reciters_max_scroll = (total_h - gh).max(0.0);
    state.reciters_scroll_y = state.reciters_scroll_y.clamp(0.0, state.reciters_max_scroll);

    for (i, r) in filtered_owned.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let cy = gy + 4.0 + row as f32 * (card_h + 10.0) - state.reciters_scroll_y;
        if cy + card_h < gy || cy > gy + gh {
            continue;
        }
        let cx = gx + (cols - 1 - col) as f32 * (col_w + 10.0);
        let active = r.id == cur_id;
        let hovered = ctx.is_hovered(cx, cy, col_w, card_h);
        let fill = if active { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.22] } else if hovered { ctx.theme.pill_hover } else { ctx.theme.pill_fill };
        ctx.gpu.fill_rounded(cx, cy, col_w, card_h, 16.0, fill);
        ctx.gpu.stroke_rounded(cx, cy, col_w, card_h, 16.0, if active { 1.3 } else { 0.8 }, if active { ctx.theme.accent } else { ctx.theme.border_subtle });

        let prof = get_reciter_profile(r);
        ctx.gpu.draw_circle_avatar(prof.photo_rel, cx + col_w - 30.0, cy + 36.0, 20.0, ctx.theme.border_subtle, 1.2);
        ctx.gpu.draw_text(&r.name, cx + 38.0, cy + 10.0, col_w - 94.0, 22.0, FontRole::CairoBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
        ctx.gpu.draw_text(&get_variant_short_label(r), cx + 38.0, cy + 34.0, col_w - 94.0, 18.0, FontRole::CairoRegular, 10.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);

        let base_badge = if r.quran_com_id.is_some() {
            "تزامن كلمة بكلمة"
        } else if r.timing_id.is_some() {
            "تتبع الآيات"
        } else {
            &r.riwaya
        };
        let mirror_count = r.fallback_servers.len() + usize::from(r.qf_server.is_some());
        let badge = match mirror_count {
            0 => base_badge.to_string(),
            1 => format!("{base_badge} • +مصدر احتياطي"),
            2 => format!("{base_badge} • +مصدران احتياطيان"),
            n => format!("{base_badge} • +{} مصادر", to_arabic_digits(&n.to_string())),
        };
        ctx.gpu.draw_text(&badge, cx + 38.0, cy + 54.0, col_w - 94.0, 18.0, FontRole::CairoSemiBold, 10.0, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);

        let fav = state.persisted.favorite_reciters.contains(&r.id);
        let fav_hit = HitId::ReciterFavToggle(r.id.clone());
        let fav_anim = ctx.eval_icon_anim(&fav_hit, cx + 4.0, cy + 6.0, 28.0, 28.0, fav);
        draw_icon_animated(ctx.gpu, IconKind::Heart, cx + 18.0, cy + 20.0, 13.5, if fav { [0.98, 0.44, 0.50, 1.0] } else { [1.0, 1.0, 1.0, 0.32] }, fav_anim);
        ctx.add_hit(fav_hit, cx + 4.0, cy + 6.0, 28.0, 28.0, Some("المفضلة"), true);
        ctx.add_hit(HitId::ReciterPick(r.id.clone()), cx + 30.0, cy, col_w - 30.0, card_h, None, true);
    }

    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Reciters, mx + 8.0, gy + 4.0, gh - 8.0, state.reciters_scroll_y, state.reciters_max_scroll);
}
