package com.uns.core.theme

import android.content.Context
import android.graphics.Typeface
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

@Immutable
data class UnsPalette(
    val key: String,
    val label: String,
    val isGlassMode: Boolean,
    val swatchA: Color,
    val swatchB: Color,
    val glassTint: Color,
    val surfacePanel: Color,
    val pillFill: Color,
    val pillHover: Color,
    val ctaFill: Color,
    val ctaInk: Color,
    val accent: Color,
    val gold: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val borderSubtle: Color,
    val cornerRadius: Dp,
)

private fun c(r: Float, g: Float, b: Float, a: Float = 1f): Color = Color(r, g, b, a)

val ALL_UNS_THEMES: List<UnsPalette> = listOf(
    UnsPalette(
        key = "liquid_glass",
        label = "الزجاج السائل",
        isGlassMode = true,
        swatchA = c(0.22f, 0.74f, 0.97f),
        swatchB = c(0.05f, 0.12f, 0.22f),
        glassTint = c(0.05f, 0.09f, 0.14f, 0.36f),
        surfacePanel = c(0.07f, 0.11f, 0.17f, 0.56f),
        pillFill = c(1f, 1f, 1f, 0.11f),
        pillHover = c(1f, 1f, 1f, 0.20f),
        ctaFill = c(1f, 1f, 1f, 0.96f),
        ctaInk = c(0.06f, 0.10f, 0.16f),
        accent = c(0.48f, 0.84f, 0.99f),
        gold = c(0.95f, 0.78f, 0.42f),
        textPrimary = c(0.98f, 0.99f, 1f, 0.98f),
        textSecondary = c(0.82f, 0.88f, 0.94f, 0.78f),
        borderSubtle = c(1f, 1f, 1f, 0.22f),
        cornerRadius = 24.dp,
    ),
    UnsPalette(
        key = "vinyl_studio",
        label = "قرص الفينيل الذهبي",
        isGlassMode = false,
        swatchA = c(0.98f, 0.75f, 0.14f),
        swatchB = c(0.14f, 0.10f, 0.06f),
        glassTint = c(0.10f, 0.07f, 0.05f, 0.76f),
        surfacePanel = c(0.10f, 0.07f, 0.05f, 0.82f),
        pillFill = c(0.98f, 0.75f, 0.14f, 0.13f),
        pillHover = c(0.98f, 0.75f, 0.14f, 0.24f),
        ctaFill = c(0.98f, 0.78f, 0.24f),
        ctaInk = c(0.12f, 0.07f, 0.03f),
        accent = c(0.98f, 0.75f, 0.14f),
        gold = c(0.99f, 0.83f, 0.30f),
        textPrimary = c(0.99f, 0.96f, 0.90f, 0.98f),
        textSecondary = c(0.89f, 0.80f, 0.64f, 0.80f),
        borderSubtle = c(0.96f, 0.73f, 0.34f, 0.36f),
        cornerRadius = 22.dp,
    ),
    UnsPalette(
        key = "retro_cassette",
        label = "كاسيت كلاسيكي",
        isGlassMode = false,
        swatchA = c(0.98f, 0.57f, 0.24f),
        swatchB = c(0.10f, 0.13f, 0.15f),
        glassTint = c(0.10f, 0.13f, 0.15f, 0.82f),
        surfacePanel = c(0.10f, 0.13f, 0.15f, 0.86f),
        pillFill = c(0.98f, 0.57f, 0.24f, 0.14f),
        pillHover = c(0.98f, 0.57f, 0.24f, 0.25f),
        ctaFill = c(0.98f, 0.57f, 0.24f),
        ctaInk = c(0.09f, 0.11f, 0.13f),
        accent = c(0.98f, 0.57f, 0.24f),
        gold = c(0.98f, 0.68f, 0.30f),
        textPrimary = c(0.96f, 0.97f, 0.97f, 0.98f),
        textSecondary = c(0.76f, 0.82f, 0.85f, 0.80f),
        borderSubtle = c(0.98f, 0.57f, 0.24f, 0.34f),
        cornerRadius = 14.dp,
    ),
    UnsPalette(
        key = "editorial_mushaf",
        label = "المصحف الأندلسي",
        isGlassMode = false,
        swatchA = c(0.96f, 0.80f, 0.47f),
        swatchB = c(0.17f, 0.12f, 0.06f),
        glassTint = c(0.15f, 0.11f, 0.06f, 0.82f),
        surfacePanel = c(0.16f, 0.11f, 0.06f, 0.86f),
        pillFill = c(0.96f, 0.80f, 0.47f, 0.14f),
        pillHover = c(0.96f, 0.80f, 0.47f, 0.24f),
        ctaFill = c(0.96f, 0.80f, 0.47f),
        ctaInk = c(0.15f, 0.10f, 0.04f),
        accent = c(0.96f, 0.80f, 0.47f),
        gold = c(0.98f, 0.84f, 0.50f),
        textPrimary = c(0.99f, 0.96f, 0.89f, 0.98f),
        textSecondary = c(0.89f, 0.81f, 0.65f, 0.82f),
        borderSubtle = c(0.96f, 0.80f, 0.47f, 0.36f),
        cornerRadius = 20.dp,
    ),
    UnsPalette(
        key = "minimal_swiss",
        label = "الشبكة السويسرية",
        isGlassMode = false,
        swatchA = c(0.97f, 0.98f, 0.99f),
        swatchB = c(0.04f, 0.05f, 0.06f),
        glassTint = c(0.05f, 0.06f, 0.07f, 0.88f),
        surfacePanel = c(0.05f, 0.06f, 0.08f, 0.90f),
        pillFill = c(1f, 1f, 1f, 0.09f),
        pillHover = c(1f, 1f, 1f, 0.18f),
        ctaFill = c(0.98f, 0.98f, 0.99f),
        ctaInk = c(0.04f, 0.05f, 0.06f),
        accent = c(0.95f, 0.96f, 0.98f),
        gold = c(0.95f, 0.80f, 0.36f),
        textPrimary = c(0.98f, 0.98f, 0.99f, 0.99f),
        textSecondary = c(0.74f, 0.77f, 0.82f, 0.80f),
        borderSubtle = c(1f, 1f, 1f, 0.24f),
        cornerRadius = 12.dp,
    ),
    UnsPalette(
        key = "cosmic_hud",
        label = "واجهة الكون HUD",
        isGlassMode = true,
        swatchA = c(0.22f, 0.74f, 0.97f),
        swatchB = c(0.51f, 0.55f, 0.97f),
        glassTint = c(0.05f, 0.08f, 0.16f, 0.72f),
        surfacePanel = c(0.06f, 0.09f, 0.18f, 0.76f),
        pillFill = c(0.22f, 0.74f, 0.97f, 0.14f),
        pillHover = c(0.22f, 0.74f, 0.97f, 0.26f),
        ctaFill = c(0.32f, 0.78f, 0.99f),
        ctaInk = c(0.04f, 0.08f, 0.16f),
        accent = c(0.35f, 0.80f, 0.99f),
        gold = c(0.68f, 0.72f, 0.99f),
        textPrimary = c(0.95f, 0.98f, 1f, 0.98f),
        textSecondary = c(0.72f, 0.84f, 0.97f, 0.80f),
        borderSubtle = c(0.32f, 0.76f, 0.98f, 0.36f),
        cornerRadius = 18.dp,
    ),
    UnsPalette(
        key = "clay_soft",
        label = "الصلصال الهادئ",
        isGlassMode = true,
        swatchA = c(0.65f, 0.95f, 0.99f),
        swatchB = c(0.23f, 0.30f, 0.48f),
        glassTint = c(0.14f, 0.19f, 0.31f, 0.74f),
        surfacePanel = c(0.15f, 0.20f, 0.32f, 0.80f),
        pillFill = c(0.72f, 0.94f, 0.99f, 0.15f),
        pillHover = c(0.72f, 0.94f, 0.99f, 0.26f),
        ctaFill = c(0.78f, 0.96f, 1f),
        ctaInk = c(0.10f, 0.15f, 0.25f),
        accent = c(0.65f, 0.95f, 0.99f),
        gold = c(0.98f, 0.82f, 0.46f),
        textPrimary = c(0.97f, 0.99f, 1f, 0.98f),
        textSecondary = c(0.80f, 0.87f, 0.96f, 0.82f),
        borderSubtle = c(0.75f, 0.94f, 0.99f, 0.30f),
        cornerRadius = 26.dp,
    ),
    UnsPalette(
        key = "island_split",
        label = "الجُزر الزمردية",
        isGlassMode = false,
        swatchA = c(0.20f, 0.83f, 0.60f),
        swatchB = c(0.03f, 0.15f, 0.12f),
        glassTint = c(0.04f, 0.15f, 0.12f, 0.78f),
        surfacePanel = c(0.04f, 0.14f, 0.12f, 0.84f),
        pillFill = c(0.20f, 0.83f, 0.60f, 0.14f),
        pillHover = c(0.20f, 0.83f, 0.60f, 0.26f),
        ctaFill = c(0.36f, 0.90f, 0.69f),
        ctaInk = c(0.02f, 0.12f, 0.09f),
        accent = c(0.36f, 0.90f, 0.69f),
        gold = c(0.96f, 0.82f, 0.42f),
        textPrimary = c(0.94f, 0.99f, 0.97f, 0.98f),
        textSecondary = c(0.71f, 0.88f, 0.82f, 0.80f),
        borderSubtle = c(0.28f, 0.84f, 0.62f, 0.32f),
        cornerRadius = 24.dp,
    ),
)

fun unsPaletteFor(key: String): UnsPalette =
    ALL_UNS_THEMES.firstOrNull { it.key == key } ?: ALL_UNS_THEMES.first()

@Immutable
data class UnsFonts(
    val amiriQuran: FontFamily,
    val cairo: FontFamily,
    val amiriTypeface: Typeface,
    val cairoTypeface: Typeface,
)

fun loadUnsFonts(context: Context): UnsFonts {
    val amiriTf = runCatching {
        Typeface.createFromAsset(context.assets, "fonts/AmiriQuran-Regular.ttf")
    }.getOrDefault(Typeface.SERIF)
    val cairoTf = runCatching {
        Typeface.createFromAsset(context.assets, "fonts/Cairo-Variable.ttf")
    }.getOrDefault(Typeface.SANS_SERIF)
    return UnsFonts(
        amiriQuran = FontFamily(amiriTf),
        cairo = FontFamily(cairoTf),
        amiriTypeface = amiriTf,
        cairoTypeface = cairoTf,
    )
}

val LocalUnsPalette = staticCompositionLocalOf { ALL_UNS_THEMES.first() }
val LocalUnsFonts = staticCompositionLocalOf {
    UnsFonts(FontFamily.Serif, FontFamily.SansSerif, Typeface.SERIF, Typeface.SANS_SERIF)
}

@Composable
fun UnsTheme(
    themeKey: String,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val palette = remember(themeKey) { unsPaletteFor(themeKey) }
    val fonts = remember(context) { loadUnsFonts(context) }

    val colorScheme = remember(palette) {
        darkColorScheme(
            primary = palette.accent,
            onPrimary = palette.ctaInk,
            secondary = palette.gold,
            background = Color(0xFF060B14),
            surface = palette.surfacePanel,
            onSurface = palette.textPrimary,
            onSurfaceVariant = palette.textSecondary,
            outline = palette.borderSubtle,
        )
    }

    CompositionLocalProvider(
        LocalLayoutDirection provides LayoutDirection.Rtl,
        LocalUnsPalette provides palette,
        LocalUnsFonts provides fonts,
    ) {
        MaterialTheme(
            colorScheme = colorScheme,
            content = content,
        )
    }
}

fun bookmarkColorCompose(key: String): Color = when (key) {
    "emerald" -> Color(0xFF33D499)
    "sapphire" -> Color(0xFF57B8FA)
    "crimson" -> Color(0xFFE04757)
    else -> Color(0xFFF2C757)
}
