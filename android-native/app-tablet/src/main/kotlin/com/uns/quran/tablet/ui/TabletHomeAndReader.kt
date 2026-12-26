package com.uns.quran.tablet.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.Ayah
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.TafsirRepository
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.data.todayEpochDay
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.GlassTier
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.theme.bookmarkColorCompose
import com.uns.core.updater.ReleaseUpdate
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.math.absoluteValue

@Composable
fun TabletHomeScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    currentSurah: Surah?,
    currentReciter: Reciter?,
    reciters: List<Reciter>,
    pb: PlaybackUiState,
    update: ReleaseUpdate?,
    onSelectReciter: (Reciter) -> Unit,
    onOpenReciters: () -> Unit,
    onSelectSurah: (Int) -> Unit,
    onPlayCurrent: () -> Unit,
    onToggleRadio: () -> Unit,
    onGoTab: (TabletTab) -> Unit,
    onOpenUpdate: (ReleaseUpdate) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var nowTick by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(60_000L)
            nowTick = System.currentTimeMillis()
        }
    }
    val prayer = remember(prefs.prayerCity, nowTick) { PrayerCalculator.computeNow(prefs.prayerCity) }
    val nextPrayer = prayer.items[prayer.nextIndex]
    val featured = remember(reciters) { reciters.distinctBy { it.name }.take(12) }
    val today = todayEpochDay()
    val readToday = if (prefs.dailyAyahsDate == today) prefs.dailyAyahsReadToday else 0
    val effectiveStreak = if (prefs.dailyStreakLastDay >= today - 1) prefs.dailyStreakCount else 0

    Row(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(start = 16.dp, top = 14.dp, end = 6.dp, bottom = 8.dp),
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        // Primary Wide Stage
        Column(
            modifier = Modifier.weight(1.65f).fillMaxHeight(),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (update != null) {
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 50.dp,
                    borderColor = palette.gold.copy(alpha = 0.5f),
                    modifier = Modifier.clickable { onOpenUpdate(update) },
                ) {
                    Text(
                        "تحديث جديد متاح • أُنس ${update.tagName} — اضغط للتحميل",
                        color = palette.gold,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 12.sp,
                        modifier = Modifier.padding(horizontal = 18.dp, vertical = 7.dp),
                    )
                }
            }

            // Hero Surah Banner
            GlassSurface(hazeState = hazeState, cornerRadius = 26.dp, modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 18.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            text = currentSurah?.name ?: "سُورَةُ الْفَاتِحَةِ",
                            fontFamily = fonts.amiriQuran,
                            fontSize = 40.sp,
                            lineHeight = 64.sp,
                            color = palette.textPrimary,
                        )
                        Spacer(Modifier.height(4.dp))
                        Text(
                            text = "${currentReciter?.name.orEmpty()} — ${currentReciter?.riwaya.orEmpty()}",
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 13.sp,
                            color = palette.gold,
                        )
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        TabletPill(
                            if (pb.isPlaying && !pb.isRadio && pb.playingSurahNum == currentSurah?.n) "إيقاف مؤقت" else "تشغيل",
                            true, cta = true, onClick = onPlayCurrent,
                        )
                        TabletPill("تغيير القارئ", false, onClick = onOpenReciters)
                    }
                }
            }

            // Live Ayah Glass Pill
            val activeAy = if (!pb.isRadio && pb.playingSurahNum == currentSurah?.n) pb.activeSync?.ayahNum else null
            val liveText = if (activeAy != null && currentSurah != null) {
                currentSurah.ayahs.firstOrNull { it.n == activeAy }?.let {
                    "${QuranRepository.formatAyahText(currentSurah.n, it)}  ﴿${toArabicDigits(activeAy)}﴾"
                }
            } else null
            if (!liveText.isNullOrBlank()) {
                GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, modifier = Modifier.fillMaxWidth()) {
                    Text(
                        liveText,
                        fontFamily = fonts.amiriQuran,
                        fontSize = 20.sp,
                        color = palette.textPrimary,
                        textAlign = TextAlign.Center,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 10.dp),
                    )
                }
            }

            // Featured Reciters Grid (real portraits!)
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("نخبة القراء والمصادر الاحتياطية", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = palette.textPrimary)
                Text("كل القراء (${toArabicDigits(reciters.size)})", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.accent, modifier = Modifier.clickable(onClick = onOpenReciters))
            }
            LazyVerticalGrid(
                columns = GridCells.Adaptive(minSize = 152.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                modifier = Modifier.weight(1f),
            ) {
                items(featured, key = { it.id }) { rec ->
                    val isCur = rec.id == currentReciter?.id
                    GlassSurface(
                        hazeState = hazeState,
                        cornerRadius = 20.dp,
                        borderColor = if (isCur) palette.accent else palette.borderSubtle,
                        modifier = Modifier.clickable { onSelectReciter(rec) },
                    ) {
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(12.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            TabletReciterAvatar(rec, size = 50.dp, borderColor = if (isCur) palette.accent else palette.borderSubtle)
                            Spacer(Modifier.height(8.dp))
                            Text(rec.name, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 12.5.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                when (rec.fallbackServers.size) {
                                    0 -> rec.readingTypeLabel
                                    1 -> "+مصدر احتياطي"
                                    2 -> "+مصدران احتياطيان"
                                    else -> "+${toArabicDigits(rec.fallbackServers.size)} مصادر"
                                },
                                fontFamily = fonts.cairo, fontSize = 10.sp, color = palette.gold, maxLines = 1,
                            )
                        }
                    }
                }
            }
        }

        // Secondary Sanctuary Panel
        Column(
            modifier = Modifier.weight(0.75f).fillMaxHeight().verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth().clickable(onClick = onToggleRadio)) {
                Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(40.dp).clip(CircleShape).background(palette.accent.copy(alpha = 0.2f)), contentAlignment = Alignment.Center) {
                        Icon(Icons.Rounded.Radio, null, tint = palette.accent)
                    }
                    Spacer(Modifier.width(10.dp))
                    Column {
                        Text(if (pb.isRadio) "يعمل الآن • بث مباشر" else "بث مباشر", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.accent)
                        Text("إذاعة القاهرة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, color = palette.textPrimary)
                    }
                }
            }

            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth().clickable { onGoTab(TabletTab.PRAYER) }) {
                Column(Modifier.padding(14.dp)) {
                    Text("الصلاة التالية • ${prayer.city.name}", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.textSecondary)
                    Text("${nextPrayer.label} — ${nextPrayer.formatted}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.gold)
                    Text("بعد ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)} • القبلة ${toArabicDigits(prayer.qiblaDegrees.toInt())}°", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.accent)
                }
            }

            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth().clickable { onGoTab(TabletTab.ADHKAR) }) {
                Row(Modifier.padding(14.dp), verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Rounded.LocalFireDepartment, null, tint = palette.gold, modifier = Modifier.size(28.dp))
                    Spacer(Modifier.width(10.dp))
                    Column {
                        Text("الورد والأذكار", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.textPrimary)
                        Text("استمرارية ${toArabicDigits(effectiveStreak)} ي • ${toArabicDigits(readToday)} من ${toArabicDigits(prefs.dailyWirdGoalAyahs)}", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.gold)
                    }
                }
            }

            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("سور مختارة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.gold)
                    listOf(18 to "سورة الكهف", 36 to "سورة يس", 55 to "سورة الرحمن", 67 to "سورة الملك").forEach { (num, lbl) ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(12.dp))
                                .background(if (prefs.lastSurah == num) palette.accent.copy(alpha = 0.22f) else palette.pillFill)
                                .clickable { onSelectSurah(num) }
                                .padding(horizontal = 12.dp, vertical = 8.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(lbl, fontFamily = fonts.cairo, fontSize = 12.5.sp, color = palette.textPrimary)
                            Icon(Icons.Rounded.PlayArrow, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                        }
                    }
                }
            }
        }
    }
}

/**
 * Dedicated 3-Zone Tahoe 26 Split-Pane Tablet Mushaf Sanctuary:
 * - Zone 1 (Collapsible): 114-Surah index pane with quiet rounded search bar
 * - Zone 2 (Center): Continuous flowing Uthmani Mushaf text canvas (zero box soup)
 * - Zone 3 (Wide tablets >= 960dp): Quiet inline Side Tafsir pane
 */
@Composable
fun TabletSplitReaderScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    surah: Surah?,
    prefs: UnsPreferences,
    activeAyah: Int?,
    tafsirRepo: TafsirRepository? = null,
    onSelectSurah: (Int) -> Unit,
    onToggleFav: (Int) -> Unit,
    onFontScaleChange: (Float) -> Unit,
    onSetBookmarkColor: (Int, Int, String?) -> Unit = { _, _, _ -> },
    onListenFromHere: (Int, Int) -> Unit = { _, _ -> },
    onAyahTap: (Surah, Ayah) -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var search by remember { mutableStateOf("") }
    var focusMode by remember { mutableStateOf(false) }
    var inlineAyahNum by remember(surah?.n) { mutableStateOf<Int?>(surah?.ayahs?.firstOrNull()?.n ?: 1) }
    var tafsirText by remember { mutableStateOf<String?>(null) }
    var tafsirFailed by remember { mutableStateOf(false) }
    val readerScrollState = rememberScrollState()

    LaunchedEffect(surah?.n) {
        readerScrollState.scrollTo(0)
    }

    LaunchedEffect(surah?.n, inlineAyahNum, tafsirRepo) {
        val s = surah ?: return@LaunchedEffect
        val ayN = inlineAyahNum ?: return@LaunchedEffect
        if (tafsirRepo != null) {
            tafsirText = null
            tafsirFailed = false
            val loaded = tafsirRepo.getAyahTafsir(s.n, ayN)
            if (loaded != null) tafsirText = loaded else tafsirFailed = true
        }
    }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(start = 14.dp, top = 12.dp, end = 6.dp, bottom = 6.dp),
    ) {
        val wideEnough = maxWidth >= 960.dp
        val showSideTafsir = wideEnough && !focusMode && inlineAyahNum != null && surah != null
        val sidebarWidth = if (maxWidth < 740.dp) 196.dp else 236.dp
        Row(modifier = Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            // Zone 1: Collapsible Surah Index Pane
            if (!focusMode) {
                GlassSurface(
                    hazeState = hazeState,
                    tier = GlassTier.READING_SHEET,
                    cornerRadius = 30.dp,
                    modifier = Modifier.width(sidebarWidth).fillMaxHeight(),
                ) {
                    Column(Modifier.fillMaxSize().padding(horizontal = 12.dp, vertical = 14.dp)) {
                        Row(
                            Modifier.fillMaxWidth().padding(horizontal = 4.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text("فهرس السور", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, color = palette.textPrimary)
                            Text("١١٤", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                        }
                        Spacer(Modifier.height(8.dp))
                        // Quiet rounded glass search pill (no harsh OutlinedTextField box)
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(50))
                                .background(Color.White.copy(alpha = 0.09f))
                                .padding(horizontal = 12.dp, vertical = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Icon(Icons.Rounded.Search, null, tint = Color.White.copy(alpha = 0.68f), modifier = Modifier.size(14.dp))
                            Box(Modifier.weight(1f)) {
                                if (search.isEmpty()) {
                                    Text("بحث", fontFamily = fonts.cairo, fontSize = 12.sp, color = Color.White.copy(alpha = 0.56f))
                                }
                                BasicTextField(
                                    value = search,
                                    onValueChange = { search = it },
                                    singleLine = true,
                                    textStyle = TextStyle(fontFamily = fonts.cairo, fontSize = 12.sp, color = Color.White),
                                    cursorBrush = SolidColor(Color.White),
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                        Spacer(Modifier.height(8.dp))
                        val normQ = QuranRepository.normalizeArabic(search)
                        val filtered = surahs.filter {
                            normQ.isEmpty() || QuranRepository.normalizeArabic(it.name).contains(normQ) || it.n.toString() == normQ
                        }
                        LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            items(filtered, key = { it.n }) { s ->
                                val active = s.n == surah?.n
                                val isFav = prefs.favorites.contains(s.n)
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clip(RoundedCornerShape(16.dp))
                                        .background(if (active) Color.White.copy(alpha = 0.20f) else Color.Transparent)
                                        .clickable { onSelectSurah(s.n) }
                                        .padding(horizontal = 12.dp, vertical = 8.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Column(Modifier.weight(1f)) {
                                        Text(QuranRepository.cleanSurahTitle(s.name), fontFamily = fonts.cairo, fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium, fontSize = 12.5.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                        Text("${QuranRepository.revelationLabel(s.revType)} • ${toArabicDigits(s.ayahs.size)} آية", fontFamily = fonts.cairo, fontSize = 10.sp, color = palette.textSecondary, maxLines = 1)
                                    }
                                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                        if (isFav) Icon(Icons.Rounded.Favorite, null, tint = Color(0xFFFA7080), modifier = Modifier.size(12.dp))
                                        Text(toArabicDigits(s.n), fontFamily = fonts.cairo, fontSize = 11.sp, color = if (active) Color.White else palette.textSecondary)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Zone 2: Wide Continuous Flowing Mushaf Sheet
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.READING_SHEET,
                cornerRadius = 30.dp,
                modifier = Modifier.weight(1f).fillMaxHeight(),
            ) {
                if (surah == null) return@GlassSurface
                val isFav = prefs.favorites.contains(surah.n)
                val juzNum = surah.ayahs.firstOrNull()?.j ?: 1

                val flowText = remember(surah.n, activeAyah, prefs.coloredBookmarks, showSideTafsir, wideEnough, focusMode) {
                    buildAnnotatedString {
                        surah.ayahs.forEach { ayah ->
                            val isAct = activeAyah == ayah.n
                            val bmCol = prefs.coloredBookmarks["${surah.n}:${ayah.n}"]?.let { bookmarkColorCompose(it) }
                            val clean = QuranRepository.formatAyahText(surah.n, ayah)
                            val link = LinkAnnotation.Clickable(
                                tag = "tab_ayah_${ayah.n}",
                                styles = TextLinkStyles(
                                    style = SpanStyle(
                                        color = Color.White.copy(alpha = 0.98f),
                                        background = if (isAct) Color(0x5CEBBC5C) else Color.Transparent,
                                        textDecoration = if (bmCol != null) TextDecoration.Underline else TextDecoration.None,
                                    ),
                                ),
                                linkInteractionListener = {
                                    if (tafsirRepo != null && wideEnough && !focusMode) {
                                        inlineAyahNum = ayah.n
                                    } else {
                                        onAyahTap(surah, ayah)
                                    }
                                },
                            )
                            withLink(link) {
                                append(clean)
                                withStyle(SpanStyle(color = bmCol ?: Color(0xFFF2C76B))) {
                                    append("  ﴿${toArabicDigits(ayah.n)}﴾  ")
                                }
                            }
                        }
                    }
                }

                Column(Modifier.fillMaxSize().padding(horizontal = 26.dp, vertical = 18.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.weight(1f)) {
                            Text(surah.name, fontFamily = fonts.amiriQuran, fontSize = 30.sp, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text(
                                "${QuranRepository.revelationLabel(surah.revType)} • ${toArabicDigits(surah.ayahs.size)} آيات • الجزء ${toArabicDigits(juzNum)}",
                                fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis,
                            )
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                            TabletPill("أ-", false, onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.75f)) })
                            TabletPill("أ+", false, onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.6f)) })
                            TabletPill(if (focusMode) "إظهار الفهرس" else "تركيز", focusMode, onClick = { focusMode = !focusMode })
                            IconButton(onClick = { onToggleFav(surah.n) }, modifier = Modifier.size(32.dp)) {
                                Icon(if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder, "مفضلة", tint = if (isFav) Color(0xFFFA7080) else Color.White, modifier = Modifier.size(18.dp))
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                    Box(Modifier.fillMaxWidth().height(1.dp).background(Color.White.copy(alpha = 0.14f)))
                    Spacer(Modifier.height(10.dp))
                    Column(
                        modifier = Modifier.fillMaxSize().verticalScroll(readerScrollState),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        if (surah.n != 1 && surah.n != 9) {
                            Text("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ", fontFamily = fonts.amiriQuran, fontSize = (27f * prefs.fontScale).sp, color = Color.White.copy(alpha = 0.95f), textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(bottom = 10.dp))
                        }
                        Text(
                            text = flowText,
                            fontFamily = fonts.amiriQuran,
                            fontSize = (25f * prefs.fontScale).sp,
                            lineHeight = (54f * prefs.fontScale).sp,
                            textAlign = TextAlign.Justify,
                            modifier = Modifier.fillMaxWidth().padding(bottom = 24.dp),
                        )
                    }
                }
            }

            // Zone 3: Quiet Inline Side Tafsir Pane (wide tablets >= 960dp)
            if (showSideTafsir && surah != null) {
                val selAyah = surah.ayahs.firstOrNull { it.n == inlineAyahNum } ?: surah.ayahs.first()
                val bmKey = "${surah.n}:${selAyah.n}"
                val curBm = prefs.coloredBookmarks[bmKey]
                val verseClean = QuranRepository.formatAyahText(surah.n, selAyah)
                GlassSurface(
                    hazeState = hazeState,
                    tier = GlassTier.READING_SHEET,
                    cornerRadius = 30.dp,
                    modifier = Modifier.width(280.dp).fillMaxHeight(),
                ) {
                    Column(Modifier.fillMaxSize().padding(18.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("التفسير الميسّر • آية ${toArabicDigits(selAyah.n)}", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 13.sp, color = Color.White)
                            IconButton(onClick = { inlineAyahNum = null }, modifier = Modifier.size(26.dp)) {
                                Icon(Icons.Rounded.Close, "إغلاق", tint = Color.White.copy(alpha = 0.78f), modifier = Modifier.size(16.dp))
                            }
                        }
                        Box(Modifier.fillMaxWidth().height(1.dp).background(Color.White.copy(alpha = 0.14f)))
                        Text(
                            text = buildAnnotatedString {
                                append(verseClean)
                                withStyle(SpanStyle(color = Color(0xFFF2C76B))) { append("  ﴿${toArabicDigits(selAyah.n)}﴾") }
                            },
                            fontFamily = fonts.amiriQuran,
                            fontSize = 18.sp,
                            lineHeight = 34.sp,
                            color = Color.White,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Box(Modifier.fillMaxWidth().height(1.dp).background(Color.White.copy(alpha = 0.14f)))
                        Box(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
                            when {
                                tafsirText != null -> Text(tafsirText.orEmpty(), fontFamily = fonts.cairo, fontSize = 12.5.sp, lineHeight = 23.sp, color = Color.White.copy(alpha = 0.92f))
                                tafsirFailed -> Text("تعذر تحميل التفسير — تحقق من الاتصال بالإنترنت.", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                                else -> Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                    CircularProgressIndicator(color = Color.White, strokeWidth = 2.dp, modifier = Modifier.size(14.dp))
                                    Text("جاري تحميل التفسير...", fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textSecondary)
                                }
                            }
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                            Text("إشارة", fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textSecondary)
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                listOf("gold" to Color(0xFFF2C76B), "emerald" to Color(0xFF67B89C), "sapphire" to Color(0xFF7EA8C9)).forEach { (ck, col) ->
                                    val on = curBm == ck
                                    Box(
                                        modifier = Modifier
                                            .size(16.dp)
                                            .clip(CircleShape)
                                            .background(col.copy(alpha = if (on) 1f else 0.72f))
                                            .border(BorderStroke(if (on) 1.5.dp else 0.dp, if (on) Color.White else Color.Transparent), CircleShape)
                                            .clickable { onSetBookmarkColor(surah.n, selAyah.n, if (on) null else ck) },
                                    )
                                }
                            }
                        }
                        TabletPill("استمع من الآية ${toArabicDigits(selAyah.n)}", true, cta = true, onClick = { onListenFromHere(surah.n, selAyah.n) }, modifier = Modifier.fillMaxWidth())
                        TabletPill("نسخ الآية", false, onClick = {
                            val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                            cm.setPrimaryClip(ClipData.newPlainText("آية قرآنية", "$verseClean ﴿${toArabicDigits(selAyah.n)}﴾"))
                            Toast.makeText(context, "تم نسخ الآية", Toast.LENGTH_SHORT).show()
                        }, modifier = Modifier.fillMaxWidth())
                    }
                }
            }
        }
    }
}

private data class SpreadPalette(
    val paperBg: Color,
    val innerBg: Color,
    val ink: Color,
    val gold: Color,
    val leather: Color,
    val label: String,
)

/**
 * TRUE Two-Page Open Leather 3D Mushaf Spread for Tablets (302 spreads covering pages 1..604).
 */
@Composable
fun TabletMushaf3dSpreadScreen(
    hazeState: HazeState,
    quranRepo: QuranRepository,
    surahCount: Int,
    prefs: UnsPreferences,
    onCycleLightMode: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val scope = rememberCoroutineScope()
    val initSpread = remember(surahCount) { ((quranRepo.firstPageForSurah(prefs.lastSurah) - 1) / 2).coerceIn(0, 301) }

    val sp = when (prefs.mushafLightMode) {
        1 -> SpreadPalette(Color(0xFF231E19), Color(0xFF2B251D), Color(0xFFF2E3C2), Color(0xFFDBB55C), Color(0xFF1C0F0A), "مصباح ليلي")
        2 -> SpreadPalette(Color(0xFFE8D6B0), Color(0xFFF2E3BF), Color(0xFF301F0F), Color(0xFFB88736), Color(0xFF3D1C0F), "عتيق مذهّب")
        else -> SpreadPalette(Color(0xFFF5EDD6), Color(0xFFFBF5E3), Color(0xFF261C12), Color(0xFFC29438), Color(0xFF381A0D), "ورق نهاري")
    }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(start = 16.dp, top = 12.dp, end = 6.dp, bottom = 8.dp),
    ) {
        val singlePage = maxWidth < 680.dp
        val pageTotal = if (singlePage) 604 else 302
        val startIdx = if (singlePage) (quranRepo.firstPageForSurah(prefs.lastSurah) - 1).coerceIn(0, 603) else initSpread
        val pagerState = rememberPagerState(initialPage = startIdx, pageCount = { pageTotal })

        Column(modifier = Modifier.fillMaxSize()) {
            val rightPage = if (singlePage) pagerState.currentPage + 1 else pagerState.currentPage * 2 + 1
            val leftPage = (rightPage + 1).coerceAtMost(604)
            val firstItem = remember(rightPage, surahCount) { quranRepo.ayahsOnPage(rightPage).firstOrNull() }
            val juzNum = firstItem?.second?.j ?: 1

            GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        TabletPill("السابقة ›", false, onClick = { scope.launch { pagerState.animateScrollToPage((pagerState.currentPage - 1).coerceAtLeast(0)) } })
                        if (!singlePage) {
                            TabletPill("جزء ›", false, onClick = {
                                val target = (quranRepo.firstPageForJuz((juzNum - 1).coerceAtLeast(1)) - 1) / 2
                                scope.launch { pagerState.animateScrollToPage(target.coerceIn(0, 301)) }
                            })
                        }
                    }
                    Text(
                        if (singlePage) "${firstItem?.first?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "الفاتحة"} • ص ${toArabicDigits(rightPage)} / ٦٠٤"
                        else "${firstItem?.first?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "الفاتحة"} • الجزء ${toArabicDigits(juzNum)} • ص ${toArabicDigits(rightPage)}–${toArabicDigits(leftPage)} / ٦٠٤",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 12.5.sp,
                        color = palette.textPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.weight(1f).padding(horizontal = 8.dp),
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        TabletPill(sp.label, true, onClick = onCycleLightMode)
                        if (!singlePage) {
                            TabletPill("‹ جزء", false, onClick = {
                                val target = (quranRepo.firstPageForJuz((juzNum + 1).coerceAtMost(30)) - 1) / 2
                                scope.launch { pagerState.animateScrollToPage(target.coerceIn(0, 301)) }
                            })
                        }
                        TabletPill("‹ التالية", false, onClick = { scope.launch { pagerState.animateScrollToPage((pagerState.currentPage + 1).coerceAtMost(pageTotal - 1)) } })
                    }
                }
            }

            Spacer(Modifier.height(10.dp))

            HorizontalPager(state = pagerState, modifier = Modifier.fillMaxWidth().weight(1f)) { idx ->
                val off = (pagerState.currentPage - idx) + pagerState.currentPageOffsetFraction

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .graphicsLayer {
                            cameraDistance = 20f * density
                            rotationY = off.coerceIn(-1f, 1f) * 20f
                            val sc = 1f - (off.absoluteValue.coerceIn(0f, 1f) * 0.05f)
                            scaleX = sc; scaleY = sc
                        }
                        .clip(RoundedCornerShape(20.dp))
                        .background(sp.leather)
                        .padding(12.dp),
                ) {
                    if (singlePage) {
                        MushafLeafView(quranRepo, prefs, idx + 1, surahCount, sp, Modifier.fillMaxSize())
                    } else {
                        val pRight = idx * 2 + 1
                        val pLeft = (pRight + 1).coerceAtMost(604)
                        Row(Modifier.fillMaxSize()) {
                            MushafLeafView(quranRepo, prefs, pRight, surahCount, sp, Modifier.weight(1f).fillMaxHeight())
                            Box(
                                modifier = Modifier
                                    .width(18.dp)
                                    .fillMaxHeight()
                                    .background(
                                        Brush.horizontalGradient(
                                            listOf(
                                                Color.Black.copy(alpha = 0.22f),
                                                Color.Black.copy(alpha = 0.42f),
                                                Color.Black.copy(alpha = 0.22f),
                                            ),
                                        ),
                                    ),
                            )
                            MushafLeafView(quranRepo, prefs, pLeft, surahCount, sp, Modifier.weight(1f).fillMaxHeight())
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MushafLeafView(
    quranRepo: QuranRepository,
    prefs: UnsPreferences,
    pageNumber: Int,
    surahCount: Int,
    sp: SpreadPalette,
    modifier: Modifier = Modifier,
) {
    val fonts = LocalUnsFonts.current
    val items = remember(pageNumber, surahCount) { quranRepo.ayahsOnPage(pageNumber) }
    val bmColor = items.firstNotNullOfOrNull { (s, a, _) -> prefs.coloredBookmarks["${s.n}:${a.n}"]?.let { bookmarkColorCompose(it) } }
    val hdrSurah = items.firstOrNull()?.first?.let { QuranRepository.cleanSurahTitle(it.name) }.orEmpty()
    val hdrJuz = items.firstOrNull()?.second?.j ?: 1

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(8.dp))
            .background(sp.paperBg)
            .padding(6.dp)
            .clip(RoundedCornerShape(6.dp))
            .background(sp.innerBg)
            .border(BorderStroke(1.2.dp, sp.gold), RoundedCornerShape(6.dp))
            .padding(horizontal = 16.dp, vertical = 10.dp),
    ) {
        if (bmColor != null) {
            Box(Modifier.align(Alignment.TopEnd).width(10.dp).height(28.dp).background(bmColor))
        }
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(top = if (bmColor != null) 20.dp else 0.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                Text(hdrSurah, color = sp.gold, fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 11.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text("الجزء ${toArabicDigits(hdrJuz)}", color = sp.gold, fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 11.sp)
            }
            Spacer(Modifier.height(4.dp))
            Box(Modifier.fillMaxWidth().height(1.dp).background(sp.gold.copy(alpha = 0.45f)))
            Spacer(Modifier.height(8.dp))
            if (items.firstOrNull()?.third == true) {
                val firstSurah = items.first().first
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 6.dp)
                        .clip(RoundedCornerShape(6.dp))
                        .background(sp.gold.copy(alpha = 0.16f))
                        .border(BorderStroke(1.dp, sp.gold), RoundedCornerShape(6.dp))
                        .padding(vertical = 3.dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(firstSurah.name, color = sp.ink, fontFamily = fonts.amiriQuran, fontSize = 16.sp)
                }
                if (firstSurah.n != 1 && firstSurah.n != 9) {
                    Text(
                        "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ",
                        color = sp.gold,
                        fontFamily = fonts.amiriQuran,
                        fontSize = 15.sp,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.padding(bottom = 4.dp),
                    )
                }
            }
            val bodyText = remember(pageNumber, surahCount) {
                buildString {
                    items.forEachIndexed { idx, (s, a, isStart) ->
                        if (isStart && idx > 0) {
                            append("\n﴿ ${s.name} ﴾\n")
                            if (s.n != 1 && s.n != 9) append("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ\n")
                        }
                        append(QuranRepository.formatAyahText(s.n, a))
                        append(" ﴿${toArabicDigits(a.n)}﴾ ")
                    }
                }
            }
            Text(
                bodyText,
                fontFamily = fonts.amiriQuran,
                fontSize = (17.5f * prefs.fontScale.coerceIn(0.85f, 1.25f)).sp,
                lineHeight = (33f * prefs.fontScale.coerceIn(0.85f, 1.25f)).sp,
                color = sp.ink,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(8.dp))
            Text(toArabicDigits(pageNumber), color = sp.gold, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 11.5.sp)
        }
    }
}
