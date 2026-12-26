package com.uns.quran.mobile.ui.components

import android.os.Build
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoStories
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Forward10
import androidx.compose.material.icons.rounded.GridView
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.MenuBook
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Replay10
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.Spa
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.formatDurationAr
import com.uns.core.data.toArabicDigits
import com.uns.core.media.AmbientMixer
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.GlassTier
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState

enum class MobileTab(val label: String, val icon: ImageVector) {
    HOME("الرئيسية", Icons.Rounded.Home),
    READER("المصحف", Icons.Rounded.MenuBook),
    MUSHAF3D("المصحف ٣D", Icons.Rounded.AutoStories),
    TOOLS("الأدوات", Icons.Rounded.GridView),
    SETTINGS("الإعدادات", Icons.Rounded.Settings),
}

private val PRIMARY_DOCK_TABS = listOf(MobileTab.HOME, MobileTab.READER, MobileTab.MUSHAF3D, MobileTab.TOOLS)

@Composable
fun ReciterAvatar(
    reciter: Reciter?,
    size: Dp,
    borderColor: Color = Color.White.copy(alpha = 0.42f),
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val asset = reciter?.photoAsset
    Box(
        modifier = Modifier
            .size(size)
            .clip(CircleShape)
            .background(Color(0xFF141920))
            .border(BorderStroke(1.5.dp, borderColor), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        if (!asset.isNullOrBlank()) {
            AsyncImage(
                model = "file:///android_asset/$asset",
                contentDescription = reciter.name,
                contentScale = ContentScale.Crop,
                modifier = Modifier.size(size).clip(CircleShape),
            )
        } else {
            Text(
                text = reciter?.name?.trim()?.firstOrNull()?.toString() ?: "أ",
                color = palette.gold,
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = (size.value * 0.40f).sp,
            )
        }
    }
}

@Composable
fun EqBarsIndicator(modifier: Modifier = Modifier) {
    Row(
        modifier = modifier.height(14.dp),
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        listOf(6.dp, 12.dp, 8.dp, 11.dp).forEach { h ->
            Box(
                modifier = Modifier
                    .width(2.2.dp)
                    .height(h)
                    .clip(RoundedCornerShape(50))
                    .background(Color.White.copy(alpha = 0.94f)),
            )
        }
    }
}

@Composable
fun GlassChipPill(
    label: String,
    active: Boolean,
    cta: Boolean = false,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val bg = when {
        cta -> palette.ctaFill
        active -> Color.White.copy(alpha = 0.24f)
        else -> Color.White.copy(alpha = 0.13f)
    }
    val ink = if (cta) palette.ctaInk else palette.textPrimary
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(50))
            .background(bg)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 6.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = ink,
            fontFamily = fonts.cairo,
            fontWeight = if (cta || active) FontWeight.SemiBold else FontWeight.Medium,
            fontSize = 11.5.sp,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
fun FloatingBottomNav(
    hazeState: HazeState,
    selected: MobileTab,
    onSelect: (MobileTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    val fonts = LocalUnsFonts.current
    GlassSurface(
        hazeState = hazeState,
        tier = GlassTier.FLOATING,
        cornerRadius = 50.dp,
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp)
            .padding(bottom = 10.dp)
            .navigationBarsPadding(),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 5.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PRIMARY_DOCK_TABS.forEach { tab ->
                val active = tab == selected
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(50))
                        .background(if (active) Color.White.copy(alpha = 0.22f) else Color.Transparent)
                        .clickable { onSelect(tab) }
                        .padding(vertical = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Icon(
                        imageVector = tab.icon,
                        contentDescription = tab.label,
                        tint = if (active) Color.White else Color.White.copy(alpha = 0.76f),
                        modifier = Modifier.size(19.dp),
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = tab.label,
                        fontFamily = fonts.cairo,
                        fontSize = 10.sp,
                        fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
                        color = if (active) Color.White else Color.White.copy(alpha = 0.76f),
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

@Composable
fun MiniPlayerBar(
    hazeState: HazeState,
    surah: Surah?,
    reciter: Reciter?,
    pb: PlaybackUiState,
    onOpenFull: () -> Unit,
    onTogglePlay: () -> Unit,
    onNext: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val pct = if (pb.isRadio) 1f else if (pb.durationMs > 1000L) (pb.positionMs.toFloat() / pb.durationMs.toFloat()).coerceIn(0f, 1f) else 0f

    GlassSurface(
        hazeState = hazeState,
        tier = GlassTier.FLOATING,
        cornerRadius = 50.dp,
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp)
            .clickable(onClick = onOpenFull),
    ) {
        Box(Modifier.fillMaxWidth()) {
            // Crisp white 2dp top progress bar
            Box(
                modifier = Modifier
                    .align(Alignment.TopStart)
                    .padding(horizontal = 24.dp)
                    .fillMaxWidth(pct.coerceIn(0f, 1f))
                    .height(2.dp)
                    .clip(RoundedCornerShape(50))
                    .background(Color.White.copy(alpha = 0.92f)),
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (pb.isRadio) {
                    Box(
                        modifier = Modifier
                            .size(36.dp)
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.16f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Radio, "إذاعة", tint = Color.White, modifier = Modifier.size(18.dp))
                    }
                } else {
                    Box(contentAlignment = Alignment.BottomEnd) {
                        ReciterAvatar(reciter, size = 36.dp)
                        if (surah != null) {
                            Box(
                                modifier = Modifier
                                    .offset(x = 3.dp, y = 2.dp)
                                    .clip(RoundedCornerShape(50))
                                    .background(Color(0xEB0A1018))
                                    .border(BorderStroke(1.dp, Color.White.copy(alpha = 0.34f)), RoundedCornerShape(50))
                                    .padding(horizontal = 4.dp, vertical = 1.dp),
                            ) {
                                Text(
                                    toArabicDigits(surah.n),
                                    fontFamily = fonts.cairo,
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 8.5.sp,
                                    color = Color.White,
                                )
                            }
                        }
                    }
                }
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = if (pb.isRadio) "إذاعة القرآن الكريم من القاهرة" else surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "أُنس",
                        color = palette.textPrimary,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = if (pb.isRadio) "بث مباشر على الهواء" else "${reciter?.name.orEmpty()} • ${formatDurationAr(pb.positionMs)}",
                        color = palette.textSecondary,
                        fontFamily = fonts.cairo,
                        fontSize = 10.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (pb.isPlaying) {
                    EqBarsIndicator(Modifier.padding(horizontal = 6.dp))
                }
                IconButton(
                    onClick = onTogglePlay,
                    modifier = Modifier
                        .size(34.dp)
                        .clip(CircleShape)
                        .background(palette.ctaFill),
                ) {
                    if (pb.isBuffering) {
                        CircularProgressIndicator(color = palette.ctaInk, strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                    } else {
                        Icon(
                            imageVector = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = "تشغيل أو إيقاف",
                            tint = palette.ctaInk,
                            modifier = Modifier.size(19.dp),
                        )
                    }
                }
                if (!pb.isRadio) {
                    IconButton(onClick = onNext, modifier = Modifier.size(30.dp)) {
                        Icon(Icons.Rounded.SkipPrevious, "السورة التالية", tint = Color.White.copy(alpha = 0.92f), modifier = Modifier.size(19.dp))
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FullPlayerSheet(
    bgAsset: String = "backgrounds/underwater_photo_2.jpg",
    surah: Surah?,
    reciter: Reciter?,
    pb: PlaybackUiState,
    repeatMode: String,
    ambientLevels: Map<String, Float>,
    onDismiss: () -> Unit,
    onTogglePlay: () -> Unit,
    onPrev: () -> Unit,
    onNext: () -> Unit,
    onSeek: (Long) -> Unit,
    onSeekBy: (Long) -> Unit,
    onCycleRepeat: () -> Unit,
    onCycleSpeed: () -> Unit,
    onCycleAbLoop: () -> Unit,
    onToggleRadio: () -> Unit,
    onSetSleep: (Int?) -> Unit,
    onSetAmbient: (String, Float) -> Unit,
    onMuteAmbient: () -> Unit,
    onOpenReciters: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val modalHaze = rememberHazeState()
    var showAmbientPanel by remember { mutableStateOf(false) }
    var showSleepPanel by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        dragHandle = null,
        containerColor = Color(0xFF06090F),
        contentColor = palette.textPrimary,
    ) {
        Box(modifier = Modifier.fillMaxWidth()) {
            // Full-bleed blurred live background matching preview_01_android_mobile.png
            Box(modifier = Modifier.matchParentSize().hazeSource(modalHaze)) {
                AsyncImage(
                    model = "file:///android_asset/$bgAsset",
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxSize()
                        .then(if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) Modifier.blur(18.dp) else Modifier),
                )
                Box(
                    Modifier
                        .fillMaxSize()
                        .background(
                            Brush.verticalGradient(
                                listOf(Color(0x9906090F), Color(0x6606090F), Color(0xCC06090F)),
                            ),
                        ),
                )
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 18.dp, vertical = 14.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                // Header
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    IconButton(onClick = onDismiss, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.KeyboardArrowDown, "إغلاق", tint = Color.White)
                    }
                    Text("الآن يتلو", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                    GlassSurface(hazeState = modalHaze, tier = GlassTier.FLOATING, cornerRadius = 50.dp) {
                        Text(
                            if (pb.isRadio) "بث مباشر" else reciter?.readingTypeLabel ?: "حفص • مرتل",
                            fontFamily = fonts.cairo,
                            fontSize = 10.5.sp,
                            color = Color.White.copy(alpha = 0.94f),
                            modifier = Modifier.padding(horizontal = 11.dp, vertical = 4.dp),
                        )
                    }
                }
                Spacer(Modifier.height(18.dp))

                // 136dp Circular Reciter Portrait
                if (pb.isRadio) {
                    Box(
                        modifier = Modifier
                            .size(136.dp)
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.14f))
                            .border(BorderStroke(1.5.dp, Color.White.copy(alpha = 0.42f)), CircleShape),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Radio, "إذاعة", tint = Color.White, modifier = Modifier.size(56.dp))
                    }
                } else {
                    ReciterAvatar(reciter, size = 136.dp, borderColor = Color.White.copy(alpha = 0.42f))
                }
                Spacer(Modifier.height(14.dp))
                Text(
                    text = if (pb.isRadio) "إذاعة القرآن الكريم" else surah?.name ?: "",
                    fontFamily = fonts.amiriQuran,
                    fontSize = 36.sp,
                    color = Color.White,
                    textAlign = TextAlign.Center,
                )
                Text(
                    text = if (pb.isRadio) "القاهرة • بث مباشر" else reciter?.name.orEmpty(),
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.Medium,
                    fontSize = 13.sp,
                    color = palette.textSecondary,
                    modifier = Modifier.clickable(onClick = onOpenReciters),
                )

                // HERO_CRYSTAL Live Synced Ayah Glass Card
                val activeAy = if (!pb.isRadio && pb.playingSurahNum == surah?.n) pb.activeSync?.ayahNum else null
                val ayObj = surah?.ayahs?.firstOrNull { it.n == (activeAy ?: 1) } ?: surah?.ayahs?.firstOrNull()
                if (!pb.isRadio && surah != null && ayObj != null) {
                    Spacer(Modifier.height(16.dp))
                    val ayText = QuranRepository.formatAyahText(surah.n, ayObj)
                    val wProgress = if (activeAy != null) pb.activeSync?.progress else null
                    GlassSurface(
                        hazeState = modalHaze,
                        tier = GlassTier.HERO_CRYSTAL,
                        cornerRadius = 28.dp,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(
                            text = buildAnnotatedString {
                                val parts = ayText.split(" ")
                                val wIdx = if (wProgress != null && parts.isNotEmpty()) {
                                    (wProgress.coerceIn(0f, 0.9999f) * parts.size).toInt() + 1
                                } else null
                                parts.forEachIndexed { idx, word ->
                                    if (wIdx != null && idx + 1 == wIdx) {
                                        withStyle(SpanStyle(background = Color(0x5CEBBC5C), color = Color.White)) { append(word) }
                                    } else {
                                        append(word)
                                    }
                                    if (idx < parts.lastIndex) append(" ")
                                }
                                withStyle(SpanStyle(color = Color(0xFFF2C76B))) { append("  ﴿${toArabicDigits(ayObj.n)}﴾") }
                            },
                            fontFamily = fonts.amiriQuran,
                            fontSize = 18.sp,
                            lineHeight = 36.sp,
                            color = Color.White,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 18.dp, vertical = 14.dp),
                        )
                    }
                }

                Spacer(Modifier.height(16.dp))

                // White Scrubber
                if (!pb.isRadio) {
                    val dur = pb.durationMs.coerceAtLeast(1L).toFloat()
                    var dragPos by remember(pb.playingSurahNum) { mutableStateOf<Float?>(null) }
                    val shownPos = dragPos ?: pb.positionMs.toFloat().coerceIn(0f, dur)
                    Slider(
                        value = shownPos.coerceIn(0f, dur),
                        onValueChange = { dragPos = it },
                        onValueChangeFinished = { dragPos?.let { onSeek(it.toLong()) }; dragPos = null },
                        valueRange = 0f..dur,
                        colors = SliderDefaults.colors(
                            thumbColor = Color.White,
                            activeTrackColor = Color.White.copy(alpha = 0.94f),
                            inactiveTrackColor = Color.White.copy(alpha = 0.28f),
                        ),
                    )
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        Text(formatDurationAr(shownPos.toLong()), fontFamily = fonts.cairo, fontSize = 11.sp, color = Color.White.copy(alpha = 0.84f))
                        Text("-${formatDurationAr((pb.durationMs - shownPos.toLong()).coerceAtLeast(0L))}", fontFamily = fonts.cairo, fontSize = 11.sp, color = Color.White.copy(alpha = 0.84f))
                    }
                }

                Spacer(Modifier.height(8.dp))

                // Primary Transport Row
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    IconButton(onClick = onCycleRepeat) {
                        Icon(
                            if (repeatMode == "repeat_one") Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                            "التكرار",
                            tint = if (repeatMode == "repeat_one") palette.gold else Color.White.copy(alpha = if (repeatMode == "stop_end") 0.45f else 0.90f),
                        )
                    }
                    IconButton(onClick = onPrev) { Icon(Icons.Rounded.SkipNext, "السابقة", tint = Color.White) }
                    IconButton(onClick = { onSeekBy(-10_000L) }) { Icon(Icons.Rounded.Replay10, "-10ث", tint = Color.White) }
                    Box(
                        modifier = Modifier
                            .size(62.dp)
                            .clip(CircleShape)
                            .background(palette.ctaFill)
                            .clickable(onClick = onTogglePlay),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (pb.isBuffering) {
                            CircularProgressIndicator(color = palette.ctaInk, strokeWidth = 2.5.dp, modifier = Modifier.size(24.dp))
                        } else {
                            Icon(
                                if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                "تشغيل",
                                tint = palette.ctaInk,
                                modifier = Modifier.size(30.dp),
                            )
                        }
                    }
                    IconButton(onClick = { onSeekBy(10_000L) }) { Icon(Icons.Rounded.Forward10, "+10ث", tint = Color.White) }
                    IconButton(onClick = onNext) { Icon(Icons.Rounded.SkipPrevious, "التالية", tint = Color.White) }
                    Text(
                        "${toArabicDigits(pb.speed.toString().removeSuffix(".0"))}×",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 12.sp,
                        color = palette.textSecondary,
                        modifier = Modifier.clickable(onClick = onCycleSpeed).padding(horizontal = 6.dp),
                    )
                }

                Spacer(Modifier.height(16.dp))

                // 3 Floating Tahoe 26 Action Pills matching preview_01_android_mobile.png
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    GlassSurface(
                        hazeState = modalHaze,
                        tier = GlassTier.FLOATING,
                        cornerRadius = 20.dp,
                        modifier = Modifier.weight(1f).clickable(onClick = onOpenReciters),
                    ) {
                        Column(
                            Modifier.fillMaxWidth().padding(vertical = 10.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Icon(Icons.Rounded.Mic, null, tint = Color.White, modifier = Modifier.size(18.dp))
                            Text("القراء", fontFamily = fonts.cairo, fontSize = 11.sp, color = Color.White)
                        }
                    }
                    GlassSurface(
                        hazeState = modalHaze,
                        tier = GlassTier.FLOATING,
                        cornerRadius = 20.dp,
                        tintAlpha = if (showAmbientPanel) 0.28f else null,
                        modifier = Modifier.weight(1f).clickable { showAmbientPanel = !showAmbientPanel; if (showAmbientPanel) showSleepPanel = false },
                    ) {
                        Column(
                            Modifier.fillMaxWidth().padding(vertical = 10.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Icon(Icons.Rounded.Spa, null, tint = Color.White, modifier = Modifier.size(18.dp))
                            Text("الطبيعة", fontFamily = fonts.cairo, fontSize = 11.sp, color = Color.White)
                        }
                    }
                    GlassSurface(
                        hazeState = modalHaze,
                        tier = GlassTier.FLOATING,
                        cornerRadius = 20.dp,
                        tintAlpha = if (showSleepPanel || pb.selectedSleepMins != null) 0.28f else null,
                        modifier = Modifier.weight(1f).clickable { showSleepPanel = !showSleepPanel; if (showSleepPanel) showAmbientPanel = false },
                    ) {
                        Column(
                            Modifier.fillMaxWidth().padding(vertical = 10.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Icon(Icons.Rounded.Bedtime, null, tint = Color.White, modifier = Modifier.size(18.dp))
                            Text(
                                pb.sleepRemainingSecs?.let { "${toArabicDigits((it + 59) / 60)} د" } ?: "المؤقت",
                                fontFamily = fonts.cairo,
                                fontSize = 11.sp,
                                color = Color.White,
                            )
                        }
                    }
                }

                if (showSleepPanel) {
                    Spacer(Modifier.height(12.dp))
                    GlassSurface(hazeState = modalHaze, tier = GlassTier.READING_SHEET, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                            Row(
                                Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                listOf(null to "إيقاف", 15 to "١٥ د", 30 to "٣٠ د", 45 to "٤٥ د", 60 to "٦٠ د").forEach { (mins, lbl) ->
                                    GlassChipPill(lbl, mins != null && pb.selectedSleepMins == mins, onClick = { onSetSleep(mins) })
                                }
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                if (!pb.isRadio) {
                                    GlassChipPill(
                                        when {
                                            pb.abLoopStartMs != null && pb.abLoopEndMs != null -> "حلقة أ–ب ✓"
                                            pb.abLoopStartMs != null -> "حدّد ب"
                                            else -> "تكرار أ–ب"
                                        },
                                        pb.abLoopStartMs != null,
                                        onClick = onCycleAbLoop,
                                    )
                                }
                                GlassChipPill("إذاعة القاهرة", pb.isRadio, onClick = onToggleRadio)
                            }
                        }
                    }
                }

                if (showAmbientPanel) {
                    Spacer(Modifier.height(12.dp))
                    GlassSurface(hazeState = modalHaze, tier = GlassTier.READING_SHEET, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
                        Column(Modifier.padding(14.dp)) {
                            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                                Text("أصوات الطبيعة (١٢ صوتًا)", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, fontSize = 12.5.sp, color = Color.White)
                                Text("كتم الكل", color = palette.gold, fontFamily = fonts.cairo, fontSize = 11.5.sp, modifier = Modifier.clickable(onClick = onMuteAmbient))
                            }
                            Spacer(Modifier.height(6.dp))
                            AmbientMixer.TRACKS.forEach { track ->
                                val lvl = ambientLevels[track.id] ?: 0f
                                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                                    Text(track.label, fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textPrimary, modifier = Modifier.width(108.dp))
                                    Slider(
                                        value = lvl,
                                        onValueChange = { onSetAmbient(track.id, it) },
                                        modifier = Modifier.weight(1f),
                                        colors = SliderDefaults.colors(
                                            thumbColor = Color.White,
                                            activeTrackColor = Color.White.copy(alpha = 0.88f),
                                            inactiveTrackColor = Color.White.copy(alpha = 0.16f),
                                        ),
                                    )
                                }
                            }
                        }
                    }
                }
                Spacer(Modifier.height(10.dp))
            }
        }
    }
}
