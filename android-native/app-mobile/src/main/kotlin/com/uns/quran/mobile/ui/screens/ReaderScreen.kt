package com.uns.quran.mobile.ui.screens

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.runtime.LaunchedEffect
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
import com.uns.core.data.Ayah
import com.uns.core.data.QuranRepository
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.theme.bookmarkColorCompose
import com.uns.quran.mobile.ui.components.GlassChipPill
import dev.chrisbanes.haze.HazeState

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ReaderScreen(
    hazeState: HazeState,
    surahs: List<Surah>,
    surah: Surah?,
    prefs: UnsPreferences,
    activeAyah: Int?,
    onSelectSurah: (Int) -> Unit,
    onToggleFavSurah: (Int) -> Unit,
    onFontScaleChange: (Float) -> Unit,
    onAyahTap: (Surah, Ayah) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var pickerOpen by remember { mutableStateOf(false) }
    var search by remember { mutableStateOf("") }
    val listState = rememberLazyListState()
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()

    LaunchedEffect(surah?.n) {
        listState.scrollToItem(0)
    }
    LaunchedEffect(activeAyah, surah?.n) {
        if (activeAyah != null && surah != null) {
            val idx = surah.ayahs.indexOfFirst { it.n == activeAyah }
            if (idx >= 0) {
                val offset = if (surah.n != 1 && surah.n != 9) 1 else 0
                listState.animateScrollToItem(idx + offset)
            }
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(top = 10.dp),
    ) {
        if (surah == null) return@Column
        val isFav = prefs.favorites.contains(surah.n)
        GlassSurface(
            hazeState = hazeState,
            cornerRadius = 22.dp,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f).clickable { pickerOpen = true }) {
                    Text(
                        "${QuranRepository.cleanSurahTitle(surah.name)} ▾",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.Bold,
                        fontSize = 15.5.sp,
                        color = palette.textPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        "${QuranRepository.revelationLabel(surah.revType)} • ${toArabicDigits(surah.ayahs.size)} آية",
                        fontFamily = fonts.cairo,
                        fontSize = 11.sp,
                        color = palette.textSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Spacer(Modifier.width(8.dp))
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    GlassChipPill("أ-", false, onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.75f)) })
                    GlassChipPill("أ+", false, onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.6f)) })
                    IconButton(onClick = { onToggleFavSurah(surah.n) }, modifier = Modifier.size(34.dp)) {
                        Icon(
                            if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            "مفضلة",
                            tint = if (isFav) Color(0xFFFA7080) else palette.textPrimary,
                        )
                    }
                }
            }
        }

        Spacer(Modifier.height(10.dp))

        LazyColumn(
            state = listState,
            modifier = Modifier.fillMaxSize().padding(horizontal = 14.dp),
            contentPadding = PaddingValues(bottom = 172.dp + navBottom),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (surah.n != 1 && surah.n != 9) {
                item {
                    Text(
                        "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ",
                        fontFamily = fonts.amiriQuran,
                        fontSize = (28f * prefs.fontScale).sp,
                        color = palette.gold,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp),
                    )
                }
            }
            items(surah.ayahs, key = { "${surah.n}:${it.n}" }) { ayah ->
                val isAct = activeAyah == ayah.n
                val bmKey = "${surah.n}:${ayah.n}"
                val bmColor = prefs.coloredBookmarks[bmKey]?.let { bookmarkColorCompose(it) }
                val clean = QuranRepository.formatAyahText(surah.n, ayah)
                val bg = when {
                    isAct -> palette.accent.copy(alpha = 0.22f)
                    else -> Color(0xFF0A1220).copy(alpha = 0.62f)
                }
                val border = when {
                    isAct -> palette.accent.copy(alpha = 0.72f)
                    bmColor != null -> bmColor.copy(alpha = 0.55f)
                    else -> palette.borderSubtle.copy(alpha = 0.45f)
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(16.dp))
                        .background(bg)
                        .border(BorderStroke(if (isAct) 1.4.dp else 0.8.dp, border), RoundedCornerShape(16.dp))
                        .clickable { onAyahTap(surah, ayah) }
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    if (bmColor != null) {
                        Box(
                            modifier = Modifier
                                .padding(top = 8.dp, end = 8.dp)
                                .size(9.dp)
                                .clip(CircleShape)
                                .background(bmColor),
                        )
                    }
                    Text(
                        text = "$clean  ﴿${toArabicDigits(ayah.n)}﴾",
                        fontFamily = fonts.amiriQuran,
                        fontSize = (23f * prefs.fontScale).sp,
                        lineHeight = (44f * prefs.fontScale).sp,
                        color = palette.textPrimary,
                        modifier = Modifier.weight(1f),
                    )
                }
            }
        }
    }

    if (pickerOpen) {
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(
            onDismissRequest = { pickerOpen = false },
            sheetState = sheetState,
            containerColor = Color(0xFF0A1220),
            contentColor = palette.textPrimary,
        ) {
            Column(Modifier.fillMaxWidth().imePadding().navigationBarsPadding().padding(horizontal = 16.dp)) {
                Text("اختر السورة (${toArabicDigits(surahs.size)})", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 16.sp, color = palette.textPrimary)
                Spacer(Modifier.height(8.dp))
                OutlinedTextField(
                    value = search,
                    onValueChange = { search = it },
                    placeholder = { Text("ابحث باسم السورة أو رقمها...", fontFamily = fonts.cairo) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                Spacer(Modifier.height(8.dp))
                val normQ = QuranRepository.normalizeArabic(search)
                val filtered = surahs.filter {
                    normQ.isEmpty() || QuranRepository.normalizeArabic(it.name).contains(normQ) || it.n.toString() == normQ
                }
                LazyColumn(
                    modifier = Modifier.fillMaxWidth().heightIn(max = 380.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                    contentPadding = PaddingValues(bottom = 24.dp),
                ) {
                    items(filtered, key = { it.n }) { s ->
                        val active = s.n == surah?.n
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(14.dp))
                                .background(if (active) palette.accent.copy(alpha = 0.22f) else Color.White.copy(alpha = 0.06f))
                                .clickable {
                                    onSelectSurah(s.n)
                                    pickerOpen = false
                                }
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text("${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}", fontFamily = fonts.cairo, fontWeight = FontWeight.SemiBold, color = palette.textPrimary)
                            Text("${QuranRepository.revelationLabel(s.revType)} • ${toArabicDigits(s.ayahs.size)}", fontFamily = fonts.cairo, fontSize = 11.sp, color = palette.gold)
                        }
                    }
                }
            }
        }
    }
}
