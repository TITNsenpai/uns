package com.uns.quran.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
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
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.mobile.ui.components.GlassChipPill
import com.uns.quran.mobile.ui.components.ReciterAvatar
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.delay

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
    onOpenUpdate: (ReleaseUpdate) -> Unit,
) {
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
    val nextPrayer = prayer.items[prayer.nextIndex]
    val featured = remember(reciters) { reciters.distinctBy { it.name }.take(18) }

    val today = todayEpochDay()
    val readToday = if (prefs.dailyAyahsDate == today) prefs.dailyAyahsReadToday else 0
    val effectiveStreak = if (prefs.dailyStreakLastDay >= today - 1) prefs.dailyStreakCount else 0
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(top = 12.dp, bottom = 166.dp + navBottom),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        // Top Floating Glass Capsule
        GlassSurface(
            hazeState = hazeState,
            cornerRadius = 50.dp,
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    modifier = Modifier.weight(1f).clickable(onClick = onOpenReciters),
                ) {
                    ReciterAvatar(currentReciter, size = 32.dp)
                    Spacer(Modifier.width(8.dp))
                    Text(
                        currentReciter?.name ?: "اختر قارئًا",
                        color = palette.textPrimary,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 12.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Spacer(Modifier.width(8.dp))
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        "${nextPrayer.label} • ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}",
                        color = palette.gold,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.5.sp,
                        maxLines = 1,
                        modifier = Modifier.clickable(onClick = onOpenPrayer).padding(horizontal = 6.dp),
                    )
                    IconButton(onClick = onOpenReciters, modifier = Modifier.size(30.dp)) {
                        Icon(Icons.Rounded.Search, "بحث", tint = palette.textPrimary, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }

        if (update != null) {
            Spacer(Modifier.height(10.dp))
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 50.dp,
                borderColor = palette.gold.copy(alpha = 0.5f),
                modifier = Modifier
                    .padding(horizontal = 16.dp)
                    .clickable { onOpenUpdate(update) },
            ) {
                Text(
                    "تحديث جديد متاح • أُنس ${update.tagName} — اضغط للتحميل",
                    color = palette.gold,
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 11.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 7.dp),
                )
            }
        }

        Spacer(Modifier.height(26.dp))

        // Hero Surah Title with subtle legibility scrim
        Box(
            modifier = Modifier
                .padding(horizontal = 24.dp)
                .clip(RoundedCornerShape(28.dp))
                .background(Color.Black.copy(alpha = 0.24f))
                .padding(horizontal = 22.dp, vertical = 14.dp),
            contentAlignment = Alignment.Center,
        ) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    text = currentSurah?.name ?: "سُورَةُ الْفَاتِحَةِ",
                    fontFamily = fonts.amiriQuran,
                    fontSize = 42.sp,
                    color = palette.textPrimary,
                    textAlign = TextAlign.Center,
                )
                Text(
                    text = "${currentReciter?.name.orEmpty()} — ${currentReciter?.riwaya.orEmpty()}",
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 12.5.sp,
                    color = palette.textPrimary.copy(alpha = 0.9f),
                    textAlign = TextAlign.Center,
                )
            }
        }

        Spacer(Modifier.height(16.dp))

        // Quick-Pin Surahs Row
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val pins = listOf(18 to "الكهف", 36 to "يس", 55 to "الرحمن", 67 to "الملك", 56 to "الواقعة")
            items(pins) { (num, title) ->
                GlassChipPill(
                    label = title,
                    active = prefs.lastSurah == num,
                    onClick = { onSelectSurah(num) },
                )
            }
        }

        Spacer(Modifier.height(20.dp))

        // Live Synced Ayah Glass Capsule
        val activeAy = pb.activeSync?.ayahNum
        val liveText = if (activeAy != null && currentSurah != null) {
            currentSurah.ayahs.firstOrNull { it.n == activeAy }?.let {
                "${QuranRepository.formatAyahText(currentSurah.n, it)}  ﴿${toArabicDigits(activeAy)}﴾"
            }
        } else null
        if (!liveText.isNullOrBlank()) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 22.dp,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
            ) {
                Text(
                    text = liveText,
                    fontFamily = fonts.amiriQuran,
                    fontSize = 19.sp,
                    lineHeight = 34.sp,
                    color = palette.textPrimary,
                    textAlign = TextAlign.Center,
                    maxLines = 4,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 12.dp),
                )
            }
            Spacer(Modifier.height(18.dp))
        }

        // Reciters Horizontal Coverflow Carousel
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("القراء المميزون", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.5.sp, color = palette.textPrimary)
            Text(
                "عرض الكل (${toArabicDigits(reciters.size)})",
                fontFamily = fonts.cairo,
                fontSize = 12.sp,
                color = palette.accent,
                modifier = Modifier.clickable(onClick = onOpenReciters),
            )
        }
        Spacer(Modifier.height(10.dp))
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            items(featured, key = { it.id }) { rec ->
                val isCur = rec.id == currentReciter?.id
                GlassSurface(
                    hazeState = hazeState,
                    cornerRadius = 22.dp,
                    borderColor = if (isCur) palette.accent else palette.borderSubtle,
                    borderWidth = if (isCur) 1.5.dp else 1.dp,
                    modifier = Modifier
                        .width(156.dp)
                        .clickable { onSelectReciter(rec) },
                ) {
                    Column(
                        modifier = Modifier.padding(14.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        ReciterAvatar(rec, size = 56.dp, borderColor = if (isCur) palette.accent else palette.borderSubtle)
                        Spacer(Modifier.height(10.dp))
                        Text(
                            rec.name,
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            color = palette.textPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            when (rec.fallbackServers.size) {
                                0 -> rec.readingTypeLabel
                                1 -> "${rec.readingTypeLabel} • +مصدر"
                                else -> "${rec.readingTypeLabel} • +${toArabicDigits(rec.fallbackServers.size)}"
                            },
                            fontFamily = fonts.cairo,
                            fontSize = 10.sp,
                            color = palette.gold,
                            maxLines = 1,
                        )
                        Spacer(Modifier.height(10.dp))
                        GlassChipPill(
                            label = if (isCur && pb.isPlaying) "يتلو الآن" else if (isCur) "المختار" else "اختيار",
                            active = isCur,
                            cta = isCur,
                            onClick = { onSelectReciter(rec) },
                        )
                    }
                }
            }
        }

        Spacer(Modifier.height(18.dp))

        // Continue Listening & Cairo Radio Cards
        Column(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 22.dp,
                modifier = Modifier.fillMaxWidth().clickable(onClick = onPlayCurrent),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier.size(44.dp).clip(CircleShape).background(palette.ctaFill),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.PlayArrow, null, tint = palette.ctaInk, modifier = Modifier.size(26.dp))
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text("متابعة التلاوة", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.gold)
                        Text(
                            currentSurah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "سورة الفاتحة",
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 14.5.sp,
                            color = palette.textPrimary,
                        )
                    }
                }
            }

            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 22.dp,
                borderColor = if (pb.isRadio) palette.accent else palette.borderSubtle,
                modifier = Modifier.fillMaxWidth().clickable(onClick = onToggleRadio),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .clip(CircleShape)
                            .background(if (pb.isRadio) palette.accent.copy(alpha = 0.25f) else palette.pillFill),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Radio, null, tint = if (pb.isRadio) palette.accent else palette.gold, modifier = Modifier.size(24.dp))
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(if (pb.isRadio) "يعمل الآن • بث مباشر" else "بث مباشر", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.accent)
                        Text("إذاعة القرآن الكريم من القاهرة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = palette.textPrimary)
                    }
                }
            }

            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 22.dp,
                modifier = Modifier.fillMaxWidth().clickable(onClick = onOpenAdhkar),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier.size(44.dp).clip(CircleShape).background(palette.gold.copy(alpha = 0.16f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.LocalFireDepartment, null, tint = palette.gold, modifier = Modifier.size(24.dp))
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text("الورد والأذكار اليومية", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.gold)
                        Text(
                            "الاستمرارية: ${toArabicDigits(effectiveStreak)} يوم • ${toArabicDigits(readToday)} من ${toArabicDigits(prefs.dailyWirdGoalAyahs)} آية",
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            color = palette.textPrimary,
                        )
                    }
                }
            }
        }
    }
}
