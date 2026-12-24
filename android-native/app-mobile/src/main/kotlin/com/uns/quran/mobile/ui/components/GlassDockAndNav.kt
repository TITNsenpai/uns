package com.uns.quran.mobile.ui.components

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
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Forward10
import androidx.compose.material.icons.rounded.GridView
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
import androidx.compose.material.icons.rounded.AutoStories
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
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
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import dev.chrisbanes.haze.HazeState

enum class MobileTab(val label: String, val icon: ImageVector) {
    HOME("الرئيسية", Icons.Rounded.Home),
    READER("المصحف", Icons.Rounded.MenuBook),
    MUSHAF3D("المصحف ٣D", Icons.Rounded.AutoStories),
    TOOLS("الأدوات", Icons.Rounded.GridView),
    SETTINGS("الإعدادات", Icons.Rounded.Settings),
}

@Composable
fun ReciterAvatar(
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
            .border(BorderStroke(1.4.dp, borderColor), CircleShape),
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
            val ch = reciter?.name?.trim()?.firstOrNull()?.toString() ?: "أ"
            Text(
                text = ch,
                color = palette.gold,
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = (size.value * 0.40f).sp,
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
        active -> palette.accent.copy(alpha = 0.24f)
        else -> palette.pillFill
    }
    val ink = if (cta) palette.ctaInk else palette.textPrimary
    val border = if (active) palette.accent.copy(alpha = 0.65f) else palette.borderSubtle
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(50))
            .background(bg)
            .border(BorderStroke(1.dp, border), RoundedCornerShape(50))
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 7.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            color = ink,
            fontFamily = fonts.cairo,
            fontWeight = if (cta || active) FontWeight.Bold else FontWeight.Medium,
            fontSize = 12.sp,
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
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    GlassSurface(
        hazeState = hazeState,
        cornerRadius = 28.dp,
        tintAlpha = if (palette.isGlassMode) 0.46f else 0.88f,
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp)
            .padding(bottom = 10.dp)
            .navigationBarsPadding(),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            MobileTab.entries.forEach { tab ->
                val active = tab == selected
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(20.dp))
                        .background(if (active) palette.accent.copy(alpha = 0.22f) else Color.Transparent)
                        .clickable { onSelect(tab) }
                        .padding(vertical = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Icon(
                        imageVector = tab.icon,
                        contentDescription = tab.label,
                        tint = if (active) palette.accent else palette.textSecondary,
                        modifier = Modifier.size(21.dp),
                    )
                    Spacer(Modifier.height(2.dp))
                    Text(
                        text = tab.label,
                        fontFamily = fonts.cairo,
                        fontSize = 10.sp,
                        fontWeight = if (active) FontWeight.Bold else FontWeight.Normal,
                        color = if (active) palette.textPrimary else palette.textSecondary,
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
        cornerRadius = 24.dp,
        tintAlpha = if (palette.isGlassMode) 0.44f else 0.86f,
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp)
            .clickable(onClick = onOpenFull),
    ) {
        Column(Modifier.fillMaxWidth()) {
            LinearProgressIndicator(
                progress = { pct },
                color = if (pb.isRadio) palette.gold else palette.accent,
                trackColor = Color.White.copy(alpha = 0.12f),
                modifier = Modifier.fillMaxWidth().height(2.5.dp),
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 9.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (pb.isRadio) {
                    Box(
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(palette.accent.copy(alpha = 0.22f))
                            .border(BorderStroke(1.2.dp, palette.accent), CircleShape),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(Icons.Rounded.Radio, "إذاعة", tint = palette.accent, modifier = Modifier.size(20.dp))
                    }
                } else {
                    ReciterAvatar(reciter, size = 40.dp)
                }
                Spacer(Modifier.width(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = if (pb.isRadio) "إذاعة القرآن الكريم من القاهرة" else surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "أُنس",
                        color = palette.textPrimary,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 13.5.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = if (pb.isRadio) "بث مباشر على الهواء" else reciter?.name ?: "",
                        color = palette.textSecondary,
                        fontFamily = fonts.cairo,
                        fontSize = 11.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(
                    onClick = onTogglePlay,
                    modifier = Modifier
                        .size(40.dp)
                        .clip(CircleShape)
                        .background(palette.ctaFill),
                ) {
                    if (pb.isBuffering) {
                        CircularProgressIndicator(
                            color = palette.ctaInk,
                            strokeWidth = 2.dp,
                            modifier = Modifier.size(18.dp),
                        )
                    } else {
                        Icon(
                            imageVector = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = "تشغيل أو إيقاف",
                            tint = palette.ctaInk,
                            modifier = Modifier.size(22.dp),
                        )
                    }
                }
                if (!pb.isRadio) {
                    IconButton(onClick = onNext, modifier = Modifier.size(36.dp)) {
                        Icon(
                            imageVector = Icons.Rounded.SkipPrevious,
                            contentDescription = "السورة التالية",
                            tint = palette.textPrimary,
                        )
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FullPlayerSheet(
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

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color(0xFF0A1220),
        contentColor = palette.textPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(bottom = 28.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("المشغّل الكامل", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.textSecondary)
                IconButton(onClick = onDismiss) { Icon(Icons.Rounded.Close, "إغلاق", tint = palette.textPrimary) }
            }
            Spacer(Modifier.height(6.dp))
            if (pb.isRadio) {
                Box(
                    modifier = Modifier
                        .size(104.dp)
                        .clip(CircleShape)
                        .background(palette.accent.copy(alpha = 0.22f))
                        .border(BorderStroke(2.dp, palette.accent), CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Radio, "إذاعة", tint = palette.accent, modifier = Modifier.size(48.dp))
                }
            } else {
                ReciterAvatar(reciter, size = 104.dp, borderColor = palette.accent)
            }
            Spacer(Modifier.height(14.dp))
            Text(
                text = if (pb.isRadio) "إذاعة القرآن الكريم" else surah?.name ?: "",
                fontFamily = fonts.amiriQuran,
                fontSize = 30.sp,
                color = palette.textPrimary,
            )
            Text(
                text = if (pb.isRadio) "القاهرة • بث مباشر" else "${reciter?.name.orEmpty()} • ${reciter?.riwaya.orEmpty()}",
                fontFamily = fonts.cairo,
                fontSize = 13.sp,
                color = palette.gold,
                modifier = Modifier.clickable(onClick = onOpenReciters),
            )
            Spacer(Modifier.height(16.dp))

            if (!pb.isRadio) {
                val dur = pb.durationMs.coerceAtLeast(1L).toFloat()
                var dragPos by remember(pb.playingSurahNum) { mutableStateOf<Float?>(null) }
                val shownPos = dragPos ?: pb.positionMs.toFloat().coerceIn(0f, dur)
                Slider(
                    value = shownPos.coerceIn(0f, dur),
                    onValueChange = { dragPos = it },
                    onValueChangeFinished = {
                        dragPos?.let { onSeek(it.toLong()) }
                        dragPos = null
                    },
                    valueRange = 0f..dur,
                    colors = SliderDefaults.colors(
                        thumbColor = palette.ctaFill,
                        activeTrackColor = palette.accent,
                        inactiveTrackColor = Color.White.copy(alpha = 0.2f),
                    ),
                )
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Text(formatDurationAr(shownPos.toLong()), fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                    Text(formatDurationAr(pb.durationMs), fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                }
            }
            Spacer(Modifier.height(10.dp))

            // Primary transport row
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceEvenly,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                IconButton(onClick = onCycleRepeat) {
                    Icon(
                        imageVector = if (repeatMode == "repeat_one") Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                        contentDescription = "التكرار",
                        tint = when (repeatMode) {
                            "repeat_one" -> palette.gold
                            "stop_end" -> palette.textSecondary.copy(alpha = 0.5f)
                            else -> palette.accent
                        },
                    )
                }
                IconButton(onClick = onPrev) { Icon(Icons.Rounded.SkipNext, "السابقة", tint = palette.textPrimary) }
                IconButton(onClick = { onSeekBy(-10_000L) }) { Icon(Icons.Rounded.Replay10, "-10 ث", tint = palette.textPrimary) }
                Box(
                    modifier = Modifier
                        .size(64.dp)
                        .clip(CircleShape)
                        .background(palette.ctaFill)
                        .clickable(onClick = onTogglePlay),
                    contentAlignment = Alignment.Center,
                ) {
                    if (pb.isBuffering) {
                        CircularProgressIndicator(color = palette.ctaInk, strokeWidth = 2.5.dp, modifier = Modifier.size(26.dp))
                    } else {
                        Icon(
                            imageVector = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            contentDescription = "تشغيل أو إيقاف",
                            tint = palette.ctaInk,
                            modifier = Modifier.size(34.dp),
                        )
                    }
                }
                IconButton(onClick = { onSeekBy(10_000L) }) { Icon(Icons.Rounded.Forward10, "+10 ث", tint = palette.textPrimary) }
                IconButton(onClick = onNext) { Icon(Icons.Rounded.SkipPrevious, "التالية", tint = palette.textPrimary) }
            }
            Spacer(Modifier.height(14.dp))

            // Secondary tool pills
            Row(
                Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
            ) {
                if (!pb.isRadio) {
                    GlassChipPill("${toArabicDigits(pb.speed.toString().removeSuffix(".0"))}×", pb.speed != 1.0f, onClick = onCycleSpeed)
                    val abLabel = when {
                        pb.abLoopStartMs != null && pb.abLoopEndMs != null -> "حلقة أ–ب ✓"
                        pb.abLoopStartMs != null -> "حدّد ب"
                        else -> "تكرار أ–ب"
                    }
                    GlassChipPill(abLabel, pb.abLoopStartMs != null, onClick = onCycleAbLoop)
                }
                GlassChipPill("إذاعة القاهرة", pb.isRadio, onClick = onToggleRadio)
            }
            Spacer(Modifier.height(16.dp))

            // Sleep timer header + scrollable chips (fixes 360dp overflow & multi-highlight!)
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Icon(Icons.Rounded.Bedtime, null, tint = palette.gold, modifier = Modifier.size(18.dp))
                    Text("مؤقت النوم:", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                }
                pb.sleepRemainingSecs?.let { rem ->
                    Text(
                        "المتبقي ${formatDurationAr(rem * 1000L)}",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 11.5.sp,
                        color = palette.gold,
                    )
                }
            }
            Spacer(Modifier.height(8.dp))
            Row(
                Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                listOf(null to "إيقاف", 15 to "١٥ د", 30 to "٣٠ د", 45 to "٤٥ د", 60 to "٦٠ د").forEach { (mins, lbl) ->
                    GlassChipPill(lbl, mins != null && pb.selectedSleepMins == mins, onClick = { onSetSleep(mins) })
                }
            }
            Spacer(Modifier.height(18.dp))

            // 12 Real Nature Ambient Tracks Mixer
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Rounded.Spa, null, tint = palette.accent, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("أصوات الطبيعة الحقيقية (١٢ صوتًا)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.textPrimary)
                }
                Text(
                    "كتم الكل",
                    color = palette.gold,
                    fontFamily = fonts.cairo,
                    fontSize = 11.5.sp,
                    modifier = Modifier.clickable(onClick = onMuteAmbient),
                )
            }
            Spacer(Modifier.height(8.dp))
            AmbientMixer.TRACKS.forEach { track ->
                val lvl = ambientLevels[track.id] ?: 0f
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                    Text(track.label, fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textPrimary, modifier = Modifier.width(116.dp))
                    Slider(
                        value = lvl,
                        onValueChange = { onSetAmbient(track.id, it) },
                        modifier = Modifier.weight(1f),
                        colors = SliderDefaults.colors(
                            thumbColor = if (lvl > 0.01f) palette.accent else Color.White.copy(alpha = 0.5f),
                            activeTrackColor = palette.accent,
                            inactiveTrackColor = Color.White.copy(alpha = 0.14f),
                        ),
                    )
                }
            }
        }
    }
}
