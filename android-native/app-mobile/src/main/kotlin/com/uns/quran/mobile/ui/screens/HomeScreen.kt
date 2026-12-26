package com.uns.quran.mobile.ui.screens

import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.background
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.GlassTier
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.mobile.ui.components.GlassChipPill
import com.uns.quran.mobile.ui.components.ReciterAvatar
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.math.absoluteValue

@Composable
fun HomeScreen(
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
    onOpenPrayer: () -> Unit,
    onOpenAdhkar: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenUpdate: (ReleaseUpdate) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val scope = rememberCoroutineScope()
    var nowTick by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(30_000L)
            nowTick = System.currentTimeMillis()
        }
    }
    val prayer = remember(prefs.prayerCity, nowTick) { PrayerCalculator.computeNow(prefs.prayerCity) }
    val nextPrayer = prayer.items[prayer.nextIndex]
    val featured = remember(reciters) { reciters.distinctBy { it.name }.take(18) }
    val initialIdx = remember(featured, currentReciter?.id) {
        featured.indexOfFirst { it.id == currentReciter?.id || it.name == currentReciter?.name }.coerceAtLeast(0)
    }
    val pagerState = rememberPagerState(initialPage = initialIdx, pageCount = { featured.size.coerceAtLeast(1) })
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    val heroShadow = remember { Shadow(Color.Black.copy(alpha = 0.64f), Offset(0f, 4f), 18f) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(top = 10.dp, bottom = 162.dp + navBottom),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        // 1. Top Floating Tahoe 26 Pill Capsule
        GlassSurface(
            hazeState = hazeState,
            tier = GlassTier.FLOATING,
            cornerRadius = 50.dp,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f).clickable(onClick = onOpenReciters),
                ) {
                    ReciterAvatar(currentReciter, size = 30.dp, borderColor = Color.White.copy(alpha = 0.42f))
                    Spacer(Modifier.width(7.dp))
                    Text(
                        currentReciter?.name ?: "اختر قارئًا",
                        color = palette.textPrimary,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Text(
                    "${nextPrayer.label} • ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}",
                    color = palette.gold,
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.Medium,
                    fontSize = 11.sp,
                    maxLines = 1,
                    modifier = Modifier.clickable(onClick = onOpenPrayer).padding(horizontal = 6.dp),
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = onOpenReciters, modifier = Modifier.size(30.dp)) {
                        Icon(Icons.Rounded.Search, "بحث", tint = palette.textPrimary, modifier = Modifier.size(17.dp))
                    }
                    IconButton(onClick = onOpenSettings, modifier = Modifier.size(30.dp)) {
                        Icon(Icons.Rounded.Settings, "الإعدادات", tint = palette.textPrimary, modifier = Modifier.size(17.dp))
                    }
                }
            }
        }

        if (update != null) {
            Spacer(Modifier.height(8.dp))
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 50.dp,
                borderColor = palette.gold.copy(alpha = 0.52f),
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .clickable { onOpenUpdate(update) },
            ) {
                Text(
                    "تحديث جديد متاح • أُنس ${update.tagName} — اضغط للتحميل",
                    color = palette.gold,
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 11.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
                )
            }
        }

        Spacer(Modifier.height(22.dp))

        // 2. Hero Surah Title floating directly over live background (no black box!)
        GlassSurface(
            hazeState = hazeState,
            tier = GlassTier.FLOATING,
            cornerRadius = 50.dp,
        ) {
            Text(
                text = "خشوع وتدبّر",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Medium,
                fontSize = 11.sp,
                color = palette.textPrimary.copy(alpha = 0.94f),
                modifier = Modifier.padding(horizontal = 14.dp, vertical = 4.dp),
            )
        }
        Spacer(Modifier.height(6.dp))
        Text(
            text = currentSurah?.name ?: "سُورَةُ الْكَهْفِ",
            style = TextStyle(
                fontFamily = fonts.amiriQuran,
                fontSize = 44.sp,
                lineHeight = 72.sp,
                color = Color.White,
                textAlign = TextAlign.Center,
                shadow = heroShadow,
            ),
            modifier = Modifier.padding(horizontal = 18.dp),
        )
        Spacer(Modifier.height(4.dp))
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
            modifier = Modifier.clickable(onClick = onOpenReciters).padding(top = 2.dp),
        ) {
            Text(
                text = "${currentReciter?.name.orEmpty()} — ${currentReciter?.riwaya.orEmpty()}",
                style = TextStyle(
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.Medium,
                    fontSize = 12.sp,
                    color = Color.White.copy(alpha = 0.92f),
                    shadow = Shadow(Color.Black.copy(alpha = 0.72f), Offset(0f, 1f), 8f),
                ),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Icon(Icons.Rounded.KeyboardArrowDown, null, tint = Color.White.copy(alpha = 0.85f), modifier = Modifier.size(15.dp))
        }

        Spacer(Modifier.height(18.dp))

        // 3. Stepped Centered Reciter Coverflow Carousel
        if (featured.isNotEmpty()) {
            HorizontalPager(
                state = pagerState,
                contentPadding = PaddingValues(horizontal = 104.dp),
                pageSpacing = 12.dp,
                modifier = Modifier.fillMaxWidth().height(206.dp),
            ) { page ->
                val rec = featured[page]
                val isCur = rec.id == currentReciter?.id
                val pageOffset = ((pagerState.currentPage - page) + pagerState.currentPageOffsetFraction).absoluteValue.coerceIn(0f, 1f)
                val scale = 1f - pageOffset * 0.16f
                val cardAlpha = 1f - pageOffset * 0.12f

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .graphicsLayer {
                            scaleX = scale
                            scaleY = scale
                            alpha = cardAlpha
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    GlassSurface(
                        hazeState = hazeState,
                        tier = GlassTier.FLOATING,
                        cornerRadius = 28.dp,
                        modifier = Modifier
                            .width(182.dp)
                            .clickable { onSelectReciter(rec) },
                    ) {
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 14.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            ReciterAvatar(
                                reciter = rec,
                                size = 58.dp,
                                borderColor = Color.White.copy(alpha = if (isCur) 0.56f else 0.34f),
                            )
                            Spacer(Modifier.height(8.dp))
                            Text(
                                text = rec.name,
                                fontFamily = fonts.cairo,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 12.5.sp,
                                color = palette.textPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = rec.readingTypeLabel,
                                fontFamily = fonts.cairo,
                                fontWeight = FontWeight.Medium,
                                fontSize = 10.5.sp,
                                color = if (isCur) palette.gold else palette.textSecondary,
                                maxLines = 1,
                            )
                            Spacer(Modifier.height(10.dp))
                            GlassChipPill(
                                label = if (isCur && pb.isPlaying) "يتلو الآن" else if (isCur) "متابعة" else "اختيار",
                                active = isCur,
                                cta = isCur,
                                onClick = { if (isCur) onPlayCurrent() else onSelectReciter(rec) },
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                    }
                }
            }

            Spacer(Modifier.height(10.dp))

            // Floating pagination indicator pill ‹ ••••• ١ من ١٨ ›
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.FLOATING,
                cornerRadius = 50.dp,
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text(
                        "‹",
                        color = Color.White.copy(alpha = 0.88f),
                        fontSize = 14.sp,
                        modifier = Modifier.clickable {
                            val prev = (pagerState.currentPage - 1).coerceAtLeast(0)
                            scope.launch { pagerState.animateScrollToPage(prev) }
                        },
                    )
                    val dotCount = featured.size.coerceAtMost(5)
                    val activeDot = if (featured.size <= 5) pagerState.currentPage else ((pagerState.currentPage.toFloat() / (featured.size - 1)) * 4f).toInt().coerceIn(0, 4)
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
                        repeat(dotCount) { i ->
                            val on = i == activeDot
                            Box(
                                modifier = Modifier
                                    .height(5.dp)
                                    .width(if (on) 16.dp else 5.dp)
                                    .clip(CircleShape)
                                    .background(if (on) Color.White else Color.White.copy(alpha = 0.36f)),
                            )
                        }
                    }
                    Text(
                        "${toArabicDigits(pagerState.currentPage + 1)} من ${toArabicDigits(featured.size)}",
                        fontFamily = fonts.cairo,
                        fontSize = 11.sp,
                        color = Color.White.copy(alpha = 0.92f),
                    )
                    Text(
                        "›",
                        color = Color.White.copy(alpha = 0.88f),
                        fontSize = 14.sp,
                        modifier = Modifier.clickable {
                            val next = (pagerState.currentPage + 1).coerceAtMost(featured.lastIndex)
                            scope.launch { pagerState.animateScrollToPage(next) }
                        },
                    )
                }
            }
        }

        Spacer(Modifier.height(14.dp))

        // 4. Compact Single-Row Quick Glass Pills
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.FLOATING,
                cornerRadius = 50.dp,
                modifier = Modifier.clickable(onClick = onToggleRadio),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 11.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    Box(Modifier.size(6.dp).clip(CircleShape).background(if (pb.isRadio) Color(0xFF6EE7B7) else Color(0xFF6EE7B7).copy(alpha = 0.72f)))
                    Text("الإذاعة", fontFamily = fonts.cairo, fontSize = 11.sp, fontWeight = FontWeight.Medium, color = Color.White.copy(alpha = 0.95f))
                }
            }
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.FLOATING,
                cornerRadius = 50.dp,
                modifier = Modifier.clickable(onClick = onOpenAdhkar),
            ) {
                Text("وردي", fontFamily = fonts.cairo, fontSize = 11.sp, fontWeight = FontWeight.Medium, color = Color.White.copy(alpha = 0.95f), modifier = Modifier.padding(horizontal = 11.dp, vertical = 5.dp))
            }
            listOf(18 to "الكهف", 36 to "يس", 55 to "الرحمن").forEach { (num, title) ->
                val active = prefs.lastSurah == num
                GlassSurface(
                    hazeState = hazeState,
                    tier = GlassTier.FLOATING,
                    cornerRadius = 50.dp,
                    tintAlpha = if (active) 0.28f else null,
                    modifier = Modifier.clickable { onSelectSurah(num) },
                ) {
                    Text(title, fontFamily = fonts.cairo, fontSize = 11.sp, fontWeight = if (active) FontWeight.Bold else FontWeight.Medium, color = Color.White.copy(alpha = 0.96f), modifier = Modifier.padding(horizontal = 11.dp, vertical = 5.dp))
                }
            }
        }

        Spacer(Modifier.height(16.dp))

        // 5. Floating Thick HERO_CRYSTAL Live Synced Ayah Card
        val activeAy = if (!pb.isRadio && pb.playingSurahNum == currentSurah?.n) pb.activeSync?.ayahNum else null
        val displayAyah = currentSurah?.ayahs?.firstOrNull { it.n == (activeAy ?: 1) } ?: currentSurah?.ayahs?.firstOrNull()
        val activeProgress = if (activeAy != null) pb.activeSync?.progress else null
        if (currentSurah != null && displayAyah != null) {
            val formatted = QuranRepository.formatAyahText(currentSurah.n, displayAyah)
            val ayahStyled = remember(formatted, displayAyah.n, activeProgress) {
                buildAnnotatedString {
                    val words = formatted.split(" ")
                    val activeWordIdx = if (activeProgress != null && words.isNotEmpty()) {
                        (activeProgress.coerceIn(0f, 0.9999f) * words.size).toInt() + 1
                    } else null
                    words.forEachIndexed { i, w ->
                        if (activeWordIdx != null && i + 1 == activeWordIdx) {
                            withStyle(SpanStyle(background = Color(0x5CEBBC5C), color = Color.White)) { append(w) }
                        } else {
                            append(w)
                        }
                        if (i < words.lastIndex) append(" ")
                    }
                    withStyle(SpanStyle(color = Color(0xFFF2C76B))) {
                        append("  ﴿${toArabicDigits(displayAyah.n)}﴾")
                    }
                }
            }
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.HERO_CRYSTAL,
                cornerRadius = 26.dp,
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 14.dp)
                    .clickable(onClick = onPlayCurrent),
            ) {
                Text(
                    text = ayahStyled,
                    fontFamily = fonts.amiriQuran,
                    fontSize = 16.sp,
                    lineHeight = 31.sp,
                    color = Color.White.copy(alpha = 0.98f),
                    textAlign = TextAlign.Center,
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
                )
            }
        }
    }
}
