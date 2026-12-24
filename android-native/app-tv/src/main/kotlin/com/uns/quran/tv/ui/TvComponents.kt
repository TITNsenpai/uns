package com.uns.quran.tv.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.MenuBook
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.People
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.tv.material3.Border
import androidx.tv.material3.ClickableSurfaceDefaults
import androidx.tv.material3.Glow
import androidx.tv.material3.Icon
import androidx.tv.material3.Surface
import androidx.tv.material3.Text
import coil3.compose.AsyncImage
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.formatDurationAr
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import dev.chrisbanes.haze.HazeState

enum class TvTab(val label: String, val icon: ImageVector) {
    HOME("الرئيسية", Icons.Rounded.Home),
    SURAHS("السور", Icons.Rounded.MenuBook),
    RECITERS("القراء", Icons.Rounded.People),
    AYAH_STAGE("الآيات", Icons.Rounded.AutoAwesome),
    SETTINGS("الإعدادات", Icons.Rounded.Settings),
}

/**
 * TV-native focusable glass surface built strictly on `androidx.tv.material3.Surface`
 * with unmistakable D-pad focus scale, crisp rim border, and soft glow at 10 feet.
 */
@Composable
fun TvFocusableCard(
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    onLongClick: (() -> Unit)? = null,
    cornerRadius: Dp = 18.dp,
    containerColor: Color = Color(0xCC0D1829),
    focusedContainerColor: Color = Color(0xEE182B47),
    borderColor: Color = LocalUnsPalette.current.borderSubtle,
    focusedBorderColor: Color = LocalUnsPalette.current.gold,
    focusedScale: Float = 1.045f,
    content: @Composable BoxScope.() -> Unit,
) {
    val shape = RoundedCornerShape(cornerRadius)
    Surface(
        onClick = onClick,
        onLongClick = onLongClick,
        modifier = modifier,
        shape = ClickableSurfaceDefaults.shape(shape = shape),
        colors = ClickableSurfaceDefaults.colors(
            containerColor = containerColor,
            contentColor = LocalUnsPalette.current.textPrimary,
            focusedContainerColor = focusedContainerColor,
            focusedContentColor = Color.White,
            pressedContainerColor = focusedContainerColor,
            pressedContentColor = Color.White,
        ),
        border = ClickableSurfaceDefaults.border(
            border = Border(
                border = BorderStroke(1.2.dp, borderColor),
                shape = shape,
            ),
            focusedBorder = Border(
                border = BorderStroke(2.6.dp, focusedBorderColor),
                shape = shape,
            ),
        ),
        scale = ClickableSurfaceDefaults.scale(focusedScale = focusedScale),
        glow = ClickableSurfaceDefaults.glow(
            focusedGlow = Glow(
                elevationColor = focusedBorderColor.copy(alpha = 0.42f),
                elevation = 14.dp,
            ),
        ),
    ) {
        Box(content = content)
    }
}

@Composable
fun TvActionPill(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    active: Boolean = false,
    cta: Boolean = false,
    icon: ImageVector? = null,
    horizontalPadding: Dp = 18.dp,
    verticalPadding: Dp = 9.dp,
    fontSize: TextUnit = 13.5.sp,
    focusedScale: Float = 1.07f,
    focusedGlowElevation: Dp = 12.dp,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val baseBg = when {
        cta -> palette.ctaFill
        active -> palette.accent.copy(alpha = 0.28f)
        else -> Color(0xB80E1B2D)
    }
    val focusedBg = if (cta) palette.gold else palette.accent.copy(alpha = 0.38f)
    val baseInk = if (cta) palette.ctaInk else palette.textPrimary

    Surface(
        onClick = onClick,
        modifier = modifier,
        shape = ClickableSurfaceDefaults.shape(shape = RoundedCornerShape(50)),
        colors = ClickableSurfaceDefaults.colors(
            containerColor = baseBg,
            contentColor = baseInk,
            focusedContainerColor = focusedBg,
            focusedContentColor = if (cta) Color(0xFF0A1220) else Color.White,
            pressedContainerColor = focusedBg,
            pressedContentColor = if (cta) Color(0xFF0A1220) else Color.White,
        ),
        border = ClickableSurfaceDefaults.border(
            border = Border(
                border = BorderStroke(1.2.dp, if (active || cta) palette.accent.copy(alpha = 0.65f) else palette.borderSubtle),
                shape = RoundedCornerShape(50),
            ),
            focusedBorder = Border(
                border = BorderStroke(2.6.dp, Color.White),
                shape = RoundedCornerShape(50),
            ),
        ),
        scale = ClickableSurfaceDefaults.scale(focusedScale = focusedScale),
        glow = ClickableSurfaceDefaults.glow(
            focusedGlow = Glow(
                elevationColor = (if (cta) palette.gold else palette.accent).copy(alpha = 0.5f),
                elevation = focusedGlowElevation,
            ),
        ),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = horizontalPadding, vertical = verticalPadding),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            if (icon != null) {
                Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(17.dp))
            }
            Text(
                text = label,
                fontFamily = fonts.cairo,
                fontWeight = if (cta || active) FontWeight.Bold else FontWeight.SemiBold,
                fontSize = fontSize,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
fun TvReciterAvatar(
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
            .border(BorderStroke(2.dp, borderColor), CircleShape),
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
                fontSize = (size.value * 0.4f).sp,
            )
        }
    }
}

/**
 * Serene top glass navigation bar (5 lean 10-foot destinations, zero clutter).
 */
@Composable
fun TvTopBar(
    hazeState: HazeState,
    selected: TvTab,
    isPlaying: Boolean,
    isRadio: Boolean,
    onSelect: (TvTab) -> Unit,
    onToggleRadio: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current

    GlassSurface(
        hazeState = hazeState,
        cornerRadius = 50.dp,
        tintAlpha = if (palette.isGlassMode) 0.48f else 0.88f,
        modifier = modifier.fillMaxWidth(),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 14.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            // Brand emblem
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(34.dp)
                        .clip(CircleShape)
                        .background(palette.accent.copy(alpha = 0.22f))
                        .border(BorderStroke(1.2.dp, palette.gold.copy(alpha = 0.7f)), CircleShape),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("أُنس", fontFamily = fonts.amiriQuran, fontSize = 13.5.sp, color = palette.gold)
                }
                Spacer(Modifier.width(8.dp))
                Column {
                    Text(
                        "أُنس TV",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.sp,
                        color = palette.textPrimary,
                    )
                    Text(
                        "مجاني بلا إعلانات",
                        fontFamily = fonts.cairo,
                        fontSize = 9.5.sp,
                        color = palette.gold,
                    )
                }
            }

            // 5 Leanback Navigation Pills (sized cleanly for 864dp safe width)
            Row(horizontalArrangement = Arrangement.spacedBy(5.dp), verticalAlignment = Alignment.CenterVertically) {
                TvTab.entries.forEach { tab ->
                    TvActionPill(
                        label = tab.label,
                        onClick = { onSelect(tab) },
                        active = selected == tab,
                        cta = selected == tab,
                        icon = tab.icon,
                        horizontalPadding = 10.dp,
                        verticalPadding = 6.dp,
                        fontSize = 12.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 6.dp,
                    )
                }
            }

            // Instant Cairo Radio pill
            TvActionPill(
                label = if (isRadio && isPlaying) "الإذاعة ●" else "الإذاعة",
                onClick = onToggleRadio,
                active = isRadio,
                icon = Icons.Rounded.Radio,
                horizontalPadding = 10.dp,
                verticalPadding = 6.dp,
                fontSize = 12.sp,
                focusedScale = 1.03f,
                focusedGlowElevation = 6.dp,
            )
        }
    }
}

/**
 * Slim bottom Now-Playing status bar for tabs 1..3 so users always see what's playing
 * and can press OK to open the fullscreen living-room Ayah Display instantly.
 */
@Composable
fun TvMiniNowPlayingBar(
    hazeState: HazeState,
    surah: Surah?,
    reciter: Reciter?,
    pb: PlaybackUiState,
    onTogglePlay: () -> Unit,
    onOpenStage: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current

    GlassSurface(
        hazeState = hazeState,
        cornerRadius = 24.dp,
        tintAlpha = if (palette.isGlassMode) 0.56f else 0.90f,
        modifier = modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp, vertical = 10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.weight(1f)) {
                    Icon(
                        imageVector = if (pb.isPlaying) Icons.Rounded.GraphicEq else Icons.Rounded.PlayArrow,
                        contentDescription = null,
                        tint = palette.gold,
                        modifier = Modifier.size(22.dp),
                    )
                    Spacer(Modifier.width(10.dp))
                    Text(
                        text = if (pb.isRadio) "إذاعة القرآن الكريم من القاهرة • بث مباشر"
                        else "${surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "أُنس"} — ${reciter?.name.orEmpty()}",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 14.sp,
                        color = palette.textPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (pb.isBuffering) {
                        CircularProgressIndicator(color = palette.gold, strokeWidth = 2.dp, modifier = Modifier.size(18.dp))
                    } else if (!pb.isRadio && pb.durationMs > 0L) {
                        Text(
                            "${formatDurationAr(pb.positionMs)} / ${formatDurationAr(pb.durationMs)}",
                            fontFamily = fonts.cairo,
                            fontSize = 12.sp,
                            color = palette.textSecondary,
                        )
                    }
                    TvActionPill(
                        label = if (pb.isPlaying) "إيقاف مؤقت" else "تشغيل",
                        onClick = onTogglePlay,
                        cta = true,
                        icon = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        horizontalPadding = 14.dp,
                        verticalPadding = 7.dp,
                        fontSize = 12.5.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 6.dp,
                    )
                    TvActionPill(
                        label = "شاشة الآيات",
                        onClick = onOpenStage,
                        active = true,
                        icon = Icons.Rounded.AutoAwesome,
                        horizontalPadding = 14.dp,
                        verticalPadding = 7.dp,
                        fontSize = 12.5.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 6.dp,
                    )
                }
            }
            if (!pb.isRadio && pb.durationMs > 0L) {
                Spacer(Modifier.height(6.dp))
                val prog = (pb.positionMs.toFloat() / pb.durationMs.toFloat()).coerceIn(0f, 1f)
                LinearProgressIndicator(
                    progress = { prog },
                    modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(50)),
                    color = palette.gold,
                    trackColor = Color.White.copy(alpha = 0.2f),
                )
            }
        }
    }
}
