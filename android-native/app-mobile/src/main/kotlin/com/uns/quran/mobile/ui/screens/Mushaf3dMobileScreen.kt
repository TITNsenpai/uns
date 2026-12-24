package com.uns.quran.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.QuranRepository
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.theme.bookmarkColorCompose
import com.uns.quran.mobile.ui.components.GlassChipPill
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.launch
import kotlin.math.absoluteValue

private data class MushafPalette(
    val paperBg: Color,
    val innerBg: Color,
    val ink: Color,
    val gold: Color,
    val leather: Color,
    val modeLabel: String,
)

@Composable
fun Mushaf3dMobileScreen(
    hazeState: HazeState,
    quranRepo: QuranRepository,
    surahCount: Int,
    prefs: UnsPreferences,
    onCycleLightMode: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val scope = rememberCoroutineScope()
    val startPage = remember(surahCount) { (quranRepo.firstPageForSurah(prefs.lastSurah) - 1).coerceIn(0, 603) }
    val pagerState = rememberPagerState(initialPage = startPage, pageCount = { 604 })

    val mushaf = when (prefs.mushafLightMode) {
        1 -> MushafPalette(Color(0xFF231E19), Color(0xFF2B251D), Color(0xFFF2E3C2), Color(0xFFDBB55C), Color(0xFF1C0F0A), "مصباح ليلي")
        2 -> MushafPalette(Color(0xFFE8D6B0), Color(0xFFF2E3BF), Color(0xFF301F0F), Color(0xFFB88736), Color(0xFF3D1C0F), "عتيق مذهّب")
        else -> MushafPalette(Color(0xFFF5EDD6), Color(0xFFFBF5E3), Color(0xFF261C12), Color(0xFFC29438), Color(0xFF381A0D), "ورق نهاري")
    }
    val paperBg = mushaf.paperBg
    val innerBg = mushaf.innerBg
    val ink = mushaf.ink
    val gold = mushaf.gold
    val leather = mushaf.leather
    val modeLabel = mushaf.modeLabel

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .navigationBarsPadding()
            .padding(top = 10.dp, bottom = 152.dp),
    ) {
        // Serene mobile top bar
        val curPageNum = pagerState.currentPage + 1
        val curItems = remember(curPageNum, surahCount) { quranRepo.ayahsOnPage(curPageNum) }
        val curSurahTitle = curItems.firstOrNull()?.first?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "الفاتحة"
        val curJuz = curItems.firstOrNull()?.second?.j ?: 1

        GlassSurface(
            hazeState = hazeState,
            cornerRadius = 22.dp,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                    Text(
                        "$curSurahTitle • ص ${toArabicDigits(curPageNum)} / ٦٠٤",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 13.sp,
                        color = palette.textPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text("الجزء ${toArabicDigits(curJuz)}", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.gold)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    GlassChipPill("جزء ›", false, onClick = {
                        val prev = (curJuz - 1).coerceAtLeast(1)
                        scope.launch { pagerState.animateScrollToPage((quranRepo.firstPageForJuz(prev) - 1).coerceIn(0, 603)) }
                    })
                    GlassChipPill("‹ جزء", false, onClick = {
                        val next = (curJuz + 1).coerceAtMost(30)
                        scope.launch { pagerState.animateScrollToPage((quranRepo.firstPageForJuz(next) - 1).coerceIn(0, 603)) }
                    })
                    GlassChipPill(modeLabel, true, onClick = onCycleLightMode)
                }
            }
        }

        Spacer(Modifier.height(10.dp))

        // Dedicated Single-Page 3D Leather Mushaf Pager (silky rotationY page-curl physics!)
        HorizontalPager(
            state = pagerState,
            modifier = Modifier.fillMaxWidth().weight(1f),
        ) { pageIdx ->
            val pageNumber = pageIdx + 1
            val items = remember(pageNumber, surahCount) { quranRepo.ayahsOnPage(pageNumber) }
            val pageOffset = (pagerState.currentPage - pageIdx) + pagerState.currentPageOffsetFraction
            val bookmarkRibbon = items.firstNotNullOfOrNull { (s, a, _) ->
                prefs.coloredBookmarks["${s.n}:${a.n}"]?.let { bookmarkColorCompose(it) }
            }

            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 14.dp)
                    .graphicsLayer {
                        cameraDistance = 16f * density
                        rotationY = pageOffset.coerceIn(-1f, 1f) * 28f
                        val scale = 1f - (pageOffset.absoluteValue.coerceIn(0f, 1f) * 0.06f)
                        scaleX = scale
                        scaleY = scale
                        alpha = 1f - (pageOffset.absoluteValue.coerceIn(0f, 1f) * 0.18f)
                    }
                    .clip(RoundedCornerShape(18.dp))
                    .background(leather)
                    .padding(8.dp),
            ) {
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .clip(RoundedCornerShape(12.dp))
                        .background(paperBg)
                        .padding(6.dp)
                        .clip(RoundedCornerShape(10.dp))
                        .background(innerBg)
                        .border(BorderStroke(1.3.dp, gold), RoundedCornerShape(10.dp))
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                ) {
                    if (bookmarkRibbon != null) {
                        Box(
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .width(12.dp)
                                .height(34.dp)
                                .clip(RoundedCornerShape(bottomStart = 4.dp, bottomEnd = 4.dp))
                                .background(bookmarkRibbon),
                        )
                    }
                    Column(
                        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        val headerSurah = items.firstOrNull()?.first?.let { QuranRepository.cleanSurahTitle(it.name) }.orEmpty()
                        val headerJuz = items.firstOrNull()?.second?.j ?: 1
                        Row(
                            Modifier.fillMaxWidth().padding(end = if (bookmarkRibbon != null) 16.dp else 0.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(headerSurah, color = gold, fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 11.sp)
                            Text("الجزء ${toArabicDigits(headerJuz)}", color = gold, fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 11.sp)
                        }
                        Spacer(Modifier.height(6.dp))
                        Box(Modifier.fillMaxWidth().height(1.dp).background(gold.copy(alpha = 0.4f)))
                        Spacer(Modifier.height(10.dp))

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
                        val firstItem = items.firstOrNull()
                        if (firstItem != null && firstItem.third) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(bottom = 6.dp)
                                    .clip(RoundedCornerShape(8.dp))
                                    .background(gold.copy(alpha = 0.16f))
                                    .border(BorderStroke(1.dp, gold), RoundedCornerShape(8.dp))
                                    .padding(vertical = 4.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(firstItem.first.name, color = ink, fontFamily = fonts.amiriQuran, fontSize = 18.sp)
                            }
                            if (firstItem.first.n != 1 && firstItem.first.n != 9) {
                                Text(
                                    "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ",
                                    color = gold,
                                    fontFamily = fonts.amiriQuran,
                                    fontSize = 17.sp,
                                    textAlign = TextAlign.Center,
                                    modifier = Modifier.fillMaxWidth().padding(bottom = 6.dp),
                                )
                            }
                        }
                        Text(
                            text = bodyText,
                            fontFamily = fonts.amiriQuran,
                            fontSize = (20f * prefs.fontScale.coerceIn(0.85f, 1.25f)).sp,
                            lineHeight = (38f * prefs.fontScale.coerceIn(0.85f, 1.25f)).sp,
                            color = ink,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Spacer(Modifier.height(12.dp))
                        Text(toArabicDigits(pageNumber), color = gold, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 12.sp)
                    }
                }
            }
        }
    }
}
