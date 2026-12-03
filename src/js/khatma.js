/**
 * Khatma Planner: divides the 604-page / 6236-ayah Quran across a chosen day count
 * and tracks daily completion.
 */

import { toArabicDigits } from "./quran_data.js";

export function todayEpochDay() {
  const now = new Date();
  return Math.floor(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 86400000);
}

export function buildKhatmaSchedule(surahs, days) {
  const totalPages = 604;
  const clampedDays = Math.max(3, Math.min(365, days));
  const pagesPerDay = totalPages / clampedDays;

  // Flatten all ayahs with surah reference for accurate range lookup
  const allAyahs = [];
  for (const s of surahs) {
    for (const a of s.ayahs) {
      allAyahs.push({ surah: s.n, surahName: s.name, ayah: a.n, page: a.p || 1 });
    }
  }

  const schedule = [];
  for (let d = 0; d < clampedDays; d += 1) {
    const startPage = Math.floor(d * pagesPerDay) + 1;
    const endPage = d === clampedDays - 1 ? totalPages : Math.floor((d + 1) * pagesPerDay);

    const inRange = allAyahs.filter((a) => a.page >= startPage && a.page <= endPage);
    const first = inRange[0] || allAyahs[0];
    const last = inRange[inRange.length - 1] || allAyahs[allAyahs.length - 1];

    schedule.push({
      dayIndex: d,
      startPage,
      endPage,
      startSurah: first.surah,
      startSurahName: first.surahName,
      startAyah: first.ayah,
      endSurah: last.surah,
      endSurahName: last.surahName,
      endAyah: last.ayah,
    });
  }
  return schedule;
}

export function formatWirdSummary(wird) {
  if (!wird) return "";
  if (wird.startSurah === wird.endSurah) {
    return `${wird.startSurahName} (آية ${toArabicDigits(wird.startAyah)} – ${toArabicDigits(wird.endAyah)}) • ص ${toArabicDigits(wird.startPage)}–${toArabicDigits(wird.endPage)}`;
  }
  return `من ${wird.startSurahName} (${toArabicDigits(wird.startAyah)}) إلى ${wird.endSurahName} (${toArabicDigits(wird.endAyah)}) • ص ${toArabicDigits(wird.startPage)}–${toArabicDigits(wird.endPage)}`;
}
