package com.uns.quran.mobile.ui.screens

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.HelpOutline
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.uns.core.data.AdhkarRepository
import com.uns.core.data.DhikrCategory
import com.uns.core.data.KhatmaScheduler
import com.uns.core.data.OfflineStorage
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.data.todayEpochDay
import com.uns.core.data.HifzHideMode
import com.uns.core.media.HifzRecorder
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.quran.mobile.ui.components.GlassChipPill
import dev.chrisbanes.haze.HazeState
import kotlin.math.cos
import kotlin.math.sin

enum class ToolPage(val title: String) {
    HUB("الأدوات والمميزات"),
    KHATMA("خطة الختمة اليومية"),
    HIFZ("مُدرّب الحفظ والمراجعة"),
    ADHKAR("أذكار الصباح والمساء"),
    PRAYER("مواقيت الصلاة والقبلة"),
    DOWNLOADS("إدارة التحميل والأوفلاين"),
    HELP("المساعدة والدعم"),
}

@Composable
private fun ToolHeader(hazeState: HazeState, title: String, onBack: () -> Unit) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    GlassSurface(
        hazeState = hazeState,
        cornerRadius = 22.dp,
        modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = onBack) {
                Icon(Icons.AutoMirrored.Rounded.ArrowBack, "رجوع", tint = palette.textPrimary)
            }
            Text(title, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.5.sp, color = palette.textPrimary)
        }
    }
}

@Composable
fun ToolsHubScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    usedBytes: Long,
    onOpenTool: (ToolPage) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val cards = listOf(
        Triple(ToolPage.KHATMA, Icons.Rounded.CalendarMonth, "استمرارية ${toArabicDigits(prefs.dailyStreakCount)} يوم"),
        Triple(ToolPage.HIFZ, Icons.Rounded.Edit, "إخفاء تدريجي + تسجيل"),
        Triple(ToolPage.ADHKAR, Icons.Rounded.AutoAwesome, "الصباح • المساء • بعد الصلاة"),
        Triple(ToolPage.PRAYER, Icons.Rounded.Explore, "١٦ مدينة + بوصلة حية"),
        Triple(ToolPage.DOWNLOADS, Icons.Rounded.CloudDownload, "${toArabicDigits("%.1f".format(usedBytes / (1024f * 1024f)))} م.ب محمّل"),
        Triple(ToolPage.HELP, Icons.AutoMirrored.Rounded.HelpOutline, "الأسئلة الشائعة والدعم"),
    )
    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(horizontal = 16.dp, vertical = 12.dp),
    ) {
        Text("الأدوات والرفيق اليومي", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 20.sp, color = palette.textPrimary)
        Spacer(Modifier.height(14.dp))
        cards.chunked(2).forEach { pair ->
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                pair.forEach { (page, icon, subtitle) ->
                    GlassSurface(
                        hazeState = hazeState,
                        cornerRadius = 22.dp,
                        modifier = Modifier
                            .weight(1f)
                            .height(128.dp)
                            .clickable { onOpenTool(page) },
                    ) {
                        Column(
                            modifier = Modifier.fillMaxSize().padding(14.dp),
                            verticalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Box(
                                modifier = Modifier.size(38.dp).clip(CircleShape).background(palette.accent.copy(alpha = 0.18f)),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(icon, null, tint = palette.accent, modifier = Modifier.size(20.dp))
                            }
                            Column {
                                Text(page.title, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.textPrimary, maxLines = 1)
                                Text(subtitle, fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.gold, maxLines = 1)
                            }
                        }
                    }
                }
            }
            Spacer(Modifier.height(12.dp))
        }
    }
}

@Composable
fun KhatmaScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    prefs: UnsPreferences,
    onBack: () -> Unit,
    onCreatePlan: (Int) -> Unit,
    onToggleDayDone: (Int) -> Unit,
    onStartWird: (Int) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val days = prefs.khatma?.days ?: 30
    val schedule = remember(surahs, days) { KhatmaScheduler.build(surahs, days) }
    val doneSet = prefs.khatma?.doneDays?.toSet().orEmpty()

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(top = 10.dp)) {
        ToolHeader(hazeState, "خطة الختمة اليومية", onBack)
        Spacer(Modifier.height(10.dp))
        GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
            Column(Modifier.padding(14.dp)) {
                Text(
                    "إنجاز ${toArabicDigits(doneSet.size)} من ${toArabicDigits(schedule.size)} يوم • استمرارية ${toArabicDigits(prefs.dailyStreakCount)} يوم",
                    fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.gold,
                )
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    listOf(7, 15, 30, 60, 90).forEach { d ->
                        GlassChipPill("${toArabicDigits(d)} ي", days == d, onClick = { onCreatePlan(d) })
                    }
                }
            }
        }
        Spacer(Modifier.height(10.dp))
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
            contentPadding = PaddingValues(bottom = 172.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(schedule, key = { it.dayIndex }) { wird ->
                val done = doneSet.contains(wird.dayIndex)
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 18.dp,
                    borderColor = if (done) palette.accent else palette.borderSubtle,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(Modifier.fillMaxWidth().padding(12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Column(Modifier.weight(1f)) {
                            Text("اليوم ${toArabicDigits(wird.dayIndex + 1)}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.gold)
                            Text(wird.summaryAr(), fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textPrimary)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            GlassChipPill("ابدأ", true, cta = true, onClick = { onStartWird(wird.startSurah) })
                            GlassChipPill(if (done) "تم ✓" else "إنجاز", done, onClick = { onToggleDayDone(wird.dayIndex) })
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun HifzScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    prefs: UnsPreferences,
    recorder: HifzRecorder,
    onBack: () -> Unit,
    onPlaySurah: (Int) -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current

    var surahNum by remember { mutableIntStateOf(prefs.lastSurah) }
    var ayahNum by remember { mutableIntStateOf(1) }
    var hideMode by remember { mutableStateOf(HifzHideMode.OFF) }
    var hideRatio by remember { mutableFloatStateOf(0.55f) }
    var isRecording by remember { mutableStateOf(false) }
    var isPlayingRec by remember { mutableStateOf(false) }

    val micPerm = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) {
            recorder.startRecording(surahNum, ayahNum).onSuccess {
                isRecording = true
                Toast.makeText(context, "بدأ التسجيل — اتلُ الآية الآن", Toast.LENGTH_SHORT).show()
            }.onFailure {
                Toast.makeText(context, it.message ?: "تعذر فتح الميكروفون", Toast.LENGTH_SHORT).show()
            }
        } else {
            Toast.makeText(context, "مطلوب إذن الميكروفون للمقارنة الصوتية", Toast.LENGTH_SHORT).show()
        }
    }

    val surah = surahs.firstOrNull { it.n == surahNum } ?: surahs.firstOrNull()
    val ayah = surah?.ayahs?.firstOrNull { it.n == ayahNum } ?: surah?.ayahs?.firstOrNull()
    val rawText = if (surah != null && ayah != null) QuranRepository.formatAyahText(surah.n, ayah) else ""
    val displayText = QuranRepository.formatHifzText(rawText, hideMode, hideRatio)

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(top = 10.dp)) {
        ToolHeader(hazeState, "مُدرّب الحفظ والمراجعة", onBack)
        Spacer(Modifier.height(12.dp))
        Column(Modifier.fillMaxWidth().padding(horizontal = 14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, modifier = Modifier.fillMaxWidth()) {
                Row(Modifier.fillMaxWidth().padding(12.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    GlassChipPill("سورة ›", false, onClick = { surahNum = if (surahNum <= 1) 114 else surahNum - 1; ayahNum = 1 })
                    Text(surah?.let { "${QuranRepository.cleanSurahTitle(it.name)} • آية ${toArabicDigits(ayahNum)}" } ?: "", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                    GlassChipPill("‹ سورة", false, onClick = { surahNum = if (surahNum >= 114) 1 else surahNum + 1; ayahNum = 1 })
                }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GlassChipPill("آية السابقة", false, onClick = { if (ayahNum > 1) ayahNum-- }, modifier = Modifier.weight(1f))
                GlassChipPill("آية التالية", false, onClick = { if (ayahNum < (surah?.ayahs?.size ?: 1)) ayahNum++ }, modifier = Modifier.weight(1f))
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GlassChipPill(hideMode.label, hideMode != HifzHideMode.OFF, onClick = { hideMode = hideMode.next() }, modifier = Modifier.weight(1f))
                if (hideMode == HifzHideMode.PARTIAL) {
                    GlassChipPill("إخفاء ${toArabicDigits((hideRatio * 100).toInt())}٪", false, onClick = {
                        hideRatio = if (hideRatio < 0.4f) 0.6f else if (hideRatio < 0.75f) 0.85f else 0.3f
                    }, modifier = Modifier.weight(1f))
                }
            }

            GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth().height(210.dp)) {
                Box(Modifier.fillMaxSize().padding(18.dp), contentAlignment = Alignment.Center) {
                    Text(
                        text = "$displayText  ﴿${toArabicDigits(ayahNum)}﴾",
                        fontFamily = fonts.amiriQuran,
                        fontSize = 24.sp,
                        lineHeight = 44.sp,
                        color = palette.textPrimary,
                        textAlign = TextAlign.Center,
                    )
                }
            }

            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GlassChipPill(
                    label = if (isRecording) "إيقاف التسجيل" else "سجّل تلاوتك",
                    active = isRecording,
                    cta = isRecording,
                    onClick = {
                        if (isRecording) {
                            recorder.stopRecording()
                            isRecording = false
                            Toast.makeText(context, "تم حفظ تسجيلك ✓", Toast.LENGTH_SHORT).show()
                        } else {
                            val granted = ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
                            if (granted) {
                                recorder.startRecording(surahNum, ayahNum).onSuccess { isRecording = true }
                            } else {
                                micPerm.launch(Manifest.permission.RECORD_AUDIO)
                            }
                        }
                    },
                    modifier = Modifier.weight(1f),
                )
                GlassChipPill(
                    label = if (isPlayingRec) "إيقاف تسجيلي" else "استمع لتسجيلي",
                    active = isPlayingRec,
                    onClick = {
                        if (isPlayingRec) {
                            recorder.stopPlayback()
                            isPlayingRec = false
                        } else {
                            recorder.playRecording(surahNum, ayahNum) { isPlayingRec = false }
                                .onSuccess { isPlayingRec = true }
                                .onFailure { Toast.makeText(context, it.message ?: "لا يوجد تسجيل", Toast.LENGTH_SHORT).show() }
                        }
                    },
                    modifier = Modifier.weight(1f),
                )
            }
            GlassChipPill("استمع لتلاوة الشيخ", true, cta = true, onClick = { onPlaySurah(surahNum) }, modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
fun AdhkarScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    onBack: () -> Unit,
    onCompleteDhikr: () -> Unit,
    onCycleWirdGoal: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var category by remember { mutableStateOf(DhikrCategory.MORNING) }
    val counts = remember { mutableStateMapOf<String, Int>() }
    val today = todayEpochDay()
    val readToday = if (prefs.dailyAyahsDate == today) prefs.dailyAyahsReadToday else 0

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(top = 10.dp)) {
        ToolHeader(hazeState, "أذكار الصباح والمساء", onBack)
        Spacer(Modifier.height(10.dp))
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            DhikrCategory.entries.forEach { cat ->
                GlassChipPill(cat.label, category == cat, onClick = { category = cat })
            }
        }
        Spacer(Modifier.height(8.dp))
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            Text(
                "الاستمرارية: ${toArabicDigits(prefs.dailyStreakCount)} يوم • ${toArabicDigits(readToday)} من ${toArabicDigits(prefs.dailyWirdGoalAyahs)} آية",
                fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.gold,
            )
            GlassChipPill("هدف اليوم", false, onClick = onCycleWirdGoal)
        }
        Spacer(Modifier.height(10.dp))
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
            contentPadding = PaddingValues(bottom = 172.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(AdhkarRepository.forCategory(category), key = { it.id }) { item ->
                val c = counts[item.id] ?: 0
                val done = c >= item.targetCount
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 20.dp,
                    borderColor = if (done) palette.gold else palette.borderSubtle,
                    modifier = Modifier.fillMaxWidth().clickable {
                        if (c < item.targetCount) {
                            counts[item.id] = c + 1
                            if (c + 1 == item.targetCount) onCompleteDhikr()
                        }
                    },
                ) {
                    Column(Modifier.padding(14.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(item.title, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, color = palette.gold)
                            GlassChipPill(
                                label = if (done) "تم ✓" else "${toArabicDigits(c)} من ${toArabicDigits(item.targetCount)}",
                                active = done,
                                cta = !done,
                                onClick = {
                                    if (c < item.targetCount) {
                                        counts[item.id] = c + 1
                                        if (c + 1 == item.targetCount) onCompleteDhikr()
                                    }
                                },
                            )
                        }
                        Spacer(Modifier.height(6.dp))
                        Text(item.text, fontFamily = fonts.amiriQuran, fontSize = 19.sp, lineHeight = 36.sp, color = palette.textPrimary)
                        Spacer(Modifier.height(4.dp))
                        Text(item.benefit, fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.textSecondary)
                    }
                }
            }
        }
    }
}

@Composable
fun PrayerQiblaScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    onBack: () -> Unit,
    onCityChange: (String) -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val prayer = remember(prefs.prayerCity) { PrayerCalculator.computeNow(prefs.prayerCity) }
    var azimuthDeg by remember { mutableFloatStateOf(0f) }

    DisposableEffect(context) {
        val sm = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
        val rot = sm.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR)
        val listener = object : SensorEventListener {
            override fun onSensorChanged(event: SensorEvent) {
                val rMat = FloatArray(9)
                val orient = FloatArray(3)
                SensorManager.getRotationMatrixFromVector(rMat, event.values)
                SensorManager.getOrientation(rMat, orient)
                azimuthDeg = Math.toDegrees(orient[0].toDouble()).toFloat()
            }
            override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
        }
        if (rot != null) sm.registerListener(listener, rot, SensorManager.SENSOR_DELAY_UI)
        onDispose { sm.unregisterListener(listener) }
    }

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(top = 10.dp)) {
        ToolHeader(hazeState, "مواقيت الصلاة والقبلة", onBack)
        Spacer(Modifier.height(10.dp))
        Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
            val idx = PrayerCalculator.CITIES.indexOfFirst { it.id == prefs.prayerCity }.coerceAtLeast(0)
            GlassChipPill("المدينة ›", false, onClick = {
                val prev = if (idx <= 0) PrayerCalculator.CITIES.lastIndex else idx - 1
                onCityChange(PrayerCalculator.CITIES[prev].id)
            })
            Text(prayer.city.name, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.textPrimary)
            GlassChipPill("‹ المدينة", false, onClick = {
                onCityChange(PrayerCalculator.CITIES[(idx + 1) % PrayerCalculator.CITIES.size].id)
            })
        }
        Spacer(Modifier.height(12.dp))

        // Live Qibla Compass Dial
        GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
            Column(Modifier.fillMaxWidth().padding(16.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                val relDeg = (prayer.qiblaDegrees.toFloat() - azimuthDeg)
                Canvas(modifier = Modifier.size(144.dp)) {
                    val c = Offset(size.width / 2f, size.height / 2f)
                    val r = size.minDimension / 2f - 10f
                    drawCircle(color = Color.White.copy(alpha = 0.22f), radius = r, center = c, style = Stroke(width = 4f))
                    val rad = Math.toRadians((relDeg - 90f).toDouble())
                    val tip = Offset(c.x + (r - 12f) * cos(rad).toFloat(), c.y + (r - 12f) * sin(rad).toFloat())
                    drawLine(color = palette.gold, start = c, end = tip, strokeWidth = 8f)
                    drawCircle(color = palette.gold, radius = 12f, center = tip)
                    drawCircle(color = palette.accent, radius = 8f, center = c)
                }
                Spacer(Modifier.height(8.dp))
                Text(
                    "اتجاه القبلة: ${toArabicDigits(prayer.qiblaDegrees.toInt())}° • التالية بعد ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}",
                    fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 12.sp, color = palette.gold,
                )
            }
        }

        Spacer(Modifier.height(12.dp))
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
            contentPadding = PaddingValues(bottom = 172.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(prayer.items.indices.toList()) { i ->
                val p = prayer.items[i]
                val isNext = i == prayer.nextIndex
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 16.dp,
                    borderColor = if (isNext) palette.gold else palette.borderSubtle,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Text(p.label, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = palette.textPrimary)
                            Text(p.shortNote, fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.textSecondary)
                        }
                        Text(p.formatted, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = if (isNext) palette.gold else palette.accent)
                    }
                }
            }
        }
    }
}

@Composable
fun DownloadsScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    reciter: Reciter?,
    storage: OfflineStorage,
    onBack: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val active by storage.active.collectAsStateWithLifecycle()
    val rev by storage.cachedRevision.collectAsStateWithLifecycle()
    var query by remember { mutableStateOf("") }

    val cached = remember(reciter?.id, rev) { reciter?.let { storage.cachedSurahs(it.id) }.orEmpty() }
    val usedMb = remember(rev, active.size) { storage.totalUsedBytes() / (1024f * 1024f) }

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(top = 10.dp)) {
        ToolHeader(hazeState, "إدارة التحميل والأوفلاين", onBack)
        Spacer(Modifier.height(10.dp))
        GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
            Row(Modifier.fillMaxWidth().padding(14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Column {
                    Text("المساحة المستخدمة: ${toArabicDigits("%.1f".format(usedMb))} م.ب", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                    Text("${reciter?.name.orEmpty()} • ${toArabicDigits(cached.size)} سورة أوفلاين", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.gold)
                }
                if (usedMb > 0.1f) {
                    GlassChipPill("حذف الكل", false, onClick = { storage.clearAll() })
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        OutlinedTextField(
            value = query,
            onValueChange = { query = it },
            placeholder = { Text("ابحث عن سورة للتحميل...", fontFamily = fonts.cairo) },
            singleLine = true,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp),
        )
        Spacer(Modifier.height(8.dp))
        val norm = QuranRepository.normalizeArabic(query)
        val filtered = surahs.filter {
            norm.isEmpty() || QuranRepository.normalizeArabic(it.name).contains(norm) || it.n.toString() == norm
        }
        LazyColumn(
            modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
            contentPadding = PaddingValues(bottom = 172.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(filtered, key = { it.n }) { s ->
                val isCached = cached.contains(s.n)
                val taskKey = "${reciter?.id}:${s.n}"
                val task = active[taskKey]
                GlassSurface(hazeState = hazeState, cornerRadius = 16.dp, modifier = Modifier.fillMaxWidth()) {
                    Column(Modifier.fillMaxWidth().padding(12.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                            when {
                                task != null && task.status == "downloading" -> GlassChipPill("إلغاء", true, onClick = { reciter?.let { storage.cancel(it.id, s.n) } })
                                isCached -> IconButton(onClick = { reciter?.let { storage.deleteSurah(it.id, s.n) } }, modifier = Modifier.size(32.dp)) {
                                    Icon(Icons.Rounded.Delete, "حذف", tint = Color(0xFFFA7080))
                                }
                                else -> GlassChipPill("تحميل", false, onClick = { reciter?.let { storage.downloadSurah(it, s.n) } })
                            }
                        }
                        if (task != null && task.status == "downloading") {
                            Spacer(Modifier.height(6.dp))
                            LinearProgressIndicator(progress = { task.progress }, modifier = Modifier.fillMaxWidth(), color = palette.accent)
                        }
                    }
                }
            }
        }
    }
}
