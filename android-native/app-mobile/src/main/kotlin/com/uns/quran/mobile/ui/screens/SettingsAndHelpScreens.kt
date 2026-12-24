package com.uns.quran.mobile.ui.screens

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import com.uns.core.data.BUILTIN_BACKGROUNDS
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.ALL_UNS_THEMES
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.mobile.BuildConfig
import com.uns.quran.mobile.ui.components.GlassChipPill
import dev.chrisbanes.haze.HazeState

@Composable
fun SettingsScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    update: ReleaseUpdate?,
    onSelectTheme: (String) -> Unit,
    onSelectBackground: (String) -> Unit,
    onFontScaleChange: (Float) -> Unit,
    onSyncOffsetChange: (Int) -> Unit,
    onCheckUpdates: () -> Unit,
    onOpenUpdate: (ReleaseUpdate) -> Unit,
    onOpenHelp: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()
    var localFontScale by remember(prefs.fontScale) { mutableFloatStateOf(prefs.fontScale) }
    var localSyncMs by remember(prefs.syncOffsetMs) { mutableIntStateOf(prefs.syncOffsetMs) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp)
            .padding(top = 12.dp, bottom = 172.dp + navBottom),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("الإعدادات والمظهر", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 20.sp, color = palette.textPrimary)

        if (update != null) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 20.dp,
                borderColor = palette.gold.copy(alpha = 0.6f),
                modifier = Modifier.fillMaxWidth().clickable { onOpenUpdate(update) },
            ) {
                Row(
                    Modifier.fillMaxWidth().padding(14.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text("تحديث جديد متاح • ${update.tagName}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.sp, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("الإصدار الحالي: v${BuildConfig.VERSION_NAME}", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.textSecondary)
                    }
                    Spacer(Modifier.width(8.dp))
                    GlassChipPill("تحميل التحديث", true, cta = true, onClick = { onOpenUpdate(update) })
                }
            }
        }

        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(14.dp)) {
                Text("الثيمات الـ ٨", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = palette.gold)
                Spacer(Modifier.height(10.dp))
                ALL_UNS_THEMES.chunked(2).forEach { pair ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEach { th ->
                            val active = th.key == prefs.themeKey
                            Row(
                                modifier = Modifier
                                    .weight(1f)
                                    .clip(RoundedCornerShape(14.dp))
                                    .background(if (active) palette.accent.copy(alpha = 0.22f) else palette.pillFill)
                                    .border(BorderStroke(if (active) 1.4.dp else 0.8.dp, if (active) palette.accent else palette.borderSubtle), RoundedCornerShape(14.dp))
                                    .clickable { onSelectTheme(th.key) }
                                    .padding(10.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(22.dp)
                                        .clip(CircleShape)
                                        .background(Brush.linearGradient(listOf(th.swatchA, th.swatchB))),
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(th.label, fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                }
            }
        }

        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(14.dp)) {
                Text("الخلفيات المدمجة (أوفلاين)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 14.sp, color = palette.gold)
                Spacer(Modifier.height(10.dp))
                BUILTIN_BACKGROUNDS.chunked(2).forEach { pair ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        pair.forEach { bg ->
                            val active = bg.id == prefs.backgroundId
                            Box(
                                modifier = Modifier
                                    .weight(1f)
                                    .height(74.dp)
                                    .clip(RoundedCornerShape(14.dp))
                                    .border(BorderStroke(if (active) 2.dp else 0.8.dp, if (active) palette.accent else palette.borderSubtle), RoundedCornerShape(14.dp))
                                    .clickable { onSelectBackground(bg.id) },
                            ) {
                                AsyncImage(
                                    model = "file:///android_asset/${bg.assetPath}",
                                    contentDescription = bg.label,
                                    contentScale = ContentScale.Crop,
                                    modifier = Modifier.fillMaxSize(),
                                )
                                Text(
                                    bg.label,
                                    fontFamily = fonts.cairo,
                                    fontSize = 11.sp,
                                    fontWeight = FontWeight.Bold,
                                    color = palette.textPrimary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier
                                        .align(Alignment.BottomCenter)
                                        .fillMaxWidth()
                                        .background(androidx.compose.ui.graphics.Color.Black.copy(alpha = 0.48f))
                                        .padding(vertical = 3.dp, horizontal = 6.dp),
                                )
                            }
                        }
                    }
                    Spacer(Modifier.height(8.dp))
                }
            }
        }

        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(14.dp)) {
                Text("حجم خط المصحف: ${toArabicDigits((localFontScale * 100).toInt())}٪", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                Slider(
                    value = localFontScale,
                    onValueChange = { localFontScale = it },
                    onValueChangeFinished = { onFontScaleChange(localFontScale) },
                    valueRange = 0.75f..1.6f,
                    colors = SliderDefaults.colors(thumbColor = palette.ctaFill, activeTrackColor = palette.accent),
                )
                Spacer(Modifier.height(6.dp))
                val sign = if (localSyncMs > 0) "+" else ""
                Text("معايرة التزامن: \u200E${sign}${localSyncMs}\u200E مللي ثانية", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                Slider(
                    value = localSyncMs.toFloat(),
                    onValueChange = { localSyncMs = it.toInt() },
                    onValueChangeFinished = { onSyncOffsetChange(localSyncMs) },
                    valueRange = -1500f..1500f,
                    colors = SliderDefaults.colors(thumbColor = palette.ctaFill, activeTrackColor = palette.gold),
                )
            }
        }

        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            GlassChipPill("التحقق من التحديثات", false, onClick = onCheckUpdates, modifier = Modifier.weight(1f))
            GlassChipPill("المساعدة والدعم", false, onClick = onOpenHelp, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
fun HelpSupportScreen(
    hazeState: HazeState,
    onBack: () -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .verticalScroll(rememberScrollState())
            .padding(top = 10.dp, bottom = 172.dp + navBottom),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        GlassSurface(hazeState = hazeState, cornerRadius = 22.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
            Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 10.dp), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                Text("المساعدة ودعم التطوير", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.textPrimary)
                GlassChipPill("رجوع", false, onClick = onBack)
            }
        }

        GlassSurface(hazeState = hazeState, cornerRadius = 20.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("عن تطبيق أُنس (Uns v${BuildConfig.VERSION_NAME})", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                Text(
                    "تطبيق قرآني مجاني ١٠٠٪ بلا إعلانات، مبني أصليًا بـ Kotlin Jetpack Compose مع Haze Liquid Glass وMedia3 لتشغيل الخلفية وشاشة القفل. يتوفر بنسخ منفصلة للموبايل والتابلت والتلفاز وWindows وLinux.",
                    fontFamily = fonts.cairo, fontSize = 12.sp, lineHeight = 20.sp, color = palette.textPrimary,
                )
            }
        }

        val wallets = listOf(
            "فودافون كاش (مصر)" to "01023662469",
            "InstaPay" to "https://ipn.eg/S/titn.mw1/instapay/261qia",
            "USDT (BEP20)" to "0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
            "ETH (Ethereum)" to "0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
            "BTC (Bitcoin)" to "bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds",
        )
        wallets.forEach { (label, value) ->
            GlassSurface(hazeState = hazeState, cornerRadius = 18.dp, modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp)) {
                Row(Modifier.fillMaxWidth().padding(12.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                    Column(Modifier.weight(1f)) {
                        Text(label, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 12.5.sp, color = palette.gold)
                        Text(value, fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.textPrimary, maxLines = 2)
                    }
                    Spacer(Modifier.width(8.dp))
                    GlassChipPill("نسخ", true, onClick = {
                        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText(label, value))
                        Toast.makeText(context, "تم نسخ $label", Toast.LENGTH_SHORT).show()
                    })
                }
            }
        }
    }
}
