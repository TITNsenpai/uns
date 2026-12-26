use crate::audio::ambient_sfx::AMBIENT_TRACKS;
use crate::data::quran::{
    clean_surah_title, format_revelation_type, normalize_arabic, QuranDataset,
};
use crate::data::reciter_meta::{get_reciter_profile, get_variant_short_label};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{
    format_mm_ss, repeat_mode_visuals, ActiveModal, AppUiState, AppView, DockPopover, HitId,
    ScrollArea, TextFocus,
};
use crate::ui::widgets::{word_u16_range, DrawCtx};

pub fn draw_chrome_and_dock(
    ctx: &mut DrawCtx<'_>,
    state: &mut AppUiState,
    w: f32,
    h: f32,
) {
    if state.zen_mode {
        draw_zen_overlay(ctx, state, w, h);
        return;
    }

    let cur_rec = state.current_reciter().clone();
    let profile = get_reciter_profile(&cur_rec);
    let cur_surah = state.quran.surah_by_number(state.persisted.last_surah);

    // 1. Top-Left Zen Fullscreen Button (magnetic glass bubble!)
    let (z_tx, z_ty, z_sc, _z_glow) = ctx.eval_magnetic(&HitId::ToggleZenMode, 18.0, 14.0, 38.0, 38.0, 6.5, 0.14);
    let zen_sz = 38.0 * z_sc;
    let zen_x = 18.0 + (38.0 - zen_sz) * 0.5 + z_tx;
    let zen_y = 14.0 + (38.0 - zen_sz) * 0.5 + z_ty;
    ctx.draw_panel_surface(zen_x, zen_y, zen_sz, zen_sz, zen_sz * 0.5, 18.0, 0.08, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        let z_anim = ctx.current_icon_anim(&HitId::ToggleZenMode, state.zen_mode);
        draw_icon_animated(ctx.gpu, IconKind::Fullscreen, zen_x + zen_sz * 0.5 + z_tx * 0.25, zen_y + zen_sz * 0.5 + z_ty * 0.25, 16.5 * z_sc, ctx.theme.text_primary, z_anim);
        ctx.add_hit(HitId::ToggleZenMode, 18.0, 14.0, 38.0, 38.0, Some("وضع الشاشة الكاملة (F11)"), true);
    }

    // 2. Top-Center Floating Glass Capsule (readable Arabic Surah names, thick Tahoe 26 lip)
    let cap_w = 564.0f32.min((w - 156.0).max(400.0));
    let cap_h = 38.0;
    let cap_x = (w - cap_w) * 0.5;
    let cap_y = 14.0;
    ctx.draw_panel_surface(cap_x, cap_y, cap_w, cap_h, 19.0, 22.0, 0.12, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        // Right side (RTL start): Reciter avatar + name
        let rec_zone_w = (cap_w * 0.32).clamp(150.0, 184.0);
        let rec_zone_x = cap_x + cap_w - rec_zone_w - 6.0;
        let av_cx = rec_zone_x + rec_zone_w - 18.0;
        ctx.gpu.draw_circle_avatar(profile.photo_rel, av_cx, cap_y + 19.0, 11.5, ctx.theme.border_subtle, 1.0);
        ctx.gpu.draw_text(
            &cur_rec.name,
            rec_zone_x + 4.0,
            cap_y,
            rec_zone_w - 38.0,
            cap_h,
            FontRole::CairoSemiBold,
            12.0,
            ctx.theme.text_primary,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::OpenRecitersModal, rec_zone_x, cap_y, rec_zone_w, cap_h, Some("اختيار القارئ ونوع القراءة"), true);

        // Separator
        ctx.gpu.draw_line(rec_zone_x - 4.0, cap_y + 9.0, rec_zone_x - 4.0, cap_y + cap_h - 9.0, 1.0, ctx.theme.border_subtle);

        // Quick Surah pins with readable names: الكهف / يس / الرحمن
        let pins: [(u16, &str, &str, f32); 3] = [
            (18, "الكهف", "سورة الكهف", 54.0),
            (36, "يس", "سورة يس", 36.0),
            (55, "الرحمن", "سورة الرحمن", 58.0),
        ];
        let mut cursor_right = rec_zone_x - 10.0;
        for (snum, s_lbl, tip, pw) in pins {
            let px = cursor_right - pw;
            let py = cap_y + 6.0;
            let active = state.persisted.last_surah == snum;
            let (p_tx, p_ty, p_sc, p_gl) = ctx.eval_magnetic(&HitId::PinSurah(snum), px, py, pw, 26.0, 4.0, 0.08);
            let sw = pw * p_sc;
            let sh = 26.0 * p_sc;
            let dpx = px + (pw - sw) * 0.5 + p_tx;
            let dpy = py + (26.0 - sh) * 0.5 + p_ty;
            let fill = if active { ctx.theme.cta_fill } else if p_gl > 0.4 { ctx.theme.pill_hover } else { ctx.theme.pill_fill };
            let ink = if active { ctx.theme.cta_ink } else { ctx.theme.text_primary };
            let mut rim = if active { ctx.theme.cta_fill } else { ctx.theme.border_subtle };
            if p_gl > 0.1 {
                rim[3] = (rim[3] + p_gl * 0.35).min(0.95);
            }
            ctx.gpu.fill_rounded(dpx, dpy, sw, sh, sh * 0.5, fill);
            if active || !ctx.is_glass_mode {
                ctx.gpu.stroke_rounded(dpx, dpy, sw, sh, sh * 0.5, 0.8 + p_gl * 0.3, rim);
            }
            ctx.gpu.draw_text(s_lbl, dpx + 2.0 + p_tx * 0.2, dpy + p_ty * 0.2, sw - 4.0, sh, FontRole::CairoSemiBold, 10.8 * p_sc, ink, HAlign::Center, VAlign::Center, false, true);
            ctx.add_hit(HitId::PinSurah(snum), px, py, pw, 26.0, Some(tip), true);
            cursor_right = px - 6.0;
        }

        let sep2_x = cursor_right - 4.0;
        ctx.gpu.draw_line(sep2_x, cap_y + 9.0, sep2_x, cap_y + cap_h - 9.0, 1.0, ctx.theme.border_subtle);

        // Next prayer countdown pill (left side)
        let np = &state.prayer_times.items[state.prayer_times.next_index];
        let cd = crate::data::prayer::format_countdown_ar(state.prayer_times.remaining_mins);
        let next_label = format!("{} • {}", np.label, cd);
        let pr_w = (sep2_x - cap_x - 8.0).max(96.0);
        let (pr_tx, pr_ty, pr_sc, _) = ctx.eval_magnetic(&HitId::SwitchView(AppView::Prayer), cap_x + 4.0, cap_y, pr_w, cap_h, 3.0, 0.04);
        let clk_anim = ctx.current_icon_anim(&HitId::SwitchView(AppView::Prayer), state.view == AppView::Prayer);
        draw_icon_animated(ctx.gpu, IconKind::Clock, cap_x + 18.0 + pr_tx * 0.7, cap_y + 19.0 + pr_ty * 0.7, 13.5 * pr_sc, ctx.theme.text_secondary, clk_anim);
        ctx.gpu.draw_text(
            &next_label,
            cap_x + 30.0 + pr_tx,
            cap_y + pr_ty,
            pr_w - 34.0,
            cap_h,
            FontRole::CairoSemiBold,
            11.5 * (1.0 + (pr_sc - 1.0) * 0.5),
            ctx.theme.text_secondary,
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::SwitchView(AppView::Prayer), cap_x + 4.0, cap_y, pr_w, cap_h, Some("فتح ساعة مواعيد الصلوات"), true);
    }

    // 3. Right Vertical Glass Ornament Rail (Viscous Magnetic Dock Magnification!)
    let rail_w = 50.0;
    let rail_h = 446.0;
    let rail_x = w - rail_w - 18.0;
    let rail_y = ((h - 96.0) - rail_h) * 0.50;
    ctx.draw_panel_surface(rail_x, rail_y, rail_w, rail_h, 25.0, 22.0, 0.10, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        // Brand crest circle (Official Mihrab-Mushaf mark)
        let b_cx = rail_x + rail_w * 0.5;
        let b_cy = rail_y + 22.0;
        ctx.gpu.fill_circle(b_cx, b_cy, 15.5, [0.05, 0.12, 0.20, 0.85]);
        ctx.gpu.stroke_circle(b_cx, b_cy, 15.5, 1.0, ctx.theme.border_subtle);
        draw_icon_animated(
            ctx.gpu,
            IconKind::UnsLogo,
            b_cx,
            b_cy,
            20.0,
            ctx.theme.accent,
            Default::default(),
        );

        let nav_items: [(HitId, IconKind, bool, &str); 8] = [
            (HitId::SwitchView(AppView::Home), IconKind::Home, state.view == AppView::Home, "الرئيسية والمختارات"),
            (HitId::SwitchView(AppView::Reader), IconKind::Book, state.view == AppView::Reader, "المصحف الشريف والقراءة الحرة"),
            (HitId::SwitchView(AppView::Mushaf3D), IconKind::Book3d, state.view == AppView::Mushaf3D, "المصحف الكلاسيكي 3D وتقليب الصفحات"),
            (HitId::ToggleSidebar, IconKind::Search, state.sidebar_open, "فهرس السور الـ ١١٤ والبحث"),
            (HitId::SwitchView(AppView::Khatma), IconKind::Calendar, state.view == AppView::Khatma, "خطة الختمة اليومية"),
            (HitId::SwitchView(AppView::Hifz), IconKind::Pen, state.view == AppView::Hifz, "مُدرّب الحفظ والمراجعة"),
            (HitId::SwitchView(AppView::Adhkar), IconKind::Adhkar, state.view == AppView::Adhkar, "أذكار الصباح والمساء والورد اليومي"),
            (HitId::SwitchView(AppView::Prayer), IconKind::Clock, state.view == AppView::Prayer, "مواعيد الصلوات — ساعة الأفق"),
        ];

        for (i, (hit, icon, active, tip)) in nav_items.into_iter().enumerate() {
            let cy = rail_y + 56.0 + i as f32 * 35.5;
            let bx = b_cx - 16.0;
            let by = cy - 16.0;
            let hovered = ctx.is_hovered(bx, by, 32.0, 32.0);
            let (tx, ty, sc, gl) = ctx.eval_magnetic(&hit, bx, by, 32.0, 32.0, 7.5, 0.22);
            let dcx = b_cx + tx;
            let dcy = cy + ty;
            let rad = 16.0 * sc;
            let ic_anim = ctx.current_icon_anim(&hit, active);
            if active {
                ctx.gpu.fill_circle(dcx, dcy, rad, ctx.theme.cta_fill);
                draw_icon_animated(ctx.gpu, icon, dcx + tx * 0.35, dcy + ty * 0.35, 15.5 * sc, ctx.theme.cta_ink, ic_anim);
            } else {
                if gl > 0.04 || hovered {
                    let mut hf = ctx.theme.pill_hover;
                    hf[3] = (hf[3] * gl.max(if hovered { 1.0 } else { 0.0 })).min(0.42);
                    ctx.gpu.fill_circle(dcx, dcy, rad, hf);
                    let mut hr = ctx.theme.border_subtle;
                    hr[3] = (gl * 0.55).min(0.85);
                    ctx.gpu.stroke_circle(dcx, dcy, rad, 1.0, hr);
                }
                draw_icon_animated(ctx.gpu, icon, dcx + tx * 0.35, dcy + ty * 0.35, 15.5 * sc, ctx.theme.text_primary, ic_anim);
            }
            ctx.add_hit(hit, bx, by, 32.0, 32.0, Some(tip), true);
        }

        // Separator + Settings Gear + Help/FAQ Guide
        let sep_y = rail_y + 340.0;
        ctx.gpu.draw_line(rail_x + 12.0, sep_y, rail_x + rail_w - 12.0, sep_y, 1.0, ctx.theme.border_subtle);
        let bottom_btns: [(f32, HitId, IconKind, bool, &str); 2] = [
            (rail_y + 370.0, HitId::OpenSettings, IconKind::Settings, state.active_modal == ActiveModal::Settings, "الإعدادات والمظهر والخلفيات"),
            (rail_y + 412.0, HitId::OpenHelpGuide, IconKind::Help, state.active_modal == ActiveModal::HelpGuide, "المساعدة والتثبيت والأسئلة الشائعة"),
        ];
        for (by_c, hid, icon, is_act, tip) in bottom_btns {
            let (stx, sty, ssc, sgl) = ctx.eval_magnetic(&hid, b_cx - 16.0, by_c - 16.0, 32.0, 32.0, 7.5, 0.22);
            let s_anim = ctx.current_icon_anim(&hid, is_act);
            let sdcx = b_cx + stx;
            let sdcy = by_c + sty;
            if is_act {
                ctx.gpu.fill_circle(sdcx, sdcy, 16.0 * ssc, ctx.theme.cta_fill);
                draw_icon_animated(ctx.gpu, icon, sdcx + stx * 0.35, sdcy + sty * 0.35, 15.5 * ssc, ctx.theme.cta_ink, s_anim);
            } else {
                if sgl > 0.04 || ctx.is_hovered(b_cx - 16.0, by_c - 16.0, 32.0, 32.0) {
                    let mut hf = ctx.theme.pill_hover;
                    hf[3] = (hf[3] * sgl.max(0.5)).min(0.42);
                    ctx.gpu.fill_circle(sdcx, sdcy, 16.0 * ssc, hf);
                }
                draw_icon_animated(ctx.gpu, icon, sdcx + stx * 0.35, sdcy + sty * 0.35, 15.5 * ssc, ctx.theme.text_primary, s_anim);
            }
            if hid == HitId::OpenSettings && state.available_update.is_some() {
                ctx.gpu.fill_circle(sdcx + 10.5 * ssc, sdcy - 10.5 * ssc, 3.8 * ssc, ctx.theme.gold);
                ctx.gpu.stroke_circle(sdcx + 10.5 * ssc, sdcy - 10.5 * ssc, 3.8 * ssc, 1.0, [0.05, 0.10, 0.16, 0.9]);
            }
            ctx.add_hit(hid, b_cx - 16.0, by_c - 16.0, 32.0, 32.0, Some(tip), true);
        }
    }

    // 3b. Floating Update Available Pill (only when a newer GitHub Release exists & not dismissed)
    if let Some(ref upd) = state.available_update {
        let dismissed = state.persisted.dismissed_update_version.as_deref() == Some(upd.version.as_str());
        if !dismissed && state.active_modal == ActiveModal::None {
            let uw = 420.0f32.min((w - 150.0).max(280.0));
            let uh = 34.0;
            let ux = (w - uw) * 0.5;
            let uy = 58.0;
            ctx.draw_panel_surface(ux, uy, uw, uh, 17.0, 16.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
            if !ctx.pass_lenses_only {
                ctx.gpu.stroke_rounded(ux, uy, uw, uh, 17.0, 1.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.45]);
                // Dismiss button (left edge in RTL)
                let dx = ux + 8.0;
                ctx.gpu.fill_circle(dx + 11.0, uy + 17.0, 10.5, ctx.theme.pill_fill);
                draw_icon_animated(ctx.gpu, IconKind::Close, dx + 11.0, uy + 17.0, 9.5, ctx.theme.text_secondary, Default::default());
                ctx.add_hit(HitId::UpdateDismiss, dx, uy + 6.0, 22.0, 22.0, Some("إخفاء الإشعار"), true);

                // Download CTA pill
                ctx.draw_pill(HitId::UpdateDownload, dx + 28.0, uy + 5.0, 98.0, 24.0, "تحميل التحديث", false, true, 10.6, Some(&upd.notes_summary));

                // Status text + gold indicator dot (right side in RTL)
                ctx.gpu.fill_circle(ux + uw - 18.0, uy + 17.0, 4.0, ctx.theme.gold);
                let msg = format!("تحديث جديد متاح • أُنس {}", upd.tag_name);
                ctx.gpu.draw_text(
                    &msg,
                    dx + 134.0,
                    uy,
                    (uw - 166.0).max(80.0),
                    uh,
                    FontRole::CairoSemiBold,
                    11.2,
                    ctx.theme.text_primary,
                    HAlign::Right,
                    VAlign::Center,
                    false,
                    true,
                );
            }
        }
    }

    // 4. Synced Ayah Subtitle Strip above Player Dock (hidden when popover, modal, or 3D Mushaf is open to avoid overlap/duplication!)
    if state.persisted.show_subtitle_ayah
        && state.active_popover == DockPopover::None
        && state.active_modal == ActiveModal::None
        && state.view != AppView::Mushaf3D
    {
        let actual_dur = if state.has_exact_duration { Some(state.duration_secs) } else { None };
        let eff_sub = state.active_sync.or_else(|| {
            state.sync_engine.evaluate_scaled(
                cur_surah.n,
                state.position_secs,
                state.persisted.sync_offset_ms,
                actual_dur,
            )
        });
        if let Some(sync) = eff_sub {
            let ay_text = if sync.ayah_num == 0 {
                "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string()
            } else if let Some(ay) = cur_surah.ayahs.iter().find(|a| a.n == sync.ayah_num) {
                format!(
                    "{} ﴿{}﴾",
                    QuranDataset::format_ayah_text(cur_surah.n, ay),
                    to_arabic_digits(&sync.ayah_num.to_string())
                )
            } else {
                String::new()
            };
            if !ay_text.is_empty() {
                let dock_y_top = h - 84.0 - 14.0;
                let sub_max_w = (w - 140.0).clamp(400.0, 960.0);
                let pad_x = 22.0;
                let pad_y = 8.0;
                let max_text_w = (sub_max_w - pad_x * 2.0).max(240.0);
                let mut font_sz = 18.0f32;
                let mut measured_w = 320.0f32;
                let mut measured_h = 28.0f32;
                let mut sub_layout = None;
                for _ in 0..5 {
                    let candidate = ctx.gpu.typo.create_layout(
                        &ay_text,
                        FontRole::AmiriQuran,
                        font_sz,
                        HAlign::Center,
                        VAlign::Top,
                        true,
                        true,
                        max_text_w,
                        220.0,
                    );
                    if let Some(l) = candidate {
                        let (mw, mh) = TypographyEngine::measure_layout(&l);
                        measured_w = mw;
                        measured_h = mh;
                        sub_layout = Some(l);
                        if measured_h <= 64.0 || font_sz <= 13.5 {
                            break;
                        }
                    }
                    font_sz = (font_sz * 0.9).max(13.5);
                }
                let sub_w = (measured_w + pad_x * 2.0).clamp(320.0, sub_max_w);
                let sub_h = (measured_h + pad_y * 2.0).clamp(40.0, 86.0);
                let sub_x = (w - sub_w) * 0.5;
                let sub_y = dock_y_top - sub_h - 16.0;
                let sub_radius = (sub_h * 0.44).clamp(16.0, 22.0);
                ctx.draw_panel_surface(sub_x, sub_y, sub_w, sub_h, sub_radius, 28.0, 0.10, 1.0, [-1e4, -1e4, 1e4, 1e4]);
                if !ctx.pass_lenses_only {
                    let inner_h = (sub_h - pad_y * 2.0).max(20.0);
                    let scroll_y = if measured_h > inner_h {
                        -((measured_h - inner_h) * sync.ayah_progress.clamp(0.0, 1.0))
                    } else {
                        ((inner_h - measured_h) * 0.5).max(0.0)
                    };
                    let text_x = sub_x + (sub_w - max_text_w) * 0.5;
                    let text_y = sub_y + pad_y + scroll_y;
                    ctx.gpu.push_clip(sub_x + 12.0, sub_y + 4.0, sub_w - 24.0, sub_h - 8.0);
                    if let (Some(layout), Some(brush)) = (&sub_layout, ctx.gpu.brush(ctx.theme.text_primary)) {
                        unsafe {
                            ctx.gpu.d2d_rt.DrawTextLayout(
                                windows_numerics::Vector2 { X: text_x, Y: text_y },
                                layout,
                                &brush,
                                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT
                                    | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                            );
                        }
                    }
                    ctx.gpu.pop_clip();
                }
            }
        }
    }

    // 5. Floating Liquid Glass Bottom Player Dock — Strictly partitioned 3 non-overlapping zones!
    let dock_w = if w < 860.0 {
        (w - 32.0).max(600.0).min((w - 16.0).max(320.0))
    } else {
        (w - 104.0).clamp(760.0, 1020.0)
    };
    let dock_h = 84.0;
    let dock_x = (w - dock_w) * 0.5;
    let dock_y = h - dock_h - 14.0;
    ctx.draw_panel_surface(dock_x, dock_y, dock_w, dock_h, 30.0, 26.0, 0.12, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if !ctx.pass_lenses_only {
        // Top hairline progress strip
        if state.persisted.ayah_progress_ring_enabled {
            let pct = if let Some(s) = state.active_sync {
                s.ayah_progress
            } else if state.duration_secs > 0.5 {
                (state.position_secs / state.duration_secs).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            if pct > 0.005 {
                ctx.gpu.fill_rounded(dock_x + 28.0, dock_y + 1.5, (dock_w - 56.0) * pct, 2.2, 1.1, ctx.theme.accent);
            }
        }

        // Zone A — Left Tools Cluster (compact step on narrow dock_w < 740)
        let compact_dock = dock_w < 740.0;
        let tool_step = if compact_dock { 32.0 } else { 36.0 };
        let left_x = dock_x + if compact_dock { 14.0 } else { 18.0 };
        let tools_y = dock_y + dock_h * 0.5;
        let vol_cx = left_x + 15.0;
        let vol_anim_active = (state.is_playing && !state.muted) || state.active_popover == DockPopover::Volume;
        draw_circle_tool_btn(ctx, HitId::TogglePopover(DockPopover::Volume), if state.muted || state.persisted.volume <= 0.01 { IconKind::Mute } else { IconKind::Volume }, vol_cx, tools_y, state.active_popover == DockPopover::Volume || state.muted, vol_anim_active, "مستوى الصوت");

        let dl_cx = vol_cx + tool_step;
        draw_circle_tool_btn(ctx, HitId::TogglePopover(DockPopover::DownloadManager), IconKind::Download, dl_cx, tools_y, state.active_popover == DockPopover::DownloadManager, state.active_popover == DockPopover::DownloadManager, "إدارة التحميل والأوفلاين");

        let spd_x = dl_cx + if compact_dock { 18.0 } else { 21.0 };
        let spd_w = if compact_dock { 42.0 } else { 46.0 };
        let spd_num = if (state.persisted.speed - 1.0).abs() < 0.05 {
            "1".to_string()
        } else {
            format!("{:.2}", state.persisted.speed)
                .replace(".00", "")
                .replace(".50", ".5")
        };
        let spd_label = format!("\u{2066}{}×\u{2069}", to_arabic_digits(&spd_num));
        ctx.draw_pill(HitId::CycleSpeed, spd_x, tools_y - 15.0, spd_w, 30.0, &spd_label, (state.persisted.speed - 1.0).abs() > 0.05, false, 12.0, Some("سرعة التلاوة"));

        let sleep_cx = spd_x + spd_w + if compact_dock { 18.0 } else { 21.0 };
        let sleep_on = state.sleep_end_at.is_some() || state.sleep_stop_end_of_surah;
        draw_circle_tool_btn(ctx, HitId::TogglePopover(DockPopover::SleepTimer), IconKind::Moon, sleep_cx, tools_y, sleep_on, sleep_on || state.active_popover == DockPopover::SleepTimer, "مؤقت النوم والتلاشي الهادئ");

        let amb_cx = sleep_cx + tool_step;
        let amb_on = AMBIENT_TRACKS.iter().any(|t| {
            state
                .persisted
                .custom_positions
                .get(&format!("amb_{}", t.id))
                .map(|p| p[0] > 0.01)
                .unwrap_or(false)
        });
        draw_circle_tool_btn(ctx, HitId::TogglePopover(DockPopover::AmbientMixer), IconKind::Leaf, amb_cx, tools_y, amb_on, amb_on || state.active_popover == DockPopover::AmbientMixer, "أصوات الطبيعة الهادئة");

        let rad_cx = amb_cx + tool_step;
        draw_circle_tool_btn(ctx, HitId::ToggleRadio, IconKind::Radio, rad_cx, tools_y, state.radio_active, state.radio_active, "إذاعة القرآن الكريم من القاهرة (بث مباشر)");
        if state.radio_active {
            ctx.gpu.fill_circle(rad_cx + 10.0, tools_y - 10.0, 3.5, [0.20, 0.85, 0.48, 1.0]);
        }
        let left_end = rad_cx + 16.0;

        // Zone C — Right Surah & Reciter Cluster
        let right_w = if compact_dock {
            (dock_w * 0.30).clamp(192.0, 236.0)
        } else {
            (dock_w * 0.30).clamp(256.0, 294.0)
        };
        let right_edge = dock_x + dock_w - 16.0;
        let right_start = right_edge - right_w;
        let badge_cx = right_edge - 23.0;
        let badge_cy = dock_y + dock_h * 0.5;
        let surah_pick_id = HitId::TogglePopover(DockPopover::SurahPicker);
        let (b_tx, b_ty, b_sc, _) = ctx.eval_magnetic(&surah_pick_id, badge_cx - 22.0, badge_cy - 22.0, 44.0, 44.0, 4.5, 0.10);
        let dbx = badge_cx + b_tx;
        let dby = badge_cy + b_ty;

        if ctx.theme.key == "vinyl_studio" {
            ctx.gpu.fill_circle(dbx, dby, 23.0 * b_sc, [0.07, 0.05, 0.04, 0.96]);
            ctx.gpu.stroke_circle(dbx, dby, 23.0 * b_sc, 2.0, ctx.theme.accent);
            ctx.gpu.draw_circle_avatar(profile.photo_rel, dbx, dby, 16.0 * b_sc, ctx.theme.accent, 1.2);
        } else {
            ctx.gpu.draw_circle_avatar(profile.photo_rel, dbx, dby, 21.5 * b_sc, ctx.theme.border_subtle, 1.4);
        }
        let bw = if cur_surah.n >= 100 { 28.0 } else { 23.0 };
        let bh = 20.0;
        let bx_b = dbx - 14.0 - bw * 0.5;
        let by_b = dby + 4.0;
        ctx.gpu.fill_rounded(bx_b, by_b, bw, bh, 10.0, [0.06, 0.10, 0.16, 0.94]);
        ctx.gpu.stroke_rounded(bx_b, by_b, bw, bh, 10.0, 0.8, ctx.theme.border_subtle);
        ctx.gpu.draw_text(
            &to_arabic_digits(&cur_surah.n.to_string()),
            bx_b,
            by_b,
            bw,
            bh,
            FontRole::CairoBold,
            11.0,
            ctx.theme.text_primary,
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::TogglePopover(DockPopover::SurahPicker), badge_cx - 24.0, badge_cy - 24.0, 48.0, 48.0, Some("اختيار السورة بسرعة"), true);

        let info_x = right_start;
        let info_w = (badge_cx - 34.0 - info_x).max(134.0);
        // 5-bar mini visualizer strictly INSIDE info_x (left edge of right zone — never collides with Center Repeat button!)
        for b in 0..5 {
            let phase = (ctx.time_sec * 5.2 + b as f32 * 1.15).sin() * 0.5 + 0.5;
            let bh = if state.is_playing { 4.0 + phase * 10.0 } else { 4.0 + (b % 3) as f32 * 1.5 };
            let bx = info_x + 2.0 + b as f32 * 4.4;
            ctx.gpu.fill_rounded(bx, dock_y + 25.0 - bh * 0.5, 2.4, bh, 1.2, ctx.theme.accent);
        }
        let chev_anim = ctx.eval_icon_anim(&HitId::TogglePopover(DockPopover::SurahPicker), info_x, dock_y + 11.0, info_w, 28.0, state.active_popover == DockPopover::SurahPicker);
        draw_icon_animated(ctx.gpu, IconKind::ChevronUp, info_x + 31.0, dock_y + 25.0, 11.0, ctx.theme.text_secondary, chev_anim);
        ctx.gpu.draw_text(
            &clean_surah_title(&cur_surah.name),
            info_x + 40.0,
            dock_y + 13.0,
            info_w - 40.0,
            24.0,
            FontRole::CairoBold,
            14.5,
            ctx.theme.text_primary,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::TogglePopover(DockPopover::SurahPicker), info_x, dock_y + 11.0, info_w, 28.0, Some("اختيار سورة أخرى (قائمة عائمة)"), true);

        let var_lbl = get_variant_short_label(&cur_rec);
        let var_w = (var_lbl.chars().count() as f32 * 5.6 + 20.0).clamp(72.0, (info_w * 0.58).min(136.0));
        ctx.draw_pill(
            HitId::TogglePopover(DockPopover::ReciterStyles),
            info_x,
            dock_y + 43.0,
            var_w,
            22.0,
            &var_lbl,
            state.active_popover == DockPopover::ReciterStyles,
            false,
            10.0,
            Some("تبديل نوع القراءة أو الرواية"),
        );
        let rec_name_w = (info_w - var_w - 8.0).max(60.0);
        ctx.gpu.draw_text(
            &cur_rec.name,
            info_x + var_w + 8.0,
            dock_y + 42.0,
            rec_name_w,
            24.0,
            FontRole::CairoRegular,
            11.8,
            ctx.theme.text_secondary,
            HAlign::Right,
            VAlign::Center,
            false,
            true,
        );
        ctx.add_hit(HitId::OpenRecitersModal, info_x + var_w + 8.0, dock_y + 42.0, rec_name_w, 24.0, Some("تغيير القارئ"), true);

        // Zone B — Center Transport & Seek Scrubber (strictly bounded between left_end + 10 and right_start - 14!)
        let center_x = left_end + 10.0;
        let center_w = (right_start - 14.0 - center_x).max(168.0);
        let mid_cx = if center_w >= 232.0 {
            (center_x + center_w * 0.5 - 16.0).max(center_x + 99.0)
        } else {
            center_x + center_w * 0.5
        };
        let trans_y = dock_y + 28.0;

        // Repeat circle strictly inside Zone B right side when space allows
        if center_w >= 220.0 {
            let rep_x = (mid_cx + 115.0).min(center_x + center_w - 16.0);
            let (r_tx, r_ty, r_sc, r_gl) = ctx.eval_magnetic(&HitId::RepeatCycle, rep_x - 15.0, trans_y - 15.0, 30.0, 30.0, 5.0, 0.16);
            let (rep_icon, rep_active, rep_fill_base, rep_ink, repeat_tip) =
                repeat_mode_visuals(&state.persisted.repeat_mode, &ctx.theme);
            let rep_anim = ctx.current_icon_anim(&HitId::RepeatCycle, rep_active);
            let rep_fill = if rep_active {
                [
                    rep_fill_base[0],
                    rep_fill_base[1],
                    rep_fill_base[2],
                    (rep_fill_base[3] + r_gl * 0.12).min(0.45),
                ]
            } else if r_gl > 0.3 {
                ctx.theme.pill_hover
            } else {
                ctx.theme.pill_fill
            };
            let rep_stroke = if rep_active {
                [rep_ink[0], rep_ink[1], rep_ink[2], 0.58]
            } else {
                ctx.theme.border_subtle
            };
            ctx.gpu.fill_circle(rep_x + r_tx, trans_y + r_ty, 15.0 * r_sc, rep_fill);
            ctx.gpu.stroke_circle(rep_x + r_tx, trans_y + r_ty, 15.0 * r_sc, 0.9 + r_gl * 0.4, rep_stroke);
            draw_icon_animated(
                ctx.gpu,
                rep_icon,
                rep_x + r_tx * 1.2,
                trans_y + r_ty * 1.2,
                15.5 * r_sc,
                rep_ink,
                rep_anim,
            );
            ctx.add_hit(HitId::RepeatCycle, rep_x - 15.0, trans_y - 15.0, 30.0, 30.0, Some(repeat_tip), true);
        }

        let gooey_half = (center_w * 0.48).min(98.0);
        // Gooey backdrop pill for prev / -10s / play / +10s / next
        ctx.gpu.fill_rounded(mid_cx - gooey_half, trans_y - 19.0, gooey_half * 2.0, 38.0, 19.0, [1.0, 1.0, 1.0, 0.08]);
        ctx.gpu.stroke_rounded(mid_cx - gooey_half, trans_y - 19.0, gooey_half * 2.0, 38.0, 19.0, 0.8, ctx.theme.border_subtle);

        let seek_dx = (gooey_half * 0.44).min(43.0);
        let track_dx = (gooey_half * 0.78).min(76.0);
        let transport_btns: [(f32, HitId, IconKind, f32, &str); 4] = [
            (mid_cx - track_dx, HitId::PrevSurah, IconKind::PrevTrack, 16.0, "السورة السابقة"),
            (mid_cx - seek_dx, HitId::SeekBack10, IconKind::SeekBack10, 20.5, "تأخير ١٠ ثوانٍ"),
            (mid_cx + seek_dx, HitId::SeekFwd10, IconKind::SeekFwd10, 20.5, "تقديم ١٠ ثوانٍ"),
            (mid_cx + track_dx, HitId::NextSurah, IconKind::NextTrack, 16.0, "السورة التالية"),
        ];
        for (bx, hit, ico, ico_sz, tip) in transport_btns {
            let hovered = ctx.is_hovered(bx - 15.0, trans_y - 15.0, 30.0, 30.0);
            let (btx, bty, bsc, bgl) = ctx.eval_magnetic(&hit, bx - 15.0, trans_y - 15.0, 30.0, 30.0, 5.5, 0.18);
            let b_anim = ctx.current_icon_anim(&hit, false);
            let dbx_t = bx + btx;
            let dby_t = trans_y + bty;
            if hovered || bgl > 0.25 {
                let mut hf = ctx.theme.pill_hover;
                hf[3] = (hf[3] * bgl.max(if hovered { 1.0 } else { 0.0 })).min(0.45);
                ctx.gpu.fill_circle(dbx_t, dby_t, 15.0 * bsc, hf);
            }
            draw_icon_animated(ctx.gpu, ico, dbx_t + btx * 0.28, dby_t + bty * 0.28, ico_sz * bsc, ctx.theme.text_primary, b_anim);
            ctx.add_hit(hit, bx - 15.0, trans_y - 15.0, 30.0, 30.0, Some(tip), true);
        }

        // 44px Solid White Play/Pause Orb (magnetic spring + jelly pulse!)
        let (ptx, pty, psc, _) = ctx.eval_magnetic(&HitId::PlayPause, mid_cx - 22.0, trans_y - 22.0, 44.0, 44.0, 6.5, 0.14);
        let p_anim = ctx.current_icon_anim(&HitId::PlayPause, state.is_playing);
        let dmx = mid_cx + ptx;
        let dmy = trans_y + pty;
        ctx.gpu.fill_circle(dmx, dmy, 22.0 * psc, ctx.theme.cta_fill);
        if state.is_buffering {
            let sweep = 210.0;
            let start = ctx.time_sec * 360.0;
            ctx.gpu.draw_arc(dmx, dmy, 16.5 * psc, start, sweep, 2.2, ctx.theme.cta_ink);
        } else {
            draw_icon_animated(
                ctx.gpu,
                if state.is_playing { IconKind::Pause } else { IconKind::Play },
                dmx + ptx * 0.22,
                dmy + pty * 0.22,
                19.0 * psc,
                ctx.theme.cta_ink,
                p_anim,
            );
        }
        ctx.add_hit(HitId::PlayPause, mid_cx - 22.0, trans_y - 22.0, 44.0, 44.0, Some("تشغيل أو إيقاف (Space)"), true);

        // Seek Scrubber Row strictly bounded inside center_x .. center_x + center_w
        let scrub_y = dock_y + 56.0;
        let (left_lbl, right_lbl, left_rtl) = if state.radio_active {
            ("بث مباشر".to_string(), "مباشر".to_string(), true)
        } else {
            let elapsed_str = format!("\u{200E}{}", to_arabic_digits(&format_mm_ss(state.position_secs)));
            let rem_secs = (state.duration_secs - state.position_secs).max(0.0);
            let rem_str = format!("\u{200E}-{}", to_arabic_digits(&format_mm_ss(rem_secs)));
            (rem_str, elapsed_str, false)
        };
        let time_w = if center_w >= 236.0 { 58.0 } else { 50.0 };
        ctx.gpu.draw_text(&left_lbl, center_x, scrub_y - 1.0, time_w, 20.0, FontRole::CairoSemiBold, if state.radio_active { 10.5 } else { 12.2 }, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, left_rtl);
        ctx.draw_seek_slider(HitId::SeekSlider, center_x + time_w + 4.0, scrub_y, (center_w - (time_w + 4.0) * 2.0).max(56.0), state, true, Some(-70.0));
        ctx.gpu.draw_text(&right_lbl, center_x + center_w - time_w, scrub_y - 1.0, time_w, 20.0, FontRole::CairoSemiBold, if state.radio_active { 10.5 } else { 12.2 }, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, left_rtl);
    }

    // 6. Active Floating Dock Popover + Click-Outside Backdrop (outside dock bounds)
    if state.active_popover != DockPopover::None && !ctx.pass_lenses_only {
        ctx.add_hit(HitId::ClosePopover, 0.0, 0.0, w, dock_y.max(0.0), None, false);
        if dock_x > 0.0 {
            ctx.add_hit(HitId::ClosePopover, 0.0, dock_y, dock_x, (h - dock_y).max(0.0), None, false);
        }
        let dock_right = dock_x + dock_w;
        if dock_right < w {
            ctx.add_hit(HitId::ClosePopover, dock_right, dock_y, (w - dock_right).max(0.0), (h - dock_y).max(0.0), None, false);
        }
        let dock_bot = dock_y + dock_h;
        if dock_bot < h {
            ctx.add_hit(HitId::ClosePopover, dock_x, dock_bot, dock_w, (h - dock_bot).max(0.0), None, false);
        }
    }
    match state.active_popover {
        DockPopover::None => {}
        DockPopover::Volume => {
            let pw = 62.0;
            let ph = 204.0;
            let px = (dock_x + 33.0 - pw * 0.5).clamp(14.0, (w - pw - 14.0).max(14.0));
            let py = (dock_y - ph - 12.0).max(58.0);
            draw_volume_popover(ctx, state, px, py);
        }
        DockPopover::SurahPicker => {
            let pw = 340.0f32.min((w - 28.0).max(280.0));
            let ph = 300.0f32.min((dock_y - 70.0).max(160.0));
            let px = (dock_x + dock_w - pw).clamp(14.0, (w - pw - 14.0).max(14.0));
            let py = (dock_y - ph - 12.0).max(58.0);
            draw_surah_picker_popover(ctx, state, px, py, pw, ph);
        }
        DockPopover::ReciterStyles => {
            draw_reciter_styles_popover(ctx, state, dock_x, dock_w, dock_y, w);
        }
        DockPopover::AmbientMixer => {
            let pw = 410.0f32.min((w - 28.0).max(300.0));
            let ph = 302.0;
            let px = (dock_x + 18.0).clamp(14.0, (w - pw - 14.0).max(14.0));
            let py = (dock_y - ph - 12.0).max(58.0);
            draw_ambient_popover(ctx, state, px, py, pw, ph);
        }
        DockPopover::SleepTimer => {
            let pw = 290.0f32.min((w - 28.0).max(260.0));
            let ph = 128.0;
            let px = (dock_x + 18.0).clamp(14.0, (w - pw - 14.0).max(14.0));
            let py = (dock_y - ph - 12.0).max(58.0);
            draw_sleep_popover(ctx, state, px, py, pw, ph);
        }
        DockPopover::DownloadManager => {
            let pw = 370.0f32.min((w - 28.0).max(300.0));
            let ph = 324.0f32.min((dock_y - 70.0).max(180.0));
            let px = (dock_x + 18.0).clamp(14.0, (w - pw - 14.0).max(14.0));
            let py = (dock_y - ph - 12.0).max(58.0);
            draw_download_popover(ctx, state, px, py, pw, ph);
        }
    }

    // 7. Tooltip & Toast (D2D pass only — rail tooltips open to the left of the rail!)
    if !ctx.pass_lenses_only {
        if let Some((tip, pos)) = &state.hover_tooltip {
            if !tip.is_empty() {
                let tw = (tip.chars().count() as f32 * 6.8 + 24.0).clamp(96.0, 286.0);
                let (tx, ty) = if pos[0] > w - 92.0 {
                    (w - 82.0 - tw, (pos[1] - 13.0).clamp(14.0, h - 38.0))
                } else {
                    ((pos[0] - tw * 0.5).clamp(12.0, w - tw - 12.0), (pos[1] - 36.0).clamp(12.0, h - 38.0))
                };
                ctx.gpu.fill_rounded(tx, ty, tw, 26.0, 13.0, [0.04, 0.08, 0.14, 0.94]);
                ctx.gpu.stroke_rounded(tx, ty, tw, 26.0, 13.0, 0.8, ctx.theme.border_subtle);
                ctx.gpu.draw_text(tip, tx + 6.0, ty, tw - 12.0, 26.0, FontRole::CairoRegular, 11.0, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
            }
        }
        if let Some(msg) = state.active_toast() {
            let tw = (msg.chars().count() as f32 * 7.2 + 32.0).clamp(180.0, (w - 36.0).min(440.0));
            let tx = 18.0;
            let ty = 60.0;
            ctx.gpu.fill_rounded(tx, ty, tw, 38.0, 19.0, [0.05, 0.09, 0.15, 0.94]);
            ctx.gpu.stroke_rounded(tx, ty, tw, 38.0, 19.0, 1.0, ctx.theme.border_subtle);
            ctx.gpu.draw_text(msg, tx + 14.0, ty, tw - 28.0, 38.0, FontRole::CairoSemiBold, 12.5, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
        }
    }
}

fn draw_circle_tool_btn(ctx: &mut DrawCtx<'_>, id: HitId, icon: IconKind, cx: f32, cy: f32, active: bool, anim_active: bool, tip: &str) {
    let bx = cx - 15.0;
    let by = cy - 15.0;
    let hovered = ctx.is_hovered(bx, by, 30.0, 30.0);
    let (tx, ty, sc, glow) = ctx.eval_magnetic(&id, bx, by, 30.0, 30.0, 5.2, 0.18);
    let anim = ctx.current_icon_anim(&id, anim_active);
    let dcx = cx + tx;
    let dcy = cy + ty;
    let r = 15.0 * sc;
    let fill = if active {
        [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.25]
    } else if hovered || glow > 0.35 {
        ctx.theme.pill_hover
    } else {
        ctx.theme.pill_fill
    };
    let mut border = ctx.theme.border_subtle;
    if glow > 0.1 {
        border[3] = (border[3] + glow * 0.35).min(0.95);
    }
    ctx.gpu.fill_circle(dcx, dcy, r, fill);
    ctx.gpu.stroke_circle(dcx, dcy, r, 0.8 + glow * 0.4, border);
    draw_icon_animated(ctx.gpu, icon, dcx + tx * 0.28, dcy + ty * 0.28, 15.5 * sc, if active { ctx.theme.accent } else { ctx.theme.text_primary }, anim);
    ctx.add_hit(id, bx, by, 30.0, 30.0, Some(tip), true);
}

fn draw_volume_popover(ctx: &mut DrawCtx<'_>, state: &AppUiState, x: f32, y: f32) {
    let pw = 62.0;
    let ph = 204.0;
    ctx.draw_panel_surface(x, y, pw, ph, 24.0, 20.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(x, y, pw, ph, 24.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.gpu.stroke_rounded(x, y, pw, ph, 24.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, x, y, pw, ph, None, false);

    let vol_val = if state.muted { 0.0 } else { state.persisted.volume as f32 };
    let is_muted_lbl = state.muted || vol_val <= 0.005;
    let pct_str = if is_muted_lbl {
        "كتم".to_string()
    } else {
        format!("{}٪", to_arabic_digits(&((vol_val * 100.0).round() as u16).to_string()))
    };
    ctx.gpu.draw_text(
        &pct_str,
        x + 4.0,
        y + 10.0,
        pw - 8.0,
        24.0,
        FontRole::CairoBold,
        13.0,
        ctx.theme.text_primary,
        HAlign::Center,
        VAlign::Center,
        false,
        true,
    );

    ctx.draw_vertical_slider(
        HitId::VolumeSlider,
        x + (pw - 28.0) * 0.5,
        y + 38.0,
        28.0,
        106.0,
        vol_val,
        Some("اسحب لضبط مستوى الصوت"),
    );

    draw_circle_tool_btn(
        ctx,
        HitId::ToggleMute,
        if state.muted || vol_val <= 0.01 { IconKind::Mute } else { IconKind::Volume },
        x + pw * 0.5,
        y + ph - 25.0,
        state.muted,
        state.is_playing && !state.muted,
        if state.muted { "إلغاء الكتم" } else { "كتم الصوت" },
    );
}

fn draw_surah_picker_popover(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, x: f32, y: f32, pw: f32, ph: f32) {
    ctx.draw_panel_surface(x, y, pw, ph, 22.0, 20.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(x, y, pw, ph, 22.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.add_hit(HitId::None, x, y, pw, ph, None, false);
    ctx.gpu.draw_text("اختيار سريع للسورة", x + 16.0, y + 12.0, pw - 32.0, 24.0, FontRole::CairoBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.draw_search_input(HitId::FocusInput(TextFocus::DockSurahSearch), x + 14.0, y + 40.0, pw - 28.0, 32.0, &state.dock_surah_query, "ابحث عن سورة...", state.text_focus == TextFocus::DockSurahSearch);

    let q = normalize_arabic(&state.dock_surah_query);
    let filtered: Vec<_> = state.quran.surahs.iter().filter(|s| q.is_empty() || normalize_arabic(&s.name).contains(&q) || s.n.to_string() == q).cloned().collect();
    let list_y = y + 80.0;
    let list_h = (ph - 90.0).max(60.0);
    let content_h = 8.0 + filtered.len() as f32 * 40.0;
    state.surah_picker_max_scroll = (content_h - list_h).max(0.0);
    state.surah_picker_scroll_y = state.surah_picker_scroll_y.clamp(0.0, state.surah_picker_max_scroll);

    let row_x = x + 20.0;
    let row_w = (pw - 34.0).max(160.0);
    ctx.gpu.push_clip(x + 18.0, list_y, (pw - 26.0).max(160.0), list_h);
    let mut cy = list_y + 4.0 - state.surah_picker_scroll_y;
    let rec_surahs = &state.current_reciter().surahs;
    let is_partial = !rec_surahs.is_empty() && rec_surahs.len() < 114;
    for s in filtered {
        if cy + 36.0 >= list_y && cy <= list_y + list_h {
            let active = s.n == state.persisted.last_surah;
            let avail = !is_partial || rec_surahs.contains(&s.n);
            let fill = if active { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.24] } else if ctx.is_hovered(row_x, cy, row_w, 34.0) { ctx.theme.pill_hover } else { ctx.theme.pill_fill };
            ctx.gpu.fill_rounded(row_x, cy, row_w, 34.0, 12.0, fill);
            let title = format!("{} • {}", to_arabic_digits(&s.n.to_string()), clean_surah_title(&s.name));
            let meta = if avail {
                format!("{} • {} آية", format_revelation_type(&s.rev_type), to_arabic_digits(&s.ayahs.len().to_string()))
            } else {
                "غير مسجلة لهذا القارئ".into()
            };
            let t_col = if avail { ctx.theme.text_primary } else { ctx.theme.text_secondary };
            let meta_w = 108.0f32.min(row_w * 0.42);
            ctx.gpu.draw_text(&title, row_x + meta_w + 10.0, cy, (row_w - meta_w - 20.0).max(80.0), 34.0, FontRole::CairoSemiBold, 12.5, t_col, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(&meta, row_x + 8.0, cy, meta_w, 34.0, FontRole::CairoRegular, 10.2, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);
            ctx.add_hit(HitId::DockSurahPick(s.n), row_x, cy, row_w, 34.0, None, true);
        }
        cy += 40.0;
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(ScrollArea::SurahPicker, x + 7.0, list_y + 4.0, list_h - 8.0, state.surah_picker_scroll_y, state.surah_picker_max_scroll);
}

#[derive(Debug, Clone, PartialEq)]
struct ReciterStylesLayout {
    x: f32,
    y: f32,
    pw: f32,
    ph: f32,
    inner_h: f32,
    content_h: f32,
    pills: Vec<(f32, f32, f32)>, // (rel_x, rel_y, width) relative to (x, inner_top)
}

fn compute_reciter_styles_layout(
    pill_widths: &[f32],
    dock_x: f32,
    dock_w: f32,
    dock_y: f32,
    win_w: f32,
) -> ReciterStylesLayout {
    let pw = 392.0f32.min((win_w - 32.0).max(290.0));
    let left_pad = 22.0; // leaves clean gutter for left scrollbar
    let right_pad = 14.0;
    let max_pill_w = (pw - left_pad - right_pad).max(120.0);
    let gap = 8.0;
    let pill_h = 28.0;
    let row_step = 34.0;

    let mut rx = pw - right_pad;
    let mut ry = 0.0f32;
    let mut pills = Vec::with_capacity(pill_widths.len());
    for &raw_w in pill_widths {
        let bw = raw_w.clamp(76.0, max_pill_w);
        if rx - bw < left_pad && (pw - right_pad - rx) > 1.0 {
            rx = pw - right_pad;
            ry += row_step;
        }
        rx -= bw;
        pills.push((rx, ry, bw));
        rx -= gap;
    }

    let content_h = if pills.is_empty() { 28.0 } else { ry + pill_h };
    let header_h = 40.0;
    let bottom_pad = 14.0;
    let max_ph = (dock_y - 70.0).clamp(140.0, 340.0);
    let ph = (header_h + content_h + bottom_pad).clamp(96.0, max_ph);
    let inner_h = (ph - header_h - bottom_pad).max(40.0);
    let x = (dock_x + dock_w - pw).clamp(14.0, (win_w - pw - 14.0).max(14.0));
    let y = (dock_y - ph - 12.0).max(58.0);
    ReciterStylesLayout {
        x,
        y,
        pw,
        ph,
        inner_h,
        content_h,
        pills,
    }
}

fn draw_reciter_styles_popover(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, dock_x: f32, dock_w: f32, dock_y: f32, win_w: f32) {
    let vars = state.current_variants();
    let max_measure_w = (392.0f32.min((win_w - 32.0).max(290.0)) - 60.0).max(120.0);
    let labels: Vec<String> = vars.iter().map(get_variant_short_label).collect();
    let widths: Vec<f32> = labels
        .iter()
        .map(|lbl| {
            let mw = ctx
                .gpu
                .typo
                .create_layout(lbl, FontRole::CairoSemiBold, 11.0, HAlign::Center, VAlign::Center, false, true, max_measure_w, 32.0)
                .as_ref()
                .map(|l| TypographyEngine::measure_layout(l).0)
                .unwrap_or_else(|| lbl.chars().count() as f32 * 6.8);
            mw + 26.0
        })
        .collect();
    let lay = compute_reciter_styles_layout(&widths, dock_x, dock_w, dock_y, win_w);
    ctx.draw_panel_surface(lay.x, lay.y, lay.pw, lay.ph, 20.0, 18.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }

    ctx.gpu.fill_rounded(lay.x, lay.y, lay.pw, lay.ph, 20.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.gpu.stroke_rounded(lay.x, lay.y, lay.pw, lay.ph, 20.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, lay.x, lay.y, lay.pw, lay.ph, None, false);
    ctx.gpu.draw_text("أنواع قراءة القارئ والروايات", lay.x + 16.0, lay.y + 10.0, lay.pw - 32.0, 22.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);

    let inner_top = lay.y + 40.0;
    state.reciter_styles_max_scroll = (lay.content_h - lay.inner_h).max(0.0);
    state.reciter_styles_scroll_y = state.reciter_styles_scroll_y.clamp(0.0, state.reciter_styles_max_scroll);

    ctx.gpu.push_clip(lay.x + 18.0, inner_top - 2.0, (lay.pw - 26.0).max(120.0), lay.inner_h + 4.0);
    for (idx, v) in vars.iter().enumerate() {
        let (rx, ry, bw) = lay.pills[idx];
        let py = inner_top + ry - state.reciter_styles_scroll_y;
        if py + 28.0 >= inner_top - 2.0 && py <= inner_top + lay.inner_h + 2.0 {
            ctx.draw_pill(
                HitId::DockVariantPick(v.id.clone()),
                lay.x + rx,
                py,
                bw,
                28.0,
                &labels[idx],
                v.id == state.persisted.last_reciter_id,
                false,
                11.0,
                Some(&v.style),
            );
        }
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(
        ScrollArea::ReciterStyles,
        lay.x + 7.0,
        inner_top,
        lay.inner_h,
        state.reciter_styles_scroll_y,
        state.reciter_styles_max_scroll,
    );
}

fn draw_ambient_popover(ctx: &mut DrawCtx<'_>, state: &AppUiState, x: f32, y: f32, pw: f32, ph: f32) {
    ctx.draw_panel_surface(x, y, pw, ph, 22.0, 20.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(x, y, pw, ph, 22.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.gpu.stroke_rounded(x, y, pw, ph, 22.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, x, y, pw, ph, None, false);
    ctx.gpu.draw_text("أصوات الطبيعة الهادئة (تسجيلات حقيقية)", x + 104.0, y + 12.0, (pw - 120.0).max(120.0), 24.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.draw_pill(HitId::AmbientMuteAll, x + 14.0, y + 12.0, 82.0, 24.0, "إيقاف الكل", false, false, 11.0, None);

    let cw = (pw - 36.0) * 0.5;
    let ch = 36.0;
    for (idx, tr) in AMBIENT_TRACKS.iter().enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let cx = x + 14.0 + col as f32 * (cw + 8.0);
        let cy = y + 46.0 + row as f32 * (ch + 4.0);
        let track_val = state.persisted.custom_positions.get(&format!("amb_{}", tr.id)).map(|p| p[0] as f32).unwrap_or(0.0);
        let active = track_val > 0.01;
        let card_bg = if active {
            [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.14]
        } else {
            ctx.theme.pill_fill
        };
        ctx.gpu.fill_rounded(cx, cy, cw, ch, 12.0, card_bg);
        if active {
            ctx.gpu.stroke_rounded(cx, cy, cw, ch, 12.0, 0.9, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.55]);
        }
        ctx.gpu.draw_text(tr.label, cx + 8.0, cy + 2.0, cw - 16.0, 16.0, FontRole::CairoRegular, 10.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
        ctx.add_hit(HitId::NotchAmbToggle(tr.id), cx + 4.0, cy + 1.0, cw - 8.0, 16.0, Some("تشغيل / إيقاف سريع"), true);
        ctx.draw_slider(HitId::AmbientSlider(idx), cx + 10.0, cy + 17.0, cw - 20.0, track_val, None);
    }
}

fn draw_sleep_popover(ctx: &mut DrawCtx<'_>, state: &AppUiState, x: f32, y: f32, pw: f32, ph: f32) {
    ctx.draw_panel_surface(x, y, pw, ph, 20.0, 18.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(x, y, pw, ph, 20.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.gpu.stroke_rounded(x, y, pw, ph, 20.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, x, y, pw, ph, None, false);
    let status = if state.sleep_stop_end_of_surah {
        "يتوقف بنهاية السورة".into()
    } else if let Some(end) = state.sleep_end_at {
        let left = end.saturating_duration_since(std::time::Instant::now()).as_secs();
        format!("المتبقي \u{2066}{}\u{2069}", to_arabic_digits(&format_mm_ss(left as f64)))
    } else {
        "غير مفعّل".into()
    };
    ctx.gpu.draw_text("مؤقت النوم والتلاشي", x + 120.0, y + 10.0, (pw - 134.0).max(90.0), 22.0, FontRole::CairoBold, 12.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_text(&status, x + 14.0, y + 10.0, 108.0, 22.0, FontRole::CairoRegular, 10.5, ctx.theme.accent, HAlign::Left, VAlign::Center, false, true);

    let items: [(u16, &str); 6] = [(15, "١٥ د"), (30, "٣٠ د"), (45, "٤٥ د"), (60, "٦٠ د"), (999, "آخر السورة"), (0, "إلغاء")];
    let bw = ((pw - 28.0 - 16.0) / 3.0).clamp(64.0, 88.0);
    for (i, (mins, lbl)) in items.into_iter().enumerate() {
        let bx = x + 14.0 + (i % 3) as f32 * (bw + 8.0);
        let by = y + 44.0 + (i / 3) as f32 * 36.0;
        let act = mins == 999 && state.sleep_stop_end_of_surah;
        ctx.draw_pill(HitId::SleepPreset(mins), bx, by, bw, 28.0, lbl, act, false, 11.0, None);
    }
}

fn draw_download_popover(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, x: f32, y: f32, pw: f32, ph: f32) {
    ctx.draw_panel_surface(x, y, pw, ph, 22.0, 20.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(x, y, pw, ph, 22.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.gpu.stroke_rounded(x, y, pw, ph, 22.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, x, y, pw, ph, None, false);
    ctx.gpu.draw_text("التحميل للأوفلاين", x + 190.0, y + 12.0, (pw - 204.0).max(90.0), 24.0, FontRole::CairoBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    ctx.draw_pill(HitId::DownloadOpenFolder, x + 14.0, y + 11.0, 62.0, 24.0, "فتح", false, false, 11.0, None);
    ctx.draw_pill(HitId::DownloadPickFolder, x + 82.0, y + 11.0, 102.0, 24.0, "تغيير المكان...", false, false, 10.5, None);
    ctx.draw_search_input(HitId::FocusInput(TextFocus::DlSurahSearch), x + 14.0, y + 44.0, pw - 28.0, 30.0, &state.dl_surah_query, "ابحث عن سورة للتحميل...", state.text_focus == TextFocus::DlSurahSearch);

    let rec_id = state.current_reciter().id.clone();
    let q = normalize_arabic(&state.dl_surah_query);
    let list: Vec<_> = state
        .quran
        .surahs
        .iter()
        .filter(|s| {
            q.is_empty()
                || normalize_arabic(&s.name).contains(&q)
                || s.n.to_string() == q
                || to_arabic_digits(&s.n.to_string()) == q
        })
        .cloned()
        .collect();
    let list_y = y + 82.0;
    let list_h = (ph - 92.0).max(60.0);
    let content_h = 8.0 + list.len() as f32 * 38.0;
    state.dl_max_scroll = (content_h - list_h).max(0.0);
    state.dl_scroll_y = state.dl_scroll_y.clamp(0.0, state.dl_max_scroll);

    let row_x = x + 20.0;
    let row_w = (pw - 34.0).max(180.0);
    ctx.gpu.push_clip(x + 18.0, list_y, (pw - 26.0).max(180.0), list_h);
    let mut cy = list_y + 4.0 - state.dl_scroll_y;
    for s in list {
        if cy + 34.0 >= list_y && cy <= list_y + list_h {
            let cached = state.cached_surahs.contains(&s.n);
            let k = crate::audio::downloads::DownloadManager::key(&rec_id, s.n);
            let dl_prog = state.downloads.states.get(&k);
            ctx.gpu.fill_rounded(row_x, cy, row_w, 32.0, 11.0, ctx.theme.pill_fill);
            ctx.gpu.draw_text(&format!("{} • {}", to_arabic_digits(&s.n.to_string()), clean_surah_title(&s.name)), row_x + 120.0, cy, (row_w - 132.0).max(80.0), 32.0, FontRole::CairoSemiBold, 12.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            if cached {
                ctx.draw_pill(HitId::DownloadDelete(s.n), row_x + 6.0, cy + 4.0, 62.0, 24.0, "حذف ✓", true, false, 10.5, None);
            } else if let Some(p) = dl_prog {
                if p.status == "downloading" {
                    let pct = format!("{}٪", to_arabic_digits(&((p.progress * 100.0).round() as u16).to_string()));
                    ctx.draw_pill(HitId::DownloadPause(s.n), row_x + 42.0, cy + 4.0, 56.0, 24.0, &pct, true, false, 10.5, Some("إيقاف مؤقت"));
                    ctx.draw_pill(HitId::DownloadCancel(s.n), row_x + 6.0, cy + 4.0, 32.0, 24.0, "✕", false, false, 10.5, Some("إلغاء"));
                } else {
                    ctx.draw_pill(HitId::DownloadStart(s.n), row_x + 6.0, cy + 4.0, 74.0, 24.0, "استئناف", false, true, 10.5, None);
                }
            } else {
                ctx.draw_pill(HitId::DownloadStart(s.n), row_x + 6.0, cy + 4.0, 64.0, 24.0, "تحميل", false, false, 10.5, None);
            }
        }
        cy += 38.0;
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(ScrollArea::Downloads, x + 7.0, list_y + 4.0, list_h - 8.0, state.dl_scroll_y, state.dl_max_scroll);
}

fn draw_zen_overlay(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let cur_rec = state.current_reciter();
    let cur_surah = state.quran.surah_by_number(state.persisted.last_surah);
    let eff_sync = state.active_sync.or_else(|| {
        state.sync_engine.evaluate(
            cur_surah.n,
            state.position_secs,
            state.persisted.sync_offset_ms,
        )
    });

    let zen_title = clean_surah_title(&cur_surah.name);
    let (meta, ayah_clean, display_num) = if let Some(sync) = eff_sync {
        if sync.ayah_num == 0 {
            (
                format!("{} • الاستعاذة والبسملة", zen_title),
                "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string(),
                None,
            )
        } else if let Some(ay) = cur_surah.ayahs.iter().find(|a| a.n == sync.ayah_num) {
            (
                format!(
                    "{} • آية {} — {}",
                    zen_title,
                    to_arabic_digits(&ay.n.to_string()),
                    cur_rec.name
                ),
                QuranDataset::format_ayah_text(cur_surah.n, ay),
                Some(ay.n),
            )
        } else {
            (
                format!("{} — {}", zen_title, cur_rec.name),
                "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string(),
                None,
            )
        }
    } else if let Some(first_ay) = cur_surah.ayahs.first() {
        (
            format!(
                "{} • آية {} — {}",
                zen_title,
                to_arabic_digits(&first_ay.n.to_string()),
                cur_rec.name
            ),
            QuranDataset::format_ayah_text(cur_surah.n, first_ay),
            Some(first_ay.n),
        )
    } else {
        (
            format!("{} — {}", zen_title, cur_rec.name),
            "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".to_string(),
            None,
        )
    };

    let ayah_full = if let Some(n) = display_num {
        format!("{}  ﴿{}﴾", ayah_clean, to_arabic_digits(&n.to_string()))
    } else {
        ayah_clean.clone()
    };

    // Original Zen Fullscreen aesthetic: ONLY one pure translucent Liquid Glass rectangle
    // that dynamically resizes & gently floats with each Ayah over the full-bleed background.
    let char_len = ayah_clean.chars().count();
    let (max_w, base_font, pad_x, pad_y) = if char_len <= 56 {
        ((w * 0.50).clamp(320.0, 520.0), 34.0, 34.0, 22.0)
    } else if char_len <= 140 {
        ((w * 0.60).clamp(380.0, 640.0), 28.0, 30.0, 20.0)
    } else {
        ((w * 0.72).clamp(440.0, 840.0), 22.0, 26.0, 18.0)
    };
    let mut font_sz = (base_font * state.persisted.font_scale as f32).clamp(16.0, 44.0);
    let measure_w = (max_w - pad_x * 2.0).max(200.0);

    let meta_w = ctx
        .gpu
        .typo
        .create_layout(
            &meta,
            FontRole::CairoSemiBold,
            12.0,
            HAlign::Center,
            VAlign::Center,
            false,
            true,
            measure_w,
            24.0,
        )
        .as_ref()
        .map(|l| TypographyEngine::measure_layout(l).0)
        .unwrap_or(180.0);

    let max_measure_h = (h * 0.74).max(200.0);
    let fit_budget_h = (h * 0.64).max(160.0);
    let mut measured_w = 320.0f32;
    let mut measured_h = 64.0f32;
    for _ in 0..8 {
        if let Some(l) = ctx.gpu.typo.create_layout(
            &ayah_full,
            FontRole::AmiriQuran,
            font_sz,
            HAlign::Center,
            VAlign::Top,
            true,
            true,
            measure_w,
            max_measure_h,
        ) {
            let (mw, mh) = TypographyEngine::measure_layout(&l);
            measured_w = mw;
            measured_h = mh;
        }
        if measured_h <= fit_budget_h || font_sz <= 14.0 {
            break;
        }
        font_sz = (font_sz * 0.88).max(14.0);
    }

    let target_w = (measured_w.max(meta_w) + pad_x * 2.0).clamp(280.0, max_w);
    let target_h = (measured_h + 24.0 + pad_y * 2.0 + 10.0).clamp(112.0, (h * 0.78).max(200.0));

    if ctx.pass_lenses_only {
        if state.zen_card_w <= 1.0 || state.zen_card_h <= 1.0 {
            state.zen_card_w = target_w;
            state.zen_card_h = target_h;
        } else {
            let dw = target_w - state.zen_card_w;
            let dh = target_h - state.zen_card_h;
            state.zen_card_w = if dw.abs() < 0.35 { target_w } else { state.zen_card_w + dw * 0.12 };
            state.zen_card_h = if dh.abs() < 0.35 { target_h } else { state.zen_card_h + dh * 0.12 };
        }
    }

    let cw = state.zen_card_w.max(280.0);
    let ch = state.zen_card_h.max(112.0).min((h - 48.0).max(112.0));
    let (float_x, float_y) = if ctx.low_ram_mode {
        (0.0, 0.0)
    } else {
        (
            (ctx.time_sec * 0.35).sin() * 3.0,
            (ctx.time_sec * 0.52).cos() * 4.5,
        )
    };
    let cx = (w - cw) * 0.5 + float_x;
    let cy = ((h - ch) * 0.5 + float_y).clamp(24.0, (h - ch - 24.0).max(24.0));
    let radius = (ch * 0.24).clamp(24.0, 34.0);

    // Subtle breathing halo behind the Zen glass card when enabled
    if state.persisted.breathing_focus_enabled && !ctx.pass_lenses_only {
        let pulse = 0.5 + 0.5 * (ctx.time_sec * 0.85).sin();
        let pad = 14.0 + pulse * 14.0;
        ctx.gpu.stroke_rounded(
            cx - pad * 0.5,
            cy - pad * 0.5,
            cw + pad,
            ch + pad,
            radius + pad * 0.35,
            1.4,
            [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.12 + pulse * 0.14],
        );
    }

    // Pure translucent thick Tahoe 26 Liquid Glass slab (no dark slab, no outer halo ring, no bottom dock)
    ctx.draw_panel_surface(cx, cy, cw, ch, radius, 30.0, 0.10, 1.0, [-1e4, -1e4, 1e4, 1e4]);

    if !ctx.pass_lenses_only {
        let meta_y = cy + pad_y;
        ctx.gpu.draw_text(
            &meta,
            cx + pad_x,
            meta_y + 1.0,
            cw - pad_x * 2.0,
            20.0,
            FontRole::CairoSemiBold,
            12.0,
            [0.0, 0.0, 0.0, 0.48],
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );
        ctx.gpu.draw_text(
            &meta,
            cx + pad_x,
            meta_y,
            cw - pad_x * 2.0,
            20.0,
            FontRole::CairoSemiBold,
            12.0,
            [1.0, 1.0, 1.0, 0.78],
            HAlign::Center,
            VAlign::Center,
            false,
            true,
        );

        let draw_text_w = measure_w;
        let text_x = cx + (cw - draw_text_w) * 0.5;
        let text_area_top = meta_y + 26.0;
        let text_area_h = (ch - pad_y * 2.0 - 26.0).max(60.0);
        let draw_layout = ctx.gpu.typo.create_layout(
            &ayah_full,
            FontRole::AmiriQuran,
            font_sz,
            HAlign::Center,
            VAlign::Top,
            true,
            true,
            draw_text_w,
            text_area_h,
        );
        let final_h = draw_layout
            .as_ref()
            .map(|l| TypographyEngine::measure_layout(l).1)
            .unwrap_or(measured_h);
        let text_y = text_area_top + ((text_area_h - final_h) * 0.5).max(0.0);

        ctx.gpu.push_clip(cx + 8.0, cy + 8.0, cw - 16.0, ch - 16.0);
        if let Some(layout) = &draw_layout {
            if let Some(w_idx) = eff_sync.and_then(|s| s.word_index) {
                if let Some((pos_u16, len_u16)) = word_u16_range(&ayah_clean, w_idx) {
                    for wb in TypographyEngine::hit_test_range(layout, pos_u16, len_u16) {
                        ctx.gpu.fill_rounded(
                            text_x + wb.left - 4.0,
                            text_y + wb.top - 2.0,
                            wb.width + 8.0,
                            wb.height + 4.0,
                            8.0,
                            [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.30],
                        );
                        ctx.gpu.fill_rounded(
                            text_x + wb.left - 1.0,
                            text_y + wb.top + wb.height - 2.0,
                            wb.width + 2.0,
                            2.2,
                            1.1,
                            [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.88],
                        );
                    }
                }
            }
            if let Some(shadow_b) = ctx.gpu.brush([0.0, 0.0, 0.0, 0.52]) {
                unsafe {
                    ctx.gpu.d2d_rt.DrawTextLayout(
                        windows_numerics::Vector2 { X: text_x, Y: text_y + 1.5 },
                        layout,
                        &shadow_b,
                        windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT
                            | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                    );
                }
            }
            if let Some(brush) = ctx.gpu.brush(ctx.theme.text_primary) {
                unsafe {
                    ctx.gpu.d2d_rt.DrawTextLayout(
                        windows_numerics::Vector2 { X: text_x, Y: text_y },
                        layout,
                        &brush,
                        windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT
                            | windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NO_SNAP,
                    );
                }
            }
        }
        ctx.gpu.pop_clip();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reciter_styles_popover_never_collides_with_dock() {
        let scenarios: &[(f32, f32, &[f32])] = &[
            (880.0, 600.0, &[120.0]),
            (880.0, 600.0, &[112.0, 128.0, 124.0, 118.0, 146.0, 168.0]),
            (880.0, 600.0, &[110.0, 122.0, 130.0, 118.0, 140.0, 152.0, 116.0, 134.0, 144.0, 126.0, 150.0, 120.0]),
            (1440.0, 900.0, &[120.0]),
            (1440.0, 900.0, &[112.0, 128.0, 124.0, 118.0, 146.0, 168.0]),
            (1440.0, 900.0, &[110.0, 122.0, 130.0, 118.0, 140.0, 152.0, 116.0, 134.0, 144.0, 126.0, 150.0, 120.0]),
        ];
        for &(win_w, win_h, widths) in scenarios {
            let dock_w = (win_w - 104.0).clamp(760.0, 1020.0);
            let dock_x = (win_w - dock_w) * 0.5;
            let dock_y = win_h - 84.0 - 14.0;
            let lay = compute_reciter_styles_layout(widths, dock_x, dock_w, dock_y, win_w);
            assert!(lay.y >= 58.0, "y={} clipped top at {}x{}", lay.y, win_w, win_h);
            assert!(lay.y + lay.ph <= dock_y - 12.0, "bottom {} collided dock {} at {}x{}", lay.y + lay.ph, dock_y, win_w, win_h);
            assert!(lay.x >= 14.0 && lay.x + lay.pw <= win_w - 14.0, "x bounds invalid at {}x{}", win_w, win_h);
            assert_eq!(lay.pills.len(), widths.len());
            if lay.content_h <= lay.inner_h {
                for &(_, ry, _) in &lay.pills {
                    assert!(ry + 28.0 <= lay.inner_h + 0.5, "pill overflowed popover height");
                }
            }
        }
    }
}
