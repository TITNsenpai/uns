package com.uns.quran.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.quran.mobile.ui.components.GlassChipPill
import com.uns.quran.mobile.ui.components.ReciterAvatar

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RecitersSheet(
    reciters: List<Reciter>,
    selectedId: String,
    favoriteIds: List<String>,
    onDismiss: () -> Unit,
    onSelect: (Reciter) -> Unit,
    onToggleFav: (String) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var query by remember { mutableStateOf("") }
    var filter by remember { mutableStateOf("all") }

    val filters = listOf(
        "all" to "الكل",
        "murattal" to "المرتل",
        "mujawwad" to "المجود",
        "muallim" to "المعلم",
        "taraweeh" to "التراويح",
        "special" to "خاصة",
        "fav" to "المفضلة",
    )

    val normQ = QuranRepository.normalizeArabic(query)
    val filtered = reciters.filter { r ->
        val passType = when (filter) {
            "fav" -> favoriteIds.contains(r.id)
            "all" -> true
            else -> r.readingType == filter
        }
        val passQuery = normQ.isEmpty() ||
            QuranRepository.normalizeArabic(r.name).contains(normQ) ||
            QuranRepository.normalizeArabic(r.riwaya).contains(normQ) ||
            QuranRepository.normalizeArabic(r.style).contains(normQ)
        passType && passQuery
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = Color(0xD60C1119),
        contentColor = palette.textPrimary,
    ) {
        Column(Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 16.dp)) {
            Text(
                "القراء والروايات (${toArabicDigits(filtered.size)})",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 16.sp,
                color = palette.textPrimary,
            )
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                placeholder = { Text("ابحث باسم القارئ أو الرواية...", fontFamily = fonts.cairo) },
                singleLine = true,
                modifier = Modifier.fillMaxWidth(),
            )
            Spacer(Modifier.height(8.dp))
            LazyRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                items(filters) { (key, lbl) ->
                    GlassChipPill(lbl, filter == key, onClick = { filter = key })
                }
            }
            Spacer(Modifier.height(10.dp))
            if (filtered.isEmpty()) {
                Text(
                    "لا توجد نتائج مطابقة للبحث.",
                    fontFamily = fonts.cairo,
                    fontSize = 13.sp,
                    color = palette.textSecondary,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
                )
            } else {
                LazyColumn(
                    modifier = Modifier.fillMaxWidth().heightIn(max = 440.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    contentPadding = PaddingValues(bottom = 28.dp),
                ) {
                    items(filtered, key = { it.id }) { rec ->
                        val active = rec.id == selectedId
                        val isFav = favoriteIds.contains(rec.id)
                        val mirrorCount = rec.fallbackServers.size + if (rec.qfServer != null) 1 else 0
                        val mirrorNote = when (mirrorCount) {
                            0 -> ""
                            1 -> " • +مصدر احتياطي"
                            2 -> " • +مصدران احتياطيان"
                            else -> " • +${toArabicDigits(mirrorCount)} مصادر"
                        }
                        val styleNote = if (rec.style.isNotBlank() && rec.style != rec.readingTypeLabel) " • ${rec.style}" else ""
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(16.dp))
                                .background(if (active) palette.accent.copy(alpha = 0.22f) else Color.White.copy(alpha = 0.06f))
                                .border(
                                    BorderStroke(1.dp, if (active) palette.accent else palette.borderSubtle.copy(alpha = 0.4f)),
                                    RoundedCornerShape(16.dp),
                                )
                                .clickable { onSelect(rec) }
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            ReciterAvatar(rec, size = 44.dp, borderColor = if (active) palette.accent else palette.borderSubtle)
                            Spacer(Modifier.width(10.dp))
                            Column(Modifier.weight(1f)) {
                                Text(rec.name, fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 13.5.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                Text("${rec.readingTypeLabel}$styleNote • ${rec.riwaya}$mirrorNote", fontFamily = fonts.cairo, fontSize = 10.5.sp, color = palette.gold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                            }
                            IconButton(onClick = { onToggleFav(rec.id) }) {
                                Icon(
                                    if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                                    "مفضلة",
                                    tint = if (isFav) Color(0xFFFA7080) else palette.textSecondary,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
