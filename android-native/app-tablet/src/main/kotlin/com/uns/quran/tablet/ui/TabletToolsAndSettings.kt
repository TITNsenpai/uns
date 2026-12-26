package com.uns.quran.tablet.ui

import android.Manifest
import android.content.ClipData
import android.content.ClipboardManager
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
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Delete
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import com.uns.core.data.AdhkarRepository
import com.uns.core.data.Ayah
import com.uns.core.data.BUILTIN_BACKGROUNDS
import com.uns.core.data.DhikrCategory
import com.uns.core.data.HifzHideMode
import com.uns.core.data.KhatmaScheduler
import com.uns.core.data.OfflineStorage
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.TafsirRepository
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.data.todayEpochDay
import com.uns.core.media.HifzRecorder
import com.uns.core.share.ShareCardExporter
import com.uns.core.share.ShareCardStyle
import com.uns.core.theme.ALL_UNS_THEMES
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.theme.bookmarkColorCompose
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.tablet.BuildConfig
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.util.Locale
import kotlin.math.cos
import kotlin.math.sin

@Composable
fun TabletKhatmaView(
    hazeState: HazeState,
    surahs: List<Surah>,
    prefs: UnsPreferences,
    onCreatePlan: (Int) -> Unit,
    onToggleDay: (Int) -> Unit,
    onStartWird: (Int) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val days = prefs.khatma?.days ?: 30
    val schedule = remember(surahs, days) { KhatmaScheduler.build(surahs, days) }
    val doneSet = prefs.khatma?.doneDays?.toSet().orEmpty()
    val today = todayEpochDay()
    val effectiveStreak = if (prefs.dailyStreakLastDay >= today - 1) prefs.dailyStreakCount else 0

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp)) {
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f).padding(end = 10.dp)) {
                    Text("خطة الختمة اليومية", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 18.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text("إنجاز ${toArabicDigits(doneSet.size)} من ${toArabicDigits(schedule.size)} يوم • استمرارية ${toArabicDigits(effectiveStreak)} يوم", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(7, 15, 30, 60, 90).forEach { d ->
                        TabletPill("${toArabicDigits(d)} ي", days == d, onClick = { onCreatePlan(d) })
                    }
                }
            }
        }
        Spacer(Modifier.height(12.dp))
        LazyVerticalGrid(
            columns = GridCells.Adaptive(minSize = 320.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(schedule, key = { it.dayIndex }) { w ->
                val done = doneSet.contains(w.dayIndex)
                GlassSurface(hazeState = hazeState, cornerRadius = 18.dp, borderColor = if (done) palette.accent else palette.borderSubtle) {
                    Row(Modifier.fillMaxWidth().padding(14.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Column(Modifier.weight(1f)) {
                            Text("اليوم ${toArabicDigits(w.dayIndex + 1)}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                            Text(w.summaryAr(), fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textPrimary)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            TabletPill("ابدأ", true, cta = true, onClick = { onStartWird(w.startSurah) })
                            TabletPill(if (done) "تم ✓" else "إنجاز", done, onClick = { onToggleDay(w.dayIndex) })
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun TabletHifzView(
    hazeState: HazeState,
    surahs: List<Surah>,
    prefs: UnsPreferences,
    recorder: HifzRecorder,
    onPlaySurahAyah: (Int, Int) -> Unit,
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

    DisposableEffect(Unit) {
        onDispose {
            recorder.stopRecording()
            recorder.stopPlayback()
        }
    }
    LaunchedEffect(surahNum, ayahNum) {
        if (isRecording) { recorder.stopRecording(); isRecording = false }
        if (isPlayingRec) { recorder.stopPlayback(); isPlayingRec = false }
    }

    val micPerm = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        if (granted) {
            recorder.startRecording(surahNum, ayahNum)
                .onSuccess { isRecording = true }
                .onFailure { isRecording = false; Toast.makeText(context, it.message ?: "تعذر فتح الميكروفون", Toast.LENGTH_SHORT).show() }
        } else {
            Toast.makeText(context, "مطلوب إذن الميكروفون للتسجيل", Toast.LENGTH_SHORT).show()
        }
    }

    val surah = surahs.firstOrNull { it.n == surahNum } ?: surahs.firstOrNull()
    val ayah = surah?.ayahs?.firstOrNull { it.n == ayahNum } ?: surah?.ayahs?.firstOrNull()
    val raw = if (surah != null && ayah != null) QuranRepository.formatAyahText(surah.n, ayah) else ""
    val shown = QuranRepository.formatHifzText(raw, hideMode, hideRatio)
    val stageFontSize = when {
        shown.length > 500 -> 20f
        shown.length > 260 -> 25f
        else -> 34f
    }

    val controlsContent: @Composable () -> Unit = {
        Column(
            Modifier.padding(16.dp).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text("مُدرّب الحفظ والمراجعة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 17.sp, color = palette.textPrimary)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                TabletPill("سورة ›", false, onClick = { surahNum = if (surahNum <= 1) 114 else surahNum - 1; ayahNum = 1 })
                Text(
                    surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "",
                    fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold,
                    maxLines = 1, overflow = TextOverflow.Ellipsis, textAlign = TextAlign.Center,
                    modifier = Modifier.weight(1f).padding(horizontal = 6.dp),
                )
                TabletPill("‹ سورة", false, onClick = { surahNum = if (surahNum >= 114) 1 else surahNum + 1; ayahNum = 1 })
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TabletPill("آية سابقة", false, onClick = { if (ayahNum > 1) ayahNum-- }, modifier = Modifier.weight(1f))
                TabletPill("آية تالية", false, onClick = { if (ayahNum < (surah?.ayahs?.size ?: 1)) ayahNum++ }, modifier = Modifier.weight(1f))
            }
            TabletPill(hideMode.label, hideMode != HifzHideMode.OFF, onClick = { hideMode = hideMode.next() }, modifier = Modifier.fillMaxWidth())
            if (hideMode == HifzHideMode.PARTIAL) {
                TabletPill("نسبة الإخفاء: ${toArabicDigits((hideRatio * 100).toInt())}٪", false, onClick = {
                    hideRatio = if (hideRatio < 0.4f) 0.6f else if (hideRatio < 0.75f) 0.85f else 0.3f
                }, modifier = Modifier.fillMaxWidth())
            }
            Spacer(Modifier.height(4.dp))
            TabletPill(
                if (isRecording) "إيقاف التسجيل ●" else "سجّل تلاوتك للمقارنة",
                isRecording, cta = isRecording,
                onClick = {
                    if (isRecording) {
                        recorder.stopRecording(); isRecording = false
                    } else {
                        if (isPlayingRec) { recorder.stopPlayback(); isPlayingRec = false }
                        val ok = ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
                        if (ok) {
                            recorder.startRecording(surahNum, ayahNum)
                                .onSuccess { isRecording = true }
                                .onFailure { isRecording = false; Toast.makeText(context, it.message ?: "تعذر فتح الميكروفون", Toast.LENGTH_SHORT).show() }
                        } else {
                            micPerm.launch(Manifest.permission.RECORD_AUDIO)
                        }
                    }
                },
                modifier = Modifier.fillMaxWidth(),
            )
            TabletPill(
                if (isPlayingRec) "إيقاف تسجيلي" else "استمع لتسجيلي",
                isPlayingRec,
                onClick = {
                    if (isPlayingRec) {
                        recorder.stopPlayback(); isPlayingRec = false
                    } else {
                        if (isRecording) { recorder.stopRecording(); isRecording = false }
                        recorder.playRecording(surahNum, ayahNum) { isPlayingRec = false }
                            .onSuccess { isPlayingRec = true }
                            .onFailure { isPlayingRec = false; Toast.makeText(context, it.message ?: "لا يوجد تسجيل", Toast.LENGTH_SHORT).show() }
                    }
                },
                modifier = Modifier.fillMaxWidth(),
            )
            TabletPill("استمع لتلاوة الشيخ", true, cta = true, onClick = { onPlaySurahAyah(surahNum, ayahNum) }, modifier = Modifier.fillMaxWidth())
        }
    }

    val stageContent: @Composable () -> Unit = {
        Box(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(28.dp),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                "$shown  ﴿${toArabicDigits(ayahNum)}﴾",
                fontFamily = fonts.amiriQuran,
                fontSize = stageFontSize.sp,
                lineHeight = (stageFontSize * 1.82f).sp,
                color = palette.textPrimary,
                textAlign = TextAlign.Center,
            )
        }
    }

    BoxWithConstraints(
        modifier = Modifier.fillMaxSize().statusBarsPadding().padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp),
    ) {
        if (maxWidth < 680.dp) {
            Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth().heightIn(max = 260.dp)) {
                    stageContent()
                }
                GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth().weight(1f)) {
                    controlsContent()
                }
            }
        } else {
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.width(280.dp).fillMaxHeight()) {
                    controlsContent()
                }
                GlassSurface(hazeState = hazeState, cornerRadius = 26.dp, modifier = Modifier.weight(1f).fillMaxHeight()) {
                    stageContent()
                }
            }
        }
    }
}

@Composable
fun TabletAdhkarView(
    hazeState: HazeState,
    prefs: UnsPreferences,
    counts: MutableMap<String, Int>,
    onCompleteDhikr: () -> Unit,
    onCycleWirdGoal: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var category by remember { mutableStateOf(DhikrCategory.MORNING) }
    val today = todayEpochDay()
    val readToday = if (prefs.dailyAyahsDate == today) prefs.dailyAyahsReadToday else 0
    val effectiveStreak = if (prefs.dailyStreakLastDay >= today - 1) prefs.dailyStreakCount else 0

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp)) {
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            BoxWithConstraints(Modifier.fillMaxWidth().padding(14.dp)) {
                val catsRow: @Composable () -> Unit = {
                    Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        DhikrCategory.entries.forEach { cat ->
                            TabletPill(cat.label, category == cat, onClick = { category = cat })
                        }
                    }
                }
                val streakRow: @Composable () -> Unit = {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Text("استمرارية ${toArabicDigits(effectiveStreak)} ي • ${toArabicDigits(readToday)} من ${toArabicDigits(prefs.dailyWirdGoalAyahs)} آية", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        TabletPill("هدف اليوم", false, onClick = onCycleWirdGoal)
                    }
                }
                if (maxWidth < 720.dp) {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        catsRow()
                        streakRow()
                    }
                } else {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        catsRow()
                        Spacer(Modifier.width(8.dp))
                        streakRow()
                    }
                }
            }
        }
        Spacer(Modifier.height(12.dp))
        LazyVerticalGrid(
            columns = GridCells.Adaptive(minSize = 320.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            items(AdhkarRepository.forCategory(category), key = { it.id }) { item ->
                val c = counts[item.id] ?: 0
                val done = c >= item.targetCount
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 20.dp,
                    borderColor = if (done) palette.gold else palette.borderSubtle,
                    modifier = Modifier.clickable {
                        if (c < item.targetCount) {
                            counts[item.id] = c + 1
                            if (c + 1 == item.targetCount) onCompleteDhikr()
                        }
                    },
                ) {
                    Column(Modifier.padding(16.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(item.title, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f).padding(end = 8.dp))
                            TabletPill(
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
                        Text(item.benefit, fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                    }
                }
            }
        }
    }
}

@Composable
fun TabletPrayerQiblaView(
    hazeState: HazeState,
    prefs: UnsPreferences,
    onCityChange: (String) -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var nowTick by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(30_000L)
            nowTick = System.currentTimeMillis()
        }
    }
    val prayer = remember(prefs.prayerCity, nowTick) { PrayerCalculator.computeNow(prefs.prayerCity) }
    var azimuthDeg by remember { mutableFloatStateOf(0f) }
    var sensorAvailable by remember { mutableStateOf(true) }

    DisposableEffect(context) {
        val sm = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
        val wm = context.getSystemService(Context.WINDOW_SERVICE) as android.view.WindowManager
        val rot = sm.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR)
        val accel = sm.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
        val mag = sm.getDefaultSensor(Sensor.TYPE_MAGNETIC_FIELD)
        val gravity = FloatArray(3)
        val geomagnetic = FloatArray(3)
        var hasG = false
        var hasM = false

        fun updateFromMatrix(rawMat: FloatArray) {
            val outMat = FloatArray(9)
            @Suppress("DEPRECATION")
            val displayRot = wm.defaultDisplay?.rotation ?: android.view.Surface.ROTATION_0
            when (displayRot) {
                android.view.Surface.ROTATION_90 -> SensorManager.remapCoordinateSystem(rawMat, SensorManager.AXIS_Y, SensorManager.AXIS_MINUS_X, outMat)
                android.view.Surface.ROTATION_180 -> SensorManager.remapCoordinateSystem(rawMat, SensorManager.AXIS_MINUS_X, SensorManager.AXIS_MINUS_Y, outMat)
                android.view.Surface.ROTATION_270 -> SensorManager.remapCoordinateSystem(rawMat, SensorManager.AXIS_MINUS_Y, SensorManager.AXIS_X, outMat)
                else -> System.arraycopy(rawMat, 0, outMat, 0, 9)
            }
            val orient = FloatArray(3)
            SensorManager.getOrientation(outMat, orient)
            azimuthDeg = Math.toDegrees(orient[0].toDouble()).toFloat()
        }

        val listener = object : SensorEventListener {
            override fun onSensorChanged(event: SensorEvent) {
                val rMat = FloatArray(9)
                when (event.sensor.type) {
                    Sensor.TYPE_ROTATION_VECTOR -> {
                        SensorManager.getRotationMatrixFromVector(rMat, event.values)
                        updateFromMatrix(rMat)
                    }
                    Sensor.TYPE_ACCELEROMETER -> {
                        System.arraycopy(event.values, 0, gravity, 0, 3)
                        hasG = true
                        if (hasM && SensorManager.getRotationMatrix(rMat, null, gravity, geomagnetic)) updateFromMatrix(rMat)
                    }
                    Sensor.TYPE_MAGNETIC_FIELD -> {
                        System.arraycopy(event.values, 0, geomagnetic, 0, 3)
                        hasM = true
                        if (hasG && SensorManager.getRotationMatrix(rMat, null, gravity, geomagnetic)) updateFromMatrix(rMat)
                    }
                }
            }
            override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) = Unit
        }
        if (rot != null) {
            sensorAvailable = true
            sm.registerListener(listener, rot, SensorManager.SENSOR_DELAY_UI)
        } else if (accel != null && mag != null) {
            sensorAvailable = true
            sm.registerListener(listener, accel, SensorManager.SENSOR_DELAY_UI)
            sm.registerListener(listener, mag, SensorManager.SENSOR_DELAY_UI)
        } else {
            sensorAvailable = false
        }
        onDispose { sm.unregisterListener(listener) }
    }

    BoxWithConstraints(
        modifier = Modifier.fillMaxSize().statusBarsPadding().padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp),
    ) {
        val compact = maxWidth < 700.dp
        val compassSize = if (compact) 168.dp else 210.dp
        val qiblaCard: @Composable (Modifier) -> Unit = { m ->
            GlassSurface(hazeState = hazeState, cornerRadius = 26.dp, modifier = m) {
                Column(Modifier.fillMaxSize().padding(20.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.Center) {
                    val idx = PrayerCalculator.CITIES.indexOfFirst { it.id == prefs.prayerCity }.coerceAtLeast(0)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        TabletPill("المدينة ›", false, onClick = { onCityChange(PrayerCalculator.CITIES[if (idx <= 0) PrayerCalculator.CITIES.lastIndex else idx - 1].id) })
                        Text(prayer.city.name, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        TabletPill("‹ المدينة", false, onClick = { onCityChange(PrayerCalculator.CITIES[(idx + 1) % PrayerCalculator.CITIES.size].id) })
                    }
                    Spacer(Modifier.height(16.dp))
                    val relDeg = if (sensorAvailable) prayer.qiblaDegrees.toFloat() - azimuthDeg else prayer.qiblaDegrees.toFloat()
                    val northDeg = if (sensorAvailable) -azimuthDeg else 0f
                    Canvas(modifier = Modifier.size(compassSize)) {
                        val c = Offset(size.width / 2f, size.height / 2f)
                        val r = size.minDimension / 2f - 14f
                        drawCircle(color = Color.White.copy(alpha = 0.22f), radius = r, center = c, style = Stroke(width = 6f))
                        val nRad = Math.toRadians((northDeg - 90f).toDouble())
                        val nTip = Offset(c.x + (r - 12f) * cos(nRad).toFloat(), c.y + (r - 12f) * sin(nRad).toFloat())
                        drawCircle(color = Color(0xFFFA7080), radius = 7f, center = nTip)
                        val rad = Math.toRadians((relDeg - 90f).toDouble())
                        val tip = Offset(c.x + (r - 16f) * cos(rad).toFloat(), c.y + (r - 16f) * sin(rad).toFloat())
                        drawLine(color = palette.gold, start = c, end = tip, strokeWidth = 10f)
                        drawCircle(color = palette.gold, radius = 14f, center = tip)
                        drawCircle(color = palette.accent, radius = 10f, center = c)
                    }
                    Spacer(Modifier.height(10.dp))
                    if (!sensorAvailable) {
                        Text("مستشعر البوصلة غير متوفر — الزاوية من الشمال", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary, textAlign = TextAlign.Center)
                    }
                    Text("اتجاه القبلة: ${toArabicDigits(prayer.qiblaDegrees.toInt())}°", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.gold)
                    Text("الصلاة التالية بعد ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}", fontFamily = fonts.cairo, fontSize = 13.sp, color = palette.accent)
                }
            }
        }
        val listContent: @Composable (Modifier) -> Unit = { m ->
            Column(m, verticalArrangement = Arrangement.spacedBy(8.dp)) {
                prayer.items.forEachIndexed { i, p ->
                    val isNext = i == prayer.nextIndex
                    GlassSurface(hazeState = hazeState, cornerRadius = 18.dp, borderColor = if (isNext) palette.gold else palette.borderSubtle, modifier = Modifier.weight(1f).fillMaxWidth()) {
                        Row(Modifier.fillMaxSize().padding(horizontal = 20.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Column {
                                Text(p.label, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.textPrimary)
                                Text(p.shortNote, fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                            }
                            Text(p.formatted, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = if (isNext) palette.gold else palette.accent)
                        }
                    }
                }
            }
        }
        if (compact) {
            Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                qiblaCard(Modifier.fillMaxWidth().height(320.dp))
                prayer.items.forEachIndexed { i, p ->
                    val isNext = i == prayer.nextIndex
                    GlassSurface(hazeState = hazeState, cornerRadius = 18.dp, borderColor = if (isNext) palette.gold else palette.borderSubtle, modifier = Modifier.fillMaxWidth()) {
                        Row(Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Column {
                                Text(p.label, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.textPrimary)
                                Text(p.shortNote, fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                            }
                            Text(p.formatted, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = if (isNext) palette.gold else palette.accent)
                        }
                    }
                }
            }
        } else {
            Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                qiblaCard(Modifier.weight(1f).fillMaxHeight())
                listContent(Modifier.weight(1f).fillMaxHeight())
            }
        }
    }
}

@Composable
fun TabletDownloadsView(
    hazeState: HazeState,
    surahs: List<Surah>,
    reciter: Reciter?,
    storage: OfflineStorage,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val active by storage.active.collectAsStateWithLifecycle()
    val rev by storage.cachedRevision.collectAsStateWithLifecycle()
    var query by remember { mutableStateOf("") }
    var usedMb by remember { mutableFloatStateOf(0f) }
    val cached = remember(reciter?.id, rev) { reciter?.let { storage.cachedSurahs(it.id) }.orEmpty() }
    LaunchedEffect(rev, active.size) {
        usedMb = withContext(Dispatchers.IO) { storage.totalUsedBytes() / (1024f * 1024f) }
    }

    Column(Modifier.fillMaxSize().statusBarsPadding().padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp)) {
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth().padding(14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text(
                    "إدارة التحميل • ${toArabicDigits(String.format(Locale.US, "%.1f", usedMb))} م.ب مستخدمة • ${toArabicDigits(cached.size)} سورة محمّلة",
                    fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.textPrimary,
                    maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f).padding(end = 8.dp),
                )
                if (usedMb > 0.1f) TabletPill("حذف الكل", false, onClick = { storage.clearAll() })
            }
        }
        Spacer(Modifier.height(10.dp))
        OutlinedTextField(value = query, onValueChange = { query = it }, placeholder = { Text("ابحث عن سورة...", fontFamily = fonts.cairo) }, singleLine = true, modifier = Modifier.fillMaxWidth())
        Spacer(Modifier.height(10.dp))
        val norm = QuranRepository.normalizeArabic(query)
        val availSet = reciter?.surahs?.takeIf { it.isNotEmpty() }?.toSet()
        val filtered = surahs.filter { norm.isEmpty() || QuranRepository.normalizeArabic(it.name).contains(norm) || it.n.toString() == norm }
        LazyVerticalGrid(columns = GridCells.Adaptive(minSize = 260.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            items(filtered, key = { it.n }) { s ->
                val isCached = cached.contains(s.n)
                val isAvail = availSet == null || availSet.contains(s.n)
                val task = active["${reciter?.id}:${s.n}"]
                GlassSurface(hazeState = hazeState, cornerRadius = 16.dp) {
                    Column(Modifier.fillMaxWidth().padding(12.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                "${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}",
                                fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold,
                                color = if (isAvail || isCached) palette.textPrimary else palette.textSecondary,
                                maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f).padding(end = 6.dp),
                            )
                            when {
                                task != null && task.status == "downloading" -> TabletPill("إلغاء", true, onClick = { reciter?.let { storage.cancel(it.id, s.n) } })
                                task != null && task.status == "error" -> TabletPill("إعادة", false, onClick = { reciter?.let { storage.downloadSurah(it, s.n) } })
                                isCached -> IconButton(onClick = { reciter?.let { storage.deleteSurah(it.id, s.n) } }, modifier = Modifier.size(30.dp)) { Icon(Icons.Rounded.Delete, "حذف", tint = Color(0xFFFA7080)) }
                                !isAvail -> Text("غير متاحة", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.textSecondary)
                                else -> TabletPill("تحميل", false, onClick = { reciter?.let { storage.downloadSurah(it, s.n) } })
                            }
                        }
                        if (task != null && task.status == "downloading") {
                            Spacer(Modifier.height(6.dp))
                            LinearProgressIndicator(progress = { task.progress }, modifier = Modifier.fillMaxWidth(), color = palette.accent)
                        } else if (task != null && task.status == "error") {
                            Spacer(Modifier.height(4.dp))
                            Text("فشل التحميل — اضغط إعادة", fontFamily = fonts.cairo, fontSize = 10.sp, color = Color(0xFFFA7080))
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun TabletSettingsView(
    hazeState: HazeState,
    prefs: UnsPreferences,
    update: ReleaseUpdate?,
    onSelectTheme: (String) -> Unit,
    onSelectBg: (String) -> Unit,
    onFontScale: (Float) -> Unit,
    onSyncOffset: (Int) -> Unit,
    onCheckUpdates: () -> Unit,
    onOpenUpdate: (ReleaseUpdate) -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var localFontScale by remember(prefs.fontScale) { mutableFloatStateOf(prefs.fontScale) }
    var localSyncMs by remember(prefs.syncOffsetMs) { mutableIntStateOf(prefs.syncOffsetMs) }

    Column(
        modifier = Modifier.fillMaxSize().statusBarsPadding().verticalScroll(rememberScrollState()).padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("الإعدادات والمظهر والدعم — أُنس تابلت (v${BuildConfig.VERSION_NAME})", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 19.sp, color = palette.textPrimary)

        if (update != null) {
            GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, borderColor = palette.gold.copy(alpha = 0.6f), modifier = Modifier.fillMaxWidth().clickable { onOpenUpdate(update) }) {
                Row(Modifier.fillMaxWidth().padding(14.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                    Text("تحديث جديد متاح • أُنس ${update.tagName}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold, modifier = Modifier.weight(1f))
                    TabletPill("تحميل التحديث", true, cta = true, onClick = { onOpenUpdate(update) })
                }
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.weight(1f)) {
                Column(Modifier.padding(14.dp)) {
                    Text("الثيمات الـ ٨", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                    Spacer(Modifier.height(8.dp))
                    ALL_UNS_THEMES.chunked(2).forEach { pair ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            pair.forEach { th ->
                                val active = th.key == prefs.themeKey
                                Row(
                                    modifier = Modifier.weight(1f).clip(RoundedCornerShape(12.dp))
                                        .background(if (active) palette.accent.copy(alpha = 0.22f) else palette.pillFill)
                                        .clickable { onSelectTheme(th.key) }.padding(8.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Box(Modifier.size(18.dp).clip(CircleShape).background(Brush.linearGradient(listOf(th.swatchA, th.swatchB))))
                                    Spacer(Modifier.width(6.dp))
                                    Text(th.label, fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                            }
                        }
                        Spacer(Modifier.height(6.dp))
                    }
                }
            }
            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.weight(1f)) {
                Column(Modifier.padding(14.dp)) {
                    Text("الخلفيات المدمجة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                    Spacer(Modifier.height(8.dp))
                    BUILTIN_BACKGROUNDS.chunked(2).forEach { pair ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            pair.forEach { bg ->
                                val active = bg.id == prefs.backgroundId
                                Box(
                                    Modifier.weight(1f).height(58.dp).clip(RoundedCornerShape(12.dp))
                                        .border(BorderStroke(if (active) 2.dp else 0.7.dp, if (active) palette.accent else palette.borderSubtle), RoundedCornerShape(12.dp))
                                        .clickable { onSelectBg(bg.id) },
                                ) {
                                    AsyncImage("file:///android_asset/${bg.assetPath}", bg.label, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
                                    Text(bg.label, fontFamily = fonts.cairo, fontSize = 10.sp, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis, textAlign = TextAlign.Center, modifier = Modifier.align(Alignment.BottomCenter).fillMaxWidth().background(Color.Black.copy(alpha = 0.55f)).padding(2.dp))
                                }
                            }
                        }
                        Spacer(Modifier.height(6.dp))
                    }
                }
            }
        }
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Row(Modifier.fillMaxWidth().padding(14.dp), horizontalArrangement = Arrangement.spacedBy(18.dp), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text("حجم الخط: ${toArabicDigits((localFontScale * 100).toInt())}٪", fontFamily = fonts.cairo, color = palette.textPrimary)
                    Slider(value = localFontScale, onValueChange = { localFontScale = it }, onValueChangeFinished = { onFontScale(localFontScale) }, valueRange = 0.75f..1.6f)
                }
                Column(Modifier.weight(1f)) {
                    val sign = if (localSyncMs > 0) "+" else ""
                    Text("معايرة التزامن: \u200E${sign}${localSyncMs}\u200E مللي ثانية", fontFamily = fonts.cairo, color = palette.textPrimary)
                    Slider(value = localSyncMs.toFloat(), onValueChange = { localSyncMs = it.toInt() }, onValueChangeFinished = { onSyncOffset(localSyncMs) }, valueRange = -1500f..1500f)
                }
                TabletPill("التحقق من التحديثات", true, onClick = onCheckUpdates)
            }
        }
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("دعم التطوير (مجاني ١٠٠٪ بلا إعلانات)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                listOf(
                    "فودافون كاش" to "01023662469",
                    "InstaPay" to "https://ipn.eg/S/titn.mw1/instapay/261qia",
                    "USDT (BEP20)" to "0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
                    "ETH (Ethereum)" to "0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
                    "BTC (Bitcoin)" to "bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds",
                ).forEach { (k, v) ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("$k: $v", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textPrimary, modifier = Modifier.weight(1f), maxLines = 2, overflow = TextOverflow.Ellipsis)
                        Spacer(Modifier.width(8.dp))
                        TabletPill("نسخ", false, onClick = {
                            val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                            cm.setPrimaryClip(ClipData.newPlainText(k, v))
                            Toast.makeText(context, "تم نسخ $k", Toast.LENGTH_SHORT).show()
                        })
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TabletRecitersSheet(
    reciters: List<Reciter>,
    selectedId: String,
    favoriteIds: List<String>,
    onDismiss: () -> Unit,
    onSelect: (Reciter) -> Unit,
    onToggleFav: (String) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var query by remember { mutableStateOf("") }
    var filter by remember { mutableStateOf("all") }
    val normQ = QuranRepository.normalizeArabic(query)
    val filtered = reciters.filter { r ->
        (filter == "all" || (filter == "fav" && favoriteIds.contains(r.id)) || r.readingType == filter) &&
            (normQ.isEmpty() ||
                QuranRepository.normalizeArabic(r.name).contains(normQ) ||
                QuranRepository.normalizeArabic(r.riwaya).contains(normQ) ||
                QuranRepository.normalizeArabic(r.style).contains(normQ))
    }
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = sheetState, containerColor = Color(0xD60C1119), contentColor = palette.textPrimary) {
        Column(Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 20.dp)) {
            Text("القراء والروايات (${toArabicDigits(filtered.size)})", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.textPrimary)
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(value = query, onValueChange = { query = it }, placeholder = { Text("ابحث باسم القارئ أو الرواية...", fontFamily = fonts.cairo) }, singleLine = true, modifier = Modifier.fillMaxWidth())
            Spacer(Modifier.height(8.dp))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(listOf("all" to "الكل", "murattal" to "المرتل", "mujawwad" to "المجود", "muallim" to "المعلم", "taraweeh" to "التراويح", "special" to "خاصة", "fav" to "المفضلة")) { (k, l) ->
                    TabletPill(l, filter == k, onClick = { filter = k })
                }
            }
            Spacer(Modifier.height(10.dp))
            if (filtered.isEmpty()) {
                Text("لا توجد نتائج مطابقة للبحث.", fontFamily = fonts.cairo, color = palette.textSecondary, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp))
            } else {
                LazyVerticalGrid(columns = GridCells.Adaptive(minSize = 260.dp), modifier = Modifier.fillMaxWidth().heightIn(max = 400.dp), horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp), contentPadding = PaddingValues(bottom = 28.dp)) {
                    items(filtered, key = { it.id }) { rec ->
                        val active = rec.id == selectedId
                        val isFav = favoriteIds.contains(rec.id)
                        val styleNote = if (rec.style.isNotBlank() && rec.style != rec.readingTypeLabel) " • ${rec.style}" else ""
                        Row(
                            Modifier.fillMaxWidth().clip(RoundedCornerShape(16.dp)).background(if (active) palette.accent.copy(alpha = 0.22f) else Color.White.copy(alpha = 0.06f))
                                .border(BorderStroke(1.dp, if (active) palette.accent else palette.borderSubtle.copy(alpha = 0.4f)), RoundedCornerShape(16.dp))
                                .clickable { onSelect(rec) }.padding(10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            TabletReciterAvatar(rec, size = 44.dp)
                            Spacer(Modifier.width(10.dp))
                            Column(Modifier.weight(1f)) {
                                Text(rec.name, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                val mirrorCount = rec.fallbackServers.size + if (rec.qfServer != null) 1 else 0
                                Text("${rec.readingTypeLabel}$styleNote • ${rec.riwaya}${if (mirrorCount > 0) " • +${toArabicDigits(mirrorCount)}" else ""}", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                            IconButton(onClick = { onToggleFav(rec.id) }) {
                                Icon(if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder, "مفضلة", tint = if (isFav) Color(0xFFFA7080) else palette.textSecondary)
                            }
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TabletAyahDetailSheet(
    surah: Surah,
    ayah: Ayah,
    currentBookmarkColor: String?,
    tafsirRepo: TafsirRepository,
    onDismiss: () -> Unit,
    onSetBookmarkColor: (String?) -> Unit,
    onListenFromHere: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val verse = remember(surah.n, ayah.n) { QuranRepository.formatAyahText(surah.n, ayah) }
    var tafsir by remember(surah.n, ayah.n) { mutableStateOf<String?>(null) }
    var failed by remember(surah.n, ayah.n) { mutableStateOf(false) }
    var shareMode by remember { mutableStateOf(false) }
    var exporting by remember { mutableStateOf(false) }
    var style by remember { mutableStateOf(ShareCardStyle.LIQUID_NIGHT) }

    LaunchedEffect(surah.n, ayah.n) {
        val loaded = tafsirRepo.getAyahTafsir(surah.n, ayah.n)
        if (loaded != null) tafsir = loaded else failed = true
    }

    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = sheetState, containerColor = Color(0xD60C1119), contentColor = palette.textPrimary) {
        Column(
            Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).navigationBarsPadding().padding(horizontal = 24.dp).padding(bottom = 28.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            if (!shareMode) {
                Text("${QuranRepository.cleanSurahTitle(surah.name)} • آية ${toArabicDigits(ayah.n)}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.gold)
                Spacer(Modifier.height(10.dp))
                Text("$verse  ﴿${toArabicDigits(ayah.n)}﴾", fontFamily = fonts.amiriQuran, fontSize = 22.sp, lineHeight = 40.sp, color = palette.textPrimary, textAlign = TextAlign.Center)
                Spacer(Modifier.height(10.dp))
                when {
                    tafsir != null -> Text(tafsir.orEmpty(), fontFamily = fonts.cairo, fontSize = 13.5.sp, lineHeight = 22.sp, color = palette.textSecondary)
                    failed -> Text("تعذر تحميل التفسير — تحقق من الاتصال بالإنترنت.", fontFamily = fonts.cairo, color = palette.textSecondary)
                    else -> CircularProgressIndicator(color = palette.accent, strokeWidth = 2.dp, modifier = Modifier.size(18.dp))
                }
                Spacer(Modifier.height(14.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text("علامة ملوّنة:", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                    listOf("gold", "emerald", "sapphire", "crimson").forEach { key ->
                        val active = currentBookmarkColor == key
                        Box(Modifier.size(if (active) 28.dp else 24.dp).clip(CircleShape).background(bookmarkColorCompose(key)).border(BorderStroke(if (active) 2.dp else 0.dp, if (active) Color.White else Color.Transparent), CircleShape).clickable { onSetBookmarkColor(if (active) null else key) })
                    }
                }
                Spacer(Modifier.height(14.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    TabletPill("استمع من هنا", true, cta = true, onClick = onListenFromHere)
                    TabletPill("مشاركة كصورة", false, onClick = { shareMode = true })
                    TabletPill("نسخ الآية", false, onClick = {
                        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText("آية", "$verse ﴿${toArabicDigits(ayah.n)}﴾ — ${QuranRepository.cleanSurahTitle(surah.name)}"))
                        Toast.makeText(context, "تم نسخ الآية", Toast.LENGTH_SHORT).show()
                    })
                }
            } else {
                Text("بطاقة مشاركة الآية (١٠٨٠×١٠٨٠)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                Spacer(Modifier.height(10.dp))
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    ShareCardStyle.entries.forEach { st -> TabletPill(st.label, style == st, onClick = { style = st }) }
                }
                Spacer(Modifier.height(12.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                    TabletPill(if (exporting) "جاري التجهيز..." else "مشاركة الآن", true, cta = true, onClick = {
                        if (!exporting) {
                            exporting = true
                            scope.launch {
                                val bmp = withContext(Dispatchers.IO) { ShareCardExporter.renderBitmap(context, surah.name, surah.n, ayah.n, verse, style) }
                                try {
                                    ShareCardExporter.shareBitmap(context, bmp, surah.n, ayah.n, verse)
                                } finally {
                                    bmp.recycle()
                                    exporting = false
                                }
                            }
                        }
                    })
                    TabletPill("حفظ بالمعرض", false, onClick = {
                        if (!exporting) {
                            exporting = true
                            scope.launch {
                                val ok = withContext(Dispatchers.IO) {
                                    val bmp = ShareCardExporter.renderBitmap(context, surah.name, surah.n, ayah.n, verse, style)
                                    try {
                                        ShareCardExporter.saveToGallery(context, bmp, surah.n, ayah.n)
                                    } finally {
                                        bmp.recycle()
                                    }
                                }
                                exporting = false
                                Toast.makeText(context, if (ok) "تم الحفظ ✓" else "تعذر الحفظ", Toast.LENGTH_SHORT).show()
                            }
                        }
                    })
                    TabletPill("رجوع", false, onClick = { shareMode = false })
                }
            }
        }
    }
}
