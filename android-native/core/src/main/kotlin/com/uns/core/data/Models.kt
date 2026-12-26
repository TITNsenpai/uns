package com.uns.core.data

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class Ayah(
    val n: Int,
    val t: String,
    val p: Int = 1,
    val j: Int = 1,
)

@Serializable
data class Surah(
    val n: Int,
    val name: String,
    @SerialName("type") val revType: String = "Meccan",
    val ayahs: List<Ayah> = emptyList(),
)

@Serializable
data class Reciter(
    val id: String,
    val name: String,
    val style: String = "",
    val readingType: String = "murattal",
    val readingTypeLabel: String = "المصحف المرتل",
    val riwaya: String = "حفص عن عاصم",
    val era: String = "",
    val eraLabel: String = "",
    val server: String,
    val fallbackServers: List<String> = emptyList(),
    val surahs: List<Int> = (1..114).toList(),
    val timingId: Long? = null,
    val quranComId: Int? = null,
    val qaQariId: Long? = null,
    val qaFileMap: Map<String, String> = emptyMap(),
    val qfServer: String? = null,
    val qfFileMap: Map<String, String> = emptyMap(),
    val photoAsset: String? = null,
)

@Serializable
data class Playlist(
    val id: String,
    val name: String,
    val surahs: List<Int> = emptyList(),
)

@Serializable
data class KhatmaPlan(
    val days: Int = 30,
    val startDay: Long = 0L,
    val doneDays: List<Int> = emptyList(),
)

@Serializable
data class UnsPreferences(
    val lastSurah: Int = 1,
    val lastReciterId: String = "118_118",
    val lastPositionMs: Long = 0L,
    val speed: Float = 1.0f,
    val repeatMode: String = "auto_next", // auto_next | repeat_one | stop_end
    val favorites: List<Int> = listOf(1, 18, 36, 55, 67),
    val favoriteReciters: List<String> = listOf("118_118", "123_123", "112_112"),
    val coloredBookmarks: Map<String, String> = emptyMap(), // "surah:ayah" -> gold|emerald|sapphire|crimson
    val playlists: List<Playlist> = listOf(
        Playlist("dawn", "تلاوات الفجر", listOf(1, 36, 55, 67, 78)),
        Playlist("friday", "سنن الجمعة", listOf(18, 62, 87, 88)),
    ),
    val khatma: KhatmaPlan? = null,
    val dailyWirdGoalAyahs: Int = 20,
    val dailyAyahsReadToday: Int = 0,
    val dailyAyahsDate: Long = 0L,
    val dailyStreakCount: Int = 0,
    val dailyStreakLastDay: Long = 0L,
    val hifzMemorized: Map<Int, List<String>> = emptyMap(),
    val prayerCity: String = "cairo",
    val themeKey: String = "liquid_glass",
    val backgroundId: String = "underwater_photo_2",
    val fontScale: Float = 1.0f,
    val syncOffsetMs: Int = 75,
    val mushafLightMode: Int = 0, // 0=day, 1=night, 2=parchment
    val showAyahOverlay: Boolean = true,
)

enum class DhikrCategory(val label: String) {
    MORNING("أذكار الصباح"),
    EVENING("أذكار المساء"),
    AFTER_PRAYER("بعد الصلاة"),
}

data class DhikrItem(
    val id: String,
    val category: DhikrCategory,
    val title: String,
    val text: String,
    val targetCount: Int,
    val benefit: String,
)

data class BackgroundPreset(
    val id: String,
    val label: String,
    val assetPath: String,
)

val BUILTIN_BACKGROUNDS: List<BackgroundPreset> = listOf(
    BackgroundPreset("underwater_photo_2", "أعماق البحر", "backgrounds/underwater_photo_2.jpg"),
    BackgroundPreset("underwater_photo_8", "أعماق الزمرد", "backgrounds/underwater_photo_8.jpg"),
    BackgroundPreset("underwater_photo_1", "صفاء الماء", "backgrounds/underwater_photo_1.jpg"),
    BackgroundPreset("space_photo_1", "سديم الكون", "backgrounds/space_photo_1.jpg"),
    BackgroundPreset("space_photo_2", "سماء النجوم", "backgrounds/space_photo_2.jpg"),
    BackgroundPreset("forest_photo_1", "هدوء الغابة", "backgrounds/forest_photo_1.jpg"),
    BackgroundPreset("ice_photo_1", "سكينة الجليد", "backgrounds/ice_photo_1.jpg"),
    BackgroundPreset("rain_photo_1", "مطر هادئ", "backgrounds/rain_photo_1.jpg"),
    BackgroundPreset("water_photo_1", "شاطئ الفجر", "backgrounds/water_photo_1.jpg"),
)

enum class HifzHideMode(val label: String) {
    OFF("إظهار كامل"),
    PARTIAL("إخفاء تدريجي"),
    FULL("إخفاء كامل");

    fun next(): HifzHideMode = when (this) {
        OFF -> PARTIAL
        PARTIAL -> FULL
        FULL -> OFF
    }
}

private val ARABIC_DIGITS = charArrayOf('٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩')

fun toArabicDigits(value: String): String = buildString(value.length) {
    for (ch in value) {
        append(if (ch in '0'..'9') ARABIC_DIGITS[ch - '0'] else ch)
    }
}

fun toArabicDigits(value: Int): String = toArabicDigits(value.toString())

fun formatMmSs(ms: Long): String {
    if (ms <= 0L) return "0:00"
    val total = ms / 1000L
    val m = total / 60L
    val s = total % 60L
    return String.format(java.util.Locale.US, "%d:%02d", m, s)
}

fun formatDurationAr(ms: Long): String = toArabicDigits(formatMmSs(ms))

fun todayEpochDay(): Long {
    val now = System.currentTimeMillis()
    val offset = java.util.TimeZone.getDefault().getOffset(now)
    return (now + offset) / 86_400_000L
}
