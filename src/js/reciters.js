/**
 * Unified 450+ reciter, reading-style, ten-qira'at & historical-era catalog
 * (mp3quran.net + QuranicAudio archives), enriched with Quran.com v4 word-by-word sync
 * and per-reciter variant grouping.
 */

const invoke = typeof window !== "undefined" ? window.__TAURI__?.core?.invoke : undefined;
const CATALOG_CACHE_KEY = "uns_web_catalog_v4";
const LEGACY_CATALOG_CACHE_KEYS = ["uns_web_catalog_v2", "uns_web_catalog_v3"];
const VALID_QURAN_COM_IDS = new Set([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 97, 161, 168]);

const ALL_SURAHS = Array.from({ length: 114 }, (_, i) => i + 1);

export const READING_TYPE_LABELS = {
  murattal: "المرتل (الترتيل)",
  mujawwad: "المجود (التجويد)",
  muallim: "المصحف المعلم",
  taraweeh: "تراويح والحرمين",
  special: "إذاعية ونادرة",
};

const READING_TYPE_ORDER = {
  murattal: 0,
  mujawwad: 1,
  muallim: 2,
  taraweeh: 3,
  special: 4,
};

export function getReciterBaseKey(name = "") {
  return String(name)
    .replace(/^(الشيخ|شيخ|الدكتور|د\.|القارئ)\s+/u, "")
    .replace(/عبد\s+/gu, "عبد")
    .replace(/[أإآ]/gu, "ا")
    .replace(/ى/gu, "ي")
    .replace(/ة/gu, "ه")
    .replace(/[\u064B-\u065F\u0670]/gu, "")
    .replace(/\s+/g, " ")
    .trim();
}

function classifyClientReadingType(style = "") {
  if (style.includes("المجود") || style.includes("مجود")) {
    return ["mujawwad", "المصحف المجود (التجويد)"];
  }
  if (style.includes("المعلم") || style.includes("معلم") || style.includes("أطفال") || style.includes("اطفال")) {
    return ["muallim", "المصحف المعلم (تعليمي)"];
  }
  if (style.includes("تراويح") || style.includes("الحرم") || style.includes("النبوي") || style.includes("قباء")) {
    return ["taraweeh", "تراويح والحرمين"];
  }
  if (
    style.includes("مميزة") ||
    style.includes("الإذاعة") ||
    style.includes("نادرة") ||
    style.includes("1967") ||
    style.includes("1387") ||
    style.includes("إصدار") ||
    style.includes("الأستوديو")
  ) {
    return ["special", "تسجيلات إذاعية ونادرة"];
  }
  return ["murattal", "المصحف المرتل (الترتيل)"];
}

function classifyClientRiwaya(style = "") {
  if (style.includes("ورش")) return "ورش عن نافع";
  if (style.includes("قالون")) return "قالون عن نافع";
  if (style.includes("أبو الحارث") || style.includes("أبي الحارث")) return "أبو الحارث عن الكسائي";
  if (style.includes("الدوري عن الكسائي") || style.includes("الكسائي")) return "الدوري عن الكسائي";
  if (style.includes("الدوري") || style.includes("دوري")) return "الدوري عن أبي عمرو";
  if (style.includes("السوسي")) return "السوسي عن أبي عمرو";
  if (style.includes("شعبة")) return "شعبة عن عاصم";
  if (style.includes("خلف")) return "خلف عن حمزة";
  if (style.includes("البزي") || style.includes("قنبل")) return "البزي وقنبل عن ابن كثير";
  if (style.includes("ابن ذكوان") || style.includes("هشام")) return "هشام وابن ذكوان عن ابن عامر";
  if (style.includes("يعقوب") || style.includes("رويس") || style.includes("روح")) return "يعقوب الحضرمي (رويس وروح)";
  if (style.includes("ابن جماز") || style.includes("أبي جعفر")) return "ابن جماز عن أبي جعفر";
  return "حفص عن عاصم";
}

export function matchQuranComId(name, style) {
  const key = getReciterBaseKey(name);
  const s = String(style || "");
  if (
    !s.includes("حفص") ||
    s.includes("تراويح") ||
    s.includes("القديمة") ||
    s.includes("كاليفورنيا") ||
    s.includes("المتصلة") ||
    s.includes("تسجيل عام") ||
    s.includes("1387") ||
    s.includes("1967")
  ) {
    return null;
  }
  if (key.includes("الحصري")) {
    if (s.includes("المعلم")) return 12;
    if (s.includes("مرتل") && !s.includes("المجود") && !s.includes("مجود")) return 6;
  }
  if (key.includes("المنشاوي")) {
    if (s.includes("أطفال") || s.includes("اطفال") || s.includes("ترديد")) return 168;
    if (s.includes("المجود") || s.includes("مجود")) return 8;
    if (s.includes("مرتل")) return 9;
  }
  if (key.includes("عبدالباسط")) {
    if (s.includes("المجود") || s.includes("مجود")) return 1;
    if (s.includes("مرتل")) return 2;
  }
  if (key.includes("العفاسي") && s.includes("مرتل")) return 7;
  if (key.includes("الشريم") && s.includes("مرتل")) return 10;
  if (key.includes("السديس") && s.includes("مرتل")) return 3;
  if (key.includes("الشاطري") && s.includes("مرتل")) return 4;
  if (key.includes("هاني الرفاعي") && s.includes("مرتل")) return 5;
  if (key.includes("ياسر الدوسري") && s.includes("مرتل")) return 97;
  if (key.includes("الطنيجي") && s.includes("مرتل")) return 161;
  return null;
}

function sanitizeQuranComId(candidate) {
  const num = Number(candidate);
  if (!Number.isInteger(num) || num === 173 || !VALID_QURAN_COM_IDS.has(num)) {
    return null;
  }
  return num;
}

function enrichReciter(reciter) {
  const style = reciter.style || "";
  const [fallbackType, fallbackTypeLabel] = classifyClientReadingType(style);
  const rawQcom =
    reciter.quranComId ??
    (reciter.qaQariId ? null : matchQuranComId(reciter.name || "", style));
  let quranComId = sanitizeQuranComId(rawQcom);
  let timingId = reciter.timingId ?? null;
  if (reciter.id === "112_112") {
    quranComId = 9;
    timingId = timingId ?? 112;
  } else if (reciter.id === "112_113") {
    quranComId = 8;
  } else if (reciter.id === "51_53") {
    quranComId = 2;
    timingId = timingId ?? 53;
  } else if (reciter.id === "51_51") {
    quranComId = 1;
    timingId = timingId ?? 51;
  } else if (reciter.id === "118_118") {
    quranComId = 6;
    timingId = timingId ?? 118;
  } else if (reciter.id === "123_123") {
    quranComId = 7;
    timingId = timingId ?? 123;
  } else if (reciter.id === "12_12") {
    timingId = timingId ?? 12;
  }
  return {
    ...reciter,
    reciterKey: getReciterBaseKey(reciter.name || ""),
    readingType: reciter.readingType || fallbackType,
    readingTypeLabel: reciter.readingTypeLabel || fallbackTypeLabel,
    riwaya: reciter.riwaya || classifyClientRiwaya(style),
    era: reciter.era || "",
    eraLabel: reciter.eraLabel || "",
    timingId,
    quranComId,
  };
}

export function getVariantShortLabel(reciter) {
  if (!reciter) return "";
  const s = reciter.style || "";
  const rw = reciter.riwaya || "حفص عن عاصم";
  const rt = reciter.readingType || "murattal";
  const isQf = String(reciter.id || "").startsWith("qf_") || s.includes("Quranify");
  const qfTag = isQf ? " (Quranify)" : "";

  if (rt === "muallim") {
    if (s.includes("أطفال") || s.includes("اطفال")) return `المعلم للأطفال${qfTag}`;
    if (s.includes("القصر")) return `المعلم بالقصر${qfTag}`;
    return `المصحف المعلم${qfTag}`;
  }
  if (rt === "mujawwad") {
    if (rw !== "حفص عن عاصم") {
      return `مجود • ${rw.split(" عن ")[0]}${qfTag}`;
    }
    if (s.includes("التوسط")) return `المجود بالتوسط${qfTag}`;
    return `${reciter.qaQariId ? "المصحف المجود (أرشيف)" : "المصحف المجود"}${qfTag}`;
  }
  if (rt === "taraweeh") {
    return reciter.eraLabel ? `تراويح • ${reciter.eraLabel}${qfTag}` : `${s || "تراويح"}${qfTag}`;
  }
  if (rt === "special") {
    if (s.includes("الإذاعة")) return `تسجيل الإذاعة${qfTag}`;
    if (s.includes("1967") || s.includes("1387")) return `تسجيل ١٩٦٧م${qfTag}`;
    if (s.includes("الأستوديو") || s.includes("ستديو")) return `تسجيل الأستوديو${qfTag}`;
    if (s.includes("مميزة")) return `تلاوة مميزة${qfTag}`;
    if (reciter.eraLabel) return `${s.split("—")[0].trim()} (${reciter.eraLabel})${qfTag}`;
    return s;
  }

  // Murattal & Riwayat
  if (rw !== "حفص عن عاصم") {
    if (s.includes("الأزرق")) return `ورش (الأزرق)${qfTag}`;
    if (s.includes("الأصبهاني")) return `ورش (الأصبهاني)${qfTag}`;
    if (s.includes("أبي نشيط")) return `قالون (أبي نشيط)${qfTag}`;
    if (s.includes("بالقصر")) return `قالون بالقصر${qfTag}`;
    return reciter.qaQariId ? `${rw} (أرشيف)` : `${rw}${qfTag}`;
  }
  const archiveTag = isQf ? " (Quranify)" : reciter.qaQariId && !reciter.eraLabel ? " (أرشيف)" : "";
  if (s.includes("جودة أستوديو")) return `مرتل • أستوديو${qfTag}`;
  if (reciter.qaQariId && reciter.eraLabel) {
    return `مرتل • ${reciter.eraLabel}`;
  }
  return `حفص • مرتل${archiveTag}`;
}

const FALLBACK_RECITERS = [
  {
    id: "118_118",
    name: "محمود خليل الحصري",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/mahmoud-husary/r1/",
    fallbackServers: ["https://server13.mp3quran.net/husr/"],
    surahs: ALL_SURAHS,
    timingId: 118,
    quranComId: 6,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "123_123",
    name: "مشاري العفاسي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/mishary-alafasy/r1/",
    surahs: ALL_SURAHS,
    timingId: 123,
    quranComId: 7,
    era: "2000s",
    eraLabel: "الألفينات",
  },
  {
    id: "112_112",
    name: "محمد صديق المنشاوي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/muhammad-minshawi/r1/",
    surahs: ALL_SURAHS,
    timingId: 112,
    quranComId: 9,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "112_113",
    name: "محمد صديق المنشاوي",
    style: "حفص عن عاصم - المصحف المجود",
    readingType: "mujawwad",
    readingTypeLabel: "المصحف المجود (التجويد)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/muhammad-minshawi/r2/",
    surahs: ALL_SURAHS,
    timingId: null,
    quranComId: 8,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "112_10924",
    name: "محمد صديق المنشاوي",
    style: "حفص عن عاصم - تسجيل عام 1387 هـ - 1967م",
    readingType: "special",
    readingTypeLabel: "تسجيلات إذاعية ونادرة",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/muhammad-minshawi/r4/",
    fallbackServers: ["https://server10.mp3quran.net/minsh/"],
    surahs: ALL_SURAHS,
    timingId: null,
    quranComId: null,
    era: "classic",
    eraLabel: "١٩٦٧م • ١٣٨٧هـ",
  },
  {
    id: "51_51",
    name: "عبدالباسط عبدالصمد",
    style: "حفص عن عاصم - المصحف المجود",
    readingType: "mujawwad",
    readingTypeLabel: "المصحف المجود (التجويد)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r1/",
    surahs: ALL_SURAHS,
    timingId: 51,
    quranComId: 1,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "51_53",
    name: "عبدالباسط عبدالصمد",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/abdulbasit-abdulsamad/r3/",
    surahs: ALL_SURAHS,
    timingId: 53,
    quranComId: 2,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "92_92",
    name: "ياسر الدوسري",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/yasser-dosari/r1/",
    surahs: ALL_SURAHS,
    timingId: 92,
    quranComId: 97,
    era: "modern",
    eraLabel: "حديث",
  },
  {
    id: "86_86",
    name: "ناصر القطامي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/nasser-qatami/r1/",
    surahs: ALL_SURAHS,
    timingId: 86,
    quranComId: null,
    era: "modern",
    eraLabel: "حديث",
  },
  {
    id: "31_31",
    name: "سعود الشريم",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/saud-shuraim/r1/",
    surahs: ALL_SURAHS,
    timingId: 31,
    quranComId: 10,
    era: "classic",
    eraLabel: "كلاسيكيات الحرمين",
  },
  {
    id: "54_54",
    name: "عبدالرحمن السديس",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/abdulrahman-sudais/r1/",
    surahs: ALL_SURAHS,
    timingId: 54,
    quranComId: 3,
    era: "classic",
    eraLabel: "كلاسيكيات الحرمين",
  },
  {
    id: "102_102",
    name: "ماهر المعيقلي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/maher-muaiqly/r1/",
    surahs: ALL_SURAHS,
    timingId: null,
    quranComId: null,
    era: "2000s",
    eraLabel: "الألفينات",
  },
  {
    id: "12_12",
    name: "إدريس أبكر",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/idrees-abkar/r1/",
    surahs: ALL_SURAHS,
    timingId: 12,
    quranComId: null,
    era: "modern",
    eraLabel: "حديث",
  },
  {
    id: "253_253",
    name: "إسلام صبحي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/islam-sobhi/r1/",
    surahs: ALL_SURAHS,
    timingId: null,
    quranComId: null,
    era: "modern",
    eraLabel: "معاصر",
  },
  {
    id: "30_30",
    name: "سعد الغامدي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/saad-ghamdi/r1/",
    surahs: ALL_SURAHS,
    timingId: 30,
    quranComId: null,
    era: "2000s",
    eraLabel: "الألفينات",
  },
  {
    id: "4_4",
    name: "أبو بكر الشاطري",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/abubakr-shatri/r1/",
    surahs: ALL_SURAHS,
    timingId: 4,
    quranComId: 4,
    era: "modern",
    eraLabel: "حديث",
  },
  {
    id: "89_89",
    name: "هاني الرفاعي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/hani-rifai/r1/",
    surahs: ALL_SURAHS,
    timingId: 89,
    quranComId: 5,
    era: "modern",
    eraLabel: "حديث",
  },
  {
    id: "106_106",
    name: "محمد الطبلاوي",
    style: "حفص عن عاصم - مرتل",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://cdn.mp3quran.net/audio/muhammad-tablawi/r1/",
    surahs: ALL_SURAHS,
    timingId: 106,
    quranComId: null,
    era: "classic",
    eraLabel: "الزمن الذهبي",
  },
  {
    id: "qa_156",
    name: "سعود الشريم",
    style: "تسجيلات الحرم القديمة",
    readingType: "taraweeh",
    readingTypeLabel: "تراويح والحرمين",
    riwaya: "حفص عن عاصم",
    server: "https://download.quranicaudio.com/quran/sa3ood_al-shuraym/older/",
    surahs: ALL_SURAHS,
    qaQariId: 156,
    era: "classic",
    eraLabel: "١٩٩٢–٢٠٠٥م",
  },
  {
    id: "qa_95",
    name: "مشاري العفاسي",
    style: "تراويح كاليفورنيا ١٤٣٠هـ",
    readingType: "taraweeh",
    readingTypeLabel: "تراويح والحرمين",
    riwaya: "حفص عن عاصم",
    server: "https://download.quranicaudio.com/quran/mishaari_california/",
    surahs: ALL_SURAHS,
    qaQariId: 95,
    era: "2000s",
    eraLabel: "٢٠٠٩م • ١٤٣٠هـ",
  },
  {
    id: "qa_159",
    name: "ماهر المعيقلي",
    style: "إصدار ١٤٤٠هـ الحديث",
    readingType: "special",
    readingTypeLabel: "تسجيلات إذاعية ونادرة",
    riwaya: "حفص عن عاصم",
    server: "https://download.quranicaudio.com/quran/maher_almu3aiqly/year1440/",
    surahs: ALL_SURAHS,
    qaQariId: 159,
    era: "modern",
    eraLabel: "٢٠١٩م • ١٤٤٠هـ",
  },
  {
    id: "qa_137",
    name: "عبدالرشيد صوفي",
    style: "رواية السوسي — إصدار ٢٠٢٠",
    readingType: "special",
    readingTypeLabel: "تسجيلات إذاعية ونادرة",
    riwaya: "السوسي عن أبي عمرو",
    server: "https://download.quranicaudio.com/quran/abdurrashid_sufi_soosi_2020/",
    surahs: ALL_SURAHS,
    qaQariId: 137,
    era: "modern",
    eraLabel: "٢٠٢٠م",
  },
  {
    id: "cur_omar_hisham",
    name: "عمر هشام العربي",
    style: "الترتيل الهادئ الخاشع — ٧١ سورة",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://archive.org/download/alfirdwsiy1433_gmail_116_201457447457577457472477245747457777/",
    fallbackServers: ["https://archive.org/download/omar-hisham-al-arabi/"],
    surahs: [1,12,14,16,17,18,19,20,22,25,32,36,40,44,49,50,51,52,53,54,55,56,58,59,61,62,66,67,68,69,70,71,72,73,75,76,77,78,79,80,81,82,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,109,110,111,112,113,114],
    timingId: null,
    era: "modern",
    eraLabel: "تلاوات هادئة معاصرة",
  },
  {
    id: "cur_omar_diaa",
    name: "عمر بن ضياء الدين",
    style: "المصحف المرتل — ٥١ سورة",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://archive.org/download/omar-ben-diya-al-din/",
    surahs: [2,3,4,5,6,8,9,10,12,15,17,18,19,20,23,24,25,29,31,32,33,34,35,40,44,47,49,50,53,55,56,57,58,59,60,62,63,64,66,67,68,69,70,71,72,73,74,75,76,77,78],
    timingId: null,
    era: "modern",
    eraLabel: "أصوات معاصرة",
  },
  {
    id: "cur_abdulrahman_mossad",
    name: "عبدالرحمن مسعد",
    style: "تلاوات خاشعة مختارة",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://archive.org/download/a2025112aaaaa5/",
    surahs: [32,49,67,73,78,87,88,100,107],
    qaFileMap: {
      "32": "032%20-%20%D8%A7%D9%84%D8%B3%D8%AC%D8%AF%D8%A9.mp3",
      "49": "049%20-%20%D8%A7%D9%84%D8%AD%D8%AC%D8%B1%D8%A7%D8%AA.mp3",
      "67": "067%20-%20%D8%A7%D9%84%D9%85%D9%84%D9%83.mp3",
      "73": "073%20-%20%D8%A7%D9%84%D9%85%D8%B2%D9%85%D9%84.mp3",
      "78": "078%20-%20%D8%A7%D9%84%D9%86%D8%A8%D8%A3.mp3",
      "87": "087%20-%20%D8%A7%D9%84%D8%A3%D8%B9%D9%84%D9%89.mp3",
      "88": "088%20-%20%D8%A7%D9%84%D8%BA%D8%A7%D8%B4%D9%8A%D8%A9.mp3",
      "100": "100%20-%20%D8%A7%D9%84%D8%B9%D8%A7%D8%AF%D9%8A%D8%A7%D8%AA.mp3",
      "107": "107%20-%20%D8%A7%D9%84%D9%85%D8%A7%D8%B9%D9%88%D9%86.mp3",
    },
    timingId: null,
    era: "modern",
    eraLabel: "تلاوات هادئة معاصرة",
  },
  {
    id: "cur_sherif_mostafa",
    name: "شريف مصطفى",
    style: "تلاوات خاشعة مختارة",
    readingType: "murattal",
    readingTypeLabel: "المصحف المرتل (الترتيل)",
    riwaya: "حفص عن عاصم",
    server: "https://archive.org/download/020_2b2012b7_b202201/",
    surahs: [20,31,32,53,55,56,57,67,75,89],
    timingId: null,
    era: "modern",
    eraLabel: "تلاوات مصرية معاصرة",
  },
];

let catalog = FALLBACK_RECITERS.map(enrichReciter);

export { FALLBACK_RECITERS, enrichReciter };

export function normalizeLegacyReciterId(id, catalogList = catalog) {
  const raw = String(id || "").trim();
  if (!raw) return "118_118";
  if (raw === "cur_islam_sobhi") {
    if (Array.isArray(catalogList) && catalogList.some((r) => r.id === "253_253")) {
      return "253_253";
    }
    if (Array.isArray(catalogList) && catalogList.some((r) => r.id === "cur_islam_sobhi")) {
      return "cur_islam_sobhi";
    }
    return "253_253";
  }
  return raw;
}

export function getAllReciters() {
  return catalog;
}

export function getReciterVariants(reciterId) {
  const current = getReciterById(reciterId);
  if (!current) return [];
  const key = current.reciterKey || getReciterBaseKey(current.name);
  return catalog
    .filter((r) => (r.reciterKey || getReciterBaseKey(r.name)) === key)
    .sort((a, b) => {
      const typeDiff =
        (READING_TYPE_ORDER[a.readingType] ?? 9) - (READING_TYPE_ORDER[b.readingType] ?? 9);
      if (typeDiff !== 0) return typeDiff;
      const aHafs = a.riwaya === "حفص عن عاصم" ? 0 : 1;
      const bHafs = b.riwaya === "حفص عن عاصم" ? 0 : 1;
      if (aHafs !== bHafs) return aHafs - bHafs;
      return String(a.style || "").localeCompare(String(b.style || ""), "ar");
    });
}

function mergeQuranifyEntries(built, qfItems) {
  if (!Array.isArray(qfItems) || !qfItems.length) return built;
  for (const qf of qfItems) {
    const id = String(qf?.id || "").trim();
    const serverRaw = String(qf?.server || "").trim();
    const fmap = qf?.qaFileMap;
    if (!id || !serverRaw.startsWith("https://media.quranify.pro/") || !fmap || typeof fmap !== "object") {
      continue;
    }
    const server = serverRaw.endsWith("/") ? serverRaw : `${serverRaw}/`;
    const style = String(qf?.style || "حفص عن عاصم - مرتل — Quranify").trim();
    const [rt, rtLabel] = classifyClientReadingType(style);
    const rw = classifyClientRiwaya(style);
    const qfKey = getReciterBaseKey(qf?.name || "");
    const qfSurahs = Array.isArray(qf?.surahs)
      ? qf.surahs.map(Number).filter((n) => n >= 1 && n <= 114 && Boolean(fmap[String(n)]))
      : [];
    if (!qfSurahs.length) continue;

    const covered = new Set();
    for (const item of built) {
      const iStyle = item.style || "";
      const iRt = item.readingType || classifyClientReadingType(iStyle)[0];
      const iRw = item.riwaya || classifyClientRiwaya(iStyle);
      if (getReciterBaseKey(item.name || "") !== qfKey || iRt !== rt || iRw !== rw) continue;
      for (const s of item.surahs || []) covered.add(Number(s));
      if (!item.qfServer) {
        item.qfServer = server;
        item.qfFileMap = fmap;
      }
    }
    const allCovered = qfSurahs.every((s) => covered.has(s));
    if (!allCovered && !built.some((x) => x.id === id)) {
      built.push({
        id,
        name: String(qf.name || "").trim(),
        style,
        readingType: rt,
        readingTypeLabel: rtLabel,
        riwaya: rw,
        server,
        fallbackServers: [],
        surahs: qfSurahs,
        qaFileMap: fmap,
        timingId: null,
        era: "recent",
        eraLabel: qf.country ? `Quranify • ${qf.country}` : "Quranify.pro",
      });
    }
  }
  return built;
}

export async function loadFullRecitersCatalog() {
  if (!invoke) {
    const storage = typeof localStorage !== "undefined" ? localStorage : null;
    if (storage) {
      for (const oldKey of LEGACY_CATALOG_CACHE_KEYS) {
        try {
          storage.removeItem(oldKey);
        } catch {}
      }
    }
    try {
      const cachedRaw = storage ? storage.getItem(CATALOG_CACHE_KEY) : null;
      if (cachedRaw) {
        const cached = JSON.parse(cachedRaw);
        if (Array.isArray(cached) && cached.length > 80) {
          catalog = cached.map(enrichReciter);
          return catalog;
        }
      }
      if (typeof fetch !== "function") return catalog;
      const [recRes, readRes, qfRes] = await Promise.all([
        fetch("https://www.mp3quran.net/api/v3/reciters?language=ar").then((r) => (r.ok ? r.json() : null)).catch(() => null),
        fetch("https://www.mp3quran.net/api/v3/ayat_timing/reads").then((r) => (r.ok ? r.json() : null)).catch(() => null),
        fetch("data/quranify_catalog.json").then((r) => (r.ok ? r.json() : null)).catch(() => null),
      ]);
      const timingMap = new Map();
      if (Array.isArray(readRes)) {
        for (const r of readRes) {
          if (r?.folder_url && r?.id) {
            timingMap.set(String(r.folder_url).replace(/\/+$/, ""), r.id);
          }
        }
      }
      if (Array.isArray(recRes?.reciters)) {
        const built = [];
        for (const rec of recRes.reciters) {
          const name = String(rec.name || "").trim();
          for (const m of rec.moshaf || []) {
            const srv = String(m.server || "").trim();
            if (!srv.startsWith("https://")) continue;
            const surahs = String(m.surah_list || "")
              .split(",")
              .map((s) => parseInt(s.trim(), 10))
              .filter((n) => n >= 1 && n <= 114);
            if (!surahs.length) continue;
            const normSrv = srv.replace(/\/+$/, "");
            built.push({
              id: `${rec.id}_${m.id}`,
              name,
              style: String(m.name || "").trim(),
              server: `${normSrv}/`,
              surahs,
              timingId: timingMap.get(normSrv) ?? null,
            });
          }
        }
        if (built.length > 80) {
          mergeQuranifyEntries(built, qfRes);
          for (const f of FALLBACK_RECITERS) {
            if (built.some((x) => x.id === f.id)) continue;
            const fKey = getReciterBaseKey(f.name || "");
            const covered = new Set();
            for (const item of built) {
              if (getReciterBaseKey(item.name || "") === fKey) {
                for (const s of item.surahs || []) covered.add(Number(s));
              }
            }
            const fCovered = (f.surahs || []).length > 0 && f.surahs.every((s) => covered.has(Number(s)));
            if (!fCovered) built.push(f);
          }
          catalog = built.map(enrichReciter);
          if (storage) {
            try {
              storage.setItem(CATALOG_CACHE_KEY, JSON.stringify(built));
            } catch {}
          }
        }
      } else if (Array.isArray(qfRes) && qfRes.length > 0) {
        const merged = mergeQuranifyEntries(FALLBACK_RECITERS.map((r) => ({ ...r })), qfRes);
        catalog = merged.map(enrichReciter);
      }
    } catch (err) {
      console.warn("Web catalog fetch fallback:", err);
    }
    return catalog;
  }
  try {
    const list = await invoke("fetch_reciters_catalog");
    if (Array.isArray(list) && list.length > 0) {
      catalog = list.map(enrichReciter);
    }
  } catch (err) {
    console.warn("Using fallback reciters list:", err);
  }
  return catalog;
}

export async function resolveQaSurahsForReciter(reciter) {
  if (!reciter?.qaQariId || reciter.qaFileMap) return reciter;
  try {
    let fileMap = null;
    if (invoke) {
      fileMap = await invoke("fetch_qa_surahs", { qaQariId: reciter.qaQariId });
    } else if (typeof fetch === "function") {
      const resp = await fetch(`https://quranicaudio.com/api/qaris/${reciter.qaQariId}/audio_files/mp3`);
      if (resp.ok) {
        const arr = await resp.json();
        if (Array.isArray(arr)) {
          fileMap = {};
          for (const item of arr) {
            const sid = Number(item?.surah_id);
            if (sid >= 1 && sid <= 114 && item?.file_name) {
              fileMap[String(sid)] = String(item.file_name);
            }
          }
        }
      }
    }
    if (fileMap && typeof fileMap === "object") {
      const available = Object.keys(fileMap)
        .map(Number)
        .filter((n) => n >= 1 && n <= 114)
        .sort((a, b) => a - b);
      if (available.length > 0) {
        reciter.qaFileMap = fileMap;
        reciter.surahs = available;
      }
    }
  } catch (err) {
    console.warn("Could not fetch QA surah map:", err);
  }
  return reciter;
}

export function getReciterById(id) {
  const normId = normalizeLegacyReciterId(id, catalog);
  const exact = catalog.find((r) => r.id === normId);
  if (exact) return exact;
  const prefix = String(normId).split("_")[0];
  const byReciter = catalog.find((r) => r.id.startsWith(`${prefix}_`));
  if (byReciter) return byReciter;
  const husary = catalog.find(
    (r) => r.name.includes("الحصري") && r.style.includes("حفص") && r.style.includes("مرتل")
  );
  return husary || catalog[0];
}

export function buildSurahAudioUrl(reciter, surahNumber) {
  const mappedFile = reciter?.qaFileMap?.[String(surahNumber)];
  if (mappedFile) {
    const base = String(reciter.server || "").endsWith("/") ? reciter.server : `${reciter.server}/`;
    return `${base}${mappedFile}`;
  }
  if (String(reciter?.server || "").includes("media.quranify.pro")) {
    return "";
  }
  const padded = String(surahNumber).padStart(3, "0");
  return `${reciter.server}${padded}.mp3`;
}

export function buildSurahFallbackUrls(reciter, surahNumber, primaryUrl) {
  const urls = [];
  const add = (u) => {
    if (u && !urls.includes(u)) urls.push(u);
  };
  add(primaryUrl);
  add(buildSurahAudioUrl(reciter, surahNumber));
  const padded = String(surahNumber).padStart(3, "0");
  for (const srv of reciter?.fallbackServers || []) {
    if (String(srv).includes("media.quranify.pro")) continue;
    const clean = srv.endsWith("/") ? srv : `${srv}/`;
    add(`${clean}${padded}.mp3`);
  }
  const qfFile = reciter?.qfFileMap?.[String(surahNumber)];
  if (reciter?.qfServer && qfFile) {
    const qfBase = reciter.qfServer.endsWith("/") ? reciter.qfServer : `${reciter.qfServer}/`;
    add(`${qfBase}${qfFile}`);
  }
  return urls;
}
