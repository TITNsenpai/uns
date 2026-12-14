use std::collections::HashMap;
use std::path::Path;
use windows::core::{Interface, HSTRING};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory3, IDWriteFactory5, IDWriteFontCollection1,
    IDWriteTextFormat, IDWriteTextLayout, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_HIT_TEST_METRICS, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_READING_DIRECTION_LEFT_TO_RIGHT,
    DWRITE_READING_DIRECTION_RIGHT_TO_LEFT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontRole {
    CairoRegular,
    CairoSemiBold,
    CairoBold,
    AmiriQuran,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HAlign {
    Right,
    Center,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VAlign {
    Top,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct FormatKey {
    role: FontRole,
    size_half_pt: u16,
    h_align: HAlign,
    v_align: VAlign,
    wrap: bool,
    rtl: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct HitBoxRect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

pub struct TypographyEngine {
    pub dwrite: IDWriteFactory5,
    pub font_collection: Option<IDWriteFontCollection1>,
    formats: HashMap<FormatKey, IDWriteTextFormat>,
}

impl TypographyEngine {
    pub fn new(assets_root: &Path) -> Result<Self, String> {
        let dwrite: IDWriteFactory5 =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
                .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;

        let font_collection = load_bundled_fonts(&dwrite, assets_root);
        Ok(Self {
            dwrite,
            font_collection,
            formats: HashMap::new(),
        })
    }

    pub fn format(
        &mut self,
        role: FontRole,
        size_dip: f32,
        h_align: HAlign,
        v_align: VAlign,
        wrap: bool,
        rtl: bool,
    ) -> Option<IDWriteTextFormat> {
        let key = FormatKey {
            role,
            size_half_pt: (size_dip.max(6.0) * 2.0).round() as u16,
            h_align,
            v_align,
            wrap,
            rtl,
        };
        if let Some(fmt) = self.formats.get(&key) {
            return Some(fmt.clone());
        }

        let (family, weight) = match role {
            FontRole::CairoRegular => ("Cairo", DWRITE_FONT_WEIGHT_NORMAL),
            FontRole::CairoSemiBold => ("Cairo", DWRITE_FONT_WEIGHT_SEMI_BOLD),
            FontRole::CairoBold => ("Cairo", DWRITE_FONT_WEIGHT_BOLD),
            FontRole::AmiriQuran => ("Amiri Quran", DWRITE_FONT_WEIGHT_NORMAL),
        };
        let fam_h = HSTRING::from(family);
        let loc_h = HSTRING::from("ar-EG");

        let coll = self
            .font_collection
            .as_ref()
            .and_then(|c| c.cast::<windows::Win32::Graphics::DirectWrite::IDWriteFontCollection>().ok());

        let fmt: IDWriteTextFormat = unsafe {
            self.dwrite.CreateTextFormat(
                &fam_h,
                coll.as_ref(),
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                key.size_half_pt as f32 * 0.5,
                &loc_h,
            )
        }
        .ok()?;

        unsafe {
            let _ = fmt.SetReadingDirection(if rtl {
                DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
            } else {
                DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
            });
            let ta = match h_align {
                HAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                HAlign::Right => {
                    if rtl { DWRITE_TEXT_ALIGNMENT_LEADING } else { DWRITE_TEXT_ALIGNMENT_TRAILING }
                }
                HAlign::Left => {
                    if rtl { DWRITE_TEXT_ALIGNMENT_TRAILING } else { DWRITE_TEXT_ALIGNMENT_LEADING }
                }
            };
            let _ = fmt.SetTextAlignment(ta);
            let _ = fmt.SetParagraphAlignment(match v_align {
                VAlign::Center => DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
                VAlign::Top => DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            });
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
        }

        if self.formats.len() > 256 {
            self.formats.clear();
        }
        self.formats.insert(key, fmt.clone());
        Some(fmt)
    }

    pub fn create_layout(
        &mut self,
        text: &str,
        role: FontRole,
        size_dip: f32,
        h_align: HAlign,
        v_align: VAlign,
        wrap: bool,
        rtl: bool,
        max_w: f32,
        max_h: f32,
    ) -> Option<IDWriteTextLayout> {
        let fmt = self.format(role, size_dip, h_align, v_align, wrap, rtl)?;
        let utf16: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            self.dwrite
                .CreateTextLayout(&utf16, &fmt, max_w.max(1.0), max_h.max(1.0))
                .ok()
        }
    }

    pub fn measure_layout(layout: &IDWriteTextLayout) -> (f32, f32) {
        let mut m = DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut m) }.is_ok() {
            (m.width, m.height)
        } else {
            (0.0, 0.0)
        }
    }

    pub fn hit_test_range(layout: &IDWriteTextLayout, start_u16: u32, len_u16: u32) -> Vec<HitBoxRect> {
        if len_u16 == 0 {
            return Vec::new();
        }
        let mut buf = vec![DWRITE_HIT_TEST_METRICS::default(); 32];
        let mut actual: u32 = 0;
        let res = unsafe { layout.HitTestTextRange(start_u16, len_u16, 0.0, 0.0, Some(&mut buf), &mut actual) };
        if res.is_err() && actual > buf.len() as u32 {
            buf.resize(actual as usize, DWRITE_HIT_TEST_METRICS::default());
            let _ = unsafe { layout.HitTestTextRange(start_u16, len_u16, 0.0, 0.0, Some(&mut buf), &mut actual) };
        }
        buf.into_iter()
            .take(actual as usize)
            .filter(|m| m.width > 0.5 && m.height > 0.5)
            .map(|m| HitBoxRect {
                left: m.left,
                top: m.top,
                width: m.width,
                height: m.height,
            })
            .collect()
    }

    pub fn hit_test_point(layout: &IDWriteTextLayout, x: f32, y: f32) -> Option<u32> {
        let mut is_trailing = windows::core::BOOL(0);
        let mut is_inside = windows::core::BOOL(0);
        let mut m = DWRITE_HIT_TEST_METRICS::default();
        unsafe {
            layout
                .HitTestPoint(x, y, &mut is_trailing, &mut is_inside, &mut m)
                .ok()?;
        }
        if is_inside.as_bool() {
            Some(m.textPosition)
        } else {
            None
        }
    }
}

fn load_bundled_fonts(dwrite5: &IDWriteFactory5, assets_root: &Path) -> Option<IDWriteFontCollection1> {
    let builder = unsafe { dwrite5.CreateFontSetBuilder().ok()? };
    for file_name in ["AmiriQuran-Regular.ttf", "Cairo-Variable.ttf"] {
        let path = assets_root.join("assets").join("fonts").join(file_name);
        if path.exists() {
            let h = HSTRING::from(path.as_os_str());
            if let Ok(font_file) = unsafe { dwrite5.CreateFontFileReference(&h, None) } {
                let _ = unsafe { builder.AddFontFile(&font_file) };
            }
        }
    }
    let font_set = unsafe { builder.CreateFontSet().ok()? };
    let dwrite3: IDWriteFactory3 = dwrite5.cast().ok()?;
    unsafe { dwrite3.CreateFontCollectionFromFontSet(&font_set).ok() }
}
