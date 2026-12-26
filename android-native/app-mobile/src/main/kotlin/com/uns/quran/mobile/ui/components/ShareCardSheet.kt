package com.uns.quran.mobile.ui.components

import android.widget.Toast
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.Ayah
import com.uns.core.data.QuranRepository
import com.uns.core.data.Surah
import com.uns.core.data.toArabicDigits
import com.uns.core.share.ShareCardExporter
import com.uns.core.share.ShareCardStyle
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ShareCardSheet(
    surah: Surah,
    ayah: Ayah,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var style by remember { mutableStateOf(ShareCardStyle.LIQUID_NIGHT) }
    var busy by remember { mutableStateOf(false) }
    val verseText = remember(surah.n, ayah.n) { QuranRepository.formatAyahText(surah.n, ayah) }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    val (bg, frame, rim, ink, gold) = when (style) {
        ShareCardStyle.ANDALUS_PARCHMENT -> listOf(Color(0xFFF0E3C7), Color(0xFFFAF2DE), Color(0xFFB88736), Color(0xFF2E1F0F), Color(0xFFA37024))
        ShareCardStyle.EMERALD_CALM -> listOf(Color(0xFF081F1A), Color(0xFF0F3026), Color(0xFF57D6A3), Color(0xFFF0FCF7), Color(0xFFF2CC6B))
        ShareCardStyle.LIQUID_NIGHT -> listOf(Color(0xFF0A1426), Color(0xFF17263D), Color(0x887AD6FC), Color(0xFFFAFCFF), Color(0xFFF2C76B))
    }

    val previewFs = when {
        verseText.length > 600 -> 10.sp
        verseText.length > 320 -> 11.5.sp
        verseText.length > 180 -> 13.5.sp
        else -> 17.sp
    }
    val previewLh = when {
        verseText.length > 600 -> 18.sp
        verseText.length > 320 -> 20.sp
        verseText.length > 180 -> 24.sp
        else -> 30.sp
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color(0xD60C1119),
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
            Text("مشاركة الآية كبطاقة صورة (١٠٨٠×١٠٨٠)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.textPrimary)
            Spacer(Modifier.height(14.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth(0.84f)
                    .aspectRatio(1f)
                    .clip(RoundedCornerShape(20.dp))
                    .background(bg)
                    .padding(14.dp),
            ) {
                Column(
                    modifier = Modifier
                        .matchParentSize()
                        .clip(RoundedCornerShape(16.dp))
                        .background(frame)
                        .border(BorderStroke(1.4.dp, rim), RoundedCornerShape(16.dp))
                        .padding(14.dp),
                    verticalArrangement = Arrangement.SpaceBetween,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        "${QuranRepository.cleanSurahTitle(surah.name)} • آية ${toArabicDigits(ayah.n)}",
                        color = gold,
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 12.sp,
                    )
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .weight(1f)
                            .padding(vertical = 6.dp)
                            .verticalScroll(rememberScrollState()),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            "$verseText  ﴿${toArabicDigits(ayah.n)}﴾",
                            color = ink,
                            fontFamily = fonts.amiriQuran,
                            fontSize = previewFs,
                            lineHeight = previewLh,
                            textAlign = TextAlign.Center,
                        )
                    }
                    Text("أُنس | Uns • القرآن الكريم بلا إعلانات", color = ink.copy(alpha = 0.62f), fontFamily = fonts.cairo, fontSize = 9.5.sp)
                }
            }
            Spacer(Modifier.height(14.dp))
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                ShareCardStyle.entries.forEach { st ->
                    GlassChipPill(st.label, style == st, onClick = { style = st })
                }
            }
            Spacer(Modifier.height(16.dp))
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                GlassChipPill(
                    if (busy) "جاري..." else "مشاركة الآن",
                    true,
                    cta = true,
                    onClick = {
                        if (busy) return@GlassChipPill
                        busy = true
                        scope.launch {
                            withContext(Dispatchers.IO) {
                                val bmp = ShareCardExporter.renderBitmap(context, surah.name, surah.n, ayah.n, verseText, style)
                                try {
                                    ShareCardExporter.shareBitmap(context, bmp, surah.n, ayah.n, "$verseText ﴿${toArabicDigits(ayah.n)}﴾ — ${QuranRepository.cleanSurahTitle(surah.name)}")
                                } finally {
                                    bmp.recycle()
                                }
                            }
                            busy = false
                        }
                    },
                    modifier = Modifier.weight(1f),
                )
                GlassChipPill(
                    if (busy) "جاري..." else "حفظ في المعرض",
                    false,
                    onClick = {
                        if (busy) return@GlassChipPill
                        busy = true
                        scope.launch {
                            val ok = withContext(Dispatchers.IO) {
                                val bmp = ShareCardExporter.renderBitmap(context, surah.name, surah.n, ayah.n, verseText, style)
                                try {
                                    ShareCardExporter.saveToGallery(context, bmp, surah.n, ayah.n)
                                } finally {
                                    bmp.recycle()
                                }
                            }
                            busy = false
                            Toast.makeText(context, if (ok) "تم حفظ البطاقة في الصور ✓" else "تعذر حفظ الصورة", Toast.LENGTH_SHORT).show()
                        }
                    },
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}
