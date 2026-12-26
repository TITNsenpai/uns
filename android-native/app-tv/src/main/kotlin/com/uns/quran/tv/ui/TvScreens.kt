package com.uns.quran.tv.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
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
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.Forward10
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
import androidx.compose.material.icons.rounded.Replay10
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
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
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.tv.material3.Icon
import androidx.tv.material3.Text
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
import com.uns.core.theme.GlassTier
import com.uns.core.theme.LocalUnsFonts
import com.uns.core.theme.LocalUnsPalette
import com.uns.core.updater.ReleaseUpdate
import com.uns.quran.tv.BuildConfig
import dev.chrisbanes.haze.HazeState
import kotlinx.coroutines.delay
import kotlin.math.roundToInt

@Composable
fun TvHomeScreen(
    hazeState: HazeState,
    prefs: UnsPreferences,
    currentSurah: Surah?,
    currentReciter: Reciter?,
    reciters: List<Reciter>,
    pb: PlaybackUiState,
    update: ReleaseUpdate?,
    shouldRequestInitialFocus: Boolean,
    onInitialFocusHandled: () -> Unit,
    onPlayCurrent: () -> Unit,
    onOpenAyahStage: () -> Unit,
    onToggleRadio: () -> Unit,
    onSelectReciter: (Reciter) -> Unit,
    onOpenAllReciters: () -> Unit,
    onQuickPlaySurah: (Int) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var nowTick by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(60_000L)
            nowTick = System.currentTimeMillis()
        }
    }
    val prayer = remember(prefs.prayerCity, nowTick) { PrayerCalculator.computeNow(prefs.prayerCity) }
    val nextPrayer = prayer.items[prayer.nextIndex]
    val featured = remember(reciters) { reciters.distinctBy { it.name }.take(12) }
    val playFocus = remember { FocusRequester() }

    LaunchedEffect(shouldRequestInitialFocus) {
        if (shouldRequestInitialFocus) {
            withFrameNanos { }
            runCatching { playFocus.requestFocus() }
            onInitialFocusHandled()
        }
    }

    Column(
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
        verticalArrangement = Arrangement.spacedBy(12.dp),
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
                    fontSize = 12.sp,
                    color = palette.gold,
                    modifier = Modifier.padding(horizontal = 18.dp, vertical = 6.dp),
                )
            }
        }

        // Hero Row: Active Surah Stage + Next Prayer Sanctuary (sized cleanly above 720p fold!)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 26.dp,
                tintAlpha = if (palette.isGlassMode) 0.18f else 0.85f,
                modifier = Modifier.weight(1.75f),
            ) {
                Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 16.dp)) {
                    Text(
                        text = currentSurah?.name ?: "سُورَةُ الْفَاتِحَةِ",
                        fontFamily = fonts.amiriQuran,
                        fontSize = 36.sp,
                        lineHeight = 58.sp,
                        color = palette.textPrimary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        text = "${currentReciter?.name.orEmpty()}  •  ${currentReciter?.riwaya.orEmpty()}",
                        fontFamily = fonts.cairo,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 14.sp,
                        color = palette.gold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.height(12.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        TvActionPill(
                            label = if (pb.isPlaying && !pb.isRadio) "إيقاف مؤقت" else "استمع الآن",
                            onClick = onPlayCurrent,
                            cta = true,
                            icon = if (pb.isPlaying && !pb.isRadio) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                            horizontalPadding = 14.dp,
                            verticalPadding = 7.dp,
                            fontSize = 12.5.sp,
                            modifier = Modifier.focusRequester(playFocus),
                        )
                        TvActionPill(
                            label = "شاشة الآيات",
                            onClick = onOpenAyahStage,
                            active = true,
                            icon = Icons.Rounded.AutoAwesome,
                            horizontalPadding = 14.dp,
                            verticalPadding = 7.dp,
                            fontSize = 12.5.sp,
                        )
                        TvActionPill(
                            label = if (pb.isRadio) "إيقاف الإذاعة" else "إذاعة القاهرة",
                            onClick = onToggleRadio,
                            active = pb.isRadio,
                            icon = Icons.Rounded.Radio,
                            horizontalPadding = 14.dp,
                            verticalPadding = 7.dp,
                            fontSize = 12.5.sp,
                        )
                    }
                }
            }

            // Next Prayer + Quick Surahs Card
            GlassSurface(
                hazeState = hazeState,
                cornerRadius = 26.dp,
                tintAlpha = if (palette.isGlassMode) 0.20f else 0.86f,
                modifier = Modifier.weight(0.95f),
            ) {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text("الصلاة التالية • ${prayer.city.name}", fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textSecondary, maxLines = 1)
                    Text("${nextPrayer.label}  —  ${nextPrayer.formatted}", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 19.sp, color = palette.gold, maxLines = 1)
                    Text("بعد ${PrayerCalculator.formatCountdownAr(prayer.remainingMins)}", fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.accent, maxLines = 1)
                    Spacer(Modifier.height(2.dp))
                    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        listOf(18 to "الكهف", 36 to "يس", 67 to "الملك").forEach { (num, lbl) ->
                            TvActionPill(
                                label = lbl,
                                onClick = { onQuickPlaySurah(num) },
                                active = prefs.lastSurah == num,
                                horizontalPadding = 10.dp,
                                verticalPadding = 5.dp,
                                fontSize = 11.5.sp,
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
                fontSize = 15.5.sp,
                color = palette.textPrimary,
            )
            TvActionPill(
                label = "كل القراء (${toArabicDigits(reciters.size)})",
                onClick = onOpenAllReciters,
                horizontalPadding = 14.dp,
                verticalPadding = 6.dp,
                fontSize = 12.sp,
            )
        }

        LazyRow(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
        ) {
            items(featured, key = { it.id }) { rec ->
                val isCur = rec.id == currentReciter?.id
                TvFocusableCard(
                    onClick = { onSelectReciter(rec) },
                    cornerRadius = 20.dp,
                    borderColor = if (isCur) palette.accent else palette.borderSubtle,
                    focusedBorderColor = palette.gold,
                    modifier = Modifier.width(160.dp),
                ) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp, vertical = 12.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        TvReciterAvatar(rec, size = 54.dp, borderColor = if (isCur) palette.gold else palette.borderSubtle)
                        Spacer(Modifier.height(8.dp))
                        Text(
                            rec.name,
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            color = palette.textPrimary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        val mirrorCount = rec.fallbackServers.size + if (rec.qfServer != null) 1 else 0
                        Text(
                            when (mirrorCount) {
                                0 -> rec.readingTypeLabel
                                1 -> "+مصدر احتياطي"
                                2 -> "+مصدران احتياطيان"
                                else -> "+${toArabicDigits(mirrorCount)} مصادر"
                            },
                            fontFamily = fonts.cairo,
                            fontSize = 10.5.sp,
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
    onToggleFavSurah: (Int) -> Unit,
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

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "سور القرآن الكريم (${toArabicDigits(shown.size)}) — اضغط مطولًا للمفضلة",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 16.sp,
                color = palette.textPrimary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("all" to "الكل (١١٤)", "fav" to "المفضلة", "juz30" to "جزء عم").forEach { (k, l) ->
                    TvActionPill(label = l, onClick = { filter = k }, active = filter == k, cta = filter == k, horizontalPadding = 14.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                }
            }
        }

        if (shown.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text("لا توجد سور في هذا القسم بعد — اضغط مطولًا على أي سورة لإضافتها.", fontFamily = fonts.cairo, fontSize = 14.sp, color = palette.textSecondary)
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Fixed(4),
                horizontalArrangement = Arrangement.spacedBy(14.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                items(shown, key = { it.n }) { s ->
                    val isCur = s.n == prefs.lastSurah
                    val isFav = prefs.favorites.contains(s.n)
                    TvFocusableCard(
                        onClick = { onPlaySurah(s.n) },
                        onLongClick = { onToggleFavSurah(s.n) },
                        cornerRadius = 18.dp,
                        borderColor = if (isCur) palette.gold else palette.borderSubtle,
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    "${toArabicDigits(s.n)}  ${QuranRepository.cleanSurahTitle(s.name)}",
                                    fontFamily = fonts.cairo,
                                    fontWeight = FontWeight.Bold,
                                    fontSize = 14.sp,
                                    color = palette.textPrimary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    "${QuranRepository.revelationLabel(s.revType)} • ${toArabicDigits(s.ayahs.size)} آية",
                                    fontFamily = fonts.cairo,
                                    fontSize = 11.sp,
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
}

@Composable
fun TvRecitersScreen(
    reciters: List<Reciter>,
    selectedId: String,
    favoriteIds: List<String>,
    onSelectReciter: (Reciter) -> Unit,
    onToggleFavReciter: (String) -> Unit,
) {
    val palette = LocalUnsPalette.current
    val fonts = LocalUnsFonts.current
    var filter by remember { mutableStateOf("all") }

    val filtered = remember(reciters, favoriteIds, filter) {
        reciters.filter { r ->
            filter == "all" || (filter == "fav" && favoriteIds.contains(r.id)) || r.readingType == filter
        }
    }

    Column(modifier = Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                "القراء والروايات (${toArabicDigits(filtered.size)})",
                fontFamily = fonts.cairo,
                fontWeight = FontWeight.Bold,
                fontSize = 16.sp,
                color = palette.textPrimary,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                listOf(
                    "all" to "الكل",
                    "murattal" to "المرتل",
                    "mujawwad" to "المجود",
                    "muallim" to "المعلم",
                    "taraweeh" to "التراويح",
                    "special" to "خاصة",
                    "fav" to "المفضلة",
                ).forEach { (k, l) ->
                    TvActionPill(label = l, onClick = { filter = k }, active = filter == k, cta = filter == k, horizontalPadding = 10.dp, verticalPadding = 6.dp, fontSize = 11.5.sp)
                }
            }
        }

        if (filtered.isEmpty()) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text("لا يوجد قراء في هذا القسم — اضغط مطولًا على قارئ لإضافته للمفضلة.", fontFamily = fonts.cairo, fontSize = 14.sp, color = palette.textSecondary)
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Fixed(3),
                horizontalArrangement = Arrangement.spacedBy(14.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 10.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                items(filtered, key = { it.id }) { rec ->
                    val active = rec.id == selectedId
                    val isFav = favoriteIds.contains(rec.id)
                    val styleNote = if (rec.style.isNotBlank() && rec.style != rec.readingTypeLabel) " • ${rec.style}" else ""
                    TvFocusableCard(
                        onClick = { onSelectReciter(rec) },
                        onLongClick = { onToggleFavReciter(rec.id) },
                        cornerRadius = 20.dp,
                        borderColor = if (active) palette.gold else palette.borderSubtle,
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 12.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            TvReciterAvatar(rec, size = 52.dp, borderColor = if (active) palette.gold else palette.borderSubtle)
                            Spacer(Modifier.width(12.dp))
                            Column(modifier = Modifier.weight(1f)) {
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
                                    "${rec.readingTypeLabel}$styleNote • ${rec.riwaya}",
                                    fontFamily = fonts.cairo,
                                    fontSize = 11.sp,
                                    color = palette.textSecondary,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                val mirrorCount = rec.fallbackServers.size + if (rec.qfServer != null) 1 else 0
                                if (mirrorCount > 0) {
                                    Text(
                                        when (mirrorCount) {
                                            1 -> "+مصدر احتياطي"
                                            2 -> "+مصدران احتياطيان"
                                            else -> "+${toArabicDigits(mirrorCount)} مصادر احتياطية"
                                        },
                                        fontFamily = fonts.cairo,
                                        fontSize = 10.5.sp,
                                        color = palette.gold,
                                    )
                                }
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
    isFavSurah: Boolean,
    nextPrayerText: String = "",
    onSelectTab: (TvTab) -> Unit = {},
    onToggleRadio: () -> Unit = {},
    onToggleFavSurah: () -> Unit,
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
    var railVisible by remember { mutableStateOf(true) }
    var interactionTick by remember { mutableLongStateOf(System.currentTimeMillis()) }

    LaunchedEffect(Unit) {
        withFrameNanos { }
        runCatching { stageFocus.requestFocus() }
    }

    // Auto-collapse side rail after 8s idle while playing for serene living-room display
    LaunchedEffect(pb.isPlaying, interactionTick) {
        if (pb.isPlaying && railVisible) {
            delay(8_000L)
            railVisible = false
        }
    }

    val activeAyNum = if (pb.isRadio) null else (pb.activeSync?.ayahNum ?: 1)
    val activeProgress = if (pb.isRadio) null else pb.activeSync?.progress
    val ayahRaw = remember(surah?.n, activeAyNum, pb.isRadio) {
        when {
            pb.isRadio -> "إِذَاعَةُ الْقُرْآنِ الْكَرِيمِ مِنَ الْقَاهِرَةِ"
            surah != null && activeAyNum != null -> {
                val a = surah.ayahs.firstOrNull { it.n == activeAyNum } ?: surah.ayahs.firstOrNull()
                if (a != null) QuranRepository.formatAyahText(surah.n, a) else surah.name
            }
            else -> "أُنس — القرآن الكريم"
        }
    }
    val ayahStyled = remember(ayahRaw, activeAyNum, activeProgress, pb.isRadio) {
        buildAnnotatedString {
            if (pb.isRadio) {
                append(ayahRaw)
            } else {
                val words = ayahRaw.split(" ")
                val activeWordIdx = if (activeProgress != null && words.isNotEmpty()) {
                    (activeProgress.coerceIn(0f, 0.9999f) * words.size).toInt() + 1
                } else null
                words.forEachIndexed { idx, word ->
                    if (activeWordIdx != null && idx + 1 == activeWordIdx) {
                        withStyle(SpanStyle(background = Color(0x5CEBBC5C), color = Color.White)) { append(word) }
                    } else {
                        append(word)
                    }
                    if (idx < words.lastIndex) append(" ")
                }
                if (activeAyNum != null) {
                    withStyle(SpanStyle(color = Color(0xFFF2C76B))) { append("  ﴿${toArabicDigits(activeAyNum)}﴾") }
                }
            }
        }
    }

    val verseFontSize = when {
        ayahRaw.length > 800 -> 17f
        ayahRaw.length > 500 -> 20.5f
        ayahRaw.length > 340 -> 25f
        ayahRaw.length > 220 -> 29f
        ayahRaw.length > 130 -> 33f
        else -> 36f
    } * prefs.fontScale.coerceIn(0.85f, 1.25f)

    // Strict 5% Android TV overscan-safe margins: 48dp x 27dp
    Row(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 48.dp, vertical = 27.dp),
        horizontalArrangement = Arrangement.spacedBy(28.dp),
    ) {
        if (railVisible) {
            TvSideRail(
                hazeState = hazeState,
                selected = TvTab.AYAH_STAGE,
                isRadio = pb.isRadio,
                onSelect = {
                    interactionTick = System.currentTimeMillis()
                    onSelectTab(it)
                },
                onToggleRadio = {
                    interactionTick = System.currentTimeMillis()
                    onToggleRadio()
                },
            )
        }

        Column(
            modifier = Modifier.weight(1f).fillMaxSize(),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.SpaceBetween,
        ) {
            // Top floating meta pills
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                GlassSurface(hazeState = hazeState, tier = GlassTier.FLOATING, cornerRadius = 50.dp) {
                    Row(
                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        TvReciterAvatar(reciter, size = 24.dp, borderColor = Color.White.copy(alpha = 0.42f))
                        Text(
                            if (pb.isRadio) "بث مباشر على الهواء" else "${reciter?.name.orEmpty()} • ${reciter?.riwaya.orEmpty()}",
                            fontFamily = fonts.cairo, fontSize = 12.sp, color = Color.White.copy(alpha = 0.94f),
                        )
                    }
                }
                if (nextPrayerText.isNotBlank()) {
                    GlassSurface(hazeState = hazeState, tier = GlassTier.FLOATING, cornerRadius = 50.dp) {
                        Text(
                            nextPrayerText,
                            fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.gold,
                            modifier = Modifier.padding(horizontal = 14.dp, vertical = 6.dp),
                        )
                    }
                }
            }

            // Center thick HERO_CRYSTAL Ayah Slab
            Box(modifier = Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                GlassSurface(
                    hazeState = hazeState,
                    tier = GlassTier.HERO_CRYSTAL,
                    cornerRadius = 34.dp,
                    modifier = Modifier
                        .widthIn(min = 420.dp, max = 920.dp)
                        .focusRequester(stageFocus)
                        .onFocusChanged { stageFocused = it.isFocused }
                        .focusable()
                        .onPreviewKeyEvent { ev ->
                            if (ev.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                            interactionTick = System.currentTimeMillis()
                            when (ev.key) {
                                Key.DirectionCenter, Key.Enter -> if (stageFocused) { onTogglePlay(); true } else false
                                Key.DirectionLeft -> if (stageFocused && !pb.isRadio) { onSeekBy(-10_000L); true } else false
                                Key.DirectionRight -> {
                                    if (!railVisible) {
                                        railVisible = true
                                        true
                                    } else if (stageFocused && !pb.isRadio) {
                                        onSeekBy(10_000L); true
                                    } else false
                                }
                                Key.Menu -> { railVisible = !railVisible; true }
                                else -> false
                            }
                        },
                ) {
                    Column(
                        modifier = Modifier
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 40.dp, vertical = 28.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Text(
                            text = if (pb.isRadio) "إذاعة القرآن الكريم — القاهرة"
                            else "${surah?.let { QuranRepository.cleanSurahTitle(it.name) } ?: "الفاتحة"} • آية ${toArabicDigits(activeAyNum ?: 1)} — ${reciter?.name.orEmpty()}",
                            fontFamily = fonts.cairo,
                            fontWeight = FontWeight.Medium,
                            fontSize = 14.sp,
                            color = Color.White.copy(alpha = 0.90f),
                            textAlign = TextAlign.Center,
                        )
                        Spacer(Modifier.height(10.dp))
                        AnimatedContent(
                            targetState = ayahStyled,
                            transitionSpec = { fadeIn() togetherWith fadeOut() },
                            label = "tv_ayah",
                        ) { styled ->
                            Text(
                                text = styled,
                                fontFamily = fonts.amiriQuran,
                                fontSize = verseFontSize.sp,
                                lineHeight = (verseFontSize * 1.95f).sp,
                                color = Color.White,
                                textAlign = TextAlign.Center,
                            )
                        }
                    }
                }
            }

            // Bottom floating Tahoe 26 transport bar
            GlassSurface(hazeState = hazeState, tier = GlassTier.FLOATING, cornerRadius = 50.dp) {
                Row(
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    TvActionPill(label = "السابقة", onClick = onPrevSurah, horizontalPadding = 12.dp, verticalPadding = 6.dp, fontSize = 12.sp, focusedScale = 1.03f, focusedGlowElevation = 4.dp)
                    if (!pb.isRadio) {
                        TvActionPill(label = "١٠ث-", onClick = { onSeekBy(-10_000L) }, horizontalPadding = 12.dp, verticalPadding = 6.dp, fontSize = 12.sp, focusedScale = 1.03f, focusedGlowElevation = 4.dp)
                    }
                    TvActionPill(
                        label = if (pb.isBuffering) "تحميل..." else if (pb.isPlaying) "إيقاف مؤقت" else "تشغيل",
                        onClick = onTogglePlay,
                        cta = true,
                        icon = if (pb.isPlaying) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                        horizontalPadding = 16.dp,
                        verticalPadding = 6.dp,
                        fontSize = 12.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 4.dp,
                    )
                    if (pb.isBuffering) {
                        CircularProgressIndicator(color = Color.White, strokeWidth = 2.dp, modifier = Modifier.size(16.dp))
                    }
                    if (!pb.isRadio) {
                        TvActionPill(label = "١٠ث+", onClick = { onSeekBy(10_000L) }, horizontalPadding = 12.dp, verticalPadding = 6.dp, fontSize = 12.sp, focusedScale = 1.03f, focusedGlowElevation = 4.dp)
                    }
                    TvActionPill(label = "التالية", onClick = onNextSurah, horizontalPadding = 12.dp, verticalPadding = 6.dp, fontSize = 12.sp, focusedScale = 1.03f, focusedGlowElevation = 4.dp)
                    if (!pb.isRadio && pb.durationMs > 0L) {
                        Text(
                            "${formatDurationAr(pb.positionMs)} / ${formatDurationAr(pb.durationMs)}",
                            fontFamily = fonts.cairo, fontSize = 12.sp, color = Color.White.copy(alpha = 0.88f),
                            modifier = Modifier.padding(horizontal = 4.dp),
                        )
                    }
                    TvActionPill(
                        label = if (isFavSurah) "مفضلة" else "إعجاب",
                        onClick = onToggleFavSurah,
                        active = isFavSurah,
                        horizontalPadding = 10.dp,
                        verticalPadding = 6.dp,
                        fontSize = 11.5.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 4.dp,
                    )
                    TvActionPill(
                        label = if (railVisible) "إخفاء" else "القائمة",
                        onClick = { railVisible = !railVisible; interactionTick = System.currentTimeMillis() },
                        horizontalPadding = 10.dp,
                        verticalPadding = 6.dp,
                        fontSize = 11.5.sp,
                        focusedScale = 1.03f,
                        focusedGlowElevation = 4.dp,
                    )
                }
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
        modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(bottom = 18.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Text(
            "الإعدادات والمظهر — أُنس TV (${toArabicDigits(BuildConfig.VERSION_NAME)})",
            fontFamily = fonts.cairo,
            fontWeight = FontWeight.Bold,
            fontSize = 18.sp,
            color = palette.textPrimary,
        )

        // Themes Row
        GlassSurface(hazeState = hazeState, cornerRadius = 24.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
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
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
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
                modifier = Modifier.fillMaxWidth().padding(16.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TvActionPill(label = "حجم الخط -", onClick = { onFontScaleChange((prefs.fontScale - 0.1f).coerceAtLeast(0.85f)) }, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                Text("${toArabicDigits((prefs.fontScale * 100f).roundToInt())}٪", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, color = palette.gold)
                TvActionPill(label = "حجم الخط +", onClick = { onFontScaleChange((prefs.fontScale + 0.1f).coerceAtMost(1.25f)) }, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                Spacer(Modifier.width(8.dp))
                TvActionPill(label = "التزامن -١٠٠", onClick = { onSyncOffsetChange((prefs.syncOffsetMs - 100).coerceAtLeast(-1500)) }, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
                Text("\u200E${if (prefs.syncOffsetMs > 0) "+" else ""}${prefs.syncOffsetMs}ms\u200E", fontFamily = fonts.cairo, color = palette.accent)
                TvActionPill(label = "التزامن +١٠٠", onClick = { onSyncOffsetChange((prefs.syncOffsetMs + 100).coerceAtMost(1500)) }, horizontalPadding = 12.dp, verticalPadding = 7.dp, fontSize = 12.5.sp)
            }
        }

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            TvActionPill(label = "المدينة: ${city.name}", onClick = onCycleCity, horizontalPadding = 14.dp, verticalPadding = 8.dp, fontSize = 13.sp)
            TvActionPill(label = "التشغيل: $repeatLabel", onClick = onCycleRepeat, horizontalPadding = 14.dp, verticalPadding = 8.dp, fontSize = 13.sp)
            TvActionPill(label = "التحقق من التحديثات", onClick = onCheckUpdates, cta = true, horizontalPadding = 14.dp, verticalPadding = 8.dp, fontSize = 13.sp)
        }

        // Focusable Help & Support Card (all 5 support links reachable by D-pad)
        TvFocusableCard(onClick = onCheckUpdates, cornerRadius = 24.dp, focusedScale = 1.015f, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("المساعدة ودعم تطوير أُنس (مجاني ١٠٠٪ بلا إعلانات)", fontFamily = fonts.cairo, fontWeight = FontWeight.Bold, fontSize = 15.sp, color = palette.gold)
                Text(
                    "مصمم خصيصًا لشاشات Android TV والريموت. التحديثات والأخبار: github.com/TITNsenpai/uns • اضغط زر العودة في الريموت للخروج من شاشة الآيات بدون إيقاف التلاوة.",
                    fontFamily = fonts.cairo, fontSize = 12.sp, color = palette.textSecondary,
                )
                Spacer(Modifier.height(4.dp))
                listOf(
                    "فودافون كاش (مصر): 01023662469",
                    "InstaPay: https://ipn.eg/S/titn.mw1/instapay/261qia",
                    "USDT (BEP20): 0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
                    "ETH (Ethereum): 0xc06a83bdc96a836441de5bd10a61937e120c2e6e",
                    "BTC (Bitcoin): bc1pmzuefw2z5jx9xmmnu696tmtfr4nu9yvvedsvtasfd78wj35m3r8sg8f3ds",
                ).forEach { line ->
                    Text(line, fontFamily = fonts.cairo, fontSize = 11.5.sp, color = palette.textPrimary)
                }
            }
        }
    }
}
