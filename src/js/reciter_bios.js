/**
 * Curated Arabic biographies, short memorable epithets, and local portrait avatars
 * for major Quran reciters, plus synthesized fallback bios & SVG calligraphy crests.
 */

import { EXTRA_RECITER_PHOTOS } from "./reciter_photos_extra.js";

function normalizeAr(str = "") {
  return String(str)
    .replace(/[\u064B-\u065F\u0670\u0640]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ة/g, "ه")
    .replace(/ى/g, "ي")
    .replace(/ؤ/g, "و")
    .replace(/ئ/g, "ي")
    .replace(/عبد\s+ال/g, "عبدال")
    .replace(/\s+/g, " ")
    .trim();
}

const NORMALIZED_EXTRA_PHOTOS = EXTRA_RECITER_PHOTOS.map((item) => ({
  key: normalizeAr(item.match),
  photo: item.photo,
}));

export const RECITER_PROFILES = [
  {
    match: ["الحصري"],
    photo: "assets/reciters/husary.jpg",
    title: "شيخ عموم المقارئ المصرية",
    era: "١٩١٧–١٩٨٠م • مصر",
    bio: "أول من سجل المصحف المرتل بصوت الإذاعة المصرية (١٩٦١م)، مرجع التجويد وضبط المخارج لكل القراء حول العالم.",
  },
  {
    match: ["عبدالباسط", "عبد الباسط"],
    photo: "assets/reciters/abdulbasit.jpg",
    title: "صوت السماء والحنجرة الذهبية",
    era: "١٩٢٧–١٩٨٨م • مصر",
    bio: "سفير القرآن الكريم بأعذب نفسٍ وأجمل قرار وجواب، صدح في الحرمين والأقصى وأسَرَ القلوب بتلاواته المجودة الخالدة.",
  },
  {
    match: ["المنشاوي"],
    photo: "assets/reciters/minshawi.jpg",
    title: "الصوت الباكي الخاشع",
    era: "١٩٢٠–١٩٦٩م • مصر",
    bio: "قارئ الروحانية والخشوع؛ تميز بنبرة حزينة آسرة تلامس القلوب وتدفع السامع إلى التدبر في معاني الآيات.",
  },
  {
    match: ["مصطفى إسماعيل"],
    photo: "assets/reciters/mustafa.jpg",
    title: "أستاذ المقامات والأداء",
    era: "١٩٠٥–١٩٧٨م • مصر",
    bio: "أمير التلاوة وصاحب المدرسة الفريدة في تنويع المقامات العربية ببراعة وتصوير بديع لمعاني القصص القرآني.",
  },
  {
    match: ["الطبلاوي"],
    photo: "assets/reciters/tablawi.jpg",
    title: "سلطان القراءات النَّفَسية",
    era: "١٩٣٤–٢٠٢٠م • مصر",
    bio: "آخِر عمالقة دولة التلاوة المصرية؛ عُرف بقوة الصوت وطول النَّفَس والانتقال المهيب بين الطبقات.",
  },
  {
    match: ["البنا"],
    photo: "assets/reciters/banna.jpg",
    title: "صاحب الصوت العذب المتزن",
    era: "١٩٢٦–١٩٨٥م • مصر",
    bio: "ركن الإذاعة المصرية الأصيل؛ جمع بين جلال التلاوة ورقة الإحساس مع التزام تام بأصول التجويد.",
  },
  {
    match: ["رفعت"],
    photo: "assets/reciters/muhammad_refaat.jpg",
    title: "قيثارة السماء ورائد التلاوة الإذاعية",
    era: "١٨٨٢–١٩٥٠م • مصر",
    bio: "أحد أعظم أعلام القراءة في التاريخ المعاصر؛ افتتح البث الإذاعي للقرآن عام ١٩٣٤م بصوت خاشع لا يُنسى.",
  },
  {
    match: ["السديس"],
    photo: "assets/reciters/sudais.jpg",
    title: "إمام وخطيب المسجد الحرام",
    era: "١٩٨٤م–الآن • السعودية",
    bio: "أشهر أصوات الحرم المكي في العصر الحديث؛ يأسر الملايين بقوته الجهورية ونبرته المهيبة في ليالي رمضان.",
  },
  {
    match: ["الشريم"],
    photo: "assets/reciters/shuraim.jpg",
    title: "شريك منبر التراويح بالحرم المكي",
    era: "١٩٩١م–٢٠٢٢م • السعودية",
    bio: "إمام المسجد الحرام الذي شكّل مع السديس ذاكرة المصلين العقود الثلاثة الماضية بتلاوة متصلة سريعة الخشوع.",
  },
  {
    match: ["العفاسي"],
    photo: "assets/reciters/afasy.jpg",
    title: "صوت الترتيل الندي المعاصر",
    era: "الكويت • إمام المسجد الكبير",
    bio: "جمع بين الأداء العذب والإتقان الموسوعي للقراءات العشر؛ تلاواته من الأكثر استماعًا في العالم الإسلامي.",
  },
  {
    match: ["المعيقلي"],
    photo: "assets/reciters/muaiqly.jpg",
    title: "إمام المسجد الحرام الهادئ",
    era: "السعودية • مكة المكرمة",
    bio: "صاحب النبرة الصافية الدافئة؛ تلاوته تجمع بين الطمأنينة والترتيل السهل المريح للسمع في الصلاة والقيام.",
  },
  {
    match: ["الحذيفي"],
    photo: "assets/reciters/hudhaify.jpg",
    title: "شيخ قرّاء المسجد النبوي",
    era: "السعودية • المدينة المنورة",
    bio: "إمام المسجد النبوي لعقود؛ عُرف برصانته المدينية الهادئة، وتحكيك الترتيل الواضح المعتمد على الأصول.",
  },
  {
    match: ["علي جابر"],
    photo: "assets/reciters/alijaber.jpg",
    title: "الصوت الحجازي الخالد",
    era: "١٩٥٣–٢٠٠٥م • مكة المكرمة",
    bio: "صاحب التلاوة الحجازية التي لا تُنسى في الحرم المكي خلال الثمانينات؛ هدوء آسر وبحة تقوى تدمع لها العين.",
  },
  {
    match: ["محمد أيوب"],
    photo: "assets/reciters/ayyub.jpg",
    title: "صاحب المقام الحجازي النبوي",
    era: "١٩٥٢–٢٠١٦م • المدينة المنورة",
    bio: "إمام المسجد النبوي الذي أحيا التلاوة الحجازية الأصيلة، وصاحب المصحف المعتمَد في مجمع الملك فهد.",
  },
  {
    match: ["الدوسري"],
    photo: "assets/reciters/dosari.jpg",
    title: "إمام المسجد الحرام",
    era: "السعودية • تلاوات خاشعة",
    bio: "يمزج بين القوة والخشوع والتفكير في الآيات بنبرة مألوفة للقلوب خاصة في سور القصص والأواخر.",
  },
  {
    match: ["القطامي"],
    photo: "assets/reciters/qatami.jpg",
    title: "الصوت النديّ الروحاني",
    era: "السعودية • الرياض",
    bio: "قارئ معاصر يتميز برقّة التلاوة وصدق النبرة في التهجد والقيام، يحببه الشباب لصفاء صوته.",
  },
  {
    match: ["الغامدي"],
    photo: "assets/reciters/ghamdi.jpg",
    title: "عميد الترتيل الواضح الهادئ",
    era: "السعودية • المنطقة الشرقية",
    bio: "مصحفه المرتل رفيق ملايين طلاب العلم والمسافرين حول العالم لوضوح حروفه وتوازنه البديع.",
  },
  {
    match: ["العجمي"],
    photo: "assets/reciters/ajmi.jpg",
    title: "صاحب النبرة الإيمانية المؤثرة",
    era: "السعودية • الخبر",
    bio: "يتميز بأسلوب حزين مؤثر وقوة في التعبير عن معاني الآيات جعلته من أبرز قراء العالم الإسلامي.",
  },
  {
    match: ["الجهني"],
    photo: "assets/reciters/juhany.jpg",
    title: "إمام المسجد الحرام",
    era: "السعودية • مكة المكرمة",
    bio: "نبرة حجازية مهيبة وإمامة متواصلة للحرم المكي بصوت ندي يجمع بين الرصانة والتدبر.",
  },
  {
    match: ["البدير"],
    photo: "assets/reciters/budair.jpg",
    title: "إمام وخطيب المسجد النبوي",
    era: "السعودية • المدينة المنورة",
    bio: "أحد أئمة الحرم النبوي البارزين؛ يتميز بترتيل مطمئن متوازن يبعث السكينة والوقار.",
  },
  {
    match: ["بليلة"],
    photo: "assets/reciters/baleela.jpg",
    title: "إمام وخطيب المسجد الحرام",
    era: "السعودية • مكة المكرمة",
    bio: "تلاوة حجازية متقنة بأداء هادئ متزن في صلوات التراويح والتهجد بالمسجد الحرام.",
  },
  {
    match: ["جبريل"],
    photo: "assets/reciters/jibreel.jpg",
    title: "شيخ القراء ودعاء القنوت",
    era: "مصر • القاهرة",
    bio: "من أشهر قراء مصر المعاصرين في التراويح والإذاعة؛ جمع بين قوة الحضور وروحانية التلاوة الخاشعة.",
  },
  {
    match: ["المطرود"],
    photo: "assets/reciters/matrood.jpg",
    title: "صوت التلاوات النجدية الخاشعة",
    era: "السعودية • الرياض",
    bio: "أسلوب هادئ رخيم قريب من القلب في القراءة المتصلة والمجالس القرآنية.",
  },
  {
    match: ["الشاطري"],
    photo: "assets/reciters/shatri.jpg",
    title: "تلاوات التراويح الخاشعة",
    era: "السعودية • جدة",
    bio: "يمتلك أسلوبًا دافئًا متدرج النبرات يجعل تلاوات السور الطويلة مريحة ومؤثرة للقلب.",
  },
  {
    match: ["فارس عباد"],
    photo: "assets/reciters/abbad.jpg",
    title: "القارئ اليمني العذب",
    era: "اليمن • قراءات هادئة",
    bio: "يُعرف بتلاوته المتأنية الرقراقة ومخارج حروفه الهادئة التي تبعث السكينة في النفوس.",
  },
  {
    match: ["إدريس أبكر"],
    photo: "assets/reciters/abkar.jpg",
    title: "قارئ الخشوع والعاطفة الإيمانية",
    era: "السعودية • جامع الشيخ زايد",
    bio: "يمتاز بتصوير الآيات وإظهار رهبة الوعد والوعيد بصوت دافئ يلامس الوجدان.",
  },
  {
    match: ["صوفي"],
    photo: "assets/reciters/sufi.jpg",
    title: "إمام القراءات المتواترة",
    era: "الصومال / قطر • القراءات العشر",
    bio: "أحد أبرز من جمعوا القراءات المتواترة كالسوسي عن أبي عمرو وخلف عن حمزة بأداء ندي متقن.",
  },
  {
    match: ["الكردي"],
    photo: "assets/reciters/kurdi.jpg",
    title: "الصوت الكردي الشاب العذب",
    era: "العراق • تلاوات حديثة",
    bio: "اشتهر بأدائه الشجي ونبرته العراقية الرخيمة التي جعلت مقاطعه محببة على نطاق واسع.",
  },
  {
    match: ["هاني الرفاعي"],
    photo: "assets/reciters/hani_rifai.jpg",
    title: "صوت الخشوع والحنين الإيماني",
    era: "السعودية • جدة",
    bio: "قارئ متأثر رقيق النبرة؛ تجمع تلاوته بين العذوبة والخشوع العميق في التهجد والمرتل.",
  },
  {
    match: ["اللحيدان"],
    photo: "assets/reciters/luhaidan.jpg",
    title: "القاضي والقارئ الحجازي المؤثر",
    era: "السعودية • الرياض",
    bio: "يمتاز بأداء مؤثر ونبرات حجازية خاشعة تُحيي القلوب في آيات الوعد والوعيد.",
  },
  {
    match: ["بو خاطر", "بوخاطر"],
    photo: "assets/reciters/bukhatir.jpg",
    title: "القارئ الإماراتي الرقراق",
    era: "الإمارات • الشارقة",
    bio: "صوت عذب ندي يجمع بين الخشوع الهادئ وصفاء المقام في التلاوات المرتلة.",
  },
  {
    match: ["الأخضر"],
    photo: "assets/reciters/akhdar.jpg",
    title: "شيخ القراء بالمسجد النبوي",
    era: "السعودية • المدينة المنورة",
    bio: "أحد أعلام الإقراء بالمسجد النبوي وصاحب المصحف المرتل المتقن برواية حفص.",
  },
  {
    match: ["الزين محمد"],
    photo: "assets/reciters/alzain.jpg",
    title: "صوت التلاوة السودانية العذب",
    era: "السودان • الخرطوم",
    bio: "تلاوة متفردة بنبرة سودانية روحانية خاشعة تأسر القلوب في السور الطويلة والقصار.",
  },
  {
    match: ["الكلباني"],
    photo: "assets/reciters/kalbani.jpg",
    title: "إمام المسجد الحرام الأسبق",
    era: "السعودية • الرياض",
    bio: "صوت جهوري رصين وتلاوة مهيبة بأسلوب حجازي متمكن ومخارج واضحة.",
  },
  {
    match: ["بصفر"],
    photo: "assets/reciters/basfar.jpg",
    title: "إمام وشيخ القراء بجدة",
    era: "السعودية • جدة",
    bio: "قارئ متمرس وأستاذ في التلاوة المرتلة الهادئة المضبوطة بأحكام التجويد.",
  },
  {
    match: ["المحيسني"],
    photo: "assets/reciters/muhaisny.jpg",
    title: "صاحب التلاوة الخاشعة الباكية",
    era: "السعودية • مكة والرياض",
    bio: "من رواد التلاوة الحزينة المتأثرة في الحرمين والمساجد الكبرى بتأثير وجداني عميق.",
  },
  {
    match: ["الصائغ", "الصايغ"],
    photo: "assets/reciters/sayegh.jpg",
    title: "صوت السكينة والترتيل المتقن",
    era: "السعودية • جدة",
    bio: "تلاوة مطمئنة بنبرة دافئة واضحة المخارج تناسب التدبر والاستماع المستمر.",
  },
  {
    match: ["نبيل الرفاعي"],
    photo: "assets/reciters/nabil_rifai.jpg",
    title: "القارئ الرقيق العذب",
    era: "السعودية • جدة",
    bio: "أداء حنون هادئ يتميز بالوقار والخشوع والانسياب اللطيف في التلاوة المرتلة.",
  },
  {
    match: ["إسلام صبحي", "اسلام صبحي"],
    photo: "assets/reciters/qf_islam-sobhi-eg.jpg",
    title: "الصوت الندي الهادئ",
    era: "مصر • المنوفية",
    bio: "من أكثر القراء الشباب استماعًا وحبًا للقلوب في التلاوات الخاشعة المريحة للأعصاب.",
  },
  {
    match: ["عبدالرحمن مسعد", "عبد الرحمن مسعد"],
    photo: "assets/reciters/qf_abdul-rahman-mossad-eg.jpg",
    title: "صوت السكينة والصفاء الروحي",
    era: "مصر • تلاوات خاشعة",
    bio: "صوت شجي هادئ يأسر الوجدان في سور الفجر والنجم والملك والمؤمنون.",
  },
  {
    match: ["عمر هشام العربي"],
    photo: "assets/reciters/qf_omar-hisham-al-arabi-eg.jpg",
    title: "الترتيل الهادئ العذب",
    era: "مصر • تلاوات معاصرة",
    bio: "أسلوب متفرد بنبرة ندية هادئة تساعد على التدبر والخشوع في القراءة.",
  },
  {
    match: ["عمر بن ضياء الدين"],
    photo: "assets/reciters/qf_omar-bn-diaaaldeen-eg.jpg",
    title: "القارئ الشاب المتقن",
    era: "مصر • أصوات معاصرة",
    bio: "صوت دافئ نقي يتميز بسلاسة الأداء واتزان الأحكام وحضور القلب.",
  },
  {
    match: ["نورين محمد صديق"],
    photo: "assets/reciters/qf_noreen-muhammad-siddiq-sd.jpg",
    title: "صوت السودان الروحاني الأصيل",
    era: "السودان • أم درمان",
    bio: "تلاوة متفردة بقراءة الدوري عن أبي عمرو ونبرة صادقة رحيمة تلامس القلوب.",
  },
  {
    match: ["أحمد النفيس"],
    photo: "assets/reciters/qf_ahmad-al-nufais-kw.jpg",
    title: "إمام المسجد الكبير",
    era: "الكويت • التلاوات العذبة",
    bio: "صوت مطمئن متوازن بين العذوبة ووقار الإمامة والخشوع.",
  },
  {
    match: ["وديع اليماني", "وديع اليمني"],
    photo: "assets/reciters/qf_wadi-al-yamani-ye.jpg",
    title: "القارئ الخاشع الهادئ",
    era: "اليمن • الكويت",
    bio: "يمتاز بتلاواته الرقيقة وأدائه الصافي في قيام الليل والمصحف المرتل.",
  },
  {
    match: ["خالد الجليل"],
    photo: "assets/reciters/qf_khalid-al-jileel-sa.jpg",
    title: "إمام جامع الملك خالد",
    era: "السعودية • الرياض",
    bio: "نبرة نجدية مهيبة مؤثرة تشتهر بروحانيتها العالية في ليالي التراويح والتهجد.",
  },
  {
    match: ["عبدالعزيز سحيم", "عبد العزيز سحيم"],
    photo: "assets/reciters/qf_abdulaziz-al-sheim-dz.jpg",
    title: "الصوت المغاربي العذب",
    era: "الجزائر • تلاوات خاشعة",
    bio: "من أندى الأصوات الجزائرية المعاصرة؛ يجمع بين الحنين الروحاني وصفاء الأداء.",
  },
  {
    match: ["عبيدة موفق"],
    photo: "assets/reciters/qf_obaida-muafaq-iq.jpg",
    title: "القارئ العراقي المتقن",
    era: "العراق • الموصل",
    bio: "تلاوة عراقية شجية مطمئنة بنبرات خشوع متوازنة وحسن أداء.",
  },
];

const FALLBACK_COLORS = [
  ["rgba(28, 38, 56, 0.88)", "rgba(14, 20, 32, 0.94)", "#e2e8f0"],
  ["rgba(24, 34, 52, 0.88)", "rgba(12, 18, 28, 0.94)", "#f3d28f"],
  ["rgba(30, 38, 50, 0.88)", "rgba(15, 22, 32, 0.94)", "#cbd5e1"],
  ["rgba(22, 36, 48, 0.88)", "rgba(12, 20, 30, 0.94)", "#bae6fd"],
];

function hashCode(str = "") {
  let h = 0;
  for (let i = 0; i < str.length; i += 1) {
    h = (h * 31 + str.charCodeAt(i)) | 0;
  }
  return Math.abs(h);
}

export function getReciterInitials(name = "") {
  const words = String(name).trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return "ق";
  if (words.length === 1) return words[0].slice(0, 2);
  const lastClean = words[words.length - 1].replace(/^ال/, "") || words[words.length - 1];
  return `${words[0][0]}${lastClean[0]}`;
}

export function makeReciterCrestDataUrl(name = "") {
  const palette = FALLBACK_COLORS[hashCode(name) % FALLBACK_COLORS.length];
  const initials = getReciterInitials(name);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128">
    <defs>
      <linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="${palette[0]}"/>
        <stop offset="100%" stop-color="${palette[1]}"/>
      </linearGradient>
      <radialGradient id="spec" cx="30%" cy="22%" r="65%">
        <stop offset="0%" stop-color="rgba(255,255,255,0.22)"/>
        <stop offset="100%" stop-color="rgba(255,255,255,0)"/>
      </radialGradient>
    </defs>
    <rect width="128" height="128" rx="64" fill="url(#g)"/>
    <rect width="128" height="128" rx="64" fill="url(#spec)"/>
    <circle cx="64" cy="64" r="59" fill="none" stroke="rgba(255,255,255,0.28)" stroke-width="1.5"/>
    <rect x="26" y="26" width="76" height="76" rx="14" fill="none" stroke="rgba(255,255,255,0.12)" stroke-width="1.2" transform="rotate(45 64 64)"/>
    <text x="64" y="75" text-anchor="middle" font-family="Cairo, Amiri, sans-serif" font-size="34" font-weight="700" fill="${palette[2]}">${initials}</text>
  </svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

export function getReciterProfile(reciterOrName) {
  const name = typeof reciterOrName === "string" ? reciterOrName : reciterOrName?.name || "";
  const reciter = typeof reciterOrName === "object" ? reciterOrName : null;
  const normName = normalizeAr(name);
  const matched = RECITER_PROFILES.find((p) =>
    p.match.some((m) => normName.includes(normalizeAr(m))),
  );
  const extraPhoto =
    matched?.photo ||
    NORMALIZED_EXTRA_PHOTOS.find(
      (item) => normName === item.key || (item.key.length >= 6 && normName.includes(item.key)),
    )?.photo ||
    null;

  const riwaya = reciter?.riwaya || "حفص عن عاصم";
  const era = matched?.era || reciter?.eraLabel || "تسجيل صوتي متقن";
  const title = matched?.title || reciter?.readingTypeLabel || "قارئ للقرآن الكريم";
  const bio =
    matched?.bio ||
    `تلاوة ${reciter?.readingTypeLabel || "مرتلة"} برواية ${riwaya}، بأداء واضح ومتصل للتدبر والاستماع الهادئ.`;

  const fallbackAvatar = makeReciterCrestDataUrl(name);
  return {
    photo: extraPhoto,
    fallbackAvatar,
    avatarUrl: extraPhoto || fallbackAvatar,
    title,
    era,
    bio,
  };
}
