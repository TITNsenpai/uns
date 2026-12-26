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
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.KeyboardArrowDown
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
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.uns.core.data.Ayah
import com.uns.core.data.QuranRepository
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.toArabicDigits
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.GlassTier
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
    var continuousMode by remember { mutableStateOf(true) }
    var search by remember { mutableStateOf("") }
    val listState = rememberLazyListState()
    val scrollState = rememberScrollState()
    val navBottom = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding()

    LaunchedEffect(surah?.n) {
        listState.scrollToItem(0)
        scrollState.scrollTo(0)
    }
    LaunchedEffect(activeAyah, surah?.n, continuousMode) {
        if (!continuousMode && activeAyah != null && surah != null) {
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
        val juzNum = surah.ayahs.firstOrNull()?.j ?: 1

        // Floating Header Pill
        GlassSurface(
            hazeState = hazeState,
            tier = GlassTier.FLOATING,
            cornerRadius = 50.dp,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Column(modifier = Modifier.weight(1f).clickable { pickerOpen = true }) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            QuranRepository.cleanSurahTitle(surah.name),
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 14.sp,
                            color = palette.textPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Icon(Icons.Rounded.KeyboardArrowDown, null, tint = palette.textSecondary, modifier = Modifier.size(16.dp))
                    }
                    Text(
                        "${QuranRepository.revelationLabel(surah.revType)} • ${toArabicDigits(surah.ayahs.size)} آيات • الجزء ${toArabicDigits(juzNum)}",
                        fontFamily = fonts.cairo,
                        fontSize = 10.sp,
                        color = palette.textSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    GlassChipPill("أ-", false, onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.75f)) })
                    GlassChipPill("أ+", false, onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.6f)) })
                    GlassChipPill(if (continuousMode) "آيات" else "متصل", false, onClick = { continuousMode = !continuousMode })
                    IconButton(onClick = { onToggleFavSurah(surah.n) }, modifier = Modifier.size(30.dp)) {
                        Icon(
                            if (isFav) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                            "مفضلة",
                            tint = if (isFav) Color(0xFFFA7080) else palette.textPrimary,
                            modifier = Modifier.size(17.dp),
                        )
                    }
                }
            }
        }

        Spacer(Modifier.height(10.dp))

        if (continuousMode) {
            // Default: ONE Continuous Thick Liquid Glass Mushaf Sheet
            GlassSurface(
                hazeState = hazeState,
                tier = GlassTier.READING_SHEET,
                cornerRadius = 30.dp,
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f)
                    .padding(horizontal = 14.dp)
                    .padding(bottom = 146.dp + navBottom),
            ) {
                val flowText = remember(surah.n, activeAyah, prefs.coloredBookmarks) {
                    buildAnnotatedString {
                        surah.ayahs.forEach { ayah ->
                            val isAct = activeAyah == ayah.n
                            val bmCol = prefs.coloredBookmarks["${surah.n}:${ayah.n}"]?.let { bookmarkColorCompose(it) }
                            val clean = QuranRepository.formatAyahText(surah.n, ayah)
                            val link = LinkAnnotation.Clickable(
                                tag = "ayah_${ayah.n}",
                                styles = TextLinkStyles(
                                    style = SpanStyle(
                                        color = Color.White.copy(alpha = 0.98f),
                                        background = if (isAct) Color(0x5CEBBC5C) else Color.Transparent,
                                        textDecoration = if (bmCol != null) TextDecoration.Underline else TextDecoration.None,
                                    ),
                                ),
                                linkInteractionListener = { onAyahTap(surah, ayah) },
                            )
                            withLink(link) {
                                append(clean)
                                withStyle(SpanStyle(color = bmCol ?: Color(0xFFF2C76B))) {
                                    append("  ﴿${toArabicDigits(ayah.n)}﴾  ")
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .verticalScroll(scrollState)
                        .padding(horizontal = 18.dp, vertical = 16.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    if (surah.n != 1 && surah.n != 9) {
                        Text(
                            "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ",
                            fontFamily = fonts.amiriQuran,
                            fontSize = (22f * prefs.fontScale).sp,
                            lineHeight = (38f * prefs.fontScale).sp,
                            color = Color.White.copy(alpha = 0.95f),
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
                        )
                    }
                    Text(
                        text = flowText,
                        fontFamily = fonts.amiriQuran,
                        fontSize = (21f * prefs.fontScale).sp,
                        lineHeight = (46f * prefs.fontScale).sp,
                        textAlign = TextAlign.Justify,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        } else {
            // Optional Verse-by-Verse Cards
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
                            fontSize = (26f * prefs.fontScale).sp,
                            color = palette.gold,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp),
                        )
                    }
                }
                items(surah.ayahs, key = { "${surah.n}:${it.n}" }) { ayah ->
                    val isAct = activeAyah == ayah.n
                    val bmColor = prefs.coloredBookmarks["${surah.n}:${ayah.n}"]?.let { bookmarkColorCompose(it) }
                    val clean = QuranRepository.formatAyahText(surah.n, ayah)
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(18.dp))
                            .background(if (isAct) Color(0x45EBBC5C) else Color(0xFF0A1018).copy(alpha = 0.44f))
                            .border(
                                BorderStroke(
                                    if (isAct) 1.2.dp else 0.7.dp,
                                    if (isAct) palette.gold.copy(alpha = 0.70f) else bmColor?.copy(alpha = 0.55f) ?: Color.White.copy(alpha = 0.10f),
                                ),
                                RoundedCornerShape(18.dp),
                            )
                            .clickable { onAyahTap(surah, ayah) }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.Top,
                    ) {
                        if (bmColor != null) {
                            Box(Modifier.padding(top = 8.dp, end = 8.dp).size(8.dp).clip(CircleShape).background(bmColor))
                        }
                        Text(
                            text = buildAnnotatedString {
                                append(clean)
                                withStyle(SpanStyle(color = palette.gold)) { append("  ﴿${toArabicDigits(ayah.n)}﴾") }
                            },
                            fontFamily = fonts.amiriQuran,
                            fontSize = (22f * prefs.fontScale).sp,
                            lineHeight = (44f * prefs.fontScale).sp,
                            color = palette.textPrimary,
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
            }
        }
    }

    if (pickerOpen) {
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(
            onDismissRequest = { pickerOpen = false },
            sheetState = sheetState,
            containerColor = Color(0xD60C1119),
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
                                .background(if (active) Color.White.copy(alpha = 0.20f) else Color.White.copy(alpha = 0.06f))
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
