package com.uns.quran.tablet.ui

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
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.Ayah
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.data.todayEpochDay
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.GlassSurface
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
                            color = palette.textPrimary,
                        )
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
 * Dedicated Split-Pane Tablet Mushaf Reader: permanent 114-Surah index pane docked beside
 * the wide flowing Uthmani text canvas.
 */
@Composable
fun TabletSplitReaderScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    surah: Surah?,
    prefs: UnsPreferences,
    activeAyah: Int?,
    onSelectSurah: (Int) -> Unit,
    onToggleFav: (Int) -> Unit,
    onFontScaleChange: (Float) -> Unit,
    onAyahTap: (Surah, Ayah) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var search by remember { mutableStateOf("") }
    val readerListState = rememberLazyListState()

    LaunchedEffect(surah?.n) {
        readerListState.scrollToItem(0)
    }
    LaunchedEffect(activeAyah, surah?.n) {
        if (activeAyah != null && surah != null) {
            val idx = surah.ayahs.indexOfFirst { it.n == activeAyah }
            if (idx >= 0) {
                val offset = if (surah.n != 1 && surah.n != 9) 1 else 0
                readerListState.animateScrollToItem(idx + offset)
            }
        }
    }

    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(start = 16.dp, top = 12.dp, end = 6.dp, bottom = 8.dp),
    ) {
        val sidebarWidth = if (maxWidth < 740.dp) 196.dp else 248.dp
        Row(modifier = Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            // Master Surah Index Sidebar
            GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.width(sidebarWidth).fillMaxHeight()) {
                Column(Modifier.fillMaxSize().padding(12.dp)) {
                    Text("فهرس السور (١١٤)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = palette.gold)
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = search,
                        onValueChange = { search = it },
                        placeholder = { Text("ابحث عن سورة...", fontFamily = fonts.cairo, fontSize = 12.sp) },
                        singleLine = true,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    Spacer(Modifier.height(8.dp))
                    val normQ = QuranRepository.normalizeArabic(search)
                    val filtered = surahs.filter {
                        normQ.isEmpty() || QuranRepository.normalizeArabic(it.name).contains(normQ) || it.n.toString() == normQ
                    }
                    LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        items(filtered, key = { it.n }) { s ->
                            val active = s.n == surah?.n
                            val isFav = prefs.favorites.contains(s.n)
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(12.dp))
                                    .background(if (active) palette.accent.copy(alpha = 0.24f) else palette.pillFill)
                                    .clickable { onSelectSurah(s.n) }
                                    .padding(horizontal = 10.dp, vertical = 8.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(Modifier.weight(1f)) {
                                    Text("${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                    Text("${QuranRepository.revelationLabel(s.revType)} • ${toArabicDigits(s.ayahs.size)} آية", fontFamily = fonts.cairo, fontSize = 10.sp, color = palette.textSecondary, maxLines = 1)
                                }
                                if (isFav) Icon(Icons.Rounded.Favorite, null, tint = Color(0xFFFA7080), modifier = Modifier.size(14.dp))
                            }
                        }
                    }
                }
            }

            // Wide Detail Reading Canvas
            GlassSurface(hazeState = hazeState, cornerRadius = 26.dp, modifier = Modifier.weight(1f).fillMaxHeight()) {
                if (surah == null) return@GlassSurface
                val isFav = prefs.favorites.contains(surah.n)
                Column(Modifier.fillMaxSize().padding(horizontal = 22.dp, vertical = 14.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column(Modifier.weight(1f).padding(end = 8.dp)) {
                            Text(surah.name, fontFamily = fonts.amiriQuran, fontSize = 28.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            Text("${QuranRepository.revelationLabel(surah.revType)} • ${toArabicDigits(surah.ayahs.size)} آية • اضغط على أي آية للتفسير أو المشاركة", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        }
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
                            TabletPill("أ-", false, onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.75f)) })
                            TabletPill("أ+", false, onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.6f)) })
                            IconButton(onClick = { onToggleFav(surah.n) }) {
                                Icon(if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder, "مفضلة", tint = if (isFav) Color(0xFFFA7080) else palette.textPrimary)
                            }
                        }
                    }
                    Box(Modifier.fillMaxWidth().height(1.dp).background(palette.borderSubtle.copy(alpha = 0.5f)))
                    Spacer(Modifier.height(10.dp))
                    LazyColumn(
                        state = readerListState,
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                        contentPadding = PaddingValues(bottom = 24.dp),
                    ) {
                        if (surah.n != 1 && surah.n != 9) {
                            item {
                                Text("بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ", fontFamily = fonts.amiriQuran, fontSize = (30f * prefs.fontScale).sp, color = palette.gold, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp))
                            }
                        }
                        items(surah.ayahs, key = { "${surah.n}:${it.n}" }) { ayah ->
                            val isAct = activeAyah == ayah.n
                            val bmColor = prefs.coloredBookmarks["${surah.n}:${ayah.n}"]?.let { bookmarkColorCompose(it) }
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(14.dp))
                                    .background(if (isAct) palette.accent.copy(alpha = 0.22f) else Color.White.copy(alpha = 0.04f))
                                    .border(BorderStroke(if (isAct) 1.3.dp else 0.7.dp, if (isAct) palette.accent else bmColor?.copy(alpha = 0.5f) ?: Color.Transparent), RoundedCornerShape(14.dp))
                                    .clickable { onAyahTap(surah, ayah) }
                                    .padding(horizontal = 16.dp, vertical = 12.dp),
                                verticalAlignment = Alignment.Top,
                            ) {
                                if (bmColor != null) {
                                    Box(Modifier.padding(top = 10.dp, end = 10.dp).size(9.dp).clip(CircleShape).background(bmColor))
                                }
                                Text(
                                    "${QuranRepository.formatAyahText(surah.n, ayah)}  ﴿${toArabicDigits(ayah.n)}﴾",
                                    fontFamily = fonts.amiriQuran,
                                    fontSize = (24f * prefs.fontScale).sp,
                                    lineHeight = (46f * prefs.fontScale).sp,
                                    color = palette.textPrimary,
                                    modifier = Modifier.weight(1f),
                                )
                            }
                        }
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
