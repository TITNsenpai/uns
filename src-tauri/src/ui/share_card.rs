//! Renders an elegant 1080x1080 PNG Ayah share card offscreen using Direct3D11 + Direct2D + DirectWrite,
//! plus a clean live preview modal allowing the user to pick card style, save PNG, or copy text.

use crate::data::quran::{clean_surah_title, QuranDataset};
use crate::data::to_arabic_digits;
use crate::gpu::renderer::GpuCore;
use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{AppUiState, HitId};
use crate::ui::widgets::DrawCtx;
use std::path::{Path, PathBuf};
use windows::core::Interface;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1,
    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE, D3D11_CPU_ACCESS_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGISurface;
use windows_numerics::Vector2;

pub const SHARE_CARD_STYLES: [(u8, &str); 3] = [
    (0, "زجاج ليلي"),
    (1, "رق أندلسي"),
    (2, "زمردي هادئ"),
];

fn style_colors(style: u8) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    // (bg, frame_fill, rim, text_primary, accent_gold)
    match style {
        1 => (
            [0.94, 0.89, 0.78, 1.0],
            [0.98, 0.95, 0.87, 1.0],
            [0.72, 0.53, 0.21, 0.85],
            [0.18, 0.12, 0.06, 1.0],
            [0.64, 0.44, 0.14, 1.0],
        ),
        2 => (
            [0.03, 0.12, 0.10, 1.0],
            [0.06, 0.19, 0.15, 0.94],
            [0.34, 0.84, 0.64, 0.52],
            [0.94, 0.99, 0.97, 1.0],
            [0.95, 0.80, 0.42, 1.0],
        ),
        _ => (
            [0.04, 0.08, 0.15, 1.0],
            [0.09, 0.15, 0.24, 0.88],
            [0.48, 0.84, 0.99, 0.48],
            [0.98, 0.99, 1.0, 1.0],
            [0.95, 0.78, 0.42, 1.0],
        ),
    }
}

pub fn default_share_output_path(surah: u16, ayah: u16) -> PathBuf {
    let base = std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Pictures").join("Uns-Cards"))
        .unwrap_or_else(|_| std::env::temp_dir().join("Uns-Cards"));
    base.join(format!("uns_s{surah:03}_a{ayah:03}.png"))
}

pub fn export_ayah_card_png(
    gpu: &mut GpuCore,
    surah_name: &str,
    surah_num: u16,
    ayah_num: u16,
    ayah_text: &str,
    style: u8,
    out_path: &Path,
) -> Result<PathBuf, String> {
    const SZ: u32 = 1080;
    let desc = D3D11_TEXTURE2D_DESC {
        Width: SZ,
        Height: SZ,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
        ..Default::default()
    };
    let mut tex = None;
    unsafe { gpu.d3d_dev.CreateTexture2D(&desc, None, Some(&mut tex)) }
        .map_err(|e| format!("Offscreen card texture failed: {e}"))?;
    let tex = tex.unwrap();
    let dxgi_surf: IDXGISurface = tex
        .cast()
        .map_err(|e| format!("Cast DXGI surface failed: {e}"))?;
    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        ..Default::default()
    };
    let d2d_bmp = unsafe { gpu.d2d_ctx.CreateBitmapFromDxgiSurface(&dxgi_surf, Some(&props)) }
        .map_err(|e| format!("CreateBitmapFromDxgiSurface failed: {e}"))?;

    let (bg, frame_fill, rim, ink, gold) = style_colors(style);
    let clean_name = clean_surah_title(surah_name);
    let ref_line = format!(
        "{clean_name}  •  آية {}",
        to_arabic_digits(&ayah_num.to_string())
    );
    let verse_full = format!(
        "{ayah_text}  ﴿{}﴾",
        to_arabic_digits(&ayah_num.to_string())
    );

    let prev_target = unsafe { gpu.d2d_ctx.GetTarget().ok() };
    unsafe {
        gpu.d2d_ctx.SetTarget(&d2d_bmp);
        gpu.d2d_rt.BeginDraw();
        gpu.d2d_rt.Clear(Some(&windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
            r: bg[0],
            g: bg[1],
            b: bg[2],
            a: 1.0,
        }));
    }

    // Outer & inner ornate frame
    let draw_rr = |gpu: &mut GpuCore, x: f32, y: f32, w: f32, h: f32, r: f32, sw: f32, fill: Option<[f32; 4]>, stroke: Option<[f32; 4]>| {
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h },
            radiusX: r,
            radiusY: r,
        };
        if let Some(fc) = fill {
            if let Some(b) = gpu.brush(fc) {
                unsafe { gpu.d2d_rt.FillRoundedRectangle(&rr, &b); }
            }
        }
        if let Some(sc) = stroke {
            if let Some(b) = gpu.brush(sc) {
                unsafe { gpu.d2d_rt.DrawRoundedRectangle(&rr, &b, sw, None); }
            }
        }
    };

    draw_rr(gpu, 56.0, 56.0, 968.0, 968.0, 52.0, 2.5, Some(frame_fill), Some(rim));
    draw_rr(gpu, 82.0, 82.0, 916.0, 916.0, 38.0, 1.2, None, Some([gold[0], gold[1], gold[2], 0.42]));

    // Subtle header ribbon
    draw_rr(gpu, 300.0, 128.0, 480.0, 62.0, 31.0, 1.5, Some([gold[0], gold[1], gold[2], 0.12]), Some([gold[0], gold[1], gold[2], 0.55]));
    if let (Some(l), Some(b)) = (
        gpu.typo.create_layout(&ref_line, FontRole::CairoBold, 26.0, HAlign::Center, VAlign::Center, false, true, 440.0, 60.0),
        gpu.brush(gold),
    ) {
        unsafe { gpu.d2d_rt.DrawTextLayout(Vector2 { X: 320.0, Y: 129.0 }, &l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
    }

    // Dynamic font size measured via DirectWrite so even Ayat Al-Kursi (2:255) fits inside the 1080x1080 frame
    let mut v_fs = 56.0f32;
    let mut v_layout = None;
    let mut v_mh = 120.0f32;
    for _ in 0..12 {
        if let Some(l) = gpu.typo.create_layout(&verse_full, FontRole::AmiriQuran, v_fs, HAlign::Center, VAlign::Top, true, true, 820.0, 2000.0) {
            v_mh = TypographyEngine::measure_layout(&l).1;
            v_layout = Some(l);
            if v_mh <= 590.0 || v_fs <= 20.0 {
                break;
            }
        }
        v_fs = (v_fs * 0.90).max(20.0);
    }
    if let (Some(l), Some(b)) = (v_layout, gpu.brush(ink)) {
        let vy = 225.0 + ((610.0 - v_mh) * 0.5).max(0.0);
        unsafe { gpu.d2d_rt.DrawTextLayout(Vector2 { X: 130.0, Y: vy }, &l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
    }

    // Footer emblem text
    let footer = format!(
        "أُنس | Uns  •  القرآن الكريم بلا إعلانات  •  سورة {}",
        to_arabic_digits(&surah_num.to_string())
    );
    if let (Some(l), Some(b)) = (
        gpu.typo.create_layout(&footer, FontRole::CairoSemiBold, 20.0, HAlign::Center, VAlign::Center, false, true, 780.0, 44.0),
        gpu.brush([ink[0], ink[1], ink[2], 0.62]),
    ) {
        unsafe { gpu.d2d_rt.DrawTextLayout(Vector2 { X: 150.0, Y: 904.0 }, &l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT); }
    }

    let end_res = unsafe { gpu.d2d_rt.EndDraw(None, None) };
    if let Some(prev) = prev_target {
        unsafe { gpu.d2d_ctx.SetTarget(&prev); }
    }
    end_res.map_err(|e| format!("Share card EndDraw failed: {e}"))?;

    // Copy offscreen texture to staging buffer and save as RGBA PNG
    let st_desc = D3D11_TEXTURE2D_DESC {
        Width: SZ,
        Height: SZ,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_STAGING,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
        ..Default::default()
    };
    let mut staging = None;
    unsafe { gpu.d3d_dev.CreateTexture2D(&st_desc, None, Some(&mut staging)) }
        .map_err(|e| format!("Card staging texture failed: {e}"))?;
    let staging = staging.unwrap();
    unsafe {
        gpu.d3d_ctx.CopyResource(&staging, &tex);
        gpu.d3d_ctx.Flush();
    }
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    unsafe { gpu.d3d_ctx.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)) }
        .map_err(|e| format!("Card staging map failed: {e}"))?;
    let pitch = mapped.RowPitch as usize;
    let mut rgba = vec![0u8; (SZ * SZ * 4) as usize];
    let src_ptr = mapped.pData as *const u8;
    for y in 0..SZ as usize {
        let src_row = unsafe { std::slice::from_raw_parts(src_ptr.add(y * pitch), SZ as usize * 4) };
        let dst_row = &mut rgba[y * SZ as usize * 4..(y + 1) * SZ as usize * 4];
        for x in 0..SZ as usize {
            let s = x * 4;
            dst_row[s] = src_row[s + 2];
            dst_row[s + 1] = src_row[s + 1];
            dst_row[s + 2] = src_row[s];
            dst_row[s + 3] = 255;
        }
    }
    unsafe { gpu.d3d_ctx.Unmap(&staging, 0); }

    if let Some(p) = out_path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    image::save_buffer(out_path, &rgba, SZ, SZ, image::ColorType::Rgba8)
        .map_err(|e| format!("حفظ الصورة فشل: {e}"))?;
    let _ = D2D_SIZE_F::default();
    Ok(out_path.to_path_buf())
}

pub fn draw_share_card_modal(ctx: &mut DrawCtx<'_>, state: &AppUiState, w: f32, h: f32) {
    if !ctx.pass_lenses_only {
        ctx.gpu.fill_rounded(0.0, 0.0, w, h, 0.0, [0.0, 0.0, 0.0, 0.55]);
        ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    }
    let mw = 540.0f32.min(w - 64.0);
    let mh = 510.0f32.min(h - 72.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;
    ctx.draw_panel_surface(mx, my, mw, mh, 26.0, 24.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only {
        return;
    }
    ctx.gpu.fill_rounded(mx, my, mw, mh, 26.0, [0.04, 0.08, 0.14, 0.94]);
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    ctx.gpu.draw_text("مشاركة الآية كبطاقة صورة (١٠٨٠×١٠٨٠)", mx + 54.0, my + 14.0, mw - 78.0, 28.0, FontRole::CairoBold, 15.5, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 14.0, my + 14.0, 30.0, 30.0, false);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 29.0, my + 29.0, 14.0, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 14.0, my + 14.0, 30.0, 30.0, Some("إغلاق"), true);

    // Live square preview matching selected style
    let surah = state.quran.surah_by_number(state.tafsir_surah);
    let ayah_txt = surah
        .ayahs
        .iter()
        .find(|a| a.n == state.tafsir_ayah)
        .map(|a| QuranDataset::format_ayah_text(surah.n, a))
        .unwrap_or_default();
    let preview_sz = (mh - 168.0).min(mw - 84.0).clamp(220.0, 330.0);
    let px = mx + (mw - preview_sz) * 0.5;
    let py = my + 56.0;
    let (bg, frame_fill, rim, ink, gold) = style_colors(state.share_card_style);
    ctx.gpu.fill_rounded(px, py, preview_sz, preview_sz, 18.0, bg);
    ctx.gpu.fill_rounded(px + 12.0, py + 12.0, preview_sz - 24.0, preview_sz - 24.0, 14.0, frame_fill);
    ctx.gpu.stroke_rounded(px + 12.0, py + 12.0, preview_sz - 24.0, preview_sz - 24.0, 14.0, 1.4, rim);
    let ref_str = format!(
        "{} • آية {}",
        clean_surah_title(&surah.name),
        to_arabic_digits(&state.tafsir_ayah.to_string())
    );
    ctx.gpu.draw_text(&ref_str, px + 24.0, py + 26.0, preview_sz - 48.0, 22.0, FontRole::CairoBold, 11.2, gold, HAlign::Center, VAlign::Center, false, true);
    let full_preview = format!("{ayah_txt} ﴿{}﴾", to_arabic_digits(&state.tafsir_ayah.to_string()));
    let pv_w = (preview_sz - 52.0).max(120.0);
    let pv_h = (preview_sz - 108.0).max(80.0);
    let mut pv_fs = 16.0f32;
    let mut pv_layout = None;
    let mut pv_mh = 40.0f32;
    for _ in 0..8 {
        if let Some(l) = ctx.gpu.typo.create_layout(&full_preview, FontRole::AmiriQuran, pv_fs, HAlign::Center, VAlign::Top, true, true, pv_w, 1200.0) {
            pv_mh = TypographyEngine::measure_layout(&l).1;
            pv_layout = Some(l);
            if pv_mh <= pv_h || pv_fs <= 9.0 {
                break;
            }
        }
        pv_fs = (pv_fs * 0.90).max(9.0);
    }
    ctx.gpu.push_clip(px + 26.0, py + 54.0, pv_w, preview_sz - 102.0);
    if let (Some(l), Some(b)) = (&pv_layout, ctx.gpu.brush(ink)) {
        let pvy = py + 56.0 + ((pv_h - pv_mh) * 0.5).max(0.0);
        unsafe {
            ctx.gpu.d2d_rt.DrawTextLayout(Vector2 { X: px + 26.0, Y: pvy }, l, &b, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
        }
    } else {
        ctx.gpu.draw_text(&full_preview, px + 26.0, py + 56.0, pv_w, preview_sz - 104.0, FontRole::AmiriQuran, pv_fs, ink, HAlign::Center, VAlign::Center, true, true);
    }
    ctx.gpu.pop_clip();
    ctx.gpu.draw_text("أُنس | Uns — مجاني بلا إعلانات", px + 24.0, py + preview_sz - 38.0, preview_sz - 48.0, 18.0, FontRole::CairoSemiBold, 9.2, [ink[0], ink[1], ink[2], 0.62], HAlign::Center, VAlign::Center, false, true);

    // Style selector pills
    let sy = py + preview_sz + 14.0;
    let sw = 98.0;
    let total_sw = sw * 3.0 + 16.0;
    let mut sx = mx + (mw - total_sw) * 0.5;
    for (id, lbl) in SHARE_CARD_STYLES {
        ctx.draw_pill(HitId::ShareCardStyle(id), sx, sy, sw, 28.0, lbl, state.share_card_style == id, false, 10.6, None);
        sx += sw + 8.0;
    }

    // Actions row
    let ay = my + mh - 50.0;
    ctx.draw_pill(HitId::ShareCardExportPng, mx + mw - 196.0, ay, 174.0, 34.0, "حفظ البطاقة PNG", false, true, 12.0, Some("حفظ في مجلد Pictures/Uns-Cards"));
    ctx.draw_pill(HitId::ShareCardCopyText, mx + mw - 332.0, ay, 126.0, 34.0, "نسخ نص الآية", false, false, 11.5, None);
}
