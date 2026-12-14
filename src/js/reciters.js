/**
 * Unified 450+ reciter, reading-style, ten-qira'at & historical-era catalog
 * (mp3quran.net + QuranicAudio archives), enriched with Quran.com v4 word-by-word sync
 * and per-reciter variant grouping.
 */

const invoke = window.__TAURI__?.core?.invoke;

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

function matchQuranComId(name, style) {
  const key = getReciterBaseKey(name);
  if (!style.includes("حفص") || style.includes("تراويح") || style.includes("القديمة") || style.includes("كاليفورنيا") || style.includes("المتصلة")) {
    return null;
  }
  if (key.includes("الحصري")) {
    if (style.includes("المعلم")) return 12;
    if (style.includes("مرتل") && !style.includes("المجود")) return 6;
  }
  if (key.includes("المنشاوي")) {
    if (style.includes("المجود") || style.includes("مجود")) return 8;
    if (style.includes("مرتل")) return 9;
  }
  if (key.includes("عبدالباسط")) {
    if (style.includes("المجود") || style.includes("مجود")) return 1;
    if (style.includes("مرتل")) return 2;
  }
  if (key.includes("العفاسي") && style.includes("مرتل")) return 7;
  if (key.includes("الشريم") && style.includes("مرتل")) return 10;
  if (key.includes("السديس") && style.includes("مرتل")) return 3;
  if (key.includes("الشاطري") && style.includes("مرتل")) return 4;
  if (key.includes("هاني الرفاعي") && style.includes("مرتل")) return 5;
  if (key.includes("ياسر الدوسري") && style.includes("مرتل")) return 97;
  if (key.includes("الطنيجي") && style.includes("مرتل")) return 161;
  return null;
}

function enrichReciter(reciter) {
  const style = reciter.style || "";
  const [fallbackType, fallbackTypeLabel] = classifyClientReadingType(style);
  return {
    ...reciter,
    reciterKey: getReciterBaseKey(reciter.name || ""),
    readingType: reciter.readingType || fallbackType,
    readingTypeLabel: reciter.readingTypeLabel || fallbackTypeLabel,
    riwaya: reciter.riwaya || classifyClientRiwaya(style),
    era: reciter.era || "",
    eraLabel: reciter.eraLabel || "",
    quranComId:
      reciter.quranComId ??
      (reciter.qaQariId ? null : matchQuranComId(reciter.name || "", style)),
  };
}

export function getVariantShortLabel(reciter) {
  if (!reciter) return "";
  const s = reciter.style || "";
  const rw = reciter.riwaya || "حفص عن عاصم";
  const rt = reciter.readingType || "murattal";

  if (rt === "muallim") {
    if (s.includes("أطفال") || s.includes("اطفال")) return "المعلم للأطفال";
    if (s.includes("القصر")) return "المعلم بالقصر";
    return "المصحف المعلم";
  }
  if (rt === "mujawwad") {
    if (rw !== "حفص عن عاصم") {
      return `مجود • ${rw.split(" عن ")[0]}`;
    }
    if (s.includes("التوسط")) return "المجود بالتوسط";
    return reciter.qaQariId ? "المصحف المجود (أرشيف)" : "المصحف المجود";
  }
  if (rt === "taraweeh") {
    return reciter.eraLabel ? `تراويح • ${reciter.eraLabel}` : s || "تراويح";
  }
  if (rt === "special") {
    if (s.includes("الإذاعة")) return "تسجيل الإذاعة";
    if (s.includes("1967") || s.includes("1387")) return "تسجيل ١٩٦٧م";
    if (s.includes("الأستوديو") || s.includes("ستديو")) return "تسجيل الأستوديو";
    if (s.includes("مميزة")) return "تلاوة مميزة";
    if (reciter.eraLabel) return `${s.split("—")[0].trim()} (${reciter.eraLabel})`;
    return s;
  }

  // Murattal & Riwayat
  if (rw !== "حفص عن عاصم") {
    if (s.includes("الأزرق")) return "ورش (الأزرق)";
    if (s.includes("الأصبهاني")) return "ورش (الأصبهاني)";
    if (s.includes("أبي نشيط")) return "قالون (أبي نشيط)";
    if (s.includes("بالقصر")) return "قالون بالقصر";
    return reciter.qaQariId ? `${rw} (أرشيف)` : rw;
  }
  const archiveTag = reciter.qaQariId && !reciter.eraLabel ? " (أرشيف)" : "";
  if (s.includes("جودة أستوديو")) return "مرتل • أستوديو";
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
    surahs: ALL_SURAHS,
    timingId: null,
    quranComId: 6,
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
    surahs: ALL_SURAHS,
    timingId: null,
    era: "classic",
    eraLabel: "١٩٦٧م • ١٣٨٧هـ",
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

export { enrichReciter };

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

export async function loadFullRecitersCatalog() {
  if (!invoke) {
    try {
      const cachedRaw = localStorage.getItem("uns_web_catalog_v2");
      if (cachedRaw) {
        const cached = JSON.parse(cachedRaw);
        if (Array.isArray(cached) && cached.length > 80) {
          catalog = cached.map(enrichReciter);
          return catalog;
        }
      }
      const [recRes, readRes] = await Promise.all([
        fetch("https://www.mp3quran.net/api/v3/reciters?language=ar").then((r) => (r.ok ? r.json() : null)).catch(() => null),
        fetch("https://www.mp3quran.net/api/v3/ayat_timing/reads").then((r) => (r.ok ? r.json() : null)).catch(() => null),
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
          for (const f of FALLBACK_RECITERS) {
            if (!built.some((x) => x.id === f.id)) built.push(f);
          }
          catalog = built.map(enrichReciter);
          try {
            localStorage.setItem("uns_web_catalog_v2", JSON.stringify(built));
          } catch {}
        }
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
    } else {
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
  const exact = catalog.find((r) => r.id === id);
  if (exact) return exact;
  const prefix = String(id).split("_")[0];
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
    return `${reciter.server}${mappedFile}`;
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
    const clean = srv.endsWith("/") ? srv : `${srv}/`;
    add(`${clean}${padded}.mp3`);
  }
  return urls;
}
