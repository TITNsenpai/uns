/**
 * Offline Uthmani Quran dataset loader, Arabic normalization,
 * word tokenization for synced recitation, and full-Quran Ayah search.
 */

const BISMILLAH_PREFIX = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ ";
const ARABIC_INDIC = ["٠", "١", "٢", "٣", "٤", "٥", "٦", "٧", "٨", "٩"];
const ORNAMENT_ONLY_RE = /^[\u06D6-\u06ED\u06DE\u06E9]+$/;

let cachedSurahs = [];
let searchIndex = null;

export function toArabicDigits(value) {
  return String(value).replace(/\d/g, (d) => ARABIC_INDIC[Number(d)]);
}

export function normalizeArabic(text) {
  return text
    .replace(/[\u064B-\u065F\u0670\u06D6-\u06ED\u06DE\u06E9\uFEFF]/g, "")
    .replace(/[أإآٱ]/g, "ا")
    .replace(/ة/g, "ه")
    .replace(/ى/g, "ي")
    .replace(/\s+/g, " ")
    .trim();
}

export async function loadQuranData() {
  if (cachedSurahs.length > 0) return cachedSurahs;
  const response = await fetch("data/quran.json");
  if (!response.ok) {
    throw new Error(`Failed to load offline Quran dataset (${response.status})`);
  }
  cachedSurahs = await response.json();
  searchIndex = null;
  return cachedSurahs;
}

function ensureSearchIndex() {
  if (searchIndex) return searchIndex;
  const idx = [];
  for (const surah of cachedSurahs) {
    const surahNorm = normalizeArabic(surah.name);
    for (const ayah of surah.ayahs) {
      const cleanText = formatAyahText(surah.n, ayah);
      idx.push({
        surahNumber: surah.n,
        surahName: surah.name,
        surahNorm,
        ayahNumber: ayah.n,
        text: cleanText,
        normText: normalizeArabic(cleanText),
      });
    }
  }
  searchIndex = idx;
  return searchIndex;
}

export function getSurahByNumber(number) {
  return cachedSurahs.find((s) => s.n === number) || cachedSurahs[0];
}

export function formatAyahText(surahNumber, ayah) {
  let text = ayah.t.replace(/^\uFEFF/, "");
  if (surahNumber !== 1 && surahNumber !== 9 && ayah.n === 1) {
    if (text.startsWith(BISMILLAH_PREFIX)) {
      text = text.slice(BISMILLAH_PREFIX.length);
    }
  }
  return text.replace(/(?<=\S)\s+(?=[\u06D6-\u06DC])/g, "");
}

/**
 * Splits an ayah into tokens aligned with Quran.com 1-based word indices,
 * keeping standalone waqf/ornament glyphs attached without shifting word numbers.
 */
export function tokenizeAyahWords(text) {
  const rawTokens = text.trim().split(/\s+/);
  const tokens = [];
  let wordIndex = 0;

  for (const token of rawTokens) {
    if (!token) continue;
    if (ORNAMENT_ONLY_RE.test(token)) {
      tokens.push({ text: token, wordIndex: null });
    } else {
      wordIndex += 1;
      tokens.push({ text: token, wordIndex });
    }
  }
  return tokens;
}

export function searchAyahs(query, limit = 30) {
  const norm = normalizeArabic(query);
  if (norm.length < 2) return [];
  const results = [];
  for (const entry of ensureSearchIndex()) {
    if (entry.normText.includes(norm)) {
      results.push(entry);
      if (results.length >= limit) break;
    }
  }
  return results;
}

export function formatRevelationType(type) {
  return type === "Meccan" ? "مكية" : "مدنية";
}
