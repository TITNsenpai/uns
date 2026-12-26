package com.uns.core.theme

import android.graphics.RuntimeShader
import android.os.Build
import androidx.annotation.RequiresApi
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ShaderBrush
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.chrisbanes.haze.HazeState
import dev.chrisbanes.haze.HazeStyle
import dev.chrisbanes.haze.HazeTint
import dev.chrisbanes.haze.hazeEffect

enum class GlassTier {
    FLOATING,
    HERO_CRYSTAL,
    READING_SHEET,
}

/**
 * Thick Seamless Tahoe 26 AGSL RuntimeShader overlay (API 33+):
 * Layers strictly between Haze backdrop blur and crisp foreground Arabic typography:
 * - Uniform top sheen + C2 monotonic meniscus lift (zero inner white line, zero wallTrough)
 * - Corner-only cyan -> violet -> magenta prismatic iridescence (monotonic to outer edge)
 * - Rounded ~2px physical crystal edge bevel blended smoothly with premultiplied alpha
 */
private const val TAHOE_GLASS_RIM_AGSL = """
uniform float2 u_size;
uniform float u_radius;
uniform float u_bezel;
uniform float u_lipLift;
uniform float u_prismStrength;
uniform float u_rimMaxAlpha;

float sdRoundedBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

float2 sdGrad(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    float2 sgn = float2(p.x >= 0.0 ? 1.0 : -1.0, p.y >= 0.0 ? 1.0 : -1.0);
    float2 g = (q.x > 0.0 && q.y > 0.0)
        ? normalize(q)
        : (q.x > q.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
    return g * sgn;
}

half4 main(float2 fragCoord) {
    float2 halfB = u_size * 0.5;
    float2 local = fragCoord - halfB;
    float rad = min(u_radius, min(halfB.x, halfB.y));
    float d = sdRoundedBox(local, halfB, rad);
    if (d > 0.75) {
        return half4(0.0);
    }

    float mask = smoothstep(0.65, -0.65, d);
    float depth = max(0.0, -d);
    float bevelW = min(max(u_bezel, 14.0), max(min(halfB.x, halfB.y) * 0.72, 14.0));
    float edgeT = clamp(1.0 - depth / bevelW, 0.0, 1.0);
    float2 outward = sdGrad(local, halfB, rad);
    float2 keyDir = normalize(float2(-0.56, -0.83));

    // Top-to-bottom gentle atmospheric face gloss (seamless across center)
    float topGrad = smoothstep(1.0, -1.0, local.y / max(halfB.y, 1.0));
    float3 sheenCol = float3(0.95, 0.97, 1.0);
    float baseAlpha = 0.036 * topGrad;

    // Monotonic thick-glass internal refraction lift along outer pillow curve
    float lipCurve = pow(max(edgeT, 0.0001), 2.4);
    float bottomLip = pow(max(edgeT, 0.0001), 3.6) * smoothstep(0.15, 0.95, outward.y) * 0.14;
    float liftAlpha = (lipCurve * u_lipLift + bottomLip * 0.45);

    // Corner-only Old Scratch Blues cyan -> violet -> magenta iridescence
    float dKey = dot(outward, keyDir);
    float keyArc = pow(max(dKey, 0.0001), 2.0) * step(0.0, dKey);
    float oppArc = pow(max(-dKey, 0.0001), 2.4) * step(0.0, -dKey);
    float cornerFactor = smoothstep(0.16, 0.80, min(abs(outward.x), abs(outward.y)) * 1.414);
    float theta = atan(outward.y, outward.x);
    float3 cCyan = float3(0.28, 0.86, 0.98);
    float3 cViolet = float3(0.68, 0.38, 0.96);
    float3 cMagenta = float3(0.92, 0.38, 0.74);
    float tSpec = 0.5 + 0.5 * sin(theta * 1.6 + edgeT * 2.0 + 0.6);
    float3 prism = (tSpec < 0.5)
        ? mix(cCyan, cViolet, tSpec * 2.0)
        : mix(cViolet, cMagenta, (tSpec - 0.5) * 2.0);
    float isPill = smoothstep(0.74, 0.98, rad / max(min(halfB.x, halfB.y), 1.0));
    float prismMask = pow(max(edgeT, 0.0001), 2.5) * (0.04 + 0.96 * cornerFactor) * (1.0 - 0.76 * keyArc) * (1.0 - 0.84 * isPill);
    float prismAlpha = prismMask * u_prismStrength;

    // Rounded ~2px physical crystal edge bevel (zero stark white CSS border)
    float outerRim = exp(-pow((depth - 0.85) / 1.15, 2.0));
    float3 rimTint = mix(
        mix(float3(0.94, 0.97, 1.0), prism, (0.12 + 0.72 * cornerFactor) * (1.0 - keyArc) * (1.0 - 0.84 * isPill)),
        float3(0.96, 0.98, 1.0),
        clamp(keyArc * 0.52 + oppArc * 0.28, 0.0, 0.58)
    );
    float rimAlpha = outerRim * (0.11 + 0.22 * keyArc + 0.12 * oppArc + 0.20 * cornerFactor * (1.0 - keyArc) * (1.0 - 0.84 * isPill));
    rimAlpha = clamp(rimAlpha, 0.0, u_rimMaxAlpha);

    // Premultiplied accumulation
    float3 rgb = sheenCol * (baseAlpha + liftAlpha) + prism * prismAlpha;
    float a = clamp(baseAlpha + liftAlpha + prismAlpha, 0.0, 0.65);

    rgb = rgb * (1.0 - rimAlpha) + rimTint * rimAlpha;
    a = rimAlpha + a * (1.0 - rimAlpha);
    a *= mask;
    rgb *= mask;
    return half4(half3(clamp(rgb, 0.0, 1.0)), half(clamp(a, 0.0, 1.0)));
}
"""

@RequiresApi(Build.VERSION_CODES.TIRAMISU)
private fun Modifier.tahoeAgslGlassRim(
    cornerRadius: Dp,
    bezelDp: Dp,
    tier: GlassTier,
): Modifier = this.drawWithCache {
    val shader = RuntimeShader(TAHOE_GLASS_RIM_AGSL)
    shader.setFloatUniform("u_size", size.width.coerceAtLeast(1f), size.height.coerceAtLeast(1f))
    shader.setFloatUniform("u_radius", cornerRadius.toPx())
    shader.setFloatUniform("u_bezel", bezelDp.toPx())
    when (tier) {
        GlassTier.HERO_CRYSTAL -> {
            shader.setFloatUniform("u_lipLift", 0.12f)
            shader.setFloatUniform("u_prismStrength", 0.12f)
            shader.setFloatUniform("u_rimMaxAlpha", 0.36f)
        }
        GlassTier.FLOATING -> {
            shader.setFloatUniform("u_lipLift", 0.10f)
            shader.setFloatUniform("u_prismStrength", 0.08f)
            shader.setFloatUniform("u_rimMaxAlpha", 0.34f)
        }
        GlassTier.READING_SHEET -> {
            shader.setFloatUniform("u_lipLift", 0.09f)
            shader.setFloatUniform("u_prismStrength", 0.08f)
            shader.setFloatUniform("u_rimMaxAlpha", 0.30f)
        }
    }
    val brush = ShaderBrush(shader)
    onDrawBehind {
        drawRect(brush = brush)
    }
}

/**
 * Hardware-accelerated Thick Seamless Tahoe 26 Liquid Glass surface.
 * - API 33+: Haze RenderEffect backdrop blur + AGSL RuntimeShader thick-glass meniscus & corner prism.
 * - API 31–32: Haze backdrop blur + soft neutral pearl gradient bevel.
 * - API 24–30: Clean translucent frosted fallback with zero crashes.
 */
@Composable
fun GlassSurface(
    hazeState: HazeState?,
    modifier: Modifier = Modifier,
    cornerRadius: Dp = LocalUnsPalette.current.cornerRadius,
    tintAlpha: Float? = null,
    borderColor: Color? = null,
    borderWidth: Dp = 1.dp,
    blurRadius: Dp? = null,
    tier: GlassTier = GlassTier.FLOATING,
    content: @Composable BoxScope.() -> Unit,
) {
    val palette = LocalUnsPalette.current
    val shape: Shape = RoundedCornerShape(cornerRadius)

    val (defaultBlur, defaultTint, bezelDp) = when (tier) {
        GlassTier.HERO_CRYSTAL -> Triple(7.dp, 0.12f, 28.dp)
        GlassTier.FLOATING -> Triple(9.dp, 0.16f, 24.dp)
        GlassTier.READING_SHEET -> Triple(14.dp, 0.28f, 26.dp)
    }
    val effBlur = blurRadius ?: defaultBlur
    val effTintAlpha = tintAlpha ?: if (palette.isGlassMode) defaultTint else palette.glassTint.alpha
    val effTint = palette.glassTint.copy(alpha = effTintAlpha.coerceIn(0f, 0.92f))

    val hazeModifier = if (hazeState != null && palette.isGlassMode && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        Modifier.hazeEffect(
            state = hazeState,
            style = HazeStyle(
                backgroundColor = effTint,
                tint = HazeTint(effTint.copy(alpha = (effTint.alpha * 0.72f).coerceIn(0.08f, 0.72f))),
                blurRadius = effBlur,
                noiseFactor = 0.015f,
            ),
        )
    } else {
        Modifier.background(
            color = palette.surfacePanel.copy(alpha = effTintAlpha.coerceIn(0.32f, 0.94f)),
        )
    }

    val useAgslRim = palette.isGlassMode && borderColor == null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU
    val rimOverlayModifier = when {
        useAgslRim -> Modifier.tahoeAgslGlassRim(cornerRadius = cornerRadius, bezelDp = bezelDp, tier = tier)
        palette.isGlassMode && borderColor == null -> Modifier
            .background(
                Brush.verticalGradient(
                    colors = listOf(Color.White.copy(alpha = 0.06f), Color.Transparent, Color.White.copy(alpha = 0.02f)),
                ),
            )
            .border(
                BorderStroke(
                    width = 1.2.dp,
                    brush = Brush.linearGradient(
                        colors = listOf(
                            Color.White.copy(alpha = 0.26f),
                            Color.White.copy(alpha = 0.08f),
                            Color(0xFFA88CF7).copy(alpha = 0.16f),
                            Color.White.copy(alpha = 0.14f),
                        ),
                    ),
                ),
                shape = shape,
            )
        else -> Modifier
            .background(
                Brush.linearGradient(
                    colors = listOf(
                        Color.White.copy(alpha = if (palette.isGlassMode) 0.07f else 0.04f),
                        Color.Transparent,
                        Color.Black.copy(alpha = 0.08f),
                    ),
                ),
            )
            .border(BorderStroke(borderWidth, borderColor ?: palette.borderSubtle), shape)
    }

    Box(
        modifier = modifier
            .shadow(
                elevation = if (palette.isGlassMode) 6.dp else 4.dp,
                shape = shape,
                ambientColor = Color.Black.copy(alpha = 0.18f),
                spotColor = Color.Black.copy(alpha = 0.22f),
            )
            .clip(shape)
            .then(hazeModifier)
            .then(rimOverlayModifier),
        content = content,
    )
}
