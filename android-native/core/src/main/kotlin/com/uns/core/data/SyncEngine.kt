package com.uns.core.data

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.OkHttpClient
import okhttp3.Request
import java.util.concurrent.TimeUnit
import kotlin.math.max

data class AyahTiming(
    val ayah: Int,
    val startMs: Long,
    val endMs: Long,
)

enum class SyncKind(val badge: String) {
    WORD("تزامن كلمة بكلمة"),
    AYAH("تتبع الآيات"),
    ESTIMATED("تتبع تقديري"),
    NONE(""),
}

data class ActiveSync(
    val ayahNum: Int,
    val progress: Float,
    val kind: SyncKind,
)

class SyncEngine {
    private val json = Json { ignoreUnknownKeys = true }
    private val http = OkHttpClient.Builder()
        .connectTimeout(8, TimeUnit.SECONDS)
        .readTimeout(12, TimeUnit.SECONDS)
        .build()

    @Volatile
    var kind: SyncKind = SyncKind.NONE
        private set

    @Volatile
    var surahNum: Int = 0
        private set

    @Volatile
    private var timings: List<AyahTiming> = emptyList()

    fun currentTimings(forSurah: Int? = null): List<AyahTiming> =
        if (forSurah == null || surahNum == forSurah) timings else emptyList()

    fun buildEstimated(surah: Surah, durationMs: Long) {
        if (surah.ayahs.isEmpty() || durationMs <= 1000L) return
        val weights = surah.ayahs.map { max(6, it.t.length).toDouble() }
        val sum = weights.sum().coerceAtLeast(1.0)
        var cursor = 0L
        timings = surah.ayahs.mapIndexed { idx, a ->
            val span = ((weights[idx] / sum) * durationMs).toLong().coerceAtLeast(500L)
            val start = cursor
            val end = if (idx == surah.ayahs.lastIndex) durationMs else (cursor + span).coerceAtMost(durationMs)
            cursor = end
            AyahTiming(a.n, start, end)
        }
        surahNum = surah.n
        kind = SyncKind.ESTIMATED
    }

    fun fetchMp3QuranTimings(timingId: Long, surah: Int): Boolean {
        val req = Request.Builder()
            .url("https://www.mp3quran.net/api/v3/ayat_timing?surah=$surah&read=$timingId")
            .build()
        val body = runCatching {
            http.newCall(req).execute().use { r -> if (r.isSuccessful) r.body?.string() else null }
        }.getOrNull() ?: return false
        return runCatching {
            val arr = json.parseToJsonElement(body).jsonArray
            val parsed = arr.mapNotNull { el ->
                val obj = el.jsonObject
                val ayah = obj["ayah"]?.jsonPrimitive?.intOrNull ?: return@mapNotNull null
                val start = obj["start_time"]?.jsonPrimitive?.doubleOrNull?.toLong() ?: return@mapNotNull null
                val end = obj["end_time"]?.jsonPrimitive?.doubleOrNull?.toLong() ?: start
                AyahTiming(ayah, start, end)
            }.sortedBy { it.startMs }
            if (parsed.isNotEmpty()) {
                timings = parsed
                surahNum = surah
                kind = SyncKind.AYAH
                true
            } else {
                false
            }
        }.getOrDefault(false)
    }

    fun evaluate(posMs: Long, offsetMs: Int, forSurah: Int? = null): ActiveSync? {
        if (forSurah != null && surahNum != forSurah) return null
        val list = timings
        if (list.isEmpty()) return null
        val t = (posMs + offsetMs).coerceAtLeast(0L)
        val entry = list.firstOrNull { t in it.startMs..it.endMs }
            ?: list.lastOrNull { it.startMs <= t }
            ?: list.first()
        val span = (entry.endMs - entry.startMs).coerceAtLeast(1L)
        val pct = ((t - entry.startMs).toFloat() / span.toFloat()).coerceIn(0f, 1f)
        return ActiveSync(entry.ayah, pct, kind)
    }

    fun clear() {
        timings = emptyList()
        surahNum = 0
        kind = SyncKind.NONE
    }
}
