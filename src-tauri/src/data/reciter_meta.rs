use crate::catalog::classify_reading_metadata;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ReciterEntry {
    pub id: String,
    pub name: String,
    pub style: String,
    pub reciter_key: String,
    pub reading_type: String,
    pub reading_type_label: String,
    pub riwaya: String,
    pub era: String,
    pub era_label: String,
    pub server: String,
    pub fallback_servers: Vec<String>,
    pub surahs: Vec<u16>,
    pub timing_id: Option<i64>,
    pub quran_com_id: Option<u16>,
    pub qa_qari_id: Option<i64>,
    pub qa_file_map: Option<HashMap<u16, String>>,
    pub qf_server: Option<String>,
    pub qf_file_map: Option<HashMap<u16, String>>,
}

#[derive(Debug, Clone)]
pub struct ReciterProfile {
    pub photo_rel: Option<&'static str>,
    pub title: String,
    pub era: String,
    pub bio: String,
}

#[derive(Debug, Clone, Copy)]
struct StaticProfile {
    matches: &'static [&'static str],
    photo: &'static str,
    title: &'static str,
    era: &'static str,
    bio: &'static str,
}

const STATIC_PROFILES: &[StaticProfile] = &[
    StaticProfile { matches: &["الحصري"], photo: "assets/reciters/husary.jpg", title: "شيخ عموم المقارئ المصرية", era: "١٩١٧–١٩٨٠م • مصر", bio: "أول من سجل المصحف المرتل بصوت الإذاعة المصرية (١٩٦١م)، مرجع التجويد وضبط المخارج لكل القراء حول العالم." },
    StaticProfile { matches: &["عبدالباسط", "عبد الباسط"], photo: "assets/reciters/abdulbasit.jpg", title: "صوت السماء والحنجرة الذهبية", era: "١٩٢٧–١٩٨٨م • مصر", bio: "سفير القرآن الكريم بأعذب نفسٍ وأجمل قرار وجواب، صدح في الحرمين والأقصى وأسَرَ القلوب بتلاواته المجودة الخالدة." },
    StaticProfile { matches: &["المنشاوي"], photo: "assets/reciters/minshawi.jpg", title: "الصوت الباكي الخاشع", era: "١٩٢٠–١٩٦٩م • مصر", bio: "قارئ الروحانية والخشوع؛ تميز بنبرة حزينة آسرة تلامس القلوب وتدفع السامع إلى التدبر في معاني الآيات." },
    StaticProfile { matches: &["مصطفى إسماعيل"], photo: "assets/reciters/mustafa.jpg", title: "أستاذ المقامات والأداء", era: "١٩٠٥–١٩٧٨م • مصر", bio: "أمير التلاوة وصاحب المدرسة الفريدة في تنويع المقامات العربية ببراعة وتصوير بديع لمعاني القصص القرآني." },
    StaticProfile { matches: &["الطبلاوي"], photo: "assets/reciters/tablawi.jpg", title: "سلطان القراءات النَّفَسية", era: "١٩٣٤–٢٠٢٠م • مصر", bio: "آخِر عمالقة دولة التلاوة المصرية؛ عُرف بقوة الصوت وطول النَّفَس والانتقال المهيب بين الطبقات." },
    StaticProfile { matches: &["البنا"], photo: "assets/reciters/banna.jpg", title: "صاحب الصوت العذب المتزن", era: "١٩٢٦–١٩٨٥م • مصر", bio: "ركن الإذاعة المصرية الأصيل؛ جمع بين جلال التلاوة ورقة الإحساس مع التزام تام بأصول التجويد." },
    StaticProfile { matches: &["رفعت"], photo: "assets/reciters/muhammad_refaat.jpg", title: "قيثارة السماء ورائد التلاوة الإذاعية", era: "١٨٨٢–١٩٥٠م • مصر", bio: "أحد أعظم أعلام القراءة في التاريخ المعاصر؛ افتتح البث الإذاعي للقرآن عام ١٩٣٤م بصوت خاشع لا يُنسى." },
    StaticProfile { matches: &["السديس"], photo: "assets/reciters/sudais.jpg", title: "إمام وخطيب المسجد الحرام", era: "١٩٨٤م–الآن • السعودية", bio: "أشهر أصوات الحرم المكي في العصر الحديث؛ يأسر الملايين بقوته الجهورية ونبرته المهيبة في ليالي رمضان." },
    StaticProfile { matches: &["الشريم"], photo: "assets/reciters/shuraim.jpg", title: "شريك منبر التراويح بالحرم المكي", era: "١٩٩١م–٢٠٢٢م • السعودية", bio: "إمام المسجد الحرام الذي شكّل مع السديس ذاكرة المصلين العقود الثلاثة الماضية بتلاوة متصلة سريعة الخشوع." },
    StaticProfile { matches: &["العفاسي"], photo: "assets/reciters/afasy.jpg", title: "صوت الترتيل الندي المعاصر", era: "الكويت • إمام المسجد الكبير", bio: "جمع بين الأداء العذب والإتقان الموسوعي للقراءات العشر؛ تلاواته من الأكثر استماعًا في العالم الإسلامي." },
    StaticProfile { matches: &["المعيقلي"], photo: "assets/reciters/muaiqly.jpg", title: "إمام المسجد الحرام الهادئ", era: "السعودية • مكة المكرمة", bio: "صاحب النبرة الصافية الدافئة؛ تلاوته تجمع بين الطمأنينة والترتيل السهل المريح للسمع في الصلاة والقيام." },
    StaticProfile { matches: &["الحذيفي"], photo: "assets/reciters/hudhaify.jpg", title: "شيخ قرّاء المسجد النبوي", era: "السعودية • المدينة المنورة", bio: "إمام المسجد النبوي لعقود؛ عُرف برصانته المدينية الهادئة، وتحكيك الترتيل الواضح المعتمد على الأصول." },
    StaticProfile { matches: &["علي جابر"], photo: "assets/reciters/alijaber.jpg", title: "الصوت الحجازي الخالد", era: "١٩٥٣–٢٠٠٥م • مكة المكرمة", bio: "صاحب التلاوة الحجازية التي لا تُنسى في الحرم المكي خلال الثمانينات؛ هدوء آسر وبحة تقوى تدمع لها العين." },
    StaticProfile { matches: &["محمد أيوب"], photo: "assets/reciters/ayyub.jpg", title: "صاحب المقام الحجازي النبوي", era: "١٩٥٢–٢٠١٦م • المدينة المنورة", bio: "إمام المسجد النبوي الذي أحيا التلاوة الحجازية الأصيلة، وصاحب المصحف المعتمَد في مجمع الملك فهد." },
    StaticProfile { matches: &["الدوسري"], photo: "assets/reciters/dosari.jpg", title: "إمام المسجد الحرام", era: "السعودية • تلاوات خاشعة", bio: "يمزج بين القوة والخشوع والتفكير في الآيات بنبرة مألوفة للقلوب خاصة في سور القصص والأواخر." },
    StaticProfile { matches: &["القطامي"], photo: "assets/reciters/qatami.jpg", title: "الصوت النديّ الروحاني", era: "السعودية • الرياض", bio: "قارئ معاصر يتميز برقّة التلاوة وصدق النبرة في التهجد والقيام، يحببه الشباب لصفاء صوته." },
    StaticProfile { matches: &["الغامدي"], photo: "assets/reciters/ghamdi.jpg", title: "عميد الترتيل الواضح الهادئ", era: "السعودية • المنطقة الشرقية", bio: "مصحفه المرتل رفيق ملايين طلاب العلم والمسافرين حول العالم لوضوح حروفه وتوازنه البديع." },
    StaticProfile { matches: &["العجمي"], photo: "assets/reciters/ajmi.jpg", title: "صاحب النبرة الإيمانية المؤثرة", era: "السعودية • الخبر", bio: "يتميز بأسلوب حزين مؤثر وقوة في التعبير عن معاني الآيات جعلته من أبرز قراء العالم الإسلامي." },
    StaticProfile { matches: &["الجهني"], photo: "assets/reciters/juhany.jpg", title: "إمام المسجد الحرام", era: "السعودية • مكة المكرمة", bio: "نبرة حجازية مهيبة وإمامة متواصلة للحرم المكي بصوت ندي يجمع بين الرصانة والتدبر." },
    StaticProfile { matches: &["البدير"], photo: "assets/reciters/budair.jpg", title: "إمام وخطيب المسجد النبوي", era: "السعودية • المدينة المنورة", bio: "أحد أئمة الحرم النبوي البارزين؛ يتميز بترتيل مطمئن متوازن يبعث السكينة والوقار." },
    StaticProfile { matches: &["بليلة"], photo: "assets/reciters/baleela.jpg", title: "إمام وخطيب المسجد الحرام", era: "السعودية • مكة المكرمة", bio: "تلاوة حجازية متقنة بأداء هادئ متزن في صلوات التراويح والتهجد بالمسجد الحرام." },
    StaticProfile { matches: &["جبريل"], photo: "assets/reciters/jibreel.jpg", title: "شيخ القراء ودعاء القنوت", era: "مصر • القاهرة", bio: "من أشهر قراء مصر المعاصرين في التراويح والإذاعة؛ جمع بين قوة الحضور وروحانية التلاوة الخاشعة." },
    StaticProfile { matches: &["المطرود"], photo: "assets/reciters/matrood.jpg", title: "صوت التلاوات النجدية الخاشعة", era: "السعودية • الرياض", bio: "أسلوب هادئ رخيم قريب من القلب في القراءة المتصلة والمجالس القرآنية." },
    StaticProfile { matches: &["الشاطري"], photo: "assets/reciters/shatri.jpg", title: "تلاوات التراويح الخاشعة", era: "السعودية • جدة", bio: "يمتلك أسلوبًا دافئًا متدرج النبرات يجعل تلاوات السور الطويلة مريحة ومؤثرة للقلب." },
    StaticProfile { matches: &["فارس عباد"], photo: "assets/reciters/abbad.jpg", title: "القارئ اليمني العذب", era: "اليمن • قراءات هادئة", bio: "يُعرف بتلاوته المتأنية الرقراقة ومخارج حروفه الهادئة التي تبعث السكينة في النفوس." },
    StaticProfile { matches: &["إدريس أبكر"], photo: "assets/reciters/abkar.jpg", title: "قارئ الخشوع والعاطفة الإيمانية", era: "السعودية • جامع الشيخ زايد", bio: "يمتاز بتصوير الآيات وإظهار رهبة الوعد والوعيد بصوت دافئ يلامس الوجدان." },
    StaticProfile { matches: &["صوفي"], photo: "assets/reciters/sufi.jpg", title: "إمام القراءات المتواترة", era: "الصومال / قطر • القراءات العشر", bio: "أحد أبرز من جمعوا القراءات المتواترة كالسوسي عن أبي عمرو وخلف عن حمزة بأداء ندي متقن." },
    StaticProfile { matches: &["الكردي"], photo: "assets/reciters/kurdi.jpg", title: "الصوت الكردي الشاب العذب", era: "العراق • تلاوات حديثة", bio: "اشتهر بأدائه الشجي ونبرته العراقية الرخيمة التي جعلت مقاطعه محببة على نطاق واسع." },
    StaticProfile { matches: &["هاني الرفاعي"], photo: "assets/reciters/hani_rifai.jpg", title: "صوت الخشوع والحنين الإيماني", era: "السعودية • جدة", bio: "قارئ متأثر رقيق النبرة؛ تجمع تلاوته بين العذوبة والخشوع العميق في التهجد والمرتل." },
    StaticProfile { matches: &["اللحيدان"], photo: "assets/reciters/luhaidan.jpg", title: "القاضي والقارئ الحجازي المؤثر", era: "السعودية • الرياض", bio: "يمتاز بأداء مؤثر ونبرات حجازية خاشعة تُحيي القلوب في آيات الوعد والوعيد." },
    StaticProfile { matches: &["بو خاطر", "بوخاطر"], photo: "assets/reciters/bukhatir.jpg", title: "القارئ الإماراتي الرقراق", era: "الإمارات • الشارقة", bio: "صوت عذب ندي يجمع بين الخشوع الهادئ وصفاء المقام في التلاوات المرتلة." },
    StaticProfile { matches: &["الأخضر"], photo: "assets/reciters/akhdar.jpg", title: "شيخ القراء بالمسجد النبوي", era: "السعودية • المدينة المنورة", bio: "أحد أعلام الإقراء بالمسجد النبوي وصاحب المصحف المرتل المتقن برواية حفص." },
    StaticProfile { matches: &["الزين محمد"], photo: "assets/reciters/alzain.jpg", title: "صوت التلاوة السودانية العذب", era: "السودان • الخرطوم", bio: "تلاوة متفردة بنبرة سودانية روحانية خاشعة تأسر القلوب في السور الطويلة والقصار." },
    StaticProfile { matches: &["الكلباني"], photo: "assets/reciters/kalbani.jpg", title: "إمام المسجد الحرام الأسبق", era: "السعودية • الرياض", bio: "صوت جهوري رصين وتلاوة مهيبة بأسلوب حجازي متمكن ومخارج واضحة." },
    StaticProfile { matches: &["بصفر"], photo: "assets/reciters/basfar.jpg", title: "إمام وشيخ القراء بجدة", era: "السعودية • جدة", bio: "قارئ متمرس وأستاذ في التلاوة المرتلة الهادئة المضبوطة بأحكام التجويد." },
    StaticProfile { matches: &["المحيسني"], photo: "assets/reciters/muhaisny.jpg", title: "صاحب التلاوة الخاشعة الباكية", era: "السعودية • مكة والرياض", bio: "من رواد التلاوة الحزينة المتأثرة في الحرمين والمساجد الكبرى بتأثير وجداني عميق." },
    StaticProfile { matches: &["الصائغ", "الصايغ"], photo: "assets/reciters/sayegh.jpg", title: "صوت السكينة والترتيل المتقن", era: "السعودية • جدة", bio: "تلاوة مطمئنة بنبرة دافئة واضحة المخارج تناسب التدبر والاستماع المستمر." },
    StaticProfile { matches: &["نبيل الرفاعي"], photo: "assets/reciters/nabil_rifai.jpg", title: "القارئ الرقيق العذب", era: "السعودية • جدة", bio: "أداء حنون هادئ يتميز بالوقار والخشوع والانسياب اللطيف في التلاوة المرتلة." },
    StaticProfile { matches: &["إسلام صبحي", "اسلام صبحي"], photo: "assets/reciters/qf_islam-sobhi-eg.jpg", title: "الصوت الندي الهادئ", era: "مصر • المنوفية", bio: "من أكثر القراء الشباب استماعًا وحبًا للقلوب في التلاوات الخاشعة المريحة للأعصاب." },
    StaticProfile { matches: &["عبدالرحمن مسعد", "عبد الرحمن مسعد"], photo: "assets/reciters/qf_abdul-rahman-mossad-eg.jpg", title: "صوت السكينة والصفاء الروحي", era: "مصر • تلاوات خاشعة", bio: "صوت شجي هادئ يأسر الوجدان في سور الفجر والنجم والملك والمؤمنون." },
    StaticProfile { matches: &["عمر هشام العربي"], photo: "assets/reciters/qf_omar-hisham-al-arabi-eg.jpg", title: "الترتيل الهادئ العذب", era: "مصر • تلاوات معاصرة", bio: "أسلوب متفرد بنبرة ندية هادئة تساعد على التدبر والخشوع في القراءة." },
    StaticProfile { matches: &["عمر بن ضياء الدين"], photo: "assets/reciters/qf_omar-bn-diaaaldeen-eg.jpg", title: "القارئ الشاب المتقن", era: "مصر • أصوات معاصرة", bio: "صوت دافئ نقي يتميز بسلاسة الأداء واتزان الأحكام وحضور القلب." },
    StaticProfile { matches: &["نورين محمد صديق"], photo: "assets/reciters/qf_noreen-muhammad-siddiq-sd.jpg", title: "صوت السودان الروحاني الأصيل", era: "السودان • أم درمان", bio: "تلاوة متفردة بقراءة الدوري عن أبي عمرو ونبرة صادقة رحيمة تلامس القلوب." },
    StaticProfile { matches: &["أحمد النفيس"], photo: "assets/reciters/qf_ahmad-al-nufais-kw.jpg", title: "إمام المسجد الكبير", era: "الكويت • التلاوات العذبة", bio: "صوت مطمئن متوازن بين العذوبة ووقار الإمامة والخشوع." },
    StaticProfile { matches: &["وديع اليماني", "وديع اليمني"], photo: "assets/reciters/qf_wadi-al-yamani-ye.jpg", title: "القارئ الخاشع الهادئ", era: "اليمن • الكويت", bio: "يمتاز بتلاواته الرقيقة وأدائه الصافي في قيام الليل والمصحف المرتل." },
    StaticProfile { matches: &["خالد الجليل"], photo: "assets/reciters/qf_khalid-al-jileel-sa.jpg", title: "إمام جامع الملك خالد", era: "السعودية • الرياض", bio: "نبرة نجدية مهيبة مؤثرة تشتهر بروحانيتها العالية في ليالي التراويح والتهجد." },
    StaticProfile { matches: &["عبدالعزيز سحيم", "عبد العزيز سحيم"], photo: "assets/reciters/qf_abdulaziz-al-sheim-dz.jpg", title: "الصوت المغاربي العذب", era: "الجزائر • تلاوات خاشعة", bio: "من أندى الأصوات الجزائرية المعاصرة؛ يجمع بين الحنين الروحاني وصفاء الأداء." },
    StaticProfile { matches: &["عبيدة موفق"], photo: "assets/reciters/qf_obaida-muafaq-iq.jpg", title: "القارئ العراقي المتقن", era: "العراق • الموصل", bio: "تلاوة عراقية شجية مطمئنة بنبرات خشوع متوازنة وحسن أداء." },
];

const EXTRA_PHOTOS: &[(&str, &str)] = &[
    ("محمد عبدالكريم", "assets/reciters/r_4b251056.jpg"),
    ("مصطفى رعد العزاوي", "assets/reciters/r_7120cb49.jpg"),
    ("العيون الكوشي", "assets/reciters/r_c2344bce.jpg"),
    ("جمال شاكر عبدالله", "assets/reciters/r_a5bf262e.jpg"),
    ("محمد رشاد الشريف", "assets/reciters/r_d26e0970.jpg"),
    ("إبراهيم الجبرين", "assets/reciters/r_1b360ddd.jpg"),
    ("خالد القحطاني", "assets/reciters/r_a5234cf1.jpg"),
    ("خالد عبدالكافي", "assets/reciters/r_9d212fba.jpg"),
    ("داود حمزة", "assets/reciters/r_0deeb0a0.jpg"),
    ("حسن صالح", "assets/reciters/r_79b67dae.jpg"),
    ("زكي داغستاني", "assets/reciters/r_d3dc08f3.jpg"),
    ("صلاح الهاشم", "assets/reciters/r_52748fec.jpg"),
    ("شيرزاد عبدالرحمن طاهر", "assets/reciters/r_5028c8fe.jpg"),
    ("أحمد سعود", "assets/reciters/r_b9a07450.jpg"),
    ("عادل ريان", "assets/reciters/r_8c447b77.jpg"),
    ("عمر القزابري", "assets/reciters/r_05bb74c8.jpg"),
    ("أحمد نعينع", "assets/reciters/r_b5046534.jpg"),
    ("مصطفى العزاوي", "assets/reciters/r_f25fa34c.jpg"),
    ("محمد حسان", "assets/reciters/r_223fb664.jpg"),
    ("صابر عبدالحكم", "assets/reciters/r_4b612a6c.jpg"),
    ("صالح آل طالب", "assets/reciters/r_b598c492.jpg"),
    ("عبدالبارئ الثبيتي", "assets/reciters/r_3c76c3c2.jpg"),
    ("عبدالعزيز الأحمد", "assets/reciters/r_3bb96f91.jpg"),
    ("عبدالله خياط", "assets/reciters/r_0bde6393.jpg"),
    ("عبدالمحسن القاسم", "assets/reciters/r_c01e572e.jpg"),
    ("عبدالهادي أحمد كناكري", "assets/reciters/r_838170ad.jpg"),
    ("عبدالولي الأركاني", "assets/reciters/r_0af710e5.jpg"),
    ("عماد زهير حافظ", "assets/reciters/r_11303bdf.jpg"),
    ("أحمد صابر", "assets/reciters/r_1df0e4ca.jpg"),
    ("فهد الكندري", "assets/reciters/r_756dd3ec.jpg"),
    ("هزاع البلوشي", "assets/reciters/hazza.jpg"),
    ("يونس اسويلص", "assets/reciters/qf_younes-souilass-ma.jpg"),
    ("يوسف الدغوش", "assets/reciters/qf_youssef-edghouch-ma.jpg"),
    ("أيمن رشدي سويد", "assets/reciters/qf_ayman-rushdi-suwaid-sy.jpg"),
    ("محمد أيوب عاصف", "assets/reciters/qf_mohammad-ayyub-asif-gb.jpg"),
    ("فاتح سفرجيك", "assets/reciters/qf_fatih-seferagic-us.jpg"),
    ("عبدالرحمن الزواوي", "assets/reciters/qf_abdelrahman-el-zwawy-eg.jpg"),
    ("عبدالباسط قوبيلوف", "assets/reciters/qf_abdulbasit-qobilov-uz.jpg"),
    ("عبدالله البخاري", "assets/reciters/qf_abdullah-bukhari-in.jpg"),
    ("أحمد ماغوميدكاميلوف", "assets/reciters/qf_ahmad-magomedkamilov-ru-da.jpg"),
    ("أحمد كاسب", "assets/reciters/qf_ahmed-kaseb-eg.jpg"),
    ("علاء عقل", "assets/reciters/qf_alaa-aqel-eg.jpg"),
    ("عليجون فيض الله", "assets/reciters/qf_alijon-fayzulloh-uz.jpg"),
    ("أربي الشيشاني", "assets/reciters/qf_arbi-ash-shishani-ru-ce.jpg"),
    ("دانيور فايز", "assets/reciters/qf_doniyor-fayz-uz.jpg"),
    ("حاتم فريد الواعر", "assets/reciters/qf_hatem-fareed-al-waer-eg.jpg"),
    ("إخلاص صالح", "assets/reciters/qf_ihlas-salih-kz.jpg"),
    ("مهدي الشيشاني", "assets/reciters/qf_mahdi-ash-shishani-ru-ce.jpg"),
    ("محمدلائق أمينوف", "assets/reciters/qf_muhammadloiq-aminov-uz.jpg"),
    ("صراط الله راؤوبوف", "assets/reciters/qf_siratullo-raupov-tj.jpg"),
    ("إرغين كوماروف", "assets/reciters/qf_yergen-kumarov-kz.jpg"),
    ("إركنبيك شوكاي", "assets/reciters/qf_yerkinbek-shoqai-kz.jpg"),
];

pub fn normalize_reciter_search(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}') {
            continue;
        }
        let m = match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' | 'ئ' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            _ => c,
        };
        out.push(m);
    }
    out.replace("عبد ال", "عبدال").split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn get_reciter_base_key(name: &str) -> String {
    let mut s = name.trim().to_string();
    for p in ["الشيخ ", "شيخ ", "الدكتور ", "د. ", "القارئ "] {
        if let Some(rest) = s.strip_prefix(p) {
            s = rest.to_string();
            break;
        }
    }
    normalize_reciter_search(&s).replace("عبد ", "عبد")
}

pub fn get_reciter_profile(reciter: &ReciterEntry) -> ReciterProfile {
    let norm = normalize_reciter_search(&reciter.name);
    let matched = STATIC_PROFILES
        .iter()
        .find(|p| p.matches.iter().any(|m| norm.contains(&normalize_reciter_search(m))));

    let photo_rel = matched.map(|p| p.photo).or_else(|| {
        EXTRA_PHOTOS.iter().find_map(|(m, path)| {
            let mk = normalize_reciter_search(m);
            if norm == mk || (mk.chars().count() >= 6 && norm.contains(&mk)) {
                Some(*path)
            } else {
                None
            }
        })
    });

    let title = matched
        .map(|m| m.title.to_string())
        .unwrap_or_else(|| reciter.reading_type_label.clone());
    let era = matched
        .map(|m| m.era.to_string())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| {
            if !reciter.era_label.is_empty() {
                reciter.era_label.clone()
            } else {
                "تسجيل صوتي متقن".to_string()
            }
        });
    let bio = matched
        .map(|m| m.bio.to_string())
        .unwrap_or_else(|| {
            format!(
                "تلاوة {} برواية {}، بأداء واضح ومتصل للتدبر والاستماع الهادئ.",
                reciter.reading_type_label, reciter.riwaya
            )
        });

    ReciterProfile {
        photo_rel,
        title,
        era,
        bio,
    }
}

pub fn get_variant_short_label(reciter: &ReciterEntry) -> String {
    let s = reciter.style.as_str();
    let rw = if reciter.riwaya.is_empty() { "حفص عن عاصم" } else { &reciter.riwaya };
    let rt = reciter.reading_type.as_str();
    let is_qf = reciter.id.starts_with("qf_") || s.contains("Quranify");
    let qf_tag = if is_qf { " (Quranify)" } else { "" };

    match rt {
        "muallim" => {
            if s.contains("أطفال") || s.contains("اطفال") { format!("المعلم للأطفال{qf_tag}") }
            else if s.contains("القصر") { format!("المعلم بالقصر{qf_tag}") }
            else { format!("المصحف المعلم{qf_tag}") }
        }
        "mujawwad" => {
            if rw != "حفص عن عاصم" {
                format!("مجود • {}{qf_tag}", rw.split(" عن ").next().unwrap_or(rw))
            } else if s.contains("التوسط") {
                format!("المجود بالتوسط{qf_tag}")
            } else if reciter.qa_qari_id.is_some() {
                format!("المصحف المجود (أرشيف){qf_tag}")
            } else {
                format!("المصحف المجود{qf_tag}")
            }
        }
        "taraweeh" => {
            if !reciter.era_label.is_empty() {
                format!("تراويح • {}{qf_tag}", reciter.era_label)
            } else if !s.is_empty() {
                format!("{s}{qf_tag}")
            } else {
                format!("تراويح{qf_tag}")
            }
        }
        "special" => {
            if s.contains("الإذاعة") { format!("تسجيل الإذاعة{qf_tag}") }
            else if s.contains("1967") || s.contains("1387") { format!("تسجيل ١٩٦٧م{qf_tag}") }
            else if s.contains("الأستوديو") || s.contains("ستديو") { format!("تسجيل الأستوديو{qf_tag}") }
            else if s.contains("مميزة") { format!("تلاوة مميزة{qf_tag}") }
            else if !reciter.era_label.is_empty() {
                format!("{} ({}){qf_tag}", s.split('—').next().unwrap_or(s).trim(), reciter.era_label)
            } else {
                s.to_string()
            }
        }
        _ => {
            if rw != "حفص عن عاصم" {
                if s.contains("الأزرق") { format!("ورش (الأزرق){qf_tag}") }
                else if s.contains("الأصبهاني") { format!("ورش (الأصبهاني){qf_tag}") }
                else if s.contains("أبي نشيط") { format!("قالون (أبي نشيط){qf_tag}") }
                else if s.contains("بالقصر") { format!("قالون بالقصر{qf_tag}") }
                else if reciter.qa_qari_id.is_some() { format!("{rw} (أرشيف)") }
                else { format!("{rw}{qf_tag}") }
            } else {
                let archive = if is_qf {
                    " (Quranify)"
                } else if reciter.qa_qari_id.is_some() && reciter.era_label.is_empty() {
                    " (أرشيف)"
                } else {
                    ""
                };
                if s.contains("جودة أستوديو") { format!("مرتل • أستوديو{qf_tag}") }
                else if reciter.qa_qari_id.is_some() && !reciter.era_label.is_empty() { format!("مرتل • {}", reciter.era_label) }
                else { format!("حفص • مرتل{archive}") }
            }
        }
    }
}

pub fn normalize_legacy_reciter_id(id: &str) -> String {
    match id.trim() {
        "cur_islam_sobhi" => "253_253".to_string(),
        other => other.to_string(),
    }
}

pub fn is_valid_quran_com_id(id: u16) -> bool {
    matches!(id, 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 12 | 97 | 161 | 168)
}

pub fn match_quran_com_id(name: &str, style: &str) -> Option<u16> {
    let key = get_reciter_base_key(name);
    if style.contains("تراويح")
        || style.contains("القديمة")
        || style.contains("كاليفورنيا")
        || style.contains("المتصلة")
        || style.contains("1967")
        || style.contains("1387")
        || style.contains("الإذاعة")
    {
        return None;
    }
    let is_non_hafs = style.contains("ورش")
        || style.contains("قالون")
        || style.contains("الدوري")
        || style.contains("السوسي")
        || style.contains("شعبة")
        || style.contains("خلف")
        || style.contains("البزي")
        || style.contains("قنبل")
        || style.contains("هشام")
        || style.contains("ابن ذكوان")
        || style.contains("يعقوب")
        || style.contains("أبي جعفر");
    if is_non_hafs
        || (!style.contains("حفص")
            && !style.contains("المعلم")
            && !style.contains("أطفال")
            && !style.contains("اطفال"))
    {
        return None;
    }
    if key.contains("الحصري") {
        if style.contains("المعلم") {
            return Some(12);
        }
        if style.contains("مرتل") && !style.contains("المجود") && !style.contains("مجود") {
            return Some(6);
        }
    }
    if key.contains("المنشاوي") {
        if style.contains("أطفال") || style.contains("اطفال") {
            return Some(168);
        }
        if style.contains("المجود") || style.contains("مجود") {
            return Some(8);
        }
        if style.contains("مرتل") {
            return Some(9);
        }
    }
    if key.contains("عبدالباسط") {
        if style.contains("المجود") || style.contains("مجود") {
            return Some(1);
        }
        if style.contains("مرتل") {
            return Some(2);
        }
    }
    if key.contains("العفاسي") && style.contains("مرتل") {
        return Some(7);
    }
    if key.contains("الشريم") && style.contains("مرتل") {
        return Some(10);
    }
    if key.contains("السديس") && style.contains("مرتل") {
        return Some(3);
    }
    if key.contains("الشاطري") && style.contains("مرتل") {
        return Some(4);
    }
    if key.contains("هاني الرفاعي") && style.contains("مرتل") {
        return Some(5);
    }
    if key.contains("ياسر الدوسري") && style.contains("مرتل") {
        return Some(97);
    }
    if key.contains("الطنيجي") && style.contains("مرتل") {
        return Some(161);
    }
    None
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawReciter {
    id: String,
    name: String,
    #[serde(default)]
    style: String,
    #[serde(default)]
    server: String,
    #[serde(default)]
    fallback_servers: Vec<String>,
    #[serde(default)]
    surahs: Vec<u16>,
    #[serde(default)]
    timing_id: Option<i64>,
    #[serde(default)]
    quran_com_id: Option<u16>,
    #[serde(default)]
    qa_qari_id: Option<i64>,
    #[serde(default)]
    qa_file_map: Option<HashMap<String, String>>,
    #[serde(default)]
    qf_server: Option<String>,
    #[serde(default)]
    qf_file_map: Option<HashMap<String, String>>,
    #[serde(default)]
    reading_type: String,
    #[serde(default)]
    reading_type_label: String,
    #[serde(default)]
    riwaya: String,
    #[serde(default)]
    era: String,
    #[serde(default)]
    era_label: String,
}

pub fn parse_catalog_value(val: Value) -> Vec<ReciterEntry> {
    let mut out = Vec::new();
    let Some(arr) = val.as_array() else {
        return out;
    };
    for item in arr {
        if let Ok(raw) = serde_json::from_value::<RawReciter>(item.clone()) {
            let (def_rt, def_rt_label, def_rw) = classify_reading_metadata(&raw.style, None, raw.qa_qari_id);
            let reading_type = if raw.reading_type.is_empty() { def_rt.to_string() } else { raw.reading_type };
            let reading_type_label = if raw.reading_type_label.is_empty() { def_rt_label.to_string() } else { raw.reading_type_label };
            let riwaya = if raw.riwaya.is_empty() { def_rw.to_string() } else { raw.riwaya };
            let qcom = raw
                .quran_com_id
                .filter(|&id| is_valid_quran_com_id(id))
                .or_else(|| {
                    if raw.qa_qari_id.is_some() {
                        None
                    } else {
                        match_quran_com_id(&raw.name, &raw.style)
                    }
                });
            let file_map = raw.qa_file_map.map(|m| {
                m.into_iter()
                    .filter_map(|(k, v)| k.parse::<u16>().ok().map(|num| (num, v)))
                    .collect()
            });
            let qf_map = raw.qf_file_map.map(|m| {
                m.into_iter()
                    .filter_map(|(k, v)| k.parse::<u16>().ok().map(|num| (num, v)))
                    .collect()
            });
            out.push(ReciterEntry {
                reciter_key: get_reciter_base_key(&raw.name),
                id: raw.id,
                name: raw.name,
                style: raw.style,
                reading_type,
                reading_type_label,
                riwaya,
                era: raw.era,
                era_label: raw.era_label,
                server: raw.server,
                fallback_servers: raw.fallback_servers,
                surahs: raw.surahs,
                timing_id: raw.timing_id,
                quran_com_id: qcom,
                qa_qari_id: raw.qa_qari_id,
                qa_file_map: file_map,
                qf_server: raw.qf_server,
                qf_file_map: qf_map,
            });
        }
    }
    out
}

pub fn fallback_reciters() -> Vec<ReciterEntry> {
    let all: Vec<u16> = (1..=114).collect();
    let entries = vec![
        ("118_118", "محمود خليل الحصري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/", all.clone(), Some(118), Some(6), None),
        ("123_123", "مشاري العفاسي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "2000s", "الألفينات", "https://cdn.mp3quran.net/audio/mishary-alafasy/r1/", all.clone(), Some(123), Some(7), None),
        ("112_112", "محمد صديق المنشاوي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/muhammad-minshawi/r1/", all.clone(), Some(112), Some(9), None),
        ("112_113", "محمد صديق المنشاوي", "حفص عن عاصم - المصحف المجود", "mujawwad", "المصحف المجود (التجويد)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/muhammad-minshawi/r2/", all.clone(), None, Some(8), None),
        ("112_10924", "محمد صديق المنشاوي", "حفص عن عاصم - تسجيل عام 1387 هـ - 1967م", "special", "تسجيلات إذاعية ونادرة", "حفص عن عاصم", "classic", "١٩٦٧م • ١٣٨٧هـ", "https://cdn.mp3quran.net/audio/muhammad-minshawi/r4/", all.clone(), None, None, None),
        ("51_51", "عبدالباسط عبدالصمد", "حفص عن عاصم - المصحف المجود", "mujawwad", "المصحف المجود (التجويد)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r1/", all.clone(), Some(51), Some(1), None),
        ("51_53", "عبدالباسط عبدالصمد", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r3/", all.clone(), Some(53), Some(2), None),
        ("92_92", "ياسر الدوسري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "modern", "حديث", "https://cdn.mp3quran.net/audio/yasser-dosari/r1/", all.clone(), Some(92), Some(97), None),
        ("86_86", "ناصر القطامي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "modern", "حديث", "https://cdn.mp3quran.net/audio/nasser-qatami/r1/", all.clone(), Some(86), None, None),
        ("31_31", "سعود الشريم", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "كلاسيكيات الحرمين", "https://cdn.mp3quran.net/audio/saud-shuraim/r1/", all.clone(), Some(31), Some(10), None),
        ("54_54", "عبدالرحمن السديس", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "كلاسيكيات الحرمين", "https://cdn.mp3quran.net/audio/abdulrahman-sudais/r1/", all.clone(), Some(54), Some(3), None),
        ("102_102", "ماهر المعيقلي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "2000s", "الألفينات", "https://cdn.mp3quran.net/audio/maher-muaiqly/r1/", all.clone(), None, None, None),
        ("12_12", "إدريس أبكر", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "modern", "حديث", "https://cdn.mp3quran.net/audio/idrees-abkar/r1/", all.clone(), Some(12), None, None),
        ("253_253", "إسلام صبحي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "recent", "معاصر", "https://cdn.mp3quran.net/audio/islam-sobhi/r1/", all.clone(), None, None, None),
        ("30_30", "سعد الغامدي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "عميد الترتيل", "https://cdn.mp3quran.net/audio/saad-ghamdi/r1/", all.clone(), Some(30), None, None),
        ("4_4", "أبو بكر الشاطري", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "2000s", "الألفينات", "https://cdn.mp3quran.net/audio/abubakr-shatri/r1/", all.clone(), Some(4), Some(4), None),
        ("89_89", "هاني الرفاعي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "2000s", "الألفينات", "https://cdn.mp3quran.net/audio/hani-rifai/r1/", all.clone(), Some(89), Some(5), None),
        ("106_106", "محمد الطبلاوي", "حفص عن عاصم - مرتل", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "classic", "الزمن الذهبي", "https://cdn.mp3quran.net/audio/muhammad-tablawi/r1/", all.clone(), Some(106), None, None),
        ("qa_156", "سعود الشريم", "تسجيلات الحرم القديمة", "taraweeh", "تراويح والحرمين", "حفص عن عاصم", "classic", "١٩٩٢–٢٠٠٥م", "https://download.quranicaudio.com/quran/sa3ood_al-shuraym/older/", all.clone(), None, None, Some(156)),
        ("qa_95", "مشاري العفاسي", "تراويح كاليفورنيا ١٤٣٠هـ", "taraweeh", "تراويح والحرمين", "حفص عن عاصم", "2000s", "٢٠٠٩م • ١٤٣٠هـ", "https://download.quranicaudio.com/quran/mishaari_california/", all.clone(), None, None, Some(95)),
        ("qa_159", "ماهر المعيقلي", "إصدار ١٤٤٠هـ الحديث", "special", "تسجيلات إذاعية ونادرة", "حفص عن عاصم", "modern", "٢٠١٩م • ١٤٤٠هـ", "https://download.quranicaudio.com/quran/maher_almu3aiqly/year1440/", all.clone(), None, None, Some(159)),
        ("qa_137", "عبدالرشيد صوفي", "رواية السوسي — إصدار ٢٠٢٠", "special", "تسجيلات إذاعية ونادرة", "السوسي عن أبي عمرو", "modern", "٢٠٢٠م", "https://download.quranicaudio.com/quran/abdurrashid_sufi_soosi_2020/", all.clone(), None, None, Some(137)),
        ("cur_omar_hisham", "عمر هشام العربي", "الترتيل الهادئ الخاشع — ٧١ سورة", "murattal", "المصحف المرتل (الترتيل)", "حفص عن عاصم", "modern", "تلاوات هادئة معاصرة", "https://archive.org/download/alfirdwsiy1433_gmail_116_201457447457577457472477245747457777/", vec![1,12,14,16,17,18,19,20,22,25,32,36,40,44,49,50,51,52,53,54,55,56,58,59,61,62,66,67,68,69,70,71,72,73,75,76,77,78,79,80,81,82,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,109,110,111,112,113,114], None, None, None),
    ];
    entries
        .into_iter()
        .map(|(id, name, style, rt, rtl, rw, era, eral, srv, surahs, tid, qcom, qa)| ReciterEntry {
            id: id.into(),
            name: name.into(),
            style: style.into(),
            reciter_key: get_reciter_base_key(name),
            reading_type: rt.into(),
            reading_type_label: rtl.into(),
            riwaya: rw.into(),
            era: era.into(),
            era_label: eral.into(),
            server: srv.into(),
            fallback_servers: match id {
                "118_118" => vec![
                    "https://server13.mp3quran.net/husr/".into(),
                    "https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/".into(),
                ],
                "123_123" => vec![
                    "https://server8.mp3quran.net/afs/".into(),
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/".into(),
                    "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/".into(),
                ],
                "112_112" => vec![
                    "https://server10.mp3quran.net/minsh/".into(),
                    "https://download.quranicaudio.com/qdc/siddiq_minshawi/murattal/".into(),
                ],
                "112_113" => vec![
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.muhammadsiddiqalminshawimujawwad/".into(),
                    "https://download.quranicaudio.com/qdc/siddiq_minshawi/mujawwad/".into(),
                ],
                "112_10924" => vec!["https://server10.mp3quran.net/minsh/".into()],
                "51_51" => vec![
                    "https://server7.mp3quran.net/basit/Almusshaf-Al-Mojawwad/".into(),
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.abdulbasitmujawwad/".into(),
                ],
                "51_53" => vec![
                    "https://server7.mp3quran.net/basit/".into(),
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.abdulbasitmurattal/".into(),
                ],
                "92_92" => vec![
                    "https://server11.mp3quran.net/yasser/".into(),
                    "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/4/".into(),
                ],
                "86_86" => vec![
                    "https://server6.mp3quran.net/qtm/".into(),
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.nasseralqatami/".into(),
                    "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/3/".into(),
                ],
                "31_31" => vec![
                    "https://server7.mp3quran.net/shur/".into(),
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.saudalshuraim/".into(),
                ],
                "54_54" => vec!["https://server11.mp3quran.net/sds/".into()],
                "102_102" => vec!["https://server12.mp3quran.net/maher/".into()],
                "12_12" => vec!["https://server6.mp3quran.net/abkr/".into()],
                "4_4" => vec![
                    "https://server11.mp3quran.net/shatri/".into(),
                    "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/2/".into(),
                ],
                "89_89" => vec![
                    "https://server8.mp3quran.net/hani/".into(),
                    "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/5/".into(),
                ],
                "106_106" => vec![
                    "https://cdn.islamic.network/quran/audio-surah/128/ar.mohamedtablawi/".into(),
                ],
                "cur_omar_hisham" => vec!["https://archive.org/download/omar-hisham-al-arabi/".into()],
                _ => Vec::new(),
            },
            surahs,
            timing_id: tid,
            quran_com_id: qcom,
            qa_qari_id: qa,
            qa_file_map: None,
            qf_server: None,
            qf_file_map: None,
        })
        .collect()
}

/// Formats a Surah MP3 URL for any supported hosting platform:
/// - `{surah:03}` / `{surah}` explicit templates
/// - Unpadded (`1.mp3`): `cdn.islamic.network/quran/audio-surah/`, `Quran-Audio-Chapters/`, `download.quranicaudio.com/qdc/`
/// - Zero-padded 3-digit (`001.mp3`): `mp3quran.net`, `download.quranicaudio.com/quran/`, `archive.org`
pub fn format_surah_url(server_or_template: &str, surah: u16) -> String {
    let trimmed = server_or_template.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains("{surah:03}") {
        return trimmed.replace("{surah:03}", &format!("{surah:03}"));
    }
    if trimmed.contains("{surah}") {
        return trimmed.replace("{surah}", &surah.to_string());
    }
    let base = if trimmed.ends_with('/') {
        trimmed.to_string()
    } else {
        format!("{trimmed}/")
    };
    let use_unpadded = base.contains("cdn.islamic.network/quran/audio-surah/")
        || base.contains("The-Quran-Project/Quran-Audio-Chapters/")
        || base.contains("download.quranicaudio.com/qdc/");
    if use_unpadded {
        format!("{base}{surah}.mp3")
    } else {
        format!("{base}{surah:03}.mp3")
    }
}

pub fn build_surah_urls(reciter: &ReciterEntry, surah: u16) -> Vec<String> {
    let mut urls = Vec::new();
    let mut push = |u: String| {
        if !u.is_empty() && !urls.contains(&u) {
            urls.push(u);
        }
    };
    if let Some(map) = &reciter.qa_file_map {
        if let Some(file) = map.get(&surah) {
            let base = if reciter.server.ends_with('/') {
                reciter.server.clone()
            } else {
                format!("{}/", reciter.server)
            };
            push(format!("{base}{file}"));
        }
    }
    if !reciter.server.contains("media.quranify.pro") {
        push(format_surah_url(&reciter.server, surah));
    }
    for srv in &reciter.fallback_servers {
        if !srv.contains("media.quranify.pro") {
            push(format_surah_url(srv, surah));
        }
    }
    if let (Some(qf_srv), Some(qf_map)) = (&reciter.qf_server, &reciter.qf_file_map) {
        if let Some(file) = qf_map.get(&surah) {
            let base = if qf_srv.ends_with('/') {
                qf_srv.clone()
            } else {
                format!("{qf_srv}/")
            };
            push(format!("{base}{file}"));
        }
    }
    urls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fallback_reciters_verified_ids_and_pairings() {
        let recs = fallback_reciters();
        let husary = recs.iter().find(|r| r.id == "118_118").unwrap();
        assert_eq!(husary.timing_id, Some(118));
        assert_eq!(husary.quran_com_id, Some(6));
        assert!(husary.server.contains("cdn.mp3quran.net/audio/mahmoud-husary/r1/"));

        let minshawi_murattal = recs.iter().find(|r| r.id == "112_112").unwrap();
        assert_eq!(minshawi_murattal.reading_type, "murattal");
        assert_eq!(minshawi_murattal.timing_id, Some(112));
        assert_eq!(minshawi_murattal.quran_com_id, Some(9));
        assert!(minshawi_murattal.server.contains("muhammad-minshawi/r1/"));

        let minshawi_mujawwad = recs.iter().find(|r| r.id == "112_113").unwrap();
        assert_eq!(minshawi_mujawwad.reading_type, "mujawwad");
        assert_eq!(minshawi_mujawwad.timing_id, None);
        assert_eq!(minshawi_mujawwad.quran_com_id, Some(8));
        assert!(minshawi_mujawwad.server.contains("muhammad-minshawi/r2/"));

        let abkar = recs.iter().find(|r| r.id == "12_12").unwrap();
        assert!(abkar.name.contains("إدريس أبكر"));
        assert_eq!(abkar.timing_id, Some(12));
        assert!(recs.iter().all(|r| r.id != "159_159"));

        let islam = recs.iter().find(|r| r.id == "253_253").unwrap();
        assert!(islam.name.contains("إسلام صبحي"));
        assert!(islam.server.contains("islam-sobhi/r1/"));
        assert!(recs.iter().all(|r| r.id != "cur_islam_sobhi"));

        let basit_murattal = recs.iter().find(|r| r.id == "51_53").unwrap();
        assert_eq!(basit_murattal.timing_id, Some(53));
        assert_eq!(basit_murattal.quran_com_id, Some(2));
    }

    #[test]
    fn test_match_quran_com_id_and_legacy_normalization() {
        assert_eq!(match_quran_com_id("محمد صديق المنشاوي", "حفص عن عاصم - مرتل"), Some(9));
        assert_eq!(match_quran_com_id("محمد صديق المنشاوي", "حفص عن عاصم - المصحف المجود"), Some(8));
        assert_eq!(match_quran_com_id("عبدالباسط عبدالصمد", "ورش عن نافع - مرتل"), None);
        assert_eq!(match_quran_com_id("عبدالباسط عبدالصمد", "حفص عن عاصم - مرتل"), Some(2));
        assert_eq!(match_quran_com_id("محمود خليل الحصري", "المصحف المعلم"), Some(12));

        assert_eq!(normalize_legacy_reciter_id("cur_islam_sobhi"), "253_253");
        assert_eq!(normalize_legacy_reciter_id("118_118"), "118_118");
        assert_eq!(normalize_legacy_reciter_id("159_159"), "159_159");

        // Ensure 173 (broken streaming endpoint) is stripped when parsing catalog JSON
        let parsed = parse_catalog_value(serde_json::json!([{
            "id": "123_999",
            "name": "مشاري العفاسي",
            "style": "تلاوة متصلة",
            "server": "https://cdn.mp3quran.net/audio/mishary-alafasy/r1/",
            "surahs": [1],
            "quranComId": 173
        }]));
        assert_eq!(parsed[0].quran_com_id, None);
    }

    #[test]
    fn test_format_surah_url_padded_vs_unpadded() {
        assert_eq!(
            format_surah_url("https://cdn.mp3quran.net/audio/mahmoud-husary/r1/", 1),
            "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/001.mp3"
        );
        assert_eq!(
            format_surah_url("https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/", 1),
            "https://cdn.islamic.network/quran/audio-surah/128/ar.alafasy/1.mp3"
        );
        assert_eq!(
            format_surah_url("https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/", 18),
            "https://raw.githubusercontent.com/The-Quran-Project/Quran-Audio-Chapters/main/Data/1/18.mp3"
        );
        assert_eq!(
            format_surah_url("https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/", 2),
            "https://download.quranicaudio.com/qdc/khalil_al_husary/murattal/2.mp3"
        );
        assert_eq!(
            format_surah_url("https://example.org/r/{surah:03}.mp3", 9),
            "https://example.org/r/009.mp3"
        );
    }

    #[test]
    fn test_build_surah_urls_quranify_primary_and_mirror() {
        let mut qf_primary_map = HashMap::new();
        qf_primary_map.insert(2, "17518.mp3".to_string());
        let qf_only = ReciterEntry {
            id: "qf_21207_100008".into(),
            name: "أديان الحميدي".into(),
            style: "حفص عن عاصم - مرتل — Quranify".into(),
            reciter_key: "اديان الحميدي".into(),
            reading_type: "murattal".into(),
            reading_type_label: "المصحف المرتل (الترتيل)".into(),
            riwaya: "حفص عن عاصم".into(),
            era: "recent".into(),
            era_label: "Quranify • سنغافورة".into(),
            server: "https://media.quranify.pro/audio/reciter_audios/21207/100008/".into(),
            fallback_servers: vec![],
            surahs: vec![2],
            timing_id: None,
            quran_com_id: None,
            qa_qari_id: None,
            qa_file_map: Some(qf_primary_map),
            qf_server: None,
            qf_file_map: None,
        };
        let urls = build_surah_urls(&qf_only, 2);
        assert_eq!(urls, vec!["https://media.quranify.pro/audio/reciter_audios/21207/100008/17518.mp3"]);
        assert!(urls.iter().all(|u| !u.ends_with("/002.mp3")));
        assert!(get_variant_short_label(&qf_only).contains("Quranify"));

        let mut mirror_map = HashMap::new();
        mirror_map.insert(1, "1179.mp3".to_string());
        let mp3q_with_qf = ReciterEntry {
            id: "118_118".into(),
            name: "محمود خليل الحصري".into(),
            style: "حفص عن عاصم - مرتل".into(),
            reciter_key: "محمود خليل الحصري".into(),
            reading_type: "murattal".into(),
            reading_type_label: "المصحف المرتل (الترتيل)".into(),
            riwaya: "حفص عن عاصم".into(),
            era: "classic".into(),
            era_label: "الزمن الذهبي".into(),
            server: "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/".into(),
            fallback_servers: vec!["https://server13.mp3quran.net/husr/".into()],
            surahs: vec![1],
            timing_id: Some(118),
            quran_com_id: Some(6),
            qa_qari_id: None,
            qa_file_map: None,
            qf_server: Some("https://media.quranify.pro/audio/reciter_audios/118/118/".into()),
            qf_file_map: Some(mirror_map),
        };
        let m_urls = build_surah_urls(&mp3q_with_qf, 1);
        assert_eq!(m_urls[0], "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/001.mp3");
        assert_eq!(m_urls[1], "https://server13.mp3quran.net/husr/001.mp3");
        assert_eq!(m_urls[2], "https://media.quranify.pro/audio/reciter_audios/118/118/1179.mp3");
    }
}
