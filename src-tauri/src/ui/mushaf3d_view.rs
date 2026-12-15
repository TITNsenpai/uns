use crate::data::quran::{clean_surah_title, QuranDataset, Surah};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::state_ui::{ActiveModal, AppUiState, DockPopover, HitId};
use crate::ui::widgets::DrawCtx;

pub struct MushafPageItem<'a> {
    pub surah: &'a Surah,
    pub is_surah_start: bool,
    pub ayah_num: u16,
    pub text: String,
    pub juz: u16,
}

pub fn collect_mushaf_page_items<'a>(quran: &'a QuranDataset, page: u16) -> Vec<MushafPageItem<'a>> {
    let target = page.clamp(1, 604);
    let mut items = Vec::new();
    for s in &quran.surahs {
        for ay in &s.ayahs {
            let p = ay.p.clamp(1, 604);
            if p == target {
                items.push(MushafPageItem {
                    surah: s,
                    is_surah_start: ay.n == 1,
                    ayah_num: ay.n,
                    text: QuranDataset::format_ayah_text(s.n, ay),
                    juz: ay.j.clamp(1, 30),
                });
            }
        }
    }
    items
}

pub fn first_page_for_surah(quran: &QuranDataset, surah_n: u16) -> u16 {
    quran
        .surah_by_number(surah_n.clamp(1, 114))
        .ayahs
        .first()
        .map(|a| a.p.clamp(1, 604))
        .unwrap_or(1)
}

pub fn first_page_for_juz(quran: &QuranDataset, juz_n: u16) -> u16 {
    let target = juz_n.clamp(1, 30);
    for s in &quran.surahs {
        for a in &s.ayahs {
            if a.j == target {
                return a.p.clamp(1, 604);
            }
        }
    }
    1
}

pub fn page_juz_and_surah(quran: &QuranDataset, page: u16) -> (u16, u16, String) {
    let items = collect_mushaf_page_items(quran, page);
    if let Some(first) = items.first() {
        (first.juz, first.surah.n, clean_surah_title(&first.surah.name))
    } else {
        (1, 1, "سورة الفاتحة".into())
    }
}

pub fn draw_mushaf3d_view(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let page = state.mushaf3d_page.clamp(1, 604);
    state.mushaf3d_page = page;
    let (juz_n, _surah_n, surah_title) = page_juz_and_surah(&state.quran, page);

    // Top control strip above the 3D Mushaf (single row, 40px height, 8px gaps)
    let bar_w = if w < 680.0 {
        (w - 32.0).clamp(440.0, 920.0)
    } else {
        (w - 168.0).clamp(560.0, 920.0)
    };
    let bar_x = (w - bar_w) * 0.5;
    let bar_y = 68.0;
    let bar_h = 40.0;
    ctx.draw_panel_surface(bar_x, bar_y, bar_w, bar_h, 20.0, 16.0, 0.16, 1.0, [-1e4, -1e4, 1e4, 1e4]);

    let (paper_bg, paper_inner, ink_col, gold_trim, leather_col, light_lbl) = match state.mushaf3d_light_mode {
        1 => (
            [0.14, 0.12, 0.10, 0.98],
            [0.17, 0.145, 0.115, 0.98],
            [0.95, 0.89, 0.76, 1.0],
            [0.86, 0.71, 0.36, 0.75],
            [0.11, 0.06, 0.04, 0.98],
            "مصباح ليلي",
        ),
        2 => (
            [0.91, 0.84, 0.69, 0.98],
            [0.95, 0.89, 0.75, 0.98],
            [0.19, 0.12, 0.06, 1.0],
            [0.72, 0.53, 0.21, 0.85],
            [0.24, 0.11, 0.06, 0.98],
            "عتيق مذهّب",
        ),
        _ => (
            [0.96, 0.93, 0.84, 0.98],
            [0.985, 0.96, 0.89, 0.98],
            [0.15, 0.11, 0.07, 1.0],
            [0.76, 0.58, 0.22, 0.85],
            [0.22, 0.10, 0.05, 0.98],
            "ورق نهاري",
        ),
    };

    if !ctx.pass_lenses_only {
        // Right side: Navigation steppers for Page & Surah (8px gap rhythm)
        let py_btn = bar_y + 6.0;
        let rx_end = bar_x + bar_w - 10.0;
        ctx.draw_pill(HitId::Mushaf3dPrevPage, rx_end - 68.0, py_btn, 68.0, 28.0, "السابقة ›", false, false, 10.5, Some("الصفحة السابقة"));
        ctx.draw_pill(HitId::Mushaf3dStepSurah(-1), rx_end - 68.0 - 8.0 - 40.0, py_btn, 40.0, 28.0, "سورة-", false, false, 9.8, None);
        ctx.draw_pill(HitId::Mushaf3dStepSurah(1), rx_end - 68.0 - 8.0 - 40.0 - 8.0 - 40.0, py_btn, 40.0, 28.0, "سورة+", false, false, 9.8, None);

        // Left side: Next Page, Juz steppers & Lighting mode (8px gap rhythm)
        let mut lx_btn = bar_x + 10.0;
        ctx.draw_pill(HitId::Mushaf3dNextPage, lx_btn, py_btn, 68.0, 28.0, "‹ التالية", false, false, 10.5, Some("الصفحة التالية"));
        lx_btn += 68.0 + 8.0;
        ctx.draw_pill(HitId::Mushaf3dStepJuz(-1), lx_btn, py_btn, 38.0, 28.0, "جزء-", false, false, 9.8, None);
        lx_btn += 38.0 + 8.0;
        ctx.draw_pill(HitId::Mushaf3dStepJuz(1), lx_btn, py_btn, 38.0, 28.0, "جزء+", false, false, 9.8, None);
        lx_btn += 38.0 + 8.0;
        ctx.draw_pill(HitId::Mushaf3dCycleLight, lx_btn, py_btn, 78.0, 28.0, light_lbl, false, true, 10.0, Some("إضاءة المصحف"));
        lx_btn += 78.0 + 8.0;

        let mid_right = rx_end - 172.0;
        let mid_w = (mid_right - lx_btn).max(0.0);
        if mid_w >= 64.0 {
            let title_str = format!(
                "{} • الجزء {} • ص {} / ٦٠٤",
                surah_title,
                to_arabic_digits(&juz_n.to_string()),
                to_arabic_digits(&page.to_string())
            );
            ctx.gpu.draw_text(&title_str, lx_btn, bar_y, mid_w, bar_h, FontRole::CairoBold, 11.5, ctx.theme.text_primary, HAlign::Center, VAlign::Center, false, true);
        }
    }

    // 3D Antique Leather Book Container (>= 16px clearance above subtitle strip / dock)
    let subtitle_visible = state.persisted.show_subtitle_ayah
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
                .is_some());
    let top_y = bar_y + bar_h + 14.0;
    let bot_limit = if subtitle_visible { h - 160.0 } else { h - 114.0 };
    let book_h = (bot_limit - top_y).clamp(240.0, 560.0);
    let book_w = if w < 680.0 {
        (w - 32.0).clamp(440.0, 940.0)
    } else {
        (w - 168.0).clamp(560.0, 940.0)
    };
    let book_x = (w - book_w) * 0.5;
    let book_y = top_y + ((bot_limit - top_y - book_h) * 0.45).max(0.0);

    if ctx.pass_lenses_only {
        return;
    }

    // 1. Soft Ambient Shadow beneath Leather Binding
    ctx.gpu.fill_rounded(book_x + 6.0, book_y + 10.0, book_w, book_h, 20.0, [0.0, 0.0, 0.0, 0.46]);

    // 2. Vintage Leather Hardcover Frame + Stitched Gold Filigree
    ctx.gpu.fill_rounded(book_x, book_y, book_w, book_h, 16.0, leather_col);
    ctx.gpu.stroke_rounded(book_x + 4.0, book_y + 4.0, book_w - 8.0, book_h - 8.0, 13.0, 1.4, [gold_trim[0], gold_trim[1], gold_trim[2], 0.52]);

    // 3. Stacked Paper Block Depth (Right side = pages read, Left side = remaining pages)
    let ratio = page as f32 / 604.0;
    let right_stack = (4.0 + ratio * 10.0).round();
    let left_stack = (4.0 + (1.0 - ratio) * 10.0).round();
    let p_y = book_y + 12.0;
    let p_h = book_h - 24.0;
    let total_spread_w = book_w - 28.0 - right_stack - left_stack;
    let spread_x = book_x + 14.0 + left_stack;

    for i in 1..=(left_stack as i32 / 2).max(1) {
        let off = i as f32 * 2.0;
        ctx.gpu.fill_rounded(spread_x - off, p_y + off * 0.25, 10.0, p_h - off * 0.5, 4.0, [0.80, 0.74, 0.62, 0.92]);
    }
    for i in 1..=(right_stack as i32 / 2).max(1) {
        let off = i as f32 * 2.0;
        ctx.gpu.fill_rounded(spread_x + total_spread_w - 10.0 + off, p_y + off * 0.25, 10.0, p_h - off * 0.5, 4.0, [0.80, 0.74, 0.62, 0.92]);
    }

    // 4. Two Open Parchment Leaves (RTL: Right Leaf = odd page `p_right`, Left Leaf = even page `p_left`)
    let odd_base = if page % 2 == 1 { page } else { page.saturating_sub(1).max(1) };
    let p_right = odd_base;
    let p_left = (odd_base + 1).min(604);
    let half_w = total_spread_w * 0.5;
    let rx = spread_x + half_w;
    let lx = spread_x;

    // Right Leaf Base
    ctx.gpu.fill_rounded(rx, p_y, half_w, p_h, 8.0, paper_bg);
    ctx.gpu.fill_rounded(rx + 6.0, p_y + 6.0, half_w - 12.0, p_h - 12.0, 6.0, paper_inner);

    // Left Leaf Base
    ctx.gpu.fill_rounded(lx, p_y, half_w, p_h, 8.0, paper_bg);
    ctx.gpu.fill_rounded(lx + 6.0, p_y + 6.0, half_w - 12.0, p_h - 12.0, 6.0, paper_inner);

    // Spine Crease & Page Curve Shading
    let spine_x = spread_x + half_w;
    ctx.gpu.fill_rounded(spine_x - 16.0, p_y + 2.0, 16.0, p_h - 4.0, 2.0, [0.0, 0.0, 0.0, 0.14]);
    ctx.gpu.fill_rounded(spine_x, p_y + 2.0, 16.0, p_h - 4.0, 2.0, [0.0, 0.0, 0.0, 0.18]);
    ctx.gpu.draw_line(spine_x, p_y + 4.0, spine_x, p_y + p_h - 4.0, 1.5, [0.0, 0.0, 0.0, 0.35]);

    // Draw Page Text on both leaves
    draw_mushaf_leaf(ctx, state, p_right, rx, p_y, half_w, p_h, ink_col, gold_trim, true);
    draw_mushaf_leaf(ctx, state, p_left, lx, p_y, half_w, p_h, ink_col, gold_trim, false);

    // 5. Animated 3D Turning Page Leaf Effect when flipping!
    let flip = state.mushaf3d_flip.value.clamp(0.0, 1.0);
    if flip > 0.02 {
        let leaf_t = if state.mushaf3d_flip_dir >= 0 { 1.0 - flip } else { flip };
        let cos_a = (leaf_t * std::f32::consts::PI).cos();
        let leaf_w = (half_w * cos_a.abs()).max(14.0);
        let leaf_x = if cos_a >= 0.0 { spine_x } else { spine_x - leaf_w };
        let shade = 0.22 * (1.0 - cos_a.abs());
        ctx.gpu.fill_rounded(leaf_x, p_y + 2.0, leaf_w, p_h - 4.0, 6.0, paper_inner);
        ctx.gpu.fill_rounded(leaf_x, p_y + 2.0, leaf_w, p_h - 4.0, 6.0, [0.0, 0.0, 0.0, shade]);
        ctx.gpu.stroke_rounded(leaf_x, p_y + 2.0, leaf_w, p_h - 4.0, 6.0, 1.0, gold_trim);
    }

    // 6. Clickable edge curl zones (Right edge -> Prev Page, Left edge -> Next Page)
    ctx.add_hit(HitId::Mushaf3dPrevPage, rx + half_w * 0.45, p_y, half_w * 0.55, p_h, Some("تقليب للصفحة السابقة"), true);
    ctx.add_hit(HitId::Mushaf3dNextPage, lx, p_y, half_w * 0.55, p_h, Some("تقليب للصفحة التالية"), true);
}

fn draw_mushaf_leaf(
    ctx: &mut DrawCtx<'_>,
    state: &AppUiState,
    page: u16,
    lx: f32,
    ly: f32,
    lw: f32,
    lh: f32,
    ink: [f32; 4],
    gold: [f32; 4],
    is_right_leaf: bool,
) {
    let margin = 18.0;
    let fx = lx + margin;
    let fy = ly + margin;
    let fw = lw - margin * 2.0;
    let fh = lh - margin * 2.0;

    // Traditional Double Islamic Gold Marginal Frame
    ctx.gpu.stroke_rounded(fx, fy, fw, fh, 6.0, 1.3, gold);
    ctx.gpu.stroke_rounded(fx + 4.0, fy + 4.0, fw - 8.0, fh - 8.0, 4.0, 0.65, [gold[0], gold[1], gold[2], 0.55]);

    let items = collect_mushaf_page_items(&state.quran, page);
    let hdr_surah = items.first().map(|i| clean_surah_title(&i.surah.name)).unwrap_or_default();
    let hdr_juz = items.first().map(|i| i.juz).unwrap_or(1);

    // Top Leaf Header Ribbon
    let header_left = if is_right_leaf {
        format!("الجزء {}", to_arabic_digits(&hdr_juz.to_string()))
    } else {
        hdr_surah.clone()
    };
    let header_right = if is_right_leaf {
        hdr_surah
    } else {
        format!("الجزء {}", to_arabic_digits(&hdr_juz.to_string()))
    };
    ctx.gpu.draw_text(&header_left, fx + 10.0, fy + 6.0, fw * 0.45, 22.0, FontRole::CairoSemiBold, 10.5, gold, HAlign::Left, VAlign::Center, false, true);
    ctx.gpu.draw_text(&header_right, fx + fw * 0.45, fy + 6.0, fw * 0.55 - 10.0, 22.0, FontRole::CairoSemiBold, 10.5, gold, HAlign::Right, VAlign::Center, false, true);
    ctx.gpu.draw_line(fx + 10.0, fy + 28.0, fx + fw - 10.0, fy + 28.0, 0.8, [gold[0], gold[1], gold[2], 0.45]);

    // Build flowing Mushaf page text (classic mushaf script density fitted smoothly)
    let mut body = String::new();
    let mut active_banner: Option<String> = None;
    for item in &items {
        if item.is_surah_start && active_banner.is_none() {
            active_banner = Some(item.surah.name.clone());
        } else if item.is_surah_start {
            body.push_str(&format!("\n﴿ {} ﴾\n", item.surah.name));
        }
        body.push_str(&item.text);
        body.push_str(&format!(" ﴿{}﴾ ", to_arabic_digits(&item.ayah_num.to_string())));
    }

    let mut ty = fy + 32.0;
    let compact_leaf = lh < 360.0;
    if let Some(banner) = active_banner {
        let bw = fw - 24.0;
        let bx = fx + 12.0;
        let bh = if compact_leaf { 22.0 } else { 28.0 };
        ctx.gpu.fill_rounded(bx, ty, bw, bh, 7.0, [gold[0], gold[1], gold[2], 0.16]);
        ctx.gpu.stroke_rounded(bx, ty, bw, bh, 7.0, 1.0, gold);
        ctx.gpu.draw_text(&banner, bx + 8.0, ty, bw - 16.0, bh, FontRole::AmiriQuran, if compact_leaf { 13.0 } else { 15.0 }, ink, HAlign::Center, VAlign::Center, false, true);
        ty += bh + if compact_leaf { 4.0 } else { 6.0 };
    }

    let text_h = (fy + fh - 28.0 - ty).max(60.0);
    let text_w = (fw - 24.0).max(120.0);
    let char_count = body.chars().count();
    let base_fs = if char_count > 680 {
        13.2
    } else if char_count > 440 {
        15.0
    } else if char_count > 220 {
        17.5
    } else {
        21.0
    };
    let height_scale = (lh / 475.0).clamp(0.66, 1.0);
    let mut font_sz = (base_fs * height_scale * (state.persisted.font_scale as f32).clamp(0.85, 1.25)).clamp(8.5, 24.0);
    let mut fitted_layout = None;
    for _ in 0..8 {
        if let Some(layout) = ctx.gpu.typo.create_layout(
            &body,
            FontRole::AmiriQuran,
            font_sz,
            HAlign::Center,
            VAlign::Top,
            true,
            true,
            text_w,
            2000.0,
        ) {
            let (_, mh) = TypographyEngine::measure_layout(&layout);
            fitted_layout = Some(layout);
            if mh <= text_h - 4.0 || font_sz <= 8.0 {
                break;
            }
        }
        font_sz = (font_sz * 0.91).max(8.0);
    }

    // Subtle crimson/gold bookmark ribbon if any ayah on this page is bookmarked
    let has_bookmark = items.iter().any(|it| {
        let key = format!("{}:{}", it.surah.n, it.ayah_num);
        state.persisted.bookmarks.contains(&key)
    });
    if has_bookmark {
        let rx_rib = if is_right_leaf { fx + fw - 26.0 } else { fx + 14.0 };
        ctx.gpu.fill_rounded(rx_rib, ly - 2.0, 12.0, 32.0, 3.0, [0.78, 0.22, 0.24, 0.92]);
        ctx.gpu.stroke_rounded(rx_rib, ly - 2.0, 12.0, 32.0, 3.0, 0.8, gold);
    }

    ctx.gpu.push_clip(fx + 8.0, ty, fw - 16.0, text_h);
    if let Some(layout) = fitted_layout {
        if let Some(brush) = ctx.gpu.brush(ink) {
            unsafe {
                ctx.gpu.d2d_rt.DrawTextLayout(
                    windows_numerics::Vector2 { X: fx + 12.0, Y: ty },
                    &layout,
                    &brush,
                    windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                );
            }
        }
    } else {
        ctx.gpu.draw_text(&body, fx + 12.0, ty, text_w, text_h, FontRole::AmiriQuran, font_sz, ink, HAlign::Center, VAlign::Top, true, true);
    }
    ctx.gpu.pop_clip();

    // Active indicator subtle bottom page badge
    let active_on_leaf = state.persisted.last_surah == items.first().map(|i| i.surah.n).unwrap_or(0)
        && state.active_sync.is_some_and(|s| items.iter().any(|i| i.ayah_num == s.ayah_num));
    let p_col = if active_on_leaf { ctx.theme.accent } else { ink };
    ctx.gpu.draw_text(&to_arabic_digits(&page.to_string()), fx, fy + fh - 24.0, fw, 20.0, FontRole::CairoBold, 11.0, p_col, HAlign::Center, VAlign::Center, false, true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::resolve_assets_root;

    #[test]
    fn test_mushaf3d_604_pages_and_30_juz() {
        let quran = QuranDataset::load(&resolve_assets_root()).expect("load quran");
        let p1 = collect_mushaf_page_items(&quran, 1);
        assert!(!p1.is_empty(), "Page 1 must contain Al-Fatiha");
        assert_eq!(p1[0].surah.n, 1);
        let p604 = collect_mushaf_page_items(&quran, 604);
        assert!(!p604.is_empty(), "Page 604 must contain Al-Nas");
        assert_eq!(first_page_for_surah(&quran, 18), 293);
        assert!(first_page_for_juz(&quran, 30) >= 580);
    }
}
