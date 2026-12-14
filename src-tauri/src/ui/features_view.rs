use crate::data::khatma::format_wird_summary;
use crate::data::prayer::{format_countdown_ar, PRAYER_CITIES};
use crate::data::quran::{clean_surah_title, format_revelation_type, normalize_arabic, QuranDataset};
use crate::data::reciter_meta::{get_reciter_profile, get_variant_short_label};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::ui::icons::{draw_icon_animated, IconAnim, IconKind};
use crate::ui::state_ui::{AppUiState, HitId, SidebarTab, TextFocus};
use crate::ui::widgets::DrawCtx;

pub fn draw_sidebar_drawer(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let t = state.sidebar_anim.value;
    if t <= 0.02 {
        return;
    }
    let dw = 330.0;
    let dh = h - 216.0;
    let dx = w - 82.0 - dw * t;
    let dy = 64.0;
    ctx.draw_panel_surface(dx, dy, dw, dh, 24.0, 22.0, 0.24, t, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.fill_rounded(dx, dy, dw, dh, 24.0, [0.04, 0.08, 0.14, 0.90 * t]);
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
                ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 44.0, 14.0, ctx.theme.pill_fill);
                ctx.gpu.draw_text(&pl.name, dx + 90.0, cy, dw - 114.0, 44.0, FontRole::CairoSemiBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(&format!("{} سورة", to_arabic_digits(&pl.surahs.len().to_string())), dx + 22.0, cy, 66.0, 44.0, FontRole::CairoRegular, 11.0, ctx.theme.accent, HAlign::Left, VAlign::Center, false, true);
                ctx.add_hit(HitId::SelectPlaylist(idx), dx + 14.0, cy, dw - 28.0, 44.0, None, true);
            }
            cy += 50.0;
            for &snum in &pl.surahs {
                if cy + 32.0 >= list_y && cy <= list_y + list_h {
                    let s = state.quran.surah_by_number(snum);
                    ctx.gpu.fill_rounded(dx + 24.0, cy, dw - 48.0, 30.0, 10.0, [1.0, 1.0, 1.0, 0.05]);
                    ctx.gpu.draw_text(&format!("{} • {}", to_arabic_digits(&s.n.to_string()), clean_surah_title(&s.name)), dx + 34.0, cy, dw - 68.0, 30.0, FontRole::CairoRegular, 12.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
                    ctx.add_hit(HitId::SelectPlaylistSurah(snum), dx + 24.0, cy, dw - 48.0, 30.0, None, true);
                }
                cy += 34.0;
            }
        }
    } else if !state.sidebar_search_hits.is_empty() && state.sidebar_query.trim().chars().count() >= 2 {
        for hit in &state.sidebar_search_hits {
            if cy + 56.0 >= list_y && cy <= list_y + list_h {
                ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 52.0, 14.0, ctx.theme.pill_fill);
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
                let fill = if active { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.24] } else if ctx.is_hovered(dx + 14.0, cy, dw - 28.0, 42.0) { ctx.theme.pill_hover } else { ctx.theme.pill_fill };
                ctx.gpu.fill_rounded(dx + 14.0, cy, dw - 28.0, 42.0, 13.0, fill);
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
    ctx.draw_scrollbar(dx + 6.0, list_y + 4.0, list_h - 8.0, state.sidebar_scroll_y, state.sidebar_max_scroll);
    ctx.gpu.pop_clip();
}

pub fn draw_khatma_view(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let pw = (w - 190.0).clamp(510.0, 920.0);
    let ph = (h - 224.0).clamp(320.0, 590.0);
    let px = (w - pw) * 0.5;
    let py = 66.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.draw_text("خطة الختمة اليومية", px + pw - 260.0, py + 14.0, 236.0, 30.0, FontRole::CairoBold, 19.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let schedule = state.current_khatma_schedule();
    let done_cnt = state.persisted.khatma.as_ref().map(|k| k.done_days.len()).unwrap_or(0);
    let meta = format!(
        "تم إنجاز {} من {} يوم • {} صفحة لكل يوم",
        to_arabic_digits(&done_cnt.to_string()),
        to_arabic_digits(&schedule.len().to_string()),
        to_arabic_digits(&(604 / schedule.len().max(1)).to_string())
    );
    ctx.gpu.draw_text(&meta, px + 22.0, py + 18.0, pw - 290.0, 24.0, FontRole::CairoRegular, 12.0, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);

    // Row 2 Toolbar: Day presets + Mode + Create CTA cleanly below header
    let day_opts: [u16; 5] = [7, 15, 30, 60, 90];
    let mut tx = px + 22.0;
    ctx.draw_pill(HitId::KhatmaCreateOrReset, tx, py + 54.0, 134.0, 28.0, "إنشاء / تجديد الخطة", false, true, 11.2, None);
    tx += 142.0;
    ctx.draw_pill(HitId::KhatmaModeToggle, tx, py + 54.0, 70.0, 28.0, if state.khatma_mode_read { "قراءة" } else { "استماع" }, false, false, 11.2, None);
    tx += 78.0;
    for d in day_opts {
        if tx + 48.0 <= px + pw - 18.0 {
            ctx.draw_pill(HitId::KhatmaDaysPreset(d), tx, py + 54.0, 48.0, 28.0, &format!("{} ي", to_arabic_digits(&d.to_string())), state.khatma_selected_days == d, false, 10.8, None);
            tx += 54.0;
        }
    }

    let frac = (done_cnt as f32 / schedule.len().max(1) as f32).clamp(0.0, 1.0);
    ctx.gpu.fill_rounded(px + 22.0, py + 90.0, pw - 44.0, 6.0, 3.0, [1.0, 1.0, 1.0, 0.12]);
    if frac > 0.005 {
        ctx.gpu.fill_rounded(px + 22.0, py + 90.0, ((pw - 44.0) * frac).max(8.0), 6.0, 3.0, ctx.theme.gold);
    }

    ctx.gpu.push_clip(px + 14.0, py + 104.0, pw - 28.0, ph - 118.0);
    let mut cy = py + 110.0 - state.khatma_scroll_y;
    let first_undone = schedule
        .iter()
        .find(|w| !state.persisted.khatma.as_ref().map(|k| k.done_days.contains(&w.day_index)).unwrap_or(false))
        .map(|w| w.day_index);
    for wird in &schedule {
        if cy + 54.0 >= py + 104.0 && cy <= py + ph - 10.0 {
            let done = state.persisted.khatma.as_ref().map(|k| k.done_days.contains(&wird.day_index)).unwrap_or(false);
            let is_today = first_undone == Some(wird.day_index);
            let bg = if done {
                [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.16]
            } else if is_today {
                [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.15]
            } else {
                ctx.theme.pill_fill
            };
            ctx.gpu.fill_rounded(px + 22.0, cy, pw - 44.0, 48.0, 14.0, bg);
            if is_today {
                ctx.gpu.stroke_rounded(px + 22.0, cy, pw - 44.0, 48.0, 14.0, 1.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.65]);
            }
            let day_title = if is_today {
                format!("اليوم {} • ورد اليوم", to_arabic_digits(&(wird.day_index + 1).to_string()))
            } else {
                format!("اليوم {}", to_arabic_digits(&(wird.day_index + 1).to_string()))
            };
            ctx.gpu.draw_text(&day_title, px + pw - 166.0, cy, 132.0, 48.0, FontRole::CairoBold, 12.5, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(&format_wird_summary(wird), px + 186.0, cy, pw - 360.0, 48.0, FontRole::CairoRegular, 12.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            ctx.draw_pill(HitId::KhatmaStartWird(wird.start_surah, wird.start_ayah), px + 96.0, cy + 10.0, 82.0, 28.0, "ابدأ الورد", false, true, 11.0, None);
            ctx.draw_pill(HitId::KhatmaToggleDayDone(wird.day_index), px + 28.0, cy + 10.0, 60.0, 28.0, if done { "تم ✓" } else { "إنجاز" }, done, false, 11.0, None);
        }
        cy += 56.0;
    }
    let list_h = ph - 118.0;
    let content_h = (cy + 8.0) - (py + 110.0 - state.khatma_scroll_y);
    state.khatma_max_scroll = (content_h - list_h).max(0.0);
    state.khatma_scroll_y = state.khatma_scroll_y.clamp(0.0, state.khatma_max_scroll);
    ctx.draw_scrollbar(px + 16.0, py + 108.0, list_h - 8.0, state.khatma_scroll_y, state.khatma_max_scroll);
    ctx.gpu.pop_clip();
}

pub fn draw_hifz_view(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    let pw = (w - 190.0).clamp(510.0, 900.0);
    let ph = (h - 224.0).clamp(320.0, 560.0);
    let px = (w - pw) * 0.5;
    let py = 66.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.draw_text("مُدرّب الحفظ والمراجعة", px + pw - 280.0, py + 14.0, 254.0, 30.0, FontRole::CairoBold, 19.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text("تكرار متقن لكل آية مع سكتة ترديد واختبار إخفاء النص", px + 190.0, py + 44.0, pw - 216.0, 20.0, FontRole::CairoRegular, 11.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    for (idx, (sp, lbl)) in [(75u8, "\u{200E}٠.٧٥×"), (100, "\u{200E}١×"), (125, "\u{200E}١.٢٥×")].into_iter().enumerate() {
        let act = ((state.persisted.speed * 100.0).round() as u8).abs_diff(sp) < 5;
        ctx.draw_pill(HitId::HifzSpeed(sp), px + 22.0 + idx as f32 * 50.0, py + 18.0, 44.0, 28.0, lbl, act, false, 10.5, None);
    }

    let card_w = (pw - 64.0) / 3.0;
    let row_y = py + 76.0;
    // Card 1: Surah
    let hs = state.quran.surah_by_number(state.hifz.surah);
    let cx1 = px + pw - 22.0 - card_w;
    ctx.gpu.fill_rounded(cx1, row_y, card_w, 72.0, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("السورة المختارة", cx1 + 12.0, row_y + 8.0, card_w - 24.0, 20.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    ctx.draw_pill(HitId::HifzSurahStep(-1), cx1 + 10.0, row_y + 34.0, 28.0, 26.0, "<", false, false, 12.0, None);
    ctx.gpu.draw_text(&clean_surah_title(&hs.name), cx1 + 42.0, row_y + 34.0, card_w - 84.0, 26.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.draw_pill(HitId::HifzSurahStep(1), cx1 + card_w - 38.0, row_y + 34.0, 28.0, 26.0, ">", false, false, 12.0, None);

    // Card 2: Ayah Range
    let cx2 = cx1 - card_w - 10.0;
    ctx.gpu.fill_rounded(cx2, row_y, card_w, 72.0, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("نطاق الآيات (من / إلى)", cx2 + 12.0, row_y + 8.0, card_w - 24.0, 20.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let hifz_from_disp = to_arabic_digits(&state.hifz_from_text);
    let hifz_to_disp = to_arabic_digits(&state.hifz_to_text);
    ctx.draw_plain_input(HitId::FocusInput(TextFocus::HifzFromAyah), cx2 + card_w * 0.52, row_y + 34.0, card_w * 0.40, 28.0, &hifz_from_disp, "من", state.text_focus == TextFocus::HifzFromAyah);
    ctx.draw_plain_input(HitId::FocusInput(TextFocus::HifzToAyah), cx2 + 12.0, row_y + 34.0, card_w * 0.40, 28.0, &hifz_to_disp, "إلى", state.text_focus == TextFocus::HifzToAyah);

    // Card 3: Repeat & Pause
    let cx3 = px + 22.0;
    ctx.gpu.fill_rounded(cx3, row_y, card_w, 72.0, 16.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text("التكرار والسكتة", cx3 + 12.0, row_y + 8.0, card_w - 24.0, 20.0, FontRole::CairoRegular, 11.0, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    ctx.draw_pill(HitId::HifzRepeatCycle, cx3 + card_w * 0.52, row_y + 34.0, card_w * 0.42, 26.0, &format!("{}×", to_arabic_digits(&state.hifz.ayah_repeat.to_string())), false, false, 11.5, None);
    ctx.draw_pill(HitId::HifzPauseCycle, cx3 + 10.0, row_y + 34.0, card_w * 0.40, 26.0, &format!("سكتة {}ث", to_arabic_digits(&state.hifz.pause_seconds.to_string())), false, false, 11.0, None);

    // Action Bar cleanly distributed from right edge
    let act_y = row_y + 86.0;
    let ab_w = ((pw - 68.0) / 4.0).clamp(96.0, 148.0);
    let mut ax = px + pw - 22.0;
    ax -= ab_w;
    if state.hifz.active {
        ctx.draw_pill(HitId::HifzStop, ax, act_y, ab_w, 32.0, "إيقاف الحفظ", true, true, 11.5, None);
    } else {
        ctx.draw_pill(HitId::HifzStart, ax, act_y, ab_w, 32.0, "ابدأ جلسة الحفظ", false, true, 11.5, None);
    }
    ax -= ab_w + 8.0;
    ctx.draw_pill(HitId::HifzToggleHide, ax, act_y, ab_w, 32.0, if state.hifz.hide_text { "إظهار النص" } else { "اختبار: إخفاء النص" }, state.hifz.hide_text, false, 11.0, None);
    ax -= ab_w + 8.0;
    ctx.draw_pill(HitId::HifzMarkMemorized, ax, act_y, ab_w, 32.0, "حفظت المقطع", false, false, 11.0, None);
    ax -= ab_w + 8.0;
    ctx.draw_pill(HitId::HifzDownloadSurah, ax.max(px + 22.0), act_y, ab_w, 32.0, "حمّل السورة", false, false, 11.0, None);

    // Stage Preview Box
    let st_y = act_y + 48.0;
    let st_h = ph - (st_y - py) - 22.0;
    ctx.gpu.fill_rounded(px + 22.0, st_y, pw - 44.0, st_h, 20.0, [1.0, 1.0, 1.0, 0.06]);
    ctx.gpu.stroke_rounded(px + 22.0, st_y, pw - 44.0, st_h, 20.0, 1.0, ctx.theme.border_subtle);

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
    ctx.gpu.draw_text(&status_line, px + 36.0, st_y + 16.0, pw - 72.0, 26.0, FontRole::CairoSemiBold, 13.0, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);

    let show_ayah_num = if state.hifz.active { state.hifz.current_ayah } else { state.hifz.from_ayah };
    let preview = if state.hifz.hide_text {
        "اختبار الحفظ نشط — استمع وردد من الذاكرة".to_string()
    } else {
        hs.ayahs
            .iter()
            .find(|a| a.n == show_ayah_num)
            .map(|a| format!("{} ﴿{}﴾", QuranDataset::format_ayah_text(hs.n, a), to_arabic_digits(&a.n.to_string())))
            .unwrap_or_else(|| "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into())
    };
    ctx.gpu.draw_text(&preview, px + 44.0, st_y + 46.0, pw - 88.0, st_h - 64.0, FontRole::AmiriQuran, 28.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, true, true);
}

pub fn draw_prayer_view(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    let pw = (w - 190.0).clamp(510.0, 880.0);
    let ph = (h - 224.0).clamp(340.0, 580.0);
    let px = (w - pw) * 0.5;
    let py = 64.0;
    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 22.0, 0.20, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.draw_text("مواعيد الصلوات", px + pw - 220.0, py + 14.0, 194.0, 32.0, FontRole::CairoBold, 20.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text("ساعة الأفق الفلكية اليومية", px + pw - 240.0, py + 44.0, 214.0, 20.0, FontRole::CairoRegular, 11.5, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);

    // City selector & live clock
    ctx.draw_pill(HitId::PrayerCityStep(-1), px + 22.0, py + 18.0, 28.0, 28.0, "<", false, false, 12.0, None);
    ctx.gpu.fill_rounded(px + 56.0, py + 18.0, 152.0, 28.0, 14.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text(state.prayer_times.city.name, px + 56.0, py + 18.0, 152.0, 28.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.draw_pill(HitId::PrayerCityStep(1), px + 214.0, py + 18.0, 28.0, 28.0, ">", false, false, 12.0, None);

    let clock_str = crate::data::prayer::format_minutes_12h_ar(state.prayer_times.now_mins.round() as i32);
    ctx.gpu.fill_rounded(px + 250.0, py + 18.0, 92.0, 28.0, 14.0, ctx.theme.pill_fill);
    ctx.gpu.draw_text(&clock_str, px + 250.0, py + 18.0, 92.0, 28.0, FontRole::CairoBold, 12.0, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);

    // 24h Solar Horizon Wheel Dial in Center!
    let dial_cx = px + pw * 0.5;
    let dial_r = ((ph - 236.0) * 0.5).clamp(70.0, 142.0);
    let dial_cy = py + 82.0 + dial_r;

    ctx.gpu.stroke_circle(dial_cx, dial_cy, dial_r, 8.0, [1.0, 1.0, 1.0, 0.08]);
    ctx.gpu.stroke_circle(dial_cx, dial_cy, dial_r - 12.0, 1.0, ctx.theme.border_subtle);

    // Current time arc sweep
    let now_deg = state.prayer_times.now_angle_deg as f32;
    ctx.gpu.draw_arc(dial_cx, dial_cy, dial_r, 0.0, now_deg.clamp(2.0, 359.0), 4.0, ctx.theme.accent);

    // 6 Prayer nodes on dial ring
    for (idx, p) in state.prayer_times.items.iter().enumerate() {
        let ang = (p.angle_deg as f32 - 90.0).to_radians();
        let nx = dial_cx + dial_r * ang.cos();
        let ny = dial_cy + dial_r * ang.sin();
        let selected = idx == state.prayer_selected_idx;
        let is_next = idx == state.prayer_times.next_index;
        let nr = if selected { 12.0 } else if is_next { 9.5 } else { 7.5 };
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
        let lx = dial_cx + (dial_r + 30.0) * ang.cos() - 32.0;
        let ly = dial_cy + (dial_r + 30.0) * ang.sin() - 10.0;
        ctx.gpu.draw_text(p.label, lx, ly, 64.0, 20.0, FontRole::CairoSemiBold, 11.0, if selected || is_next { ctx.theme.text_primary } else { ctx.theme.text_secondary }, HAlign::Center, VAlign::Center, false, true);
        ctx.add_hit(HitId::PrayerNode(idx), nx - 18.0, ny - 18.0, 36.0, 36.0, Some(p.label), true);
    }

    // Center Hero inside Dial
    let sel_p = &state.prayer_times.items[state.prayer_selected_idx.min(5)];
    let cd_str = format!("الصلاة التالية بعد {}", format_countdown_ar(state.prayer_times.remaining_mins));
    ctx.gpu.draw_text(sel_p.label, dial_cx - 90.0, dial_cy - 54.0, 180.0, 28.0, FontRole::CairoBold, 18.0, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
    ctx.gpu.draw_text(&sel_p.formatted, dial_cx - 100.0, dial_cy - 22.0, 200.0, 34.0, FontRole::CairoBold, 24.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
    ctx.gpu.draw_text(&cd_str, dial_cx - 105.0, dial_cy + 16.0, 210.0, 20.0, FontRole::CairoRegular, 11.0, ctx.theme.gold, HAlign::Center, VAlign::Center, false, true);
    ctx.gpu.draw_text(sel_p.short_note, dial_cx - 110.0, dial_cy + 36.0, 220.0, 20.0, FontRole::CairoRegular, 10.0, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);

    // Bottom 6-prayer quick strip
    let strip_y = py + ph - 82.0;
    let cw = (pw - 44.0 - 40.0) / 6.0;
    for (idx, p) in state.prayer_times.items.iter().enumerate() {
        let bx = px + pw - 22.0 - (idx as f32 + 1.0) * cw - idx as f32 * 8.0;
        let selected = idx == state.prayer_selected_idx;
        let is_next = idx == state.prayer_times.next_index;
        let fill = if selected { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.25] } else { ctx.theme.pill_fill };
        ctx.gpu.fill_rounded(bx, strip_y, cw, 64.0, 14.0, fill);
        if is_next || selected {
            ctx.gpu.stroke_rounded(bx, strip_y, cw, 64.0, 14.0, 1.0, ctx.theme.accent);
        }
        ctx.gpu.draw_text(p.label, bx, strip_y + 10.0, cw, 22.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
        ctx.gpu.draw_text(&p.formatted, bx, strip_y + 34.0, cw, 22.0, FontRole::CairoRegular, 11.5, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
        ctx.add_hit(HitId::PrayerNode(idx), bx, strip_y, cw, 64.0, None, true);
    }

    let _ = PRAYER_CITIES;
}

pub fn draw_reciters_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.0, 0.0, 0.0, 0.45]);
        ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    }
    let mw = (w - 130.0).clamp(640.0, 920.0);
    let mh = (h - 90.0).clamp(420.0, 650.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;
    ctx.draw_panel_surface(mx, my, mw, mh, 26.0, 24.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(mx, my, mw, mh, 26.0, [0.04, 0.08, 0.14, 0.92]);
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

    let cols = 3usize;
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

        let badge = if r.quran_com_id.is_some() {
            "كلمة بكلمة"
        } else if r.timing_id.is_some() {
            "تتبع الآيات"
        } else {
            &r.riwaya
        };
        ctx.gpu.draw_text(badge, cx + 38.0, cy + 54.0, col_w - 94.0, 18.0, FontRole::CairoSemiBold, 10.0, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);

        let fav = state.persisted.favorite_reciters.contains(&r.id);
        let fav_hit = HitId::ReciterFavToggle(r.id.clone());
        let fav_anim = ctx.eval_icon_anim(&fav_hit, cx + 4.0, cy + 6.0, 28.0, 28.0, fav);
        draw_icon_animated(ctx.gpu, IconKind::Heart, cx + 18.0, cy + 20.0, 13.5, if fav { [0.98, 0.44, 0.50, 1.0] } else { [1.0, 1.0, 1.0, 0.32] }, fav_anim);
        ctx.add_hit(fav_hit, cx + 4.0, cy + 6.0, 28.0, 28.0, Some("المفضلة"), true);
        ctx.add_hit(HitId::ReciterPick(r.id.clone()), cx + 30.0, cy, col_w - 30.0, card_h, None, true);
    }

    ctx.draw_scrollbar(mx + 8.0, gy + 4.0, gh - 8.0, state.reciters_scroll_y, state.reciters_max_scroll);
    ctx.gpu.pop_clip();
}
