package com.uns.core.data

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json

data class SearchHit(
    val surahNumber: Int,
    val surahName: String,
    val ayahNumber: Int,
    val text: String,
)

class QuranRepository(private val context: Context) {
    private val json = Json { ignoreUnknownKeys = true }
    @Volatile
    private var cachedSurahs: List<Surah>? = null

    suspend fun loadSurahs(): List<Surah> = withContext(Dispatchers.IO) {
        cachedSurahs?.let { return@withContext it }
        val raw = context.assets.open("data/quran.json").bufferedReader(Charsets.UTF_8).use { it.readText() }
        val parsed = json.decodeFromString<List<Surah>>(raw)
        cachedSurahs = parsed
        parsed
    }

    fun getLoaded(): List<Surah> = cachedSurahs.orEmpty()

    fun surahByNumber(number: Int): Surah? =
        cachedSurahs?.firstOrNull { it.n == number } ?: cachedSurahs?.firstOrNull()

    fun firstPageForSurah(surahNum: Int): Int =
        surahByNumber(surahNum)?.ayahs?.firstOrNull()?.p?.coerceIn(1, 604) ?: 1

    fun firstPageForJuz(juzNum: Int): Int {
        val target = juzNum.coerceIn(1, 30)
        for (s in cachedSurahs.orEmpty()) {
            for (a in s.ayahs) {
                if (a.j == target) return a.p.coerceIn(1, 604)
            }
        }
        return 1
    }

    fun ayahsOnPage(page: Int): List<Triple<Surah, Ayah, Boolean>> {
        val target = page.coerceIn(1, 604)
        val out = ArrayList<Triple<Surah, Ayah, Boolean>>(20)
        for (s in cachedSurahs.orEmpty()) {
            for (a in s.ayahs) {
                if (a.p == target) out.add(Triple(s, a, a.n == 1))
            }
        }
        return out
    }

    fun search(query: String, limit: Int = 30): List<SearchHit> {
        val norm = normalizeArabic(query)
        if (norm.length < 2) return emptyList()
        val hits = ArrayList<SearchHit>(limit)
        for (s in cachedSurahs.orEmpty()) {
            val sNorm = normalizeArabic(s.name)
            if (sNorm.contains(norm) || s.n.toString() == norm) {
                s.ayahs.firstOrNull()?.let { first ->
                    hits.add(SearchHit(s.n, cleanSurahTitle(s.name), first.n, formatAyahText(s.n, first)))
                }
                if (hits.size >= limit) break
            }
            for (a in s.ayahs) {
                val clean = formatAyahText(s.n, a)
                if (normalizeArabic(clean).contains(norm)) {
                    hits.add(SearchHit(s.n, cleanSurahTitle(s.name), a.n, clean))
                    if (hits.size >= limit) return hits
                }
            }
        }
        return hits
    }

    companion object {
        private val BISMILLAH_REGEX = Regex("^ب\\u0651?ِسْمِ ٱلل\\u0651?َهِ ٱلر\\u0651?َحْمَٰنِ ٱلر\\u0651?َحِيمِ\\s+")
        private val WAQF_SPACE_REGEX = Regex("""(?<=\S)\s+(?=[\u06D6-\u06DC])""")

        fun formatAyahText(surahNumber: Int, ayah: Ayah): String {
            var text = ayah.t.trimStart('\uFEFF')
            if (surahNumber != 1 && surahNumber != 9 && ayah.n == 1) {
                text = text.replaceFirst(BISMILLAH_REGEX, "")
            }
            return text.replace(WAQF_SPACE_REGEX, "")
        }

        fun revelationLabel(type: String): String = if (type == "Meccan") "مكية" else "مدنية"

        fun cleanSurahTitle(name: String): String = buildString(name.length) {
            for (ch in name) {
                val code = ch.code
                val isMark = code in 0x064B..0x065F || code == 0x0670 || code in 0x06D6..0x06ED || code in 0x0610..0x061A || code == 0xFEFF || code == 0x0640
                if (isMark) continue
                append(if (ch == '\u0671') 'ا' else ch)
            }
        }

        fun normalizeArabic(input: String): String = buildString(input.length) {
            var lastSpace = true
            for (ch in input) {
                val code = ch.code
                if (code in 0x064B..0x065F || code == 0x0670 || code in 0x06D6..0x06ED || code == 0xFEFF || code == 0x0640) continue
                val mapped = when (ch) {
                    'أ', 'إ', 'آ', 'ٱ' -> 'ا'
                    'ة' -> 'ه'
                    'ى', 'ئ' -> 'ي'
                    'ؤ' -> 'و'
                    in '٠'..'٩' -> ('0' + (ch - '٠'))
                    else -> ch
                }
                if (mapped.isWhitespace()) {
                    if (!lastSpace) {
                        append(' ')
                        lastSpace = true
                    }
                } else {
                    append(mapped)
                    lastSpace = false
                }
            }
        }.trim()

        fun formatHifzText(ayahText: String, mode: HifzHideMode, hideRatio: Float): String = when (mode) {
            HifzHideMode.OFF -> ayahText
            HifzHideMode.FULL -> "اختبار الحفظ نشط — استمع وردد من الذاكرة"
            HifzHideMode.PARTIAL -> {
                val words = ayahText.split(Regex("\\s+")).filter { it.isNotEmpty() }
                if (words.size <= 2) {
                    ayahText
                } else {
                    val maskable = words.size - 1
                    val hideCount = (maskable * hideRatio.coerceIn(0.2f, 0.95f)).toInt().coerceIn(1, maskable)
                    words.mapIndexed { idx, w ->
                        if (idx == 0) w
                        else if (words.size - 1 - idx < hideCount) "ـ".repeat((w.length / 2).coerceIn(3, 6))
                        else w
                    }.joinToString(" ")
                }
            }
        }
    }
}
