use crate::gpu::typography::{FontRole, HAlign, VAlign};
use crate::ui::icons::{draw_icon_animated, IconKind};
use crate::ui::state_ui::{AppUiState, HitId};
use crate::ui::widgets::DrawCtx;

pub fn draw_help_guide_modal(ctx: &mut DrawCtx<'_>, state: &mut AppUiState, w: f32, h: f32) {
    let mw = (w - 84.0).clamp(580.0, 860.0);
    let mh = (h - 76.0).clamp(440.0, 620.0);
    let mx = (w - mw) * 0.5;
    let my = (h - mh) * 0.5;

    ctx.draw_panel_surface(mx, my, mw, mh, 26.0, 26.0, 0.24, 1.0, [-1e4, -1e4, 1e4, 1e4]);
    if ctx.pass_lenses_only {
        return;
    }
    ctx.gpu.fill_rounded(mx, my, mw, mh, 26.0, [0.03, 0.06, 0.11, 0.88]);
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
        mw - 82.0,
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
        "مجاني ١٠٠٪ بلا إعلانات • يدعم Windows (المثبت والنسخة المحمولة)، Android، و Android TV",
        mx + 62.0,
        my + 38.0,
        mw - 82.0,
        18.0,
        FontRole::CairoRegular,
        11.0,
        ctx.theme.text_secondary,
        HAlign::Right,
        VAlign::Center,
        false,
        true,
    );

    // Tabs row
    let tabs: [(u8, &str); 4] = [
        (0, "عن أُنس والمنصات"),
        (1, "إيه اللي شغال أوفلاين؟"),
        (2, "خطوات التثبيت والتحديث"),
        (3, "الأسئلة الشائعة (FAQ)"),
    ];
    let mut tx = mx + mw - 20.0;
    let ty = my + 68.0;
    for (idx, lbl) in tabs {
        let bw = (lbl.chars().count() as f32 * 6.8 + 26.0).clamp(112.0, 180.0);
        tx -= bw;
        ctx.draw_pill(HitId::HelpTabSelect(idx), tx, ty, bw, 30.0, lbl, state.help_tab == idx, false, 11.0, None);
        tx -= 8.0;
    }
    ctx.gpu.draw_line(mx + 18.0, ty + 38.0, mx + mw - 18.0, ty + 38.0, 1.0, ctx.theme.border_subtle);

    // Scrollable Body
    let sx = mx + 22.0;
    let sy = ty + 46.0;
    let sw = mw - 44.0;
    let sh = mh - (sy - my) - 18.0;
    ctx.gpu.push_clip(sx, sy, sw, sh);

    let start_y = sy + 4.0 - state.help_scroll_y;
    let mut cy = start_y;

    let cards: &[(&str, &str)] = match state.help_tab {
        0 => &[
            ("اسم البرنامج وهويته — أُنس | Uns (الإصدار ٢.٢.٠)", "تطبيق قرآني متكامل مجاني ١٠٠٪ بدون أي إعلانات أو تتبع. مصمم بواجهة زجاجية هادئة (Liquid Glass) للخشوع والتدبّر مع قراءة مريحة وتلاوات منتقاة وأصوات طبيعة حقيقية."),
            ("Windows (المثبت + النسخة المحمولة Portable)", "يعمل على Windows 10 / 11 بمعمارية Direct3D11 + Direct2D فائقة السرعة واستهلاك منخفض للذاكرة. يتوفر بصيغة المثبت الرسمي (uns-setup.exe) والنسخة المحمولة (uns-portable.zip) التي لا تحتاج تثبيت وتحفظ بياناتك بجانب الملف."),
            ("Android للموبايل والتابلت (uns-android.apk)", "نسخة مخصصة للهواتف والأجهزة اللوحية بواجهة لمس سريعة، شريط تنقل سفلي واضح، المصحف العادي والمصحف 3D، التزامن الصوتي، الحفظ، الختمة، ومواقيت الصلاة."),
            ("Android TV والشاشات الكبيرة", "واجهة ١٠-أقدام مخصصة للشاشات والريموت (الأسهم ↑↓←→، زر OK، وزر Back)، مع أزرار تشغيل سريع للتلاوة وإذاعة القرآن الكريم ووضع المصحف 3D وملء الشاشة."),
        ],
        1 => &[
            ("يعمل أوفلاين ١٠٠٪ بدون إنترنت", "• نص المصحف الشريف كاملًا (١١٤ سورة / ٦٢٣٦ آية) بالرسم العثماني والبحث الفوري.\n• وضع المصحف 3D بتقليب الصفحات الواقعي (٦٠٤ صفحة / ٣٠ جزء) مع التفسير إذا حُمّل مسبقًا.\n• خطة الختمة اليومية، مُدرّب الحفظ، مواقيت الصلاة، الـ ١٢ صوت طبيعة حقيقي، الثيمات الـ ٨، والخلفيات والصور والفيديوهات المدمجة.\n• كل السور التي حملتها مسبقًا للقارئ المفضل."),
            ("يحتاج اتصالًا بالإنترنت", "• البث المباشر لأكثر من ٤٤٠ قارئ (mp3quran و QuranicAudio).\n• البث المباشر لإذاعة القرآن الكريم من القاهرة.\n• تنزيل سور جديدة أو تحميل التفسير الميسر لأول مرة — وبعدها تبقى متاحة أوفلاين تمامًا."),
        ],
        2 => &[
            ("تثبيت وتحديث Windows", "١) المثبت القياسي: شغّل uns-setup.exe واتبع خطوات الكتاب التفاعلي؛ سيثبت أُنس تلقائيًا في مجلد البرامج ويضيف اختصار سطح المكتب وقائمة ابدأ.\n٢) النسخة المحمولة: فك ضغط uns-portable.zip في أي مجلد أو فلاشة USB وشغّل uns.exe مباشرة (يوجد ملف portable.flag ليحفظ بياناتك داخله).\n٣) التحديث الآمن: شغّل أحدث uns-setup.exe فوق النسخة القديمة — إعداداتك وختمتك وتلاواتك المحملة لا تُمس نهائيًا."),
            ("تثبيت Android (موبايل / تابلت)", "١) نزّل ملف uns-android.apk من صفحة التحميل أو انقله لهاتفك.\n٢) اضغط على الملف، وإذا طلب النظام، فعّل (السماح بالتثبيت من هذا المصدر).\n٣) افتح «أُنس» واستمتع بالمصحف وأصوات الطبيعة فورًا."),
            ("تثبيت على Android TV", "١) نزّل uns-android.apk عبر المتصفح أو انقله بالـ USB أو تطبيق Send Files to TV.\n٢) افتحه من مدير الملفات وثبّته (تأكد من تفعيل السماح بالمصادر غير المعروفة للتطبيق المستخدم).\n٣) سيظهر أيقونة «أُنس» العريضة في قائمة تطبيقات التلفاز، واستخدم أسهم الريموت للتنقل وOK للاختيار وPlay/Pause للتحكم السريع."),
        ],
        _ => &[
            ("هل يوجد أي إعلانات أو اشتراكات في أُنس؟", "لا، البرنامج خالٍ تمامًا من الإعلانات والمشتريات، وكل الميزات الأساسية مفتوحة مجانًا للجميع لوجه الله."),
            ("ليه بعض القراء زمان ماكنوش بيشتغلوا أو الآيات بتتأخر؟", "تم إصلاح نظام الخوادم الاحتياطية ومعالجة إعادة التوجيه (Redirects) وإضافة تزامن تلقائي تقديري موزون لحين تحميل بيانات التوقيت الدقيقة، كما يتم مطابقة ملف صوت القارئ مع توقيت التلاوة لنفس الإصدار."),
            ("إزاي أبدل الخلفيات الحية تلقائيًا؟", "من الإعدادات → معرض المشاهد والخلفيات: فعّل زر «التغيير التلقائي» واختر المدة (من ٣٠ ثانية حتى ١٥ دقيقة)، أو اضغط «تبديل الآن» للتجربة فورًا."),
            ("إزاي أفتح وضع المصحف 3D القديم؟", "اضغط على أيقونة الكتاب المفتوح ثلاثي الأبعاد في الشريط الجانبي (أو استخدم تقليب الصفحة بسحبها أو بالأسهم ← →)."),
        ],
    };

    for (title, body) in cards {
        let lines = body.matches('\n').count() as f32 + 1.0 + (body.chars().count() as f32 / 86.0).ceil();
        let ch = (52.0 + lines * 20.0).clamp(92.0, 230.0);
        if cy + ch >= sy && cy <= sy + sh {
            ctx.gpu.fill_rounded(sx, cy, sw - 14.0, ch, 16.0, ctx.theme.pill_fill);
            ctx.gpu.stroke_rounded(sx, cy, sw - 14.0, ch, 16.0, 0.85, ctx.theme.border_subtle);
            ctx.gpu.draw_text(title, sx + 16.0, cy + 10.0, sw - 46.0, 24.0, FontRole::CairoBold, 13.0, ctx.theme.gold, HAlign::Right, VAlign::Center, false, true);
            ctx.gpu.draw_text(body, sx + 16.0, cy + 38.0, sw - 46.0, ch - 46.0, FontRole::CairoRegular, 11.4, ctx.theme.text_primary, HAlign::Right, VAlign::Top, true, true);
        }
        cy += ch + 10.0;
    }

    let content_h = (cy + 10.0) - start_y;
    state.help_max_scroll = (content_h - sh).max(0.0);
    state.help_scroll_y = state.help_scroll_y.clamp(0.0, state.help_max_scroll);
    ctx.draw_scrollbar(sx + sw - 8.0, sy + 4.0, sh - 8.0, state.help_scroll_y, state.help_max_scroll);
    ctx.gpu.pop_clip();
}
