package com.uns.quran.mobile.ui.components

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
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.Ayah
import com.uns.core.data.QuranRepository
import com.uns.core.data.Surah
import com.uns.core.data.TafsirRepository
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.theme.bookmarkColorCompose

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AyahDetailSheet(
    surah: Surah,
    ayah: Ayah,
    currentBookmarkColor: String?,
    tafsirRepo: TafsirRepository,
    onDismiss: () -> Unit,
    onSetBookmarkColor: (String?) -> Unit,
    onListenFromHere: () -> Unit,
    onOpenShareCard: () -> Unit,
) {
    val context = LocalContext.current
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val verseText = remember(surah.n, ayah.n) { QuranRepository.formatAyahText(surah.n, ayah) }

    var tafsir by remember(surah.n, ayah.n) { mutableStateOf<String?>(null) }
    var failed by remember(surah.n, ayah.n) { mutableStateOf(false) }
    var retryTick by remember(surah.n, ayah.n) { mutableIntStateOf(0) }
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)

    LaunchedEffect(surah.n, ayah.n, retryTick) {
        failed = false
        val loaded = tafsirRepo.getAyahTafsir(surah.n, ayah.n)
        if (loaded != null) tafsir = loaded else failed = true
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
        ) {
            Text(
                text = "التفسير الميسر — ${QuranRepository.cleanSurahTitle(surah.name)} • آية ${toArabicDigits(ayah.n)}",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 15.sp,
                color = palette.textPrimary,
            )
            Spacer(Modifier.height(10.dp))
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(16.dp))
                    .background(Color.White.copy(alpha = 0.06f))
                    .padding(14.dp),
            ) {
                Text(
                    text = "$verseText  ﴿${toArabicDigits(ayah.n)}﴾",
                    fontFamily = fonts.amiriQuran,
                    fontSize = 20.sp,
                    lineHeight = 36.sp,
                    color = palette.gold,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            Spacer(Modifier.height(12.dp))
            when {
                tafsir != null -> Text(
                    text = tafsir.orEmpty(),
                    fontFamily = fonts.cairo,
                    fontSize = 13.5.sp,
                    lineHeight = 23.sp,
                    color = palette.textPrimary,
                )
                failed -> Row(
                    Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "تعذر تحميل التفسير — تحقق من الاتصال بالإنترنت.",
                        fontFamily = fonts.cairo,
                        fontSize = 12.5.sp,
                        color = palette.textSecondary,
                        modifier = Modifier.weight(1f),
                    )
                    Spacer(Modifier.width(8.dp))
                    GlassChipPill("إعادة المحاولة", false, onClick = { retryTick++ })
                }
                else -> Row(verticalAlignment = Alignment.CenterVertically) {
                    CircularProgressIndicator(color = palette.accent, strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(8.dp))
                    Text("جاري تحميل التفسير الميسر...", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                }
            }
            Spacer(Modifier.height(16.dp))

            // Colored bookmark swatches
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("علامة ملوّنة:", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary)
                listOf("gold" to "ذهبي", "emerald" to "زمردي", "sapphire" to "سماوي", "crimson" to "ياقوتي").forEach { (key, lbl) ->
                    val col = bookmarkColorCompose(key)
                    val active = currentBookmarkColor == key
                    Box(
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .semantics { contentDescription = "علامة $lbl" }
                            .clickable { onSetBookmarkColor(if (active) null else key) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(if (active) 30.dp else 26.dp)
                                .clip(CircleShape)
                                .background(col)
                                .border(
                                    BorderStroke(if (active) 2.5.dp else 0.dp, if (active) Color.White else Color.Transparent),
                                    CircleShape,
                                ),
                        )
                    }
                }
                if (currentBookmarkColor != null) {
                    GlassChipPill("إزالة", false, onClick = { onSetBookmarkColor(null) })
                }
            }
            Spacer(Modifier.height(16.dp))

            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                GlassChipPill("استمع من هنا", true, cta = true, onClick = onListenFromHere, modifier = Modifier.weight(1.2f))
                GlassChipPill("بطاقة صورة", false, onClick = onOpenShareCard, modifier = Modifier.weight(1f))
                GlassChipPill(
                    "نسخ",
                    false,
                    onClick = {
                        val cm = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        cm.setPrimaryClip(ClipData.newPlainText("آية قرآنية", "$verseText ﴿${toArabicDigits(ayah.n)}﴾ — ${QuranRepository.cleanSurahTitle(surah.name)}"))
                        Toast.makeText(context, "تم نسخ الآية", Toast.LENGTH_SHORT).show()
                    },
                    modifier = Modifier.weight(0.75f),
                )
            }
        }
    }
}
