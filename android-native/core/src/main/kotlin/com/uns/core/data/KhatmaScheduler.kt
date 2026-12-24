package com.uns.core.data

import kotlin.math.floor

data class KhatmaWird(
    val dayIndex: Int,
    val startPage: Int,
    val endPage: Int,
    val startSurah: Int,
    val startSurahName: String,
    val startAyah: Int,
    val endSurah: Int,
    val endSurahName: String,
    val endAyah: Int,
) {
    fun summaryAr(): String {
        val sName = QuranRepository.cleanSurahTitle(startSurahName)
        val eName = QuranRepository.cleanSurahTitle(endSurahName)
        return if (startSurah == endSurah) {
            toArabicDigits("$sName (آية $startAyah – $endAyah) • ص $startPage–$endPage")
        } else {
            toArabicDigits("من $sName ($startAyah) إلى $eName ($endAyah) • ص $startPage–$endPage")
        }
    }
}

object KhatmaScheduler {
    fun build(surahs: List<Surah>, days: Int): List<KhatmaWird> {
        if (surahs.isEmpty()) return emptyList()
        val clamped = days.coerceIn(3, 365)
        val perDay = 604.0 / clamped.toDouble()
        val all = ArrayList<Triple<Surah, Ayah, Int>>(6240)
        for (s in surahs) {
            for (a in s.ayahs) all.add(Triple(s, a, a.p.coerceAtLeast(1)))
        }
        if (all.isEmpty()) return emptyList()

        return (0 until clamped).map { d ->
            val sp = floor(d * perDay).toInt() + 1
            val ep = if (d + 1 == clamped) 604 else floor((d + 1) * perDay).toInt().coerceAtLeast(sp)
            var first = all.first()
            var last = all.last()
            var found = false
            for (item in all) {
                if (item.third in sp..ep) {
                    if (!found) {
                        first = item
                        found = true
                    }
                    last = item
                }
            }
            KhatmaWird(
                dayIndex = d,
                startPage = sp,
                endPage = ep,
                startSurah = first.first.n,
                startSurahName = first.first.name,
                startAyah = first.second.n,
                endSurah = last.first.n,
                endSurahName = last.first.name,
                endAyah = last.second.n,
            )
        }
    }
}
