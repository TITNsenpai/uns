package com.uns.core.theme

import android.os.Build
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.HazeStyle
import dev.chrisbanes.haze.HazeTint
import dev.chrisbanes.haze.hazeEffect

/**
 * Hardware-accelerated Liquid Glass surface powered by Haze 1.6.10.
 * Uses real RenderEffect backdrop blur on API 31+ and cleanly falls back to rich translucent
 * frosted surfaces on API 24-30 without crashing or hurting scroll FPS.
 */
@Composable
fun GlassSurface(
    hazeState: HazeState?,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = LocalUnsPalette.current.cornerRadius,
    tintAlpha: Float? = null,
    borderColor: Color? = null,
    borderWidth: Dp = 1.dp,
    blurRadius: Dp = 20.dp,
    content: @Composable BoxScope.() -> Unit,
) {
    val palette = LocalUnsPalette.current
    val shape: Shape = RoundedCornerShape(cornerRadius)
    val effTint = palette.glassTint.copy(alpha = tintAlpha ?: palette.glassTint.alpha)
    val rim = borderColor ?: palette.borderSubtle

    val hazeModifier = if (hazeState != null && palette.isGlassMode && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        Modifier.hazeEffect(
            state = hazeState,
            style = HazeStyle(
                backgroundColor = effTint,
                tint = HazeTint(effTint.copy(alpha = (effTint.alpha * 0.72f).coerceIn(0.18f, 0.78f))),
                blurRadius = blurRadius,
                noiseFactor = 0.03f,
            ),
        )
    } else {
        Modifier.background(
            color = palette.surfacePanel.copy(alpha = (tintAlpha ?: 0.78f).coerceIn(0.45f, 0.94f)),
        )
    }

    val sheen = Brush.linearGradient(
        colors = listOf(
            Color.White.copy(alpha = if (palette.isGlassMode) 0.14f else 0.05f),
            Color.Transparent,
            Color.Black.copy(alpha = 0.10f),
        ),
    )

    Box(
        modifier = modifier
            .clip(shape)
            .then(hazeModifier)
            .background(sheen)
            .border(BorderStroke(borderWidth, rim), shape),
        content = content,
    )
}
