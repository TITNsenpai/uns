use crate::data::quran::{clean_surah_title, format_revelation_type, tokenize_ayah_words, QuranDataset};
use crate::data::to_arabic_digits;
use crate::gpu::typography::{FontRole, HAlign, HitBoxRect, TypographyEngine, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{ActiveModal, AppUiState, DockPopover, HitId, TextFocus};
use crate::ui::sync_kind_badge;
use crate::ui::widgets::{word_u16_range, DrawCtx};

pub struct CachedAyahSpan {
    pub ayah_num: u16,
    pub boxes: Vec<HitBoxRect>,
    pub word_ranges: Vec<(u16, u32, u32)>,
    pub text_clean: String,
    pub card_h: f32,
}

pub struct CachedReaderChunk {
    pub layout: Option<windows::Win32::Graphics::DirectWrite::IDWriteTextLayout>,
    pub height: f32,
    pub spans: Vec<CachedAyahSpan>,
}

pub struct ReaderLayoutCache {
    pub key: (u16, u32, u32, bool),
    pub chunks: Vec<CachedReaderChunk>,
}

fn ensure_reader_cache<'a>(
    ctx: &mut DrawCtx<'_>,
    state: &'a mut AppUiState,
    surah_n: u16,
    font_sz: f32,
    body_w: f32,
    verse_by_verse: bool,
) -> &'a ReaderLayoutCache {
    let key = (
        surah_n,
        (font_sz * 20.0).round() as u32,
        body_w.round() as u32,
        verse_by_verse,
    );
    let valid = state.reader_cache.as_ref().is_some_and(|c| c.key == key);
    if !valid {
        let surah = state.quran.surah_by_number(surah_n).clone();
        let mut chunks = Vec::new();
        if verse_by_verse {
            let card_w = (body_w - 40.0).max(320.0);
            for ayah in &surah.ayahs {
                let txt = QuranDataset::format_ayah_text(surah.n, ayah);
                let line_str = format!("{}  ﴿{}﴾", txt, to_arabic_digits(&ayah.n.to_string()));
                let layout = ctx.gpu.typo.create_layout(
                    &line_str,
                    FontRole::AmiriQuran,
                    font_sz,
                    HAlign::Right,
                    VAlign::Top,
                    true,
                    true,
                    card_w - 36.0,
                    2000.0,
                );
                let th = layout.as_ref().map(|l| TypographyEngine::measure_layout(l).1).unwrap_or(44.0);
                let ch = (th + 24.0).max(52.0);
                chunks.push(CachedReaderChunk {
                    layout,
                    height: ch,
                    spans: vec![CachedAyahSpan {
                        ayah_num: ayah.n,
                        boxes: Vec::new(),
                        word_ranges: Vec::new(),
                        text_clean: txt,
                        card_h: ch,
                    }],
                });
            }
        } else {
            let para_w = (body_w - 48.0).clamp(340.0, 780.0);
            for chunk in surah.ayahs.chunks(18) {
                let mut combined = String::new();
                struct RawSpan {
                    ayah_num: u16,
                    u16_start: u32,
                    u16_len: u32,
                    word_ranges: Vec<(u16, u32, u32)>,
                }
                let mut raw_spans = Vec::with_capacity(chunk.len());
                for ay in chunk {
                    let clean = QuranDataset::format_ayah_text(surah.n, ay);
                    let start_u16 = combined.encode_utf16().count() as u32;
                    let mut word_ranges = Vec::new();
                    for tok in tokenize_ayah_words(&clean) {
                        let w_start = combined.encode_utf16().count() as u32;
                        combined.push_str(&tok.text);
                        let w_len = (combined.encode_utf16().count() as u32) - w_start;
                        if let Some(wi) = tok.word_index {
                            word_ranges.push((wi, w_start, w_len));
                        }
                        combined.push(' ');
                    }
                    combined.push_str(&format!("﴿{}﴾  ", to_arabic_digits(&ay.n.to_string())));
                    let end_u16 = combined.encode_utf16().count() as u32;
                    raw_spans.push(RawSpan {
                        ayah_num: ay.n,
                        u16_start: start_u16,
                        u16_len: end_u16 - start_u16,
                        word_ranges,
                    });
                }
                let layout = ctx.gpu.typo.create_layout(
                    &combined,
                    FontRole::AmiriQuran,
                    font_sz,
                    HAlign::Center,
                    VAlign::Top,
                    true,
                    true,
                    para_w,
                    8000.0,
                );
                let mh = layout.as_ref().map(|l| TypographyEngine::measure_layout(l).1).unwrap_or(120.0);
                let mut spans = Vec::with_capacity(raw_spans.len());
                if let Some(l) = &layout {
                    for rs in raw_spans {
                        let boxes = TypographyEngine::hit_test_range(l, rs.u16_start, rs.u16_len);
                        spans.push(CachedAyahSpan {
                            ayah_num: rs.ayah_num,
                            boxes,
                            word_ranges: rs.word_ranges,
                            text_clean: String::new(),
                            card_h: 0.0,
                        });
                    }
                }
                chunks.push(CachedReaderChunk {
                    layout,
                    height: mh,
                    spans,
                });
            }
        }
        state.reader_cache = Some(ReaderLayoutCache { key, chunks });
    }
    state.reader_cache.as_ref().expect("reader_cache populated")
}

pub fn draw_reader_view(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let inline_tafsir = state.active_modal == ActiveModal::Tafsir && !state.sidebar_open && w >= 1060.0;
    let py = 68.0 + crate::ui::update_banner_offset(state);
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
    let bot_limit = if subtitle_visible { h - 160.0 } else { h - 114.0 };
    let ph = (bot_limit - py).clamp(300.0, 640.0);
    let (px, pw, tafsir_rect) = if inline_tafsir {
        let right_edge = w - 82.0;
        let total_w = (w - 120.0).clamp(920.0, 1240.0);
        let reader_w = (total_w * 0.67).round();
        let tf_w = (total_w - reader_w - 16.0).max(260.0);
        let tf_x = right_edge - total_w;
        (right_edge - reader_w, reader_w, Some((tf_x, py, tf_w, ph)))
    } else {
        let rw = if w < 680.0 {
            (w - 32.0).clamp(400.0, 840.0)
        } else {
            (w - 176.0).clamp(520.0, 840.0)
        };
        ((w - rw) * 0.5, rw, None)
    };
    let compact = w < 960.0 || pw < 680.0;

    ctx.draw_panel_surface(px, py, pw, ph, ctx.theme.corner_radius, 28.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);

    let surah = state.quran.surah_by_number(state.reader_active_surah).clone();
    let juz = surah.ayahs.first().map(|a| a.j).unwrap_or(1);
    let meta = format!(
        "{} • {} آيات • الجزء {}",
        format_revelation_type(&surah.rev_type),
        to_arabic_digits(&surah.ayahs.len().to_string()),
        to_arabic_digits(&juz.to_string())
    );
    let is_fav = state.persisted.favorites.contains(&surah.n);
    let sync_badge = if state.persisted.last_surah == surah.n {
        sync_kind_badge(state.sync_engine.kind)
    } else {
        None
    };

    if !ctx.pass_lenses_only {
        // Header row — cleanly separated right title/sync/meta vs left tools
        let hdr_h = if compact { 52.0 } else { 56.0 };
        let title_fs = if compact { 21.5 } else { 25.0 };
        ctx.gpu.draw_text(&surah.name, px + pw - 166.0, py + 10.0, 148.0, 34.0, FontRole::AmiriQuran, title_fs, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
        if let Some(s_lbl) = sync_badge {
            if pw >= 680.0 {
                let bx = px + pw - 282.0;
                ctx.gpu.fill_rounded(bx, py + 16.0, 108.0, 24.0, 12.0, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.22]);
                ctx.gpu.stroke_rounded(bx, py + 16.0, 108.0, 24.0, 12.0, 0.8, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.45]);
                ctx.gpu.draw_text(s_lbl, bx + 4.0, py + 16.0, 100.0, 24.0, FontRole::CairoSemiBold, 10.2, ctx.theme.accent, HAlign::Center, VAlign::Center, false, true);
                if pw >= 800.0 {
                    ctx.gpu.draw_text(&meta, px + pw - 462.0, py + 15.0, 172.0, 26.0, FontRole::CairoRegular, 11.2, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
                }
            }
        } else if pw >= 680.0 {
            ctx.gpu.draw_text(&meta, px + pw - 346.0, py + 15.0, 172.0, 26.0, FontRole::CairoRegular, 11.2, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
        }

        // Left Header Tools
        let fav_x = px + 16.0;
        let tool_y = py + (hdr_h - 28.0) * 0.5;
        let (ftx, fty, fsc, _) = ctx.eval_magnetic(&HitId::ReaderToggleFav, fav_x, tool_y - 1.0, 30.0, 30.0, 4.5, 0.16);
        let fav_anim = ctx.current_icon_anim(&HitId::ReaderToggleFav, is_fav);
        ctx.gpu.fill_circle(fav_x + 15.0 + ftx, tool_y + 14.0 + fty, 15.0 * fsc, if is_fav { [0.96, 0.35, 0.42, 0.28] } else { ctx.theme.pill_fill });
        ctx.gpu.stroke_circle(fav_x + 15.0 + ftx, tool_y + 14.0 + fty, 15.0 * fsc, 0.8, ctx.theme.border_subtle);
        draw_icon_animated(ctx.gpu, IconKind::Heart, fav_x + 15.0 + ftx * 1.2, tool_y + 14.0 + fty * 1.2, 14.5 * fsc, if is_fav { [0.98, 0.44, 0.50, 1.0] } else { ctx.theme.text_primary }, fav_anim);
        ctx.add_hit(HitId::ReaderToggleFav, fav_x, tool_y - 1.0, 30.0, 30.0, Some("إضافة للمفضلة"), true);

        ctx.draw_pill(HitId::ReaderFontDec, fav_x + 36.0, tool_y, 32.0, 28.0, "أ-", false, false, 12.0, Some("تصغير الخط"));
        ctx.draw_pill(HitId::ReaderFontInc, fav_x + 74.0, tool_y, 32.0, 28.0, "أ+", false, false, 12.0, Some("تكبير الخط"));
        let mode_lbl = if state.reader_verse_by_verse { "آية بآية" } else { "صفحة متصلة" };
        ctx.draw_pill(HitId::ReaderToggleMode, fav_x + 112.0, tool_y, 88.0, 28.0, mode_lbl, false, false, 11.2, Some("تبديل نمط القراءة"));
        ctx.draw_pill(HitId::ReaderAddToPlaylist, fav_x + 206.0, tool_y, 68.0, 28.0, "+ قائمة", false, false, 11.2, Some("إضافة السورة إلى قائمة"));

        ctx.gpu.draw_line(px + 18.0, py + hdr_h, px + pw - 18.0, py + hdr_h, 1.0, [1.0, 1.0, 1.0, 0.12]);

        // Scrollable Mushaf Canvas
        let body_x = px + 24.0;
        let body_y = py + hdr_h + 6.0;
        let body_w = pw - 48.0;
        let body_h = (ph - hdr_h - 24.0).max(120.0);
        state.reader_click_ayahs.clear();

        let base_fs = if compact { 25.0 } else { 27.5 };
        let font_sz = (base_fs * state.persisted.font_scale as f32).clamp(18.0, 44.0);
        let active_ayah = if state.persisted.last_surah == surah.n {
            state.active_sync.map(|s| s.ayah_num)
        } else {
            None
        };
        let active_word = if state.persisted.last_surah == surah.n {
            state.active_sync.and_then(|s| s.word_index)
        } else {
            None
        };

        // Ensure cached DirectWrite layouts exist (rebuilt ONLY on surah/font/width/mode changes!)
        let _ = ensure_reader_cache(ctx, state, surah.n, font_sz, body_w, state.reader_verse_by_verse);

        // Compute active & pending Khatma ayah doc offsets before rendering
        let mut active_doc_y: Option<f32> = None;
        let pending_target_ayah = state.pending_reader_scroll_ayah.take();
        let mut pending_doc_y: Option<f32> = None;
        let basmala_h = if surah.n != 1 && surah.n != 9 {
            if compact { 44.0 } else { 52.0 }
        } else {
            0.0
        };
        if let Some(cache) = &state.reader_cache {
            let mut doc_y = basmala_h;
            if state.reader_verse_by_verse {
                for ch_item in &cache.chunks {
                    if let Some(sp) = ch_item.spans.first() {
                        if active_ayah == Some(sp.ayah_num) {
                            active_doc_y = Some(doc_y);
                        }
                        if pending_target_ayah == Some(sp.ayah_num) {
                            pending_doc_y = Some(doc_y);
                        }
                    }
                    doc_y += ch_item.height + 10.0;
                }
            } else {
                for ch_item in &cache.chunks {
                    if let Some(ay_n) = active_ayah {
                        if let Some(sp) = ch_item.spans.iter().find(|s| s.ayah_num == ay_n) {
                            let top_off = sp.boxes.first().map(|b| b.top).unwrap_or(0.0);
                            active_doc_y = Some(doc_y + top_off);
                        }
                    }
                    if let Some(ay_n) = pending_target_ayah {
                        if let Some(sp) = ch_item.spans.iter().find(|s| s.ayah_num == ay_n) {
                            let top_off = sp.boxes.first().map(|b| b.top).unwrap_or(0.0);
                            pending_doc_y = Some(doc_y + top_off);
                        }
                    }
                    doc_y += ch_item.height + 12.0;
                }
            }
            // Compute exact total content height once from all chunks
            let exact_total = basmala_h
                + if state.reader_verse_by_verse {
                    cache.chunks.iter().map(|c| c.height + 10.0).sum::<f32>()
                } else {
                    cache.chunks.iter().map(|c| c.height + 12.0).sum::<f32>()
                }
                + 84.0;
            state.reader_max_scroll = (exact_total - body_h).max(0.0);
            if let Some(p_y) = pending_doc_y {
                state.reader_scroll_y = (p_y - 16.0).clamp(0.0, state.reader_max_scroll);
                if state.is_playing && state.persisted.last_surah == surah.n && active_ayah != pending_target_ayah {
                    state.reader_detached = true;
                }
            } else if state.is_playing && state.persisted.last_surah == surah.n && !state.reader_detached {
                if let Some(ay_y) = active_doc_y {
                    let target_scroll = (ay_y - body_h * 0.34).clamp(0.0, state.reader_max_scroll);
                    state.reader_scroll_y += (target_scroll - state.reader_scroll_y) * 0.14;
                }
            }
            state.reader_scroll_y = state.reader_scroll_y.clamp(0.0, state.reader_max_scroll);
        }

        ctx.gpu.push_clip(body_x - 8.0, body_y, body_w + 16.0, body_h);
        let mut cy = body_y + 12.0 - state.reader_scroll_y;

        if surah.n != 1 && surah.n != 9 {
            let b_draw_h = if compact { 36.0 } else { 42.0 };
            let b_fs = (font_sz * 1.02).min(if compact { 30.0 } else { 36.0 });
            if cy + b_draw_h >= body_y && cy <= body_y + body_h {
                ctx.gpu.draw_text_glow("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ", body_x, cy, body_w, b_draw_h, FontRole::AmiriQuran, b_fs, ctx.theme.text_primary, HAlign::Center, VAlign::Center);
            }
            cy += basmala_h;
        }

        let cache = state.reader_cache.take();
        if let Some(ref c_ref) = cache {
            if state.reader_verse_by_verse {
                let card_w = (body_w - 40.0).max(320.0);
                let card_x = body_x + 20.0;
                for ch_item in &c_ref.chunks {
                    let ch = ch_item.height;
                    if cy + ch >= body_y && cy <= body_y + body_h {
                        if let Some(sp) = ch_item.spans.first() {
                            let is_act = active_ayah == Some(sp.ayah_num);
                            let bm_key = format!("{}:{}", surah.n, sp.ayah_num);
                            let bm_col = state
                                .persisted
                                .colored_bookmarks
                                .get(&bm_key)
                                .map(|c| crate::ui::state_ui::bookmark_color_rgba(c))
                                .or_else(|| {
                                    state
                                        .persisted
                                        .bookmarks
                                        .contains(&bm_key)
                                        .then_some([0.95, 0.78, 0.34, 0.94])
                                });
                            let bg = if is_act { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.20] } else { [1.0, 1.0, 1.0, 0.05] };
                            ctx.gpu.fill_rounded(card_x, cy, card_w, ch, 16.0, bg);
                            if is_act {
                                ctx.gpu.stroke_rounded(card_x, cy, card_w, ch, 16.0, 1.0, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.50]);
                            }
                            if let Some(bc) = bm_col {
                                ctx.gpu.fill_circle(card_x + card_w - 11.0, cy + 16.0, 4.5, bc);
                            }
                            if let Some(l) = &ch_item.layout {
                                if is_act {
                                    if let Some(w_idx) = active_word {
                                        highlight_word_in_ayah(ctx, l, &sp.text_clean, w_idx, card_x + 18.0, cy + 12.0);
                                    }
                                }
                                if let Some(b) = ctx.gpu.brush(ctx.theme.text_primary) {
                                    unsafe {
                                        ctx.gpu.d2d_rt.DrawTextLayout(
                                            windows_numerics::Vector2 { X: card_x + 18.0, Y: cy + 12.0 },
                                            l,
                                            &b,
                                            windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                                        );
                                    }
                                }
                            }
                            state.reader_click_ayahs.push((card_x, cy, card_w, ch, sp.ayah_num));
                            ctx.add_hit(HitId::ReaderTextCanvas, card_x, cy, card_w, ch, Some("اضغط للتفسير أو الاستماع من الآية"), true);
                        }
                    }
                    cy += ch + 10.0;
                }
            } else {
                let para_w = (body_w - 48.0).clamp(340.0, 780.0);
                let para_x = body_x + (body_w - para_w) * 0.5;
                for ch_item in &c_ref.chunks {
                    let mh = ch_item.height;
                    if cy + mh >= body_y - 40.0 && cy <= body_y + body_h + 40.0 {
                        if let Some(l) = &ch_item.layout {
                            for sp in &ch_item.spans {
                                let is_act = active_ayah == Some(sp.ayah_num);
                                let bm_key = format!("{}:{}", surah.n, sp.ayah_num);
                                let bm_col = state
                                    .persisted
                                    .colored_bookmarks
                                    .get(&bm_key)
                                    .map(|c| crate::ui::state_ui::bookmark_color_rgba(c))
                                    .or_else(|| {
                                        state
                                            .persisted
                                            .bookmarks
                                            .contains(&bm_key)
                                            .then_some([0.95, 0.78, 0.34, 0.94])
                                    });
                                for (bi, b) in sp.boxes.iter().enumerate() {
                                    if is_act {
                                        ctx.gpu.fill_rounded(para_x + b.left - 3.0, cy + b.top - 2.0, b.width + 6.0, b.height + 4.0, 8.0, [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.14]);
                                    }
                                    if let Some(bc) = bm_col {
                                        ctx.gpu.fill_rounded(para_x + b.left, cy + b.top + b.height - 2.0, b.width, 2.2, 1.1, [bc[0], bc[1], bc[2], 0.78]);
                                        if bi == 0 {
                                            ctx.gpu.fill_circle(para_x + b.left + b.width + 3.0, cy + b.top + 8.0, 3.2, bc);
                                        }
                                    }
                                    state.reader_click_ayahs.push((para_x + b.left, cy + b.top, b.width, b.height, sp.ayah_num));
                                }
                                if is_act {
                                    if let Some(w_idx) = active_word {
                                        for (wi, ws, wl) in &sp.word_ranges {
                                            if *wi == w_idx {
                                                for wb in TypographyEngine::hit_test_range(l, *ws, *wl) {
                                                    ctx.gpu.fill_rounded(para_x + wb.left - 2.0, cy + wb.top - 1.0, wb.width + 4.0, wb.height + 2.0, 6.0, [0.96, 0.78, 0.34, 0.28]);
                                                    ctx.gpu.fill_rounded(para_x + wb.left - 1.0, cy + wb.top + wb.height - 2.0, wb.width + 2.0, 2.0, 1.0, [0.96, 0.78, 0.34, 0.92]);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some(brush) = ctx.gpu.brush(ctx.theme.text_primary) {
                                unsafe {
                                    ctx.gpu.d2d_rt.DrawTextLayout(
                                        windows_numerics::Vector2 { X: para_x, Y: cy },
                                        l,
                                        &brush,
                                        windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                                    );
                                }
                            }
                            ctx.add_hit(HitId::ReaderTextCanvas, para_x, cy, para_w, mh, None, true);
                        }
                    }
                    cy += mh + 12.0;
                }
            }
        }
        state.reader_cache = cache;

        // Prev / Next Surah Footer inside scroll
        cy += 16.0;
        if cy <= body_y + body_h && cy + 40.0 >= body_y {
            ctx.draw_pill(HitId::ReaderNextSurah, body_x + 20.0, cy, 124.0, 32.0, "السورة التالية", false, false, 12.0, None);
            ctx.gpu.draw_text("اضغط على أي آية للتفسير أو التلاوة", body_x + 154.0, cy, body_w - 308.0, 32.0, FontRole::CairoRegular, 11.5, ctx.theme.text_secondary, HAlign::Center, VAlign::Center, false, true);
            ctx.draw_pill(HitId::ReaderPrevSurah, body_x + body_w - 144.0, cy, 124.0, 32.0, "السورة السابقة", false, false, 12.0, None);
        }
        let total_content_h = (cy + 56.0) - (body_y + 12.0 - state.reader_scroll_y);
        state.reader_max_scroll = (total_content_h - body_h).max(0.0);
        ctx.gpu.pop_clip();
        ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Reader, px + 10.0, body_y + 4.0, body_h - 8.0, state.reader_scroll_y, state.reader_max_scroll);

        // Return to Reciter / Resume Auto-Follow floating CTA pill
        if (state.reader_detached && state.is_playing) || state.reader_active_surah != state.persisted.last_surah {
            ctx.draw_pill(HitId::ReaderReturnToReciter, px + 24.0, py + ph - 52.0, 174.0, 34.0, "متابعة الآية الحالية ↵", false, true, 12.0, None);
        }
    }

    if let Some((tf_x, tf_y, tf_w, tf_h)) = tafsir_rect {
        draw_inline_tafsir_pane(ctx, state, tf_x, tf_y, tf_w, tf_h);
    }
}

fn draw_inline_tafsir_pane(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, mx: f32, my: f32, mw: f32, mh: f32) {
    ctx.draw_panel_surface(mx, my, mw, mh, ctx.theme.corner_radius, 28.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    let s = state.quran.surah_by_number(state.tafsir_surah);
    let title = format!("التفسير الميسّر • آية {}", to_arabic_digits(&state.tafsir_ayah.to_string()));
    ctx.gpu.draw_text(&title, mx + 46.0, my + 16.0, mw - 66.0, 28.0, FontRole::CairoBold, 14.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 12.0, my + 14.0, 30.0, 30.0, false);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 27.0, my + 29.0, 14.0, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 12.0, my + 14.0, 30.0, 30.0, Some("إغلاق التفسير"), true);

    let ay_txt = format!(
        "{} ﴿{}﴾",
        s.ayahs.iter().find(|a| a.n == state.tafsir_ayah).map(|a| QuranDataset::format_ayah_text(s.n, a)).unwrap_or_default(),
        to_arabic_digits(&state.tafsir_ayah.to_string())
    );
    let ay_box_x = mx + 18.0;
    let ay_box_y = my + 52.0;
    let ay_box_w = (mw - 36.0).max(160.0);
    let ay_box_h = 122.0;
    ctx.gpu.draw_line(ay_box_x, ay_box_y, ay_box_x + ay_box_w, ay_box_y, 1.0, [1.0, 1.0, 1.0, 0.14]);
    ctx.gpu.draw_line(ay_box_x, ay_box_y + ay_box_h, ay_box_x + ay_box_w, ay_box_y + ay_box_h, 1.0, [1.0, 1.0, 1.0, 0.14]);
    let ay_inner_w = (ay_box_w - 16.0).max(120.0);
    let ay_inner_h = ay_box_h - 14.0;
    let mut ay_fs = 18.0f32;
    let mut ay_layout = None;
    let mut ay_mh = 28.0f32;
    for _ in 0..10 {
        if let Some(l) = ctx.gpu.typo.create_layout(
            &ay_txt,
            FontRole::AmiriQuran,
            ay_fs,
            HAlign::Center,
            VAlign::Top,
            true,
            true,
            ay_inner_w,
            600.0,
        ) {
            ay_mh = TypographyEngine::measure_layout(&l).1;
            ay_layout = Some(l);
            if ay_mh <= ay_inner_h || ay_fs <= 11.0 {
                break;
            }
        }
        ay_fs = (ay_fs * 0.90).max(11.0);
    }
    ctx.gpu.push_clip(ay_box_x, ay_box_y + 4.0, ay_box_w, ay_box_h - 8.0);
    if let (Some(l), Some(b)) = (&ay_layout, ctx.gpu.brush(ctx.theme.text_primary)) {
        let ay_draw_y = ay_box_y + 7.0 + ((ay_inner_h - ay_mh) * 0.5).max(0.0);
        unsafe {
            ctx.gpu.d2d_rt.DrawTextLayout(
                windows_numerics::Vector2 { X: ay_box_x + 8.0, Y: ay_draw_y },
                l,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
        }
    }
    ctx.gpu.pop_clip();

    let tafsir_opt = state
        .tafsir_cache
        .get(&state.tafsir_surah)
        .and_then(|m| m.get(&state.tafsir_ayah))
        .map(|s| s.as_str());
    let (tafsir_text, tafsir_col) = match tafsir_opt {
        Some(txt) => (txt, ctx.theme.text_primary),
        None if state.tafsir_failed_surahs.contains(&state.tafsir_surah) => (
            "تعذر تحميل التفسير — تحقق من الاتصال بالإنترنت",
            ctx.theme.text_secondary,
        ),
        None => ("جاري تحميل التفسير الميسر...", ctx.theme.text_secondary),
    };
    let tf_y = ay_box_y + ay_box_h + 12.0;
    let tf_h = (my + mh - 140.0 - tf_y).max(60.0);
    let tf_w = (mw - 48.0).max(140.0);
    let tf_layout = ctx.gpu.typo.create_layout(
        tafsir_text,
        FontRole::CairoRegular,
        13.2,
        HAlign::Right,
        VAlign::Top,
        true,
        true,
        tf_w,
        4000.0,
    );
    let tf_content_h = tf_layout.as_ref().map(|l| TypographyEngine::measure_layout(l).1 + 12.0).unwrap_or(tf_h);
    state.tafsir_max_scroll = (tf_content_h - tf_h).max(0.0);
    state.tafsir_scroll_y = state.tafsir_scroll_y.clamp(0.0, state.tafsir_max_scroll);

    ctx.gpu.push_clip(mx + 18.0, tf_y, mw - 30.0, tf_h);
    if let (Some(l), Some(b)) = (&tf_layout, ctx.gpu.brush(tafsir_col)) {
        unsafe {
            ctx.gpu.d2d_rt.DrawTextLayout(
                windows_numerics::Vector2 { X: mx + 26.0, Y: tf_y + 4.0 - state.tafsir_scroll_y },
                l,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
        }
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Tafsir, mx + 10.0, tf_y + 2.0, tf_h - 4.0, state.tafsir_scroll_y, state.tafsir_max_scroll);

    // Bookmark swatch dots
    let bm_key = format!("{}:{}", state.tafsir_surah, state.tafsir_ayah);
    let cur_bm_col = state.persisted.colored_bookmarks.get(&bm_key).map(String::as_str);
    let bm_y = my + mh - 126.0;
    ctx.gpu.draw_text("إشارة", mx + mw - 62.0, bm_y, 44.0, 24.0, FontRole::CairoRegular, 11.2, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let swatches: [(&str, &str); 3] = [("gold", "ذهبي"), ("emerald", "زمردي"), ("sapphire", "سماوي")];
    let mut sx = mx + 20.0;
    for (ck, lbl) in swatches {
        let rgba = crate::ui::state_ui::bookmark_color_rgba(ck);
        let active = cur_bm_col == Some(ck);
        ctx.gpu.fill_circle(sx + 8.0, bm_y + 12.0, if active { 7.5 } else { 6.5 }, rgba);
        if active {
            ctx.gpu.stroke_circle(sx + 8.0, bm_y + 12.0, 9.0, 1.4, [1.0, 1.0, 1.0, 0.95]);
        }
        ctx.add_hit(HitId::TafsirBookmarkColor(ck), sx, bm_y, 18.0, 24.0, Some(lbl), true);
        sx += 24.0;
    }
    if cur_bm_col.is_some() || state.persisted.bookmarks.contains(&bm_key) {
        ctx.draw_pill(HitId::TafsirRemoveBookmark, sx + 4.0, bm_y, 48.0, 22.0, "إزالة", false, false, 9.8, None);
    }

    // Bottom stacked action pills matching preview_04_windows_pc.png
    let btn_w = (mw - 36.0).max(160.0);
    ctx.draw_pill(HitId::TafsirListenFromHere, mx + 18.0, my + mh - 90.0, btn_w, 34.0, &format!("استمع من الآية {}", to_arabic_digits(&state.tafsir_ayah.to_string())), false, true, 12.0, None);
    let half_w = (btn_w - 8.0) * 0.5;
    ctx.draw_pill(HitId::TafsirOpenShareCard, mx + 18.0 + half_w + 8.0, my + mh - 48.0, half_w, 32.0, "حفظ كصورة", false, false, 11.2, None);
    ctx.draw_pill(HitId::TafsirCopyAyah, mx + 18.0, my + mh - 48.0, half_w, 32.0, "نسخ الآية", false, false, 11.2, None);
}

fn highlight_word_in_ayah(
    ctx: &mut DrawCtx<'_>,
    layout: &windows::Win32::Graphics::DirectWrite::IDWriteTextLayout,
    ayah_clean: &str,
    word_idx: u16,
    ox: f32,
    oy: f32,
) {
    if let Some((pos_u16, len_u16)) = word_u16_range(ayah_clean, word_idx) {
        for wb in TypographyEngine::hit_test_range(layout, pos_u16, len_u16) {
            ctx.gpu.fill_rounded(
                ox + wb.left - 2.0,
                oy + wb.top - 1.0,
                wb.width + 4.0,
                wb.height + 2.0,
                6.0,
                [0.96, 0.78, 0.34, 0.28],
            );
            ctx.gpu.fill_rounded(
                ox + wb.left - 1.0,
                oy + wb.top + wb.height - 2.0,
                wb.width + 2.0,
                2.0,
                1.0,
                [0.96, 0.78, 0.34, 0.92],
            );
        }
    }
}

pub fn draw_tafsir_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.0, 0.0, 0.0, 0.45]);
        ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    }
    let mw = 580.0f32.min(w - 64.0);
    let mh = 452.0f32.min(h - 84.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;
    ctx.draw_panel_surface(mx, my, mw, mh, 26.0, 24.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(mx, my, mw, mh, 26.0, [0.04, 0.08, 0.14, 0.92]);
    ctx.gpu.stroke_rounded(mx, my, mw, mh, 26.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    let s = state.quran.surah_by_number(state.tafsir_surah);
    let title = format!("التفسير الميسر — {} • آية {}", clean_surah_title(&s.name), to_arabic_digits(&state.tafsir_ayah.to_string()));
    ctx.gpu.draw_text(&title, mx + 60.0, my + 16.0, mw - 84.0, 32.0, FontRole::CairoBold, 16.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 14.0, my + 16.0, 32.0, 32.0, false);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 30.0, my + 32.0, 15.0, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 14.0, my + 16.0, 32.0, 32.0, Some("إغلاق"), true);

    let ay_txt = s.ayahs.iter().find(|a| a.n == state.tafsir_ayah).map(|a| QuranDataset::format_ayah_text(s.n, a)).unwrap_or_default();
    let ay_box_x = mx + 22.0;
    let ay_box_y = my + 58.0;
    let ay_box_w = mw - 44.0;
    let ay_box_h = 112.0;
    ctx.gpu.fill_rounded(ay_box_x, ay_box_y, ay_box_w, ay_box_h, 16.0, [1.0, 1.0, 1.0, 0.07]);
    let ay_inner_w = (ay_box_w - 28.0).max(120.0);
    let ay_inner_h = ay_box_h - 14.0;
    let mut ay_fs = 19.0f32;
    let mut ay_layout = None;
    let mut ay_mh = 28.0f32;
    for _ in 0..10 {
        if let Some(l) = ctx.gpu.typo.create_layout(
            &ay_txt,
            FontRole::AmiriQuran,
            ay_fs,
            HAlign::Center,
            VAlign::Top,
            true,
            true,
            ay_inner_w,
            600.0,
        ) {
            ay_mh = TypographyEngine::measure_layout(&l).1;
            ay_layout = Some(l);
            if ay_mh <= ay_inner_h || ay_fs <= 11.0 {
                break;
            }
        }
        ay_fs = (ay_fs * 0.90).max(11.0);
    }
    ctx.gpu.push_clip(ay_box_x + 10.0, ay_box_y + 6.0, ay_box_w - 20.0, ay_box_h - 12.0);
    if let (Some(l), Some(b)) = (&ay_layout, ctx.gpu.brush(ctx.theme.gold)) {
        let ay_draw_y = ay_box_y + 7.0 + ((ay_inner_h - ay_mh) * 0.5).max(0.0);
        unsafe {
            ctx.gpu.d2d_rt.DrawTextLayout(
                windows_numerics::Vector2 { X: ay_box_x + 14.0, Y: ay_draw_y },
                l,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
        }
    } else {
        ctx.gpu.draw_text(&ay_txt, ay_box_x + 14.0, ay_box_y + 7.0, ay_inner_w, ay_inner_h, FontRole::AmiriQuran, ay_fs, ctx.theme.gold, HAlign::Center, VAlign::Center, true, true);
    }
    ctx.gpu.pop_clip();

    let tafsir_opt = state
        .tafsir_cache
        .get(&state.tafsir_surah)
        .and_then(|m| m.get(&state.tafsir_ayah))
        .map(|s| s.as_str());
    let (tafsir_text, tafsir_col) = match tafsir_opt {
        Some(txt) => (txt, ctx.theme.text_primary),
        None if state.tafsir_failed_surahs.contains(&state.tafsir_surah) => (
            "تعذر تحميل التفسير — تحقق من الاتصال بالإنترنت",
            ctx.theme.text_secondary,
        ),
        None => ("جاري تحميل التفسير الميسر...", ctx.theme.text_secondary),
    };
    let tf_y = ay_box_y + ay_box_h + 10.0;
    let tf_h = (my + mh - 102.0 - tf_y).max(40.0);
    let tf_w = (mw - 60.0).max(160.0);
    let tf_layout = ctx.gpu.typo.create_layout(
        tafsir_text,
        FontRole::CairoRegular,
        14.5,
        HAlign::Right,
        VAlign::Top,
        true,
        true,
        tf_w,
        4000.0,
    );
    let tf_content_h = tf_layout.as_ref().map(|l| TypographyEngine::measure_layout(l).1 + 12.0).unwrap_or(tf_h);
    state.tafsir_max_scroll = (tf_content_h - tf_h).max(0.0);
    state.tafsir_scroll_y = state.tafsir_scroll_y.clamp(0.0, state.tafsir_max_scroll);

    ctx.gpu.push_clip(mx + 22.0, tf_y, mw - 42.0, tf_h);
    if let (Some(l), Some(b)) = (&tf_layout, ctx.gpu.brush(tafsir_col)) {
        unsafe {
            ctx.gpu.d2d_rt.DrawTextLayout(
                windows_numerics::Vector2 { X: mx + 34.0, Y: tf_y + 4.0 - state.tafsir_scroll_y },
                l,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
            );
        }
    } else {
        ctx.gpu.draw_text(tafsir_text, mx + 34.0, tf_y + 4.0 - state.tafsir_scroll_y, tf_w, tf_h, FontRole::CairoRegular, 14.5, tafsir_col, HAlign::Right, VAlign::Top, true, true);
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Tafsir, mx + 12.0, tf_y + 2.0, tf_h - 4.0, state.tafsir_scroll_y, state.tafsir_max_scroll);

    // Colored Bookmarks row
    let bm_key = format!("{}:{}", state.tafsir_surah, state.tafsir_ayah);
    let cur_bm_col = state.persisted.colored_bookmarks.get(&bm_key).map(String::as_str);
    let bm_y = my + mh - 92.0;
    ctx.gpu.draw_text("علامة ملوّنة:", mx + mw - 102.0, bm_y, 80.0, 28.0, FontRole::CairoSemiBold, 11.2, ctx.theme.text_secondary, HAlign::Right, VAlign::Center, false, true);
    let swatches: [(&str, &str); 4] = [
        ("gold", "ذهبي"),
        ("emerald", "زمردي"),
        ("sapphire", "سماوي"),
        ("crimson", "ياقوتي"),
    ];
    let mut sx = mx + mw - 110.0;
    for (ck, lbl) in swatches {
        sx -= 28.0;
        let rgba = crate::ui::state_ui::bookmark_color_rgba(ck);
        let active = cur_bm_col == Some(ck);
        ctx.gpu.fill_circle(sx + 12.0, bm_y + 14.0, if active { 11.5 } else { 9.5 }, rgba);
        if active {
            ctx.gpu.stroke_circle(sx + 12.0, bm_y + 14.0, 13.0, 1.5, [1.0, 1.0, 1.0, 0.95]);
        }
        ctx.add_hit(HitId::TafsirBookmarkColor(ck), sx, bm_y + 1.0, 24.0, 26.0, Some(lbl), true);
        sx -= 8.0;
    }
    if cur_bm_col.is_some() || state.persisted.bookmarks.contains(&bm_key) {
        ctx.draw_pill(HitId::TafsirRemoveBookmark, sx - 86.0, bm_y + 1.0, 78.0, 26.0, "إزالة العلامة", false, false, 10.2, None);
    }

    // Bottom Actions Row: Listen / Share Card / Copy Ayah
    let act_y = my + mh - 50.0;
    ctx.draw_pill(HitId::TafsirListenFromHere, mx + mw - 178.0, act_y, 156.0, 34.0, "استمع من هذه الآية", false, true, 12.0, None);
    ctx.draw_pill(HitId::TafsirOpenShareCard, mx + mw - 332.0, act_y, 144.0, 34.0, "مشاركة كصورة", false, false, 11.6, Some("إنشاء بطاقة PNG ١٠٨٠×١٠٨٠"));
    ctx.draw_pill(HitId::TafsirCopyAyah, mx + mw - 442.0, act_y, 100.0, 34.0, "نسخ الآية", false, false, 11.4, None);
}

pub fn draw_playlist_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.0, 0.0, 0.0, 0.45]);
        ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    }
    let mw = 420.0f32.min(w - 80.0);
    let mh = 360.0f32.min(h - 100.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;
    ctx.draw_panel_surface(mx, my, mw, mh, 26.0, 24.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only { return; }
    ctx.gpu.fill_rounded(mx, my, mw, mh, 26.0, [0.04, 0.08, 0.14, 0.92]);
    ctx.gpu.stroke_rounded(mx, my, mw, mh, 26.0, 1.0, ctx.theme.border_subtle);
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    ctx.gpu.draw_text("إضافة السورة إلى قائمة", mx + 60.0, my + 16.0, mw - 84.0, 30.0, FontRole::CairoBold, 16.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 14.0, my + 15.0, 32.0, 32.0, false);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 30.0, my + 31.0, 15.0, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 14.0, my + 15.0, 32.0, 32.0, Some("إغلاق"), true);

    ctx.draw_search_input(HitId::FocusInput(TextFocus::NewPlaylistName), mx + 106.0, my + 58.0, mw - 126.0, 34.0, &state.new_playlist_name, "اسم قائمة جديدة...", state.text_focus == TextFocus::NewPlaylistName);
    ctx.draw_pill(HitId::CreatePlaylist, mx + 20.0, my + 59.0, 76.0, 32.0, "إنشاء", false, true, 12.0, None);

    let snum = state.reader_active_surah;
    let list_y = my + 104.0;
    let list_h = (mh - 122.0).max(60.0);
    let content_h = 6.0 + state.persisted.playlists.len() as f32 * 42.0;
    state.playlist_max_scroll = (content_h - list_h).max(0.0);
    state.playlist_scroll_y = state.playlist_scroll_y.clamp(0.0, state.playlist_max_scroll);

    let row_x = mx + 24.0;
    let row_w = (mw - 44.0).max(160.0);
    ctx.gpu.push_clip(mx + 20.0, list_y, mw - 36.0, list_h);
    let mut cy = list_y + 4.0 - state.playlist_scroll_y;
    for (idx, pl) in state.persisted.playlists.iter().enumerate() {
        if cy + 36.0 >= list_y && cy <= list_y + list_h {
            let has = pl.surahs.contains(&snum);
            let row_hit = HitId::ToggleSurahInPlaylist(idx);
            let chk_anim = ctx.eval_icon_anim(&row_hit, row_x, cy, row_w, 36.0, has);
            ctx.gpu.fill_rounded(row_x, cy, row_w, 36.0, 12.0, if has { [ctx.theme.accent[0], ctx.theme.accent[1], ctx.theme.accent[2], 0.22] } else { ctx.theme.pill_fill });
            ctx.gpu.draw_text(&format!("{} ({} سورة)", pl.name, to_arabic_digits(&pl.surahs.len().to_string())), row_x + 52.0, cy, (row_w - 66.0).max(80.0), 36.0, FontRole::CairoSemiBold, 13.0, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            if has {
                draw_icon_animated(ctx.gpu, IconKind::Check, row_x + 22.0, cy + 18.0, 14.0, ctx.theme.accent, chk_anim);
            }
            ctx.add_hit(row_hit, row_x, cy, row_w, 36.0, None, true);
        }
        cy += 42.0;
    }
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Playlists, mx + 10.0, list_y + 4.0, list_h - 8.0, state.playlist_scroll_y, state.playlist_max_scroll);
    let _ = ActiveModal::Playlist;
}
