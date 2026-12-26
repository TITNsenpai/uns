use crate::gpu::typography::{FontRole, HAlign, TypographyEngine, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{AppUiState, HitId};
use crate::ui::widgets::DrawCtx;

pub fn draw_help_guide_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let mw = (w - 84.0).clamp(580.0, 860.0);
    let mh = (h - 76.0).clamp(440.0, 620.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;

    ctx.draw_panel_surface(mx, my, mw, mh, 28.0, 28.0, 0.22, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only {
        return;
    }
    ctx.add_hit(HitId::CloseModal, 0.0, 0.0, w, h, None, false);
    ctx.add_hit(HitId::None, mx, my, mw, mh, None, false);

    // Header
    let close_anim = ctx.eval_icon_anim(&HitId::CloseModal, mx + 18.0, my + 16.0, 32.0, 32.0, false);
    ctx.gpu.fill_circle(mx + 34.0, my + 32.0, 15.0, ctx.theme.pill_fill);
    ctx.gpu.stroke_circle(mx + 34.0, my + 32.0, 15.0, 0.8, ctx.theme.border_subtle);
    draw_icon_animated(ctx.gpu, IconKind::Close, mx + 34.0, my + 32.0, 13.5, ctx.theme.text_primary, close_anim);
    ctx.add_hit(HitId::CloseModal, mx + 18.0, my + 16.0, 32.0, 32.0, Some("إغلاق المساعدة"), true);

    ctx.gpu.draw_text(
        "المساعدة ودليل التثبيت والأسئلة الشائعة — أُنس (Uns)",
        mx + 62.0,
        my + 14.0,
        mw - 84.0,
        24.0,
        FontRole::CairoBold,
        16.0,
        ctx.theme.text_primary,
        HAlign::Right,
        VAlign::Center,
        false,
        true,
    );
    ctx.gpu.draw_text(
        "مجاني ١٠٠٪ بلا إعلانات • يدعم Windows، Linux، Android (موبايل/تابلت)، و Android TV",
        mx + 62.0,
        my + 38.0,
        mw - 84.0,
        18.0,
        FontRole::CairoRegular,
        11.0,
        ctx.theme.text_secondary,
        HAlign::Right,
        VAlign::Center,
        false,
        true,
    );

    // Tabs row (5 compact pills with 8px gaps, always fitting inside mw)
    let tabs: [(u8, &str); 5] = [
        (0, "عن أُنس والمنصات"),
        (1, "الأوفلاين والأونلاين"),
        (2, "التثبيت والتحديث"),
        (3, "الأسئلة الشائعة"),
        (4, "دعم التطوير"),
    ];
    let avail_tabs_w = mw - 40.0;
    let gap = 8.0;
    let mut widths: Vec<f32> = tabs
        .iter()
        .map(|(_, lbl)| (lbl.chars().count() as f32 * 6.2 + 24.0).clamp(92.0, 160.0))
        .collect();
    let total_w: f32 = widths.iter().sum::<f32>() + gap * (tabs.len() - 1) as f32;
    if total_w > avail_tabs_w {
        let scale = (avail_tabs_w - gap * (tabs.len() - 1) as f32) / widths.iter().sum::<f32>();
        for wv in &mut widths {
            *wv = (*wv * scale).max(76.0);
        }
    }
    let mut tx = mx + mw - 20.0;
    let ty = my + 68.0;
    for (pos, (idx, lbl)) in tabs.iter().enumerate() {
        let bw = widths[pos];
        tx -= bw;
        ctx.draw_pill(HitId::HelpTabSelect(*idx), tx, ty, bw, 30.0, lbl, state.help_tab == *idx, false, 10.6, None);
        tx -= gap;
    }
    ctx.gpu.draw_line(mx + 20.0, ty + 38.0, mx + mw - 20.0, ty + 38.0, 1.0, ctx.theme.border_subtle);

    // Scrollable Body (>= 16px margins, zero clipped footer text)
    let sx = mx + 20.0;
    let sy = ty + 46.0;
    let sw = mw - 40.0;
    let sh = mh - (sy - my) - 20.0;
    ctx.gpu.push_clip(sx, sy, sw, sh);

    let start_y = sy + 4.0 - state.help_scroll_y;
    let mut cy = start_y;

    let about_title = format!(
        "اسم البرنامج وهويته — أُنس | Uns (الإصدار {})",
        crate::data::to_arabic_digits(env!("CARGO_PKG_VERSION"))
    );
    let cards: &[(&str, &str)] = match state.help_tab {
        0 => &[
            (about_title.as_str(), "تطبيق قرآني متكامل مجاني ١٠٠٪ بدون أي إعلانات أو تتبع. مصمم بواجهة زجاجية هادئة (Liquid Glass) للخشوع والتدبّر مع قراءة مريحة وتلاوات منتقاة وأصوات طبيعة حقيقية."),
            ("Windows و Linux (سطح المكتب)", "Windows 10/11 بمعمارية Direct3D11 + Direct2D:\n• \u{2066}Uns-Setup-Windows-x64.exe\u{2069}\n• \u{2066}Uns-Portable-Windows-x64.zip\u{2069}\nنسخة Linux منفصلة:\n• \u{2066}Uns-Linux-x86_64.AppImage\u{2069}\n• \u{2066}Uns-Linux-amd64.deb\u{2069}"),
            ("Android للموبايل والتابلت (نسخ منفصلة)", "نسختان منفصلتان ومخصصتان لكل شاشة:\n• الموبايل: Uns-Android-Mobile.apk\n• التابلت: Uns-Android-Tablet.apk\nمع المصحف العادي و3D، التزامن الصوتي، الحفظ، الختمة، ومواقيت الصلاة."),
            ("Android TV والشاشات الكبيرة (نسخة منفصلة)", "ملف Uns-Android-TV.apk بواجهة ١٠-أقدام مخصصة للشاشات والريموت (الأسهم ↑↓←→، زر OK، وزر Back)، مع تشغيل سريع للتلاوة وإذاعة القرآن الكريم."),
        ],
        1 => &[
            ("يعمل أوفلاين ١٠٠٪ بدون إنترنت", "• نص المصحف الشريف كاملًا (١١٤ سورة / ٦٢٣٦ آية) بالرسم العثماني والبحث الفوري.\n• وضع المصحف 3D بتقليب الصفحات الواقعي (٦٠٤ صفحة / ٣٠ جزء) مع التفسير إذا حُمّل مسبقًا.\n• خطة الختمة اليومية، مُدرّب الحفظ، مواقيت الصلاة، الـ ١٢ صوت طبيعة حقيقي، الثيمات الـ ٨، والخلفيات والصور والفيديوهات المدمجة.\n• كل السور التي حملتها مسبقًا للقارئ المفضل."),
            ("يحتاج اتصالًا بالإنترنت", "• البث المباشر لأكثر من ٤٤٠ قارئًا عبر عدة منصات احتياطية متكاملة (mp3quran v3/v4، Quranify.pro، Islamic Network CDN، QuranicAudio، The-Quran-Project، وArchive.org).\n• البث المباشر لإذاعة القرآن الكريم من القاهرة.\n• تنزيل سور جديدة أو تحميل التفسير الميسر لأول مرة — وبعدها تبقى متاحة أوفلاين تمامًا."),
        ],
        2 => &[
            ("تثبيت وتحديث Windows و Linux", "١) Windows المثبت: شغّل Uns-Setup-Windows-x64.exe واتبع خطوات الكتاب التفاعلي؛ التحديث الآمن يحفظ إعداداتك وختمتك وتلاواتك دون مساس.\n٢) Windows المحمولة: فك ضغط Uns-Portable-Windows-x64.zip وشغّل uns.exe مباشرة (ملف portable.flag يحفظ بياناتك داخله).\n٣) Linux: اجعل ملف Uns-Linux-x86_64.AppImage قابلًا للتنفيذ (chmod +x) وشغّله، أو ثبّت حزمة Uns-Linux-amd64.deb."),
            ("تثبيت Android (موبايل / تابلت)", "١) للموبايل نزّل Uns-Android-Mobile.apk، وللتابلت نزّل Uns-Android-Tablet.apk.\n٢) اضغط على الملف، وإذا طلب النظام، فعّل (السماح بالتثبيت من هذا المصدر).\n٣) افتح «أُنس» واستمتع بالمصحف وأصوات الطبيعة فورًا."),
            ("تثبيت على Android TV", "١) نزّل Uns-Android-TV.apk عبر المتصفح أو انقله بالـ USB أو تطبيق Send Files to TV.\n٢) افتحه من مدير الملفات وثبّته (تأكد من تفعيل السماح بالمصادر غير المعروفة للتطبيق المستخدم).\n٣) ستظهر أيقونة «أُنس» العريضة في قائمة تطبيقات التلفاز، واستخدم أسهم الريموت للتنقل وOK للاختيار وPlay/Pause للتحكم السريع."),
        ],
        _ => &[
            ("هل يوجد أي إعلانات أو اشتراكات في أُنس؟", "لا، البرنامج خالٍ تمامًا من الإعلانات والمشتريات، وكل الميزات الأساسية مفتوحة مجانًا للجميع لوجه الله."),
            ("كيف يعمل نظام التزامن رباعي المستويات؟", "يختار أُنس تلقائيًا أعلى دقة متاحة لصوت القارئ النشط: تزامن كلمة بكلمة، تتبع الآيات الموزون، تتبع صوتي ذكي للملفات الأوفلاين، أو تتبع تقديري فوري — مع إمكانية المعايرة بالمللي ثانية من الإعدادات."),
            ("إزاي أبدل الخلفيات الحية تلقائيًا؟", "من الإعدادات → معرض المشاهد والخلفيات: فعّل زر «التغيير التلقائي» واختر المدة (من ٣٠ ثانية حتى ١٥ دقيقة)، أو اضغط «تبديل الآن» للتجربة فورًا."),
            ("إزاي أفتح وضع المصحف 3D القديم؟", "اضغط على أيقونة الكتاب المفتوح ثلاثي الأبعاد في الشريط الجانبي (أو استخدم تقليب الصفحة بسحبها أو بالأسهم ← →)."),
        ],
    };

    let card_w = sw - 14.0;
    let body_w = card_w - 32.0;

    if state.help_tab == 4 {
        let intro = "تطبيق «أُنس» مجاني ١٠٠٪ بلا إعلانات أو اشتراكات. إذا نفعك التطبيق، يمكنك دعم استمرار تطويره وصيانته بأي طريقة تناسبك — جزاك الله خيرًا.";
        let intro_h = ctx
            .gpu
            .typo
            .create_layout(intro, FontRole::CairoRegular, 11.4, HAlign::Right, VAlign::Top, true, true, body_w, 120.0)
            .as_ref()
            .map(|l| TypographyEngine::measure_layout(l).1)
            .unwrap_or(36.0);
        let ic_h = (intro_h + 28.0).max(52.0);
        if cy + ic_h >= sy && cy <= sy + sh {
            ctx.gpu.fill_rounded(sx, cy, card_w, ic_h, 14.0, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.09]);
            ctx.gpu.stroke_rounded(sx, cy, card_w, ic_h, 14.0, 0.85, [ctx.theme.gold[0], ctx.theme.gold[1], ctx.theme.gold[2], 0.30]);
            ctx.gpu.draw_text(intro, sx + 16.0, cy + 12.0, body_w, ic_h - 20.0, FontRole::CairoRegular, 11.4, ctx.theme.text_primary, HAlign::Right, VAlign::Center, true, true);
        }
        cy += ic_h + 12.0;

        let items: [(u8, &str, &str, &str, bool); 5] = [
            (0, "فودافون كاش (Vodafone Cash)", "محفظة محلية • مصر", "01023662469", false),
            (1, "InstaPay (إنستاباي)", "تحويل فوري • مصر", crate::updater::INSTAPAY_SUPPORT_URL, true),
            (2, "USDT (BEP20)", "شبكة BNB Smart Chain (BEP20)", "0xc06a83bdc96a836441de5bd10a61937e120c2e6e", false),
            (3, "ETH (Ethereum)", "شبكة Ethereum الرئيسية", "0xc06a83bdc96a836441de5bd10a61937e120c2e6e", false),
            (4, "BTC (Bitcoin)", "شبكة Bitcoin (SegWit / Taproot)", "bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds", false),
        ];

        for (id, title, subtitle, value, has_open) in items {
            let rh = 72.0;
            if cy + rh >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(sx, cy, card_w, rh, 18.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.06] } else { ctx.theme.pill_fill });
                ctx.gpu.stroke_rounded(sx, cy, card_w, rh, 18.0, if ctx.is_glass_mode { 0.7 } else { 0.85 }, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.10] } else { ctx.theme.border_subtle });

                let btns_w = if has_open { 176.0 } else { 82.0 };
                let text_x = sx + 14.0 + btns_w + 12.0;
                let text_w = (card_w - 28.0 - btns_w - 12.0).max(160.0);

                ctx.gpu.draw_text(title, text_x, cy + 9.0, text_w, 22.0, FontRole::CairoBold, 12.4, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
                let sub_w = 190.0f32.min(text_w * 0.45);
                ctx.gpu.draw_text(subtitle, text_x, cy + 10.0, sub_w, 20.0, FontRole::CairoRegular, 10.0, ctx.theme.text_secondary, HAlign::Left, VAlign::Center, false, true);

                ctx.gpu.fill_rounded(text_x, cy + 36.0, text_w, 26.0, 8.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.07] } else { [0.02, 0.05, 0.09, 0.55] });
                ctx.gpu.stroke_rounded(text_x, cy + 36.0, text_w, 26.0, 8.0, 0.7, ctx.theme.border_subtle);
                ctx.gpu.draw_text(value, text_x + 10.0, cy + 36.0, (text_w - 20.0).max(60.0), 26.0, FontRole::CairoSemiBold, 10.6, ctx.theme.text_primary, HAlign::Left, VAlign::Center, false, false);

                ctx.draw_pill(HitId::CopySupport(id), sx + 14.0, cy + 22.0, 76.0, 28.0, "نسخ", false, true, 10.8, Some("نسخ إلى الحافظة"));
                if has_open {
                    ctx.draw_pill(HitId::OpenSupportLink, sx + 96.0, cy + 22.0, 88.0, 28.0, "فتح الرابط", false, false, 10.6, Some("فتح رابط InstaPay"));
                }
            }
            cy += rh + 10.0;
        }

        let content_h = (cy + 16.0) - start_y;
        state.help_max_scroll = (content_h - sh).max(0.0);
        state.help_scroll_y = state.help_scroll_y.clamp(0.0, state.help_max_scroll);
        ctx.gpu.pop_clip();
        ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Help, sx + sw - 6.0, sy + 4.0, sh - 8.0, state.help_scroll_y, state.help_max_scroll);
        return;
    }

    // 2-column grid for Platform overview on Tab 0, or sectioned cards measured dynamically via DirectWrite
    if state.help_tab == 0 && sw >= 620.0 {
        let col_gap = 12.0;
        let col_w = (card_w - col_gap) * 0.5;
        let col_body_w = col_w - 32.0;
        for pair in cards.chunks(2) {
            let mut row_h = 104.0f32;
            for (_, body) in pair {
                let mh = ctx
                    .gpu
                    .typo
                    .create_layout(body, FontRole::CairoRegular, 11.4, HAlign::Right, VAlign::Top, true, true, col_body_w, 400.0)
                    .as_ref()
                    .map(|l| TypographyEngine::measure_layout(l).1)
                    .unwrap_or(68.0);
                row_h = row_h.max(mh + 54.0);
            }
            for (c_idx, (title, body)) in pair.iter().enumerate() {
                let cx = sx + (1 - c_idx) as f32 * (col_w + col_gap);
                if cy + row_h >= sy && cy <= sy + sh {
                    ctx.gpu.fill_rounded(cx, cy, col_w, row_h, 18.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.06] } else { ctx.theme.pill_fill });
                    ctx.gpu.stroke_rounded(cx, cy, col_w, row_h, 18.0, if ctx.is_glass_mode { 0.7 } else { 0.85 }, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.10] } else { ctx.theme.border_subtle });
                    ctx.gpu.draw_text(title, cx + 16.0, cy + 10.0, col_body_w, 24.0, FontRole::CairoBold, 12.8, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
                    ctx.gpu.draw_text(body, cx + 16.0, cy + 38.0, col_body_w, row_h - 46.0, FontRole::CairoRegular, 11.4, ctx.theme.text_primary, HAlign::Right, VAlign::Top, true, true);
                }
            }
            cy += row_h + 12.0;
        }
    } else {
        for (title, body) in cards {
            let mh = ctx
                .gpu
                .typo
                .create_layout(body, FontRole::CairoRegular, 11.4, HAlign::Right, VAlign::Top, true, true, body_w, 600.0)
                .as_ref()
                .map(|l| TypographyEngine::measure_layout(l).1)
                .unwrap_or(64.0);
            let ch = (mh + 54.0).max(88.0);
            if cy + ch >= sy && cy <= sy + sh {
                ctx.gpu.fill_rounded(sx, cy, card_w, ch, 18.0, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.06] } else { ctx.theme.pill_fill });
                ctx.gpu.stroke_rounded(sx, cy, card_w, ch, 18.0, if ctx.is_glass_mode { 0.7 } else { 0.85 }, if ctx.is_glass_mode { [1.0, 1.0, 1.0, 0.10] } else { ctx.theme.border_subtle });
                ctx.gpu.draw_text(title, sx + 16.0, cy + 10.0, body_w, 24.0, FontRole::CairoBold, 13.0, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
                ctx.gpu.draw_text(body, sx + 16.0, cy + 38.0, body_w, ch - 46.0, FontRole::CairoRegular, 11.4, ctx.theme.text_primary, HAlign::Right, VAlign::Top, true, true);
            }
            cy += ch + 12.0;
        }
    }

    // Keyboard shortcuts table on Tab 0 & Tab 3
    if state.help_tab == 0 || state.help_tab == 3 {
        if cy + 28.0 >= sy && cy <= sy + sh {
            ctx.gpu.draw_text("اختصارات لوحة المفاتيح والتحكم السريع", sx + 4.0, cy, card_w - 8.0, 24.0, FontRole::CairoBold, 12.5, ctx.theme.accent, HAlign::Right, VAlign::Center, false, true);
        }
        cy += 28.0;
        let shortcuts: [(&str, &str); 6] = [
            ("Space", "تشغيل / إيقاف التلاوة"),
            ("← / →", "تقديم أو تأخير ١٠ ثوانٍ (أو تقليب 3D)"),
            ("↑ / ↓", "رفع أو خفض مستوى الصوت"),
            ("F11 / Esc", "تفعيل أو الخروج من وضع ملء الشاشة"),
            ("M", "كتم أو استعادة الصوت"),
            ("كليك يمين", "تحديد حلقة تكرار (أ–ب) على الشريط"),
        ];
        let cols = if card_w < 480.0 { 1usize } else { 2usize };
        let col_gap = 10.0;
        let sc_w = if cols == 1 { card_w } else { (card_w - col_gap) * 0.5 };
        for (idx, (key_lbl, desc)) in shortcuts.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let bx = sx + (cols - 1 - col) as f32 * (sc_w + col_gap);
            let by = cy + row as f32 * 40.0;
            if by + 34.0 >= sy && by <= sy + sh {
                let key_rtl = key_lbl.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
                ctx.gpu.fill_rounded(bx, by, sc_w, 34.0, 10.0, [1.0, 1.0, 1.0, 0.05]);
                if !ctx.is_glass_mode {
                    ctx.gpu.stroke_rounded(bx, by, sc_w, 34.0, 10.0, 0.8, ctx.theme.border_subtle);
                }
                ctx.gpu.fill_rounded(bx + 8.0, by + 5.0, 96.0, 24.0, 7.0, [1.0, 1.0, 1.0, 0.09]);
                ctx.gpu.draw_text(key_lbl, bx + 10.0, by + 5.0, 92.0, 24.0, FontRole::CairoSemiBold, 10.0, ctx.theme.gold, HAlign::Center, VAlign::Center, false, key_rtl);
                ctx.gpu.draw_text(desc, bx + 112.0, by, (sc_w - 124.0).max(40.0), 34.0, FontRole::CairoRegular, 10.8, ctx.theme.text_primary, HAlign::Right, VAlign::Center, false, true);
            }
        }
        let sc_rows = (shortcuts.len() + cols - 1) / cols;
        cy += sc_rows as f32 * 40.0 + 8.0;
    }

    let content_h = (cy + 16.0) - start_y;
    state.help_max_scroll = (content_h - sh).max(0.0);
    state.help_scroll_y = state.help_scroll_y.clamp(0.0, state.help_max_scroll);
    ctx.gpu.pop_clip();
    ctx.draw_scrollbar(crate::ui::state_ui::ScrollArea::Help, sx + sw - 6.0, sy + 4.0, sh - 8.0, state.help_scroll_y, state.help_max_scroll);
}
