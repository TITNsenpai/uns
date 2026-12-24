package com.uns.quran.tv.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.focusable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.Forward10
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Replay10
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import com.uns.core.data.BUILTIN_BACKGROUNDS
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.formatDurationAr
import com.uns.core.data.toArabicDigits
import com.uns.core.media.PlaybackUiState
import com.uns.core.theme.ALL_UNS_THEMES
import com.uns.core.theme.GlassSurface
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.tv.BuildConfig
import dev.chrisbanes.haze.HazeState

@Composable
fun TvHomeScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    currentSurah: Surah?,
    currentReciter: Reciter?,
    reciters: List<Reciter>,
    pb: PlaybackUiState,
    update: ReleaseUpdate?,
    onPlayCurrent: () -> Unit,
    onOpenAyahStage: () -> Unit,
    onToggleRadio: () -> Unit,
    onSelectReciter: (Reciter) -> Unit,
    onOpenAllReciters: () -> Unit,
    onQuickPlaySurah: (Int) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val prayer = remember(prefs.prayerCity) { PrayerCalculator.computeNow(prefs.prayerCity) }
    val nextPrayer = prayer.items[prayer.nextIndex]
    val featured = remember(reciters) { reciters.distinctBy { it.name }.take(12) }
    val playFocus = remember { FocusRequester() }

    LaunchedEffect(Unit) {
        runCatching { playFocus.requestFocus() }
    }

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (update != null) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 50.dp,
                borderColor = palette.gold.copy(alpha = 0.65f),
            ) {
                Text(
                    "تحديث جديد متاح: أُنس ${update.tagName} — افتح GitHub Releases لتحميله",
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.Bold,
                    fontSize = 13.sp,
                    color = palette.gold,
                    modifier = Modifier.padding(horizontal = 20.dp, vertical = 8.dp),
                )
            }
        }

        // Hero Row: Active Surah Stage + Next Prayer Sanctuary
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(18.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 28.dp,
                tintAlpha = if (palette.isGlassMode) 0.44f else 0.85f,
                modifier = Modifier.weight(1.75f),
            ) {
                Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 28.dp, vertical = 24.dp)) {
                    Text(
                        text = currentSurah?.name ?: "سُورَةُ الْفَاتِحَةِ",
                        fontFamily = fonts.amiriQuran,
                        fontSize = 44.sp,
                        color = palette.textPrimary,
                    )
                    Spacer(Modifier.height(4.dp))
                    Text(
                        text = "${currentReciter?.name.orEmpty()}  •  ${currentReciter?.riwaya.orEmpty()}",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 16.sp,
                        color = palette.gold,
                    )
                    Spacer(Modifier.height(18.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        TvActionPill(
                            label = if (pb.isPlaying && !pb.isRadio) "إيقاف مؤقت" else "استمع الآن",
                            onClick = onPlayCurrent,
                            cta = true,
                            icon = if (pb.isPlaying && !pb.isRadio) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            modifier = Modifier.focusRequester(playFocus),
                        )
                        TvActionPill(
                            label = "شاشة الآيات الكاملة",
                            onClick = onOpenAyahStage,
                            active = true,
                            icon = Icons.Rounded.AutoAwesome,
                        )
                        TvActionPill(
                            label = if (pb.isRadio) "إيقاف الإذاعة" else "إذاعة القاهرة",
                            onClick = onToggleRadio,
                            active = pb.isRadio,
                            icon = Icons.Rounded.Radio,
                        )
                    }
                }
            }

            // Next Prayer + Quick Surahs Card
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 28.dp,
                tintAlpha = if (palette.isGlassMode) 0.48f else 0.86f,
                modifier = Modifier.weight(0.95f),
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(22.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Text("الصلاة التالية • ${prayer.city.name}", fontFamily = fonts.cairo, fontSize = 12.5.sp, color = palette.textSecondary)
                    Text("${nextPrayer.label}  —  ${nextPrayer.formatted}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 22.sp, color = palette.gold)
                    Text("بعد ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}", fontFamily = fonts.cairo, fontSize = 13.sp, color = palette.accent)
                    Spacer(Modifier.height(4.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        listOf(18 to "الكهف", 36 to "يس", 67 to "الملك").forEach { (num, lbl) ->
                            TvActionPill(
                                label = lbl,
                                onClick = { onQuickPlaySurah(num) },
                                active = prefs.lastSurah == num,
                            )
                        }
                    }
                }
            }
        }

        // Featured Reciters Horizontal Row
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "نخبة القراء والمصادر الاحتياطية",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 17.sp,
                color = palette.textPrimary,
            )
            TvActionPill(
                label = "كل القراء (${toArabicDigits(reciters.size)})",
                onClick = onOpenAllReciters,
            )
        }

        LazyRow(
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
        ) {
            items(featured, key = { it.id }) { rec ->
                val isCur = rec.id == currentReciter?.id
                TvFocusableCard(
                    onClick = { onSelectReciter(rec) },
                    cornerRadius = 22.dp,
                    borderColor = if (isCur) palette.accent else palette.borderSubtle,
                    focusedBorderColor = palette.gold,
                    modifier = Modifier.width(176.dp),
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        TvReciterAvatar(rec, size = 64.dp, borderColor = if (isCur) palette.gold else palette.borderSubtle)
                        Spacer(Modifier.height(10.dp))
                        Text(
                            rec.name,
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 14.sp,
                            color = palette.textPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            when (rec.fallbackServers.size) {
                                0 -> rec.readingTypeLabel
                                1 -> "+مصدر احتياطي"
                                2 -> "+مصدران احتياطيان"
                                else -> "+${toArabicDigits(rec.fallbackServers.size)} مصادر"
                            },
                            fontFamily = fonts.cairo,
                            fontSize = 11.5.sp,
                            color = palette.gold,
                            maxLines = 1,
                        )
                    }
                }
            }
        }
    }
}

@Composable
fun TvSurahsScreen(
    surahs: List<Surah>,
    prefs: UnsPreferences,
    onPlaySurah: (Int) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var filter by remember { mutableStateOf("all") }

    val shown = remember(surahs, prefs.favorites, filter) {
        when (filter) {
            "fav" -> surahs.filter { prefs.favorites.contains(it.n) }
            "juz30" -> surahs.filter { it.n >= 78 }
            else -> surahs
        }
    }

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "سور القرآن الكريم (${toArabicDigits(shown.size)}) — اضغط موافق للتشغيل الفوري",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 17.sp,
                color = palette.textPrimary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                listOf("all" to "الكل (١١٤)", "fav" to "المفضلة", "juz30" to "جزء عم").forEach { (k, l) ->
                    TvActionPill(label = l, onClick = { filter = k }, active = filter == k, cta = filter == k)
                }
            }
        }

        LazyVerticalGrid(
            columns = GridCells.Fixed(4),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
            contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
            modifier = Modifier.fillMaxSize(),
        ) {
            items(shown, key = { it.n }) { s ->
                val isCur = s.n == prefs.lastSurah
                val isFav = prefs.favorites.contains(s.n)
                TvFocusableCard(
                    onClick = { onPlaySurah(s.n) },
                    cornerRadius = 18.dp,
                    borderColor = if (isCur) palette.gold else palette.borderSubtle,
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                "${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}",
                                fontFamily = fonts.cairo,
                                fontWeight = FontWeight.Bold,
                                fontSize = 15.sp,
                                color = palette.textPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                "${QuranRepository.revelationLabel(s.revType)} • ${toArabicDigits(s.ayahs.size)} آية",
                                fontFamily = fonts.cairo,
                                fontSize = 11.5.sp,
                                color = palette.textSecondary,
                            )
                        }
                        if (isFav) {
                            Icon(Icons.Rounded.Favorite, null, tint = Color(0xFFFA7080), modifier = Modifier.size(18.dp))
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun TvRecitersScreen(
    reciters: List<Reciter>,
    selectedId: String,
    favoriteIds: List<String>,
    onSelectReciter: (Reciter) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var filter by remember { mutableStateOf("all") }

    val filtered = remember(reciters, favoriteIds, filter) {
        reciters.filter { r ->
            filter == "all" || (filter == "fav" && favoriteIds.contains(r.id)) || r.readingType == filter
        }
    }

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "القراء والروايات (${toArabicDigits(filtered.size)})",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 17.sp,
                color = palette.textPrimary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("all" to "الكل", "murattal" to "المرتل", "mujawwad" to "المجود", "muallim" to "المعلم", "fav" to "المفضلة").forEach { (k, l) ->
                    TvActionPill(label = l, onClick = { filter = k }, active = filter == k, cta = filter == k)
                }
            }
        }

        LazyVerticalGrid(
            columns = GridCells.Fixed(3),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
            contentPadding = PaddingValues(horizontal = 4.dp, vertical = 6.dp),
            modifier = Modifier.fillMaxSize(),
        ) {
            items(filtered, key = { it.id }) { rec ->
                val active = rec.id == selectedId
                TvFocusableCard(
                    onClick = { onSelectReciter(rec) },
                    cornerRadius = 20.dp,
                    borderColor = if (active) palette.gold else palette.borderSubtle,
                ) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 14.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        TvReciterAvatar(rec, size = 56.dp, borderColor = if (active) palette.gold else palette.borderSubtle)
                        Spacer(Modifier.width(14.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                rec.name,
                                fontFamily = fonts.cairo,
                                fontWeight = FontWeight.Bold,
                                fontSize = 15.sp,
                                color = palette.textPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                "${rec.readingTypeLabel} • ${rec.riwaya}",
                                fontFamily = fonts.cairo,
                                fontSize = 12.sp,
                                color = palette.textSecondary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (rec.fallbackServers.isNotEmpty()) {
                                Text(
                                    when (rec.fallbackServers.size) {
                                        1 -> "+مصدر احتياطي"
                                        2 -> "+مصدران احتياطيان"
                                        else -> "+${toArabicDigits(rec.fallbackServers.size)} مصادر احتياطية"
                                    },
                                    fontFamily = fonts.cairo,
                                    fontSize = 11.sp,
                                    color = palette.gold,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

/**
 * Pure serene living-room Fullscreen Ayah Display — echoes the exact Windows PC glass pill:
 * Full-bleed ambient scene + ONE centered translucent frosted glass Ayah card that resizes
 * naturally with the verse length, plus minimal remote-friendly controls at the bottom.
 */
@Composable
fun TvAyahStageScreen(
    hazeState: HazeState,
    surah: Surah?,
    reciter: Reciter?,
    pb: PlaybackUiState,
    prefs: UnsPreferences,
    onTogglePlay: () -> Unit,
    onPrevSurah: () -> Unit,
    onNextSurah: () -> Unit,
    onSeekBy: (Long) -> Unit,
    onExitStage: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val stageFocus = remember { FocusRequester() }
    var stageFocused by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) {
        runCatching { stageFocus.requestFocus() }
    }

    val activeAyNum = if (pb.isRadio) null else (pb.activeSync?.ayahNum ?: 1)
    val ayahText = remember(surah?.n, activeAyNum, pb.isRadio) {
        when {
            pb.isRadio -> "إِذَاعَةُ الْقُرْآنِ الْكَرِيمِ مِنَ الْقَاهِرَةِ"
            surah != null && activeAyNum != null -> {
                val a = surah.ayahs.firstOrNull { it.n == activeAyNum } ?: surah.ayahs.firstOrNull()
                if (a != null) "${QuranRepository.formatAyahText(surah.n, a)}  ﴿${toArabicDigits(a.n)}﴾"
                else surah.name
            }
            else -> "أُنس — القرآن الكريم"
        }
    }

    val verseFontSize = when {
        ayahText.length > 340 -> 26f
        ayahText.length > 220 -> 31f
        ayahText.length > 130 -> 36f
        else -> 42f
    } * prefs.fontScale.coerceIn(0.85f, 1.25f)

    Box(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 48.dp, vertical = 27.dp),
    ) {
        // SINGLE centered floating glass card — zero clutter!
        // Only captures D-pad keys while the card itself holds focus, so bottom transport buttons stay freely navigable.
        GlassSurface(
            hazeState = hazeState,
            cornerRadius = 32.dp,
            tintAlpha = if (palette.isGlassMode) 0.44f else 0.78f,
            borderColor = if (stageFocused) palette.gold.copy(alpha = 0.65f) else Color.White.copy(alpha = 0.28f),
            modifier = Modifier
                .align(Alignment.Center)
                .widthIn(min = 420.dp, max = 820.dp)
                .focusRequester(stageFocus)
                .onFocusChanged { stageFocused = it.isFocused }
                .focusable()
                .onPreviewKeyEvent { ev ->
                    if (!stageFocused || ev.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                    when (ev.key) {
                        Key.DirectionCenter, Key.Enter -> { onTogglePlay(); true }
                        Key.DirectionLeft -> { onSeekBy(-10_000L); true }
                        Key.DirectionRight -> { onSeekBy(10_000L); true }
                        Key.DirectionUp -> { onPrevSurah(); true }
                        else -> false
                    }
                },
        ) {
            Column(
                modifier = Modifier.padding(horizontal = 42.dp, vertical = 30.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(
                    text = if (pb.isRadio) "بث مباشر على الهواء"
                    else "${surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "الفاتحة"}  •  آية ${toArabicDigits(activeAyNum ?: 1)}  —  ${reciter?.name.orEmpty()}",
                    fontFamily = fonts.cairo,
                    fontWeight = FontWeight.SemiBold,
                    fontSize = 14.5.sp,
                    color = palette.gold,
                    textAlign = TextAlign.Center,
                )
                Spacer(Modifier.height(16.dp))
                AnimatedContent(
                    targetState = ayahText,
                    transitionSpec = { fadeIn() togetherWith fadeOut() },
                    label = "tv_ayah",
                ) { text ->
                    Text(
                        text = text,
                        fontFamily = fonts.amiriQuran,
                        fontSize = verseFontSize.sp,
                        lineHeight = (verseFontSize * 1.9f).sp,
                        color = Color.White,
                        textAlign = TextAlign.Center,
                    )
                }
            }
        }

        // Whisper-quiet remote transport bar tucked cleanly at the bottom
        GlassSurface(
            hazeState = hazeState,
            cornerRadius = 50.dp,
            tintAlpha = 0.46f,
            borderColor = Color.White.copy(alpha = 0.18f),
            modifier = Modifier.align(Alignment.BottomCenter),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                TvActionPill(label = "السابقة", onClick = onPrevSurah, icon = Icons.Rounded.SkipNext, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                TvActionPill(label = "-١٠ث", onClick = { onSeekBy(-10_000L) }, icon = Icons.Rounded.Replay10, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                TvActionPill(
                    label = if (pb.isPlaying) "إيقاف" else "تشغيل",
                    onClick = onTogglePlay,
                    cta = true,
                    icon = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                    horizontalPadding = 14.dp,
                    verticalPadding = 7.dp,
                    fontSize = 12.5.sp,
                )
                TvActionPill(label = "+١٠ث", onClick = { onSeekBy(10_000L) }, icon = Icons.Rounded.Forward10, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                TvActionPill(label = "التالية", onClick = onNextSurah, icon = Icons.Rounded.SkipPrevious, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                if (!pb.isRadio && pb.durationMs > 0L) {
                    Text(
                        "${formatDurationAr(pb.positionMs)} / ${formatDurationAr(pb.durationMs)}",
                        fontFamily = fonts.cairo,
                        fontSize = 12.sp,
                        color = palette.textSecondary,
                        modifier = Modifier.padding(horizontal = 6.dp),
                    )
                }
                TvActionPill(label = "عودة", onClick = onExitStage, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
            }
        }
    }
}

@Composable
fun TvSettingsScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    onSelectTheme: (String) -> Unit,
    onSelectBg: (String) -> Unit,
    onFontScaleChange: (Float) -> Unit,
    onSyncOffsetChange: (Int) -> Unit,
    onCycleCity: () -> Unit,
    onCycleRepeat: () -> Unit,
    onCheckUpdates: () -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    val city = remember(prefs.prayerCity) { PrayerCalculator.cityById(prefs.prayerCity) }
    val repeatLabel = when (prefs.repeatMode) {
        "repeat_one" -> "تكرار السورة"
        "stop_end" -> "إيقاف بنهاية السورة"
        else -> "الانتقال للسورة التالية"
    }

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(
            "الإعدادات والمظهر — أُنس TV (${toArabicDigits(BuildConfig.VERSION_NAME)})",
            fontFamily = fonts.cairo,
            fontWeight = FontWeight.Bold,
            fontSize = 19.sp,
            color = palette.textPrimary,
        )

        // Themes Row
        GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("الثيمات الـ ٨", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.gold)
                ALL_UNS_THEMES.chunked(4).forEach { row ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        row.forEach { th ->
                            val active = th.key == prefs.themeKey
                            TvFocusableCard(
                                onClick = { onSelectTheme(th.key) },
                                cornerRadius = 16.dp,
                                borderColor = if (active) palette.gold else palette.borderSubtle,
                                modifier = Modifier.weight(1f),
                            ) {
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Box(Modifier.size(22.dp).clip(CircleShape).background(Brush.linearGradient(listOf(th.swatchA, th.swatchB))))
                                    Spacer(Modifier.width(10.dp))
                                    Text(th.label, fontFamily = fonts.cairo, fontSize = 13.sp, color = palette.textPrimary, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                            }
                        }
                    }
                }
            }
        }

        // Living-room Backgrounds Row
        GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("خلفيات شاشة التلفاز الهادئة", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.gold)
                BUILTIN_BACKGROUNDS.chunked(4).forEach { row ->
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        row.forEach { bg ->
                            val active = bg.id == prefs.backgroundId
                            TvFocusableCard(
                                onClick = { onSelectBg(bg.id) },
                                cornerRadius = 16.dp,
                                borderColor = if (active) palette.gold else palette.borderSubtle,
                                modifier = Modifier.weight(1f).height(88.dp),
                            ) {
                                Box(Modifier.fillMaxSize()) {
                                    AsyncImage(
                                        model = "file:///android_asset/${bg.assetPath}",
                                        contentDescription = bg.label,
                                        contentScale = ContentScale.Crop,
                                        modifier = Modifier.fillMaxSize(),
                                    )
                                    Text(
                                        bg.label,
                                        fontFamily = fonts.cairo,
                                        fontWeight = FontWeight.Bold,
                                        fontSize = 12.sp,
                                        color = Color.White,
                                        textAlign = TextAlign.Center,
                                        modifier = Modifier.align(Alignment.BottomCenter).fillMaxWidth().background(Color.Black.copy(alpha = 0.58f)).padding(vertical = 4.dp),
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }

        // Tuning Controls
        GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier.fillMaxWidth().padding(18.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TvActionPill(label = "حجم الخط -", onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.85f)) })
                Text("${toArabicDigits((prefs.fontScale * 100).toInt())}٪", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                TvActionPill(label = "حجم الخط +", onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.25f)) })
                Spacer(Modifier.width(8.dp))
                TvActionPill(label = "التزامن -١٠٠", onClick = { onSyncOffsetChange((prefs.syncOffsetMs - 100).coerceAtLeast(-1500)) })
                Text("${toArabicDigits(prefs.syncOffsetMs)}ms", fontFamily = fonts.cairo, color = palette.accent)
                TvActionPill(label = "التزامن +١٠٠", onClick = { onSyncOffsetChange((prefs.syncOffsetMs + 100).coerceAtMost(1500)) })
            }
        }

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            TvActionPill(label = "المدينة: ${city.name}", onClick = onCycleCity)
            TvActionPill(label = "التشغيل: $repeatLabel", onClick = onCycleRepeat)
            TvActionPill(label = "التحقق من التحديثات", onClick = onCheckUpdates, cta = true)
        }

        Text(
            "أُنس TV — تطبيق قرآن كريم مجاني ١٠٠٪ وبلا إعلانات، مصمم خصيصًا لشاشات Android TV والريموت. التحديثات والأخبار: github.com/TITNsenpai/uns",
            fontFamily = fonts.cairo,
            fontSize = 12.5.sp,
            color = palette.textSecondary,
        )
    }
}
