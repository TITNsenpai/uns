package com.uns.core.data

import java.util.Calendar
import java.util.TimeZone
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.acos
import kotlin.math.asin
import kotlin.math.atan
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.floor
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.tan

data class PrayerCity(
    val id: String,
    val name: String,
    val lat: Double,
    val lng: Double,
    val stdOffsetHours: Double,
    val fajrAngle: Double,
    val ishaAngle: Double? = null,
    val ishaMins: Double? = null,
)

data class PrayerItem(
    val id: String,
    val label: String,
    val shortNote: String,
    val minutes: Int,
    val formatted: String,
    val passed: Boolean,
)

data class DailyPrayerTimes(
    val city: PrayerCity,
    val nowMins: Double,
    val items: List<PrayerItem>,
    val nextIndex: Int,
    val remainingMins: Int,
    val qiblaDegrees: Double,
)

object PrayerCalculator {
    val CITIES: List<PrayerCity> = listOf(
        PrayerCity("cairo", "القاهرة، مصر", 30.0444, 31.2357, 2.0, 19.5, ishaAngle = 17.5),
        PrayerCity("alexandria", "الإسكندرية، مصر", 31.2001, 29.9187, 2.0, 19.5, ishaAngle = 17.5),
        PrayerCity("makkah", "مكة المكرمة", 21.4225, 39.8262, 3.0, 18.5, ishaMins = 90.0),
        PrayerCity("madinah", "المدينة المنورة", 24.4672, 39.6112, 3.0, 18.5, ishaMins = 90.0),
        PrayerCity("riyadh", "الرياض", 24.7136, 46.6753, 3.0, 18.5, ishaMins = 90.0),
        PrayerCity("kuwait", "الكويت", 29.3759, 47.9774, 3.0, 18.0, ishaAngle = 17.5),
        PrayerCity("doha", "الدوحة", 25.2854, 51.531, 3.0, 18.5, ishaMins = 90.0),
        PrayerCity("dubai", "دبي", 25.2048, 55.2708, 4.0, 18.2, ishaAngle = 18.2),
        PrayerCity("amman", "عمّان", 31.9454, 35.9284, 3.0, 18.0, ishaAngle = 17.0),
        PrayerCity("jerusalem", "القدس الشريف", 31.7683, 35.2137, 2.0, 18.0, ishaAngle = 17.0),
        PrayerCity("baghdad", "بغداد", 33.3152, 44.3661, 3.0, 18.0, ishaAngle = 17.0),
        PrayerCity("casablanca", "الدار البيضاء", 33.5731, -7.5898, 1.0, 18.0, ishaAngle = 17.0),
        PrayerCity("tunis", "تونس", 36.8065, 10.1815, 1.0, 18.0, ishaAngle = 17.0),
        PrayerCity("algiers", "الجزائر", 36.7538, 3.0588, 1.0, 18.0, ishaAngle = 17.0),
        PrayerCity("istanbul", "إسطنبول", 41.0082, 28.9784, 3.0, 18.0, ishaAngle = 17.0),
        PrayerCity("london", "لندن", 51.5072, -0.1276, 0.0, 18.0, ishaAngle = 17.0),
    )

    private val META = listOf(
        Triple("fajr", "الفجر", "بداية الفجر الصادق وتلاوة السحر"),
        Triple("sunrise", "الشروق", "وقت الضحى والأذكار الصباحية"),
        Triple("dhuhr", "الظهر", "زوال الشمس ومنتصف النهار"),
        Triple("asr", "العصر", "الصلاة الوسطى وأذكار المساء"),
        Triple("maghrib", "المغرب", "غروب الشمس وبداية الليل"),
        Triple("isha", "العشاء", "السكينة وقيام الليل والوتر"),
    )

    private const val D2R = PI / 180.0
    private const val R2D = 180.0 / PI

    private fun dsin(d: Double) = sin(d * D2R)
    private fun dcos(d: Double) = cos(d * D2R)
    private fun dtan(d: Double) = tan(d * D2R)
    private fun darcsin(x: Double) = asin(x.coerceIn(-1.0, 1.0)) * R2D
    private fun darccos(x: Double) = acos(x.coerceIn(-1.0, 1.0)) * R2D
    private fun darccot(x: Double) = atan(1.0 / x) * R2D
    private fun fixHour(h: Double) = ((h % 24.0) + 24.0) % 24.0

    fun cityById(id: String): PrayerCity = CITIES.firstOrNull { it.id == id } ?: CITIES.first()

    fun computeQiblaDegrees(latDeg: Double, lngDeg: Double): Double {
        val kLat = 21.4225 * D2R
        val kLng = 39.8262
        val lat1 = latDeg * D2R
        val dlng = (kLng - lngDeg) * D2R
        val y = sin(dlng)
        val x = cos(lat1) * tan(kLat) - sin(lat1) * cos(dlng)
        return (atan2(y, x) * R2D + 360.0) % 360.0
    }

    private fun daysInMonth(year: Int, month: Int): Int = when (month) {
        1, 3, 5, 7, 8, 10, 12 -> 31
        4, 6, 9, 11 -> 30
        2 -> if ((year % 4 == 0 && year % 100 != 0) || year % 400 == 0) 29 else 28
        else -> 30
    }

    private fun dayOfWeek(year: Int, month: Int, day: Int): Int {
        val t = intArrayOf(0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4)
        val y = if (month < 3) year - 1 else year
        return ((y + y / 4 - y / 100 + y / 400 + t[(month - 1).coerceIn(0, 11)] + day) % 7 + 7) % 7
    }

    private fun lastWeekdayOfMonth(year: Int, month: Int, targetDow: Int): Int {
        val last = daysInMonth(year, month)
        val lastDow = dayOfWeek(year, month, last)
        return last - (((lastDow - targetDow) % 7 + 7) % 7)
    }

    private fun effectiveTzOffset(city: PrayerCity, year: Int, month: Int, day: Int): Double {
        val inDst = when (city.id) {
            "cairo", "alexandria" -> {
                val start = lastWeekdayOfMonth(year, 4, 5) // last Friday of April
                val end = lastWeekdayOfMonth(year, 10, 4) // last Thursday of October
                (month in 5..9) || (month == 4 && day >= start) || (month == 10 && day <= end)
            }
            "london" -> {
                val start = lastWeekdayOfMonth(year, 3, 0)
                val end = lastWeekdayOfMonth(year, 10, 0)
                (month in 4..9) || (month == 3 && day >= start) || (month == 10 && day < end)
            }
            "jerusalem" -> {
                val start = (lastWeekdayOfMonth(year, 3, 0) - 2).coerceAtLeast(1)
                val end = lastWeekdayOfMonth(year, 10, 0)
                (month in 4..9) || (month == 3 && day >= start) || (month == 10 && day < end)
            }
            else -> false
        }
        return if (inDst) city.stdOffsetHours + 1.0 else city.stdOffsetHours
    }

    private fun toJulian(year: Int, month: Int, day: Int): Double {
        var y = year
        var m = month
        if (m <= 2) {
            y -= 1
            m += 12
        }
        val a = floor(y / 100.0)
        val b = 2.0 - a + floor(a / 4.0)
        return floor(365.25 * (y + 4716)) + floor(30.6001 * (m + 1)) + day + b - 1524.5
    }

    private fun sunPosition(jd: Double): Pair<Double, Double> {
        val d = jd - 2451545.0
        val g = fixHour((357.529 + 0.98560028 * d) / 15.0) * 15.0
        val q = fixHour((280.459 + 0.98564736 * d) / 15.0) * 15.0
        val l = q + 1.915 * dsin(g) + 0.02 * dsin(2.0 * g)
        val e = 23.439 - 0.00000036 * d
        val ra = (atan2(dcos(e) * dsin(l), dcos(l)) * R2D) / 15.0
        val decl = darcsin(dsin(e) * dsin(l))
        val eqt = q / 15.0 - fixHour(ra)
        return decl to eqt
    }

    private fun sunAngleTime(angle: Double, jd: Double, lat: Double, ccw: Boolean): Double {
        val (decl, eqt) = sunPosition(jd)
        val noon = fixHour(12.0 - eqt)
        val ratio = ((-dsin(angle) - dsin(decl) * dsin(lat)) / (dcos(decl) * dcos(lat))).coerceIn(-0.999, 0.999)
        val t = (1.0 / 15.0) * darccos(ratio)
        return noon + if (ccw) -t else t
    }

    fun computeNow(cityId: String): DailyPrayerTimes {
        val city = cityById(cityId)
        val nowMs = System.currentTimeMillis()
        val utcCal = Calendar.getInstance(TimeZone.getTimeZone("UTC")).apply { timeInMillis = nowMs }
        val approxOffsetMs = (city.stdOffsetHours * 3_600_000.0).toLong()
        val localCal = Calendar.getInstance(TimeZone.getTimeZone("UTC")).apply { timeInMillis = nowMs + approxOffsetMs }
        var year = localCal.get(Calendar.YEAR)
        var month = localCal.get(Calendar.MONTH) + 1
        var day = localCal.get(Calendar.DAY_OF_MONTH)
        val tz = effectiveTzOffset(city, year, month, day)
        val actualOffsetMs = (tz * 3_600_000.0).toLong()
        if (actualOffsetMs != approxOffsetMs) {
            localCal.timeInMillis = nowMs + actualOffsetMs
            year = localCal.get(Calendar.YEAR)
            month = localCal.get(Calendar.MONTH) + 1
            day = localCal.get(Calendar.DAY_OF_MONTH)
        }
        val utcHour = utcCal.get(Calendar.HOUR_OF_DAY)
        val utcMin = utcCal.get(Calendar.MINUTE)
        val utcSec = utcCal.get(Calendar.SECOND)
        val jd = toJulian(year, month, day) - city.lng / (15.0 * 24.0)
        val shift = { h: Double -> fixHour(h + tz - city.lng / 15.0) }
        val (_, eqtNoon) = sunPosition(jd + 0.5)
        val midDay = fixHour(12.0 - eqtNoon)

        val sunriseH = shift(sunAngleTime(0.833, jd + 6.0 / 24.0, city.lat, true))
        var fajrH = shift(sunAngleTime(city.fajrAngle, jd + 5.0 / 24.0, city.lat, true))
        val dhuhrH = shift(midDay + 1.0 / 60.0)
        val (decl, _) = sunPosition(jd + 13.0 / 24.0)
        val asrAngle = -darccot(1.0 + dtan(abs(city.lat - decl)))
        val asrH = shift(sunAngleTime(asrAngle, jd + 13.0 / 24.0, city.lat, false))
        val maghribH = shift(sunAngleTime(0.833, jd + 18.0 / 24.0, city.lat, false))
        var ishaH = if (city.ishaMins != null) {
            fixHour(maghribH + city.ishaMins / 60.0)
        } else {
            shift(sunAngleTime(city.ishaAngle ?: 17.5, jd + 18.0 / 24.0, city.lat, false))
        }

        val nightSpan = fixHour(sunriseH - maghribH)
        if (fajrH >= sunriseH || sunriseH - fajrH > nightSpan) fajrH = (sunriseH - nightSpan / 7.0).coerceAtLeast(0.05)
        if (ishaH <= maghribH || ishaH - maghribH > nightSpan) ishaH = (maghribH + nightSpan / 7.0).coerceAtMost(23.95)

        val nowMins = (((utcHour * 60.0 + utcMin + utcSec / 60.0) + tz * 60.0) % 1440.0 + 1440.0) % 1440.0
        val hours = doubleArrayOf(fajrH, sunriseH, dhuhrH, asrH, maghribH, ishaH)
        val items = META.mapIndexed { idx, (id, label, note) ->
            val mins = (hours[idx] * 60.0).roundToInt()
            PrayerItem(
                id = id,
                label = label,
                shortNote = note,
                minutes = mins,
                formatted = formatMinutes12hAr(mins),
                passed = mins.toDouble() <= nowMins,
            )
        }
        val nextIdx = items.indexOfFirst { it.minutes.toDouble() > nowMins }.takeIf { it >= 0 } ?: 0
        val remaining = if (items[nextIdx].minutes.toDouble() > nowMins) {
            (items[nextIdx].minutes - nowMins).roundToInt().coerceAtLeast(0)
        } else {
            (1440.0 - nowMins + items[0].minutes).roundToInt().coerceAtLeast(0)
        }

        return DailyPrayerTimes(
            city = city,
            nowMins = nowMins,
            items = items,
            nextIndex = nextIdx,
            remainingMins = remaining,
            qiblaDegrees = computeQiblaDegrees(city.lat, city.lng),
        )
    }

    fun formatMinutes12hAr(totalMins: Int): String {
        val mNorm = ((totalMins % 1440) + 1440) % 1440
        val h24 = mNorm / 60
        val mins = mNorm % 60
        val suffix = if (h24 >= 12) "م" else "ص"
        val h12 = if (h24 % 12 == 0) 12 else h24 % 12
        return toArabicDigits(String.format(java.util.Locale.US, "%02d:%02d %s", h12, mins, suffix))
    }

    fun formatCountdownAr(mins: Int): String {
        val h = mins / 60
        val m = mins % 60
        return if (h <= 0) toArabicDigits("$m د") else toArabicDigits("$h س $m د")
    }
}
