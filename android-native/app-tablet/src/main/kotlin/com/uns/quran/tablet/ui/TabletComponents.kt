package com.uns.quran.tablet.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.AutoStories
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.CalendarMonth
import androidx.compose.material.icons.rounded.CloudDownload
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Forward10
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.MenuBook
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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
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

enum class TabletTab(val label: String, val icon: ImageVector) {
    HOME("الرئيسية", Icons.Rounded.Home),
    READER("المصحف", Icons.Rounded.MenuBook),
    MUSHAF3D("3D", Icons.Rounded.AutoStories),
    KHATMA("الختمة", Icons.Rounded.CalendarMonth),
    HIFZ("الحفظ", Icons.Rounded.Edit),
    ADHKAR("الأذكار", Icons.Rounded.AutoAwesome),
    PRAYER("الصلاة", Icons.Rounded.Explore),
    DOWNLOADS("التحميل", Icons.Rounded.CloudDownload),
    SETTINGS("الإعدادات", Icons.Rounded.Settings),
}

@Composable
fun TabletReciterAvatar(
    reciter: Reciter?,
    size: Dp,
    borderColor: Color = LocalUnsPalette.current.borderSubtle,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val asset = reciter?.photoAsset
    Box(
        modifier = Modifier
            .size(size)
            .clip(CircleShape)
            .background(Color(0xFF0E1B2D))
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
fun TabletPill(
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
            .padding(horizontal = 13.dp, vertical = 6.dp),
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

/**
 * Persistent vertical glass Navigation Rail pinned to the RTL start (right) edge —
 * directly echoing the flagship Windows PC vertical ornament rail.
 */
@Composable
fun TabletNavRail(
    hazeState: HazeState,
    selected: TabletTab,
    onSelect: (TabletTab) -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    GlassSurface(
        hazeState = hazeState,
        tier = GlassTier.FLOATING,
        cornerRadius = 30.dp,
        modifier = modifier
            .statusBarsPadding()
            .navigationBarsPadding()
            .padding(vertical = 14.dp, horizontal = 12.dp)
            .width(68.dp)
            .fillMaxHeight(),
    ) {
        Column(
            modifier = Modifier
                .fillMaxHeight()
                .verticalScroll(rememberScrollState())
                .padding(vertical = 12.dp, horizontal = 6.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(38.dp)
                    .clip(CircleShape)
                    .background(Color.White.copy(alpha = 0.16f)),
                contentAlignment = Alignment.Center,
            ) {
                Text("أُنس", fontFamily = fonts.amiriQuran, fontSize = 13.5.sp, color = palette.gold)
            }
            Spacer(Modifier.height(6.dp))
            TabletTab.entries.forEach { tab ->
                val active = tab == selected
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(16.dp))
                        .background(if (active) palette.ctaFill else Color.Transparent)
                        .clickable { onSelect(tab) }
                        .padding(vertical = 8.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Icon(
                        imageVector = tab.icon,
                        contentDescription = tab.label,
                        tint = if (active) palette.ctaInk else palette.textPrimary,
                        modifier = Modifier.size(21.dp),
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        tab.label,
                        fontFamily = fonts.cairo,
                        fontSize = 9.5.sp,
                        fontWeight = if (active) FontWeight.Bold else FontWeight.Normal,
                        color = if (active) palette.ctaInk else palette.textSecondary,
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

/**
 * Wide 3-Zone Floating Liquid Glass Player Dock matching Windows PC:
 * Right: Surah & Reciter | Center: Transport + Seek + Repeat + Speed | Left: Radio + Ambient + Sleep.
 */
@Composable
fun TabletPlayerDock(
    hazeState: HazeState,
    surah: Surah?,
    reciter: Reciter?,
    pb: PlaybackUiState,
    repeatMode: String,
    ambientActive: Boolean,
    onTogglePlay: () -> Unit,
    onPrev: () -> Unit,
    onNext: () -> Unit,
    onSeek: (Long) -> Unit,
    onSeekBy: (Long) -> Unit,
    onCycleRepeat: () -> Unit,
    onCycleSpeed: () -> Unit,
    onCycleAbLoop: () -> Unit,
    onToggleRadio: () -> Unit,
    onOpenAmbient: () -> Unit,
    onOpenSleep: () -> Unit,
    onOpenReciters: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var draggingSeek by remember { mutableStateOf(false) }
    var dragPos by remember { mutableFloatStateOf(0f) }

    val sleepText = pb.sleepRemainingSecs?.let { secs ->
        val m = (secs + 59) / 60
        "نوم ${toArabicDigits(m)}د"
    }

    GlassSurface(
        hazeState = hazeState,
        tier = GlassTier.FLOATING,
        cornerRadius = 50.dp,
        modifier = modifier
            .fillMaxWidth()
            .navigationBarsPadding()
            .padding(horizontal = 16.dp, vertical = 10.dp),
    ) {
        BoxWithConstraints(modifier = Modifier.fillMaxWidth()) {
            val compact = maxWidth < 860.dp
            val dur = pb.durationMs.coerceAtLeast(1L).toFloat()
            val sliderVal = if (draggingSeek) dragPos.coerceIn(0f, dur) else pb.positionMs.toFloat().coerceIn(0f, dur)

            val trackInfo: @Composable (Modifier) -> Unit = { m ->
                Row(
                    modifier = m.clickable(onClick = onOpenReciters),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(contentAlignment = Alignment.BottomEnd) {
                        TabletReciterAvatar(reciter, size = 40.dp, borderColor = Color.White.copy(alpha = 0.42f))
                        if (surah != null) {
                            Box(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(50))
                                    .background(Color(0xEB0A1018))
                                    .border(BorderStroke(1.dp, Color.White.copy(alpha = 0.34f)), RoundedCornerShape(50))
                                    .padding(horizontal = 4.dp, vertical = 1.dp),
                            ) {
                                Text(toArabicDigits(surah.n), fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 8.5.sp, color = Color.White)
                            }
                        }
                    }
                    Spacer(Modifier.width(10.dp))
                    Column {
                        Text(
                            text = if (pb.isRadio) "إذاعة القرآن الكريم" else surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "أُنس",
                            color = palette.textPrimary,
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (pb.isRadio) "القاهرة • بث مباشر" else "${reciter?.name.orEmpty()} • ${reciter?.riwaya.orEmpty()}",
                            color = palette.gold,
                            fontFamily = fonts.cairo,
                            fontSize = 10.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }

            val transportRow: @Composable () -> Unit = {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                ) {
                    IconButton(onClick = onCycleRepeat, modifier = Modifier.size(34.dp)) {
                        Icon(
                            if (repeatMode == "repeat_one") Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                            "تكرار",
                            tint = when (repeatMode) {
                                "repeat_one" -> palette.gold
                                "stop_end" -> palette.textSecondary.copy(alpha = 0.45f)
                                else -> palette.accent
                            },
                            modifier = Modifier.size(19.dp),
                        )
                    }
                    IconButton(onClick = onPrev, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.SkipNext, "السابقة", tint = palette.textPrimary, modifier = Modifier.size(21.dp))
                    }
                    IconButton(onClick = { onSeekBy(-10_000L) }, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.Replay10, "-10ث", tint = palette.textPrimary, modifier = Modifier.size(20.dp))
                    }
                    Box(
                        modifier = Modifier
                            .size(44.dp)
                            .clip(CircleShape)
                            .background(palette.ctaFill)
                            .clickable(onClick = onTogglePlay),
                        contentAlignment = Alignment.Center,
                    ) {
                        if (pb.isBuffering) {
                            CircularProgressIndicator(color = palette.ctaInk, strokeWidth = 2.dp, modifier = Modifier.size(20.dp))
                        } else {
                            Icon(
                                if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                "تشغيل",
                                tint = palette.ctaInk,
                                modifier = Modifier.size(26.dp),
                            )
                        }
                    }
                    IconButton(onClick = { onSeekBy(10_000L) }, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.Forward10, "+10ث", tint = palette.textPrimary, modifier = Modifier.size(20.dp))
                    }
                    IconButton(onClick = onNext, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.SkipPrevious, "التالية", tint = palette.textPrimary, modifier = Modifier.size(21.dp))
                    }
                }
            }

            val seekRow: @Composable () -> Unit = {
                if (pb.isRadio) {
                    Text("● بث مباشر — إذاعة القرآن الكريم", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.accent, maxLines = 1)
                } else {
                    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                        Text(formatDurationAr(sliderVal.toLong()), fontFamily = fonts.cairo, fontSize = 10.sp, color = palette.textSecondary)
                        Slider(
                            value = sliderVal,
                            onValueChange = { draggingSeek = true; dragPos = it },
                            onValueChangeFinished = {
                                onSeek(dragPos.toLong())
                                draggingSeek = false
                            },
                            valueRange = 0f..dur,
                            modifier = Modifier.weight(1f).height(32.dp).padding(horizontal = 6.dp),
                            colors = SliderDefaults.colors(
                                thumbColor = Color.White,
                                activeTrackColor = Color.White.copy(alpha = 0.94f),
                                inactiveTrackColor = Color.White.copy(alpha = 0.24f),
                            ),
                        )
                        Text(formatDurationAr(pb.durationMs), fontFamily = fonts.cairo, fontSize = 10.sp, color = palette.textSecondary)
                    }
                }
            }

            val utilityRow: @Composable (Modifier) -> Unit = { m ->
                Row(
                    modifier = m,
                    horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.End),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    TabletPill("${toArabicDigits(pb.speed.toString().removeSuffix(".0"))}×", pb.speed != 1.0f, onClick = onCycleSpeed)
                    IconButton(onClick = onCycleAbLoop, modifier = Modifier.size(32.dp)) {
                        Text(
                            if (pb.abLoopEndMs != null) "أ-ب" else if (pb.abLoopStartMs != null) "أ…" else "أ-ب",
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 10.sp,
                            color = if (pb.abLoopStartMs != null) palette.gold else palette.textSecondary,
                        )
                    }
                    IconButton(onClick = onToggleRadio, modifier = Modifier.size(32.dp)) {
                        Icon(Icons.Rounded.Radio, "إذاعة القاهرة", tint = if (pb.isRadio) palette.accent else palette.textPrimary, modifier = Modifier.size(19.dp))
                    }
                    IconButton(onClick = onOpenAmbient, modifier = Modifier.size(32.dp)) {
                        Icon(Icons.Rounded.Spa, "أصوات الطبيعة", tint = if (ambientActive) palette.accent else palette.textPrimary, modifier = Modifier.size(19.dp))
                    }
                    if (sleepText != null) {
                        TabletPill(sleepText, true, onClick = onOpenSleep)
                    } else {
                        IconButton(onClick = onOpenSleep, modifier = Modifier.size(32.dp)) {
                            Icon(Icons.Rounded.Bedtime, "مؤقت النوم", tint = palette.textPrimary, modifier = Modifier.size(19.dp))
                        }
                    }
                }
            }

            if (compact) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        trackInfo(Modifier.weight(1f).padding(end = 8.dp))
                        utilityRow(Modifier)
                    }
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        transportRow()
                        Box(Modifier.weight(1f), contentAlignment = Alignment.Center) { seekRow() }
                    }
                }
            } else {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    trackInfo(Modifier.weight(0.95f))
                    Column(modifier = Modifier.weight(1.45f), horizontalAlignment = Alignment.CenterHorizontally) {
                        transportRow()
                        seekRow()
                    }
                    utilityRow(Modifier.weight(0.9f))
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TabletAmbientSheet(
    levels: Map<String, Float>,
    onSetLevel: (String, Float) -> Unit,
    onMuteAll: () -> Unit,
    onDismiss: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    ModalBottomSheet(onDismissRequest = onDismiss, containerColor = Color(0xD60C1119), contentColor = palette.textPrimary) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp)
                .padding(bottom = 28.dp),
        ) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("أصوات الطبيعة الحقيقية (١٢ صوتًا)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.gold)
                TabletPill("كتم الكل", false, onClick = onMuteAll)
            }
            Spacer(Modifier.height(10.dp))
            AmbientMixer.TRACKS.chunked(2).forEach { pair ->
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(18.dp)) {
                    pair.forEach { tr ->
                        val lvl = levels[tr.id] ?: 0f
                        Column(Modifier.weight(1f)) {
                            Text(tr.label, fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textPrimary)
                            Slider(
                                value = lvl,
                                onValueChange = { onSetLevel(tr.id, it) },
                                colors = SliderDefaults.colors(thumbColor = palette.accent, activeTrackColor = palette.accent),
                            )
                        }
                    }
                    if (pair.size == 1) Spacer(Modifier.weight(1f))
                }
            }
        }
    }
}
