package com.uns.quran.tv.ui

import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import com.uns.core.data.BUILTIN_BACKGROUNDS
import com.uns.core.data.PrayerCalculator
import com.uns.core.data.UnsPreferences
import com.uns.core.updater.ReleaseUpdate
import com.uns.core.updater.UpdateChecker
import com.uns.quran.tv.BuildConfig
import com.uns.quran.tv.UnsTvApp
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import kotlinx.coroutines.launch

@Composable
fun TvRoot(app: UnsTvApp, prefs: UnsPreferences) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val hazeState = rememberHazeState()

    val surahs by app.surahs.collectAsStateWithLifecycle()
    val reciters by app.reciters.collectAsStateWithLifecycle()
    val pb by app.playback.state.collectAsStateWithLifecycle()

    var tab by remember { mutableStateOf(TvTab.HOME) }
    var availableUpdate by remember { mutableStateOf<ReleaseUpdate?>(null) }
    var hasFocusedHomeOnce by remember { mutableStateOf(false) }

    val currentSurah = surahs.firstOrNull { it.n == prefs.lastSurah } ?: surahs.firstOrNull()
    val currentReciter = reciters.firstOrNull { it.id == prefs.lastReciterId } ?: reciters.firstOrNull()
    val bgAsset = BUILTIN_BACKGROUNDS.firstOrNull { it.id == prefs.backgroundId }?.assetPath ?: BUILTIN_BACKGROUNDS.first().assetPath

    LaunchedEffect(Unit) {
        availableUpdate = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-TV.apk")
    }

    LaunchedEffect(pb.errorMessage) {
        val err = pb.errorMessage
        if (!err.isNullOrBlank()) {
            Toast.makeText(context, err, Toast.LENGTH_LONG).show()
            app.playback.clearError()
        }
    }

    // Pressing BACK on TV exits fullscreen Ayah stage or sub-tabs back to Home without stopping audio.
    BackHandler(enabled = tab != TvTab.HOME) {
        tab = TvTab.HOME
    }

    fun playSurahNum(surahNum: Int, startMs: Long = 0L, jumpToStage: Boolean = false) {
        val s = surahs.firstOrNull { it.n == surahNum } ?: return
        val r = currentReciter ?: return
        if (r.surahs.isNotEmpty() && !r.surahs.contains(surahNum)) {
            Toast.makeText(context, "هذه السورة غير متوفرة لهذا القارئ", Toast.LENGTH_SHORT).show()
            return
        }
        scope.launch { app.preferences.update { it.copy(lastSurah = surahNum) } }
        app.playback.playRecitation(r, s, app.offlineStorage.localSurahFile(r.id, s.n), startMs, true)
        if (jumpToStage) tab = TvTab.AYAH_STAGE
    }

    fun playOrToggleCurrent() {
        val target = currentSurah ?: return
        if (pb.isRadio || pb.playingSurahNum != target.n || (!pb.isPlaying && pb.durationMs == 0L)) {
            val start = if (pb.playingSurahNum == target.n && !pb.isRadio) pb.positionMs else prefs.lastPositionMs
            playSurahNum(target.n, start)
        } else {
            app.playback.togglePlayPause()
        }
    }

    fun stepSurah(delta: Int) {
        val cur = currentSurah ?: return
        val r = currentReciter ?: return
        val list = if (r.surahs.isNotEmpty()) r.surahs else (1..114).toList()
        val idx = list.indexOf(cur.n).coerceAtLeast(0)
        playSurahNum(list[(idx + delta + list.size) % list.size], 0L, jumpToStage = false)
    }

    Box(modifier = Modifier.fillMaxSize()) {
        // Full-bleed edge-to-edge living-room background (never clipped by overscan padding!)
        Box(modifier = Modifier.fillMaxSize().hazeSource(hazeState)) {
            AsyncImage(
                model = "file:///android_asset/$bgAsset",
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
            Box(
                modifier = Modifier.fillMaxSize().background(
                    Brush.verticalGradient(
                        listOf(Color(0x88040811), Color(0x44040811), Color(0xAA040811)),
                    ),
                ),
            )
        }

        if (tab == TvTab.AYAH_STAGE) {
            val prayerInfo = remember(prefs.prayerCity) { PrayerCalculator.computeNow(prefs.prayerCity) }
            val nextPr = prayerInfo.items[prayerInfo.nextIndex]
            TvAyahStageScreen(
                hazeState = hazeState,
                surah = currentSurah,
                reciter = currentReciter,
                pb = pb,
                prefs = prefs,
                isFavSurah = currentSurah?.let { prefs.favorites.contains(it.n) } == true,
                nextPrayerText = "${nextPr.label} بعد ${PrayerCalculator.formatCountdownAr(prayerInfo.remainingMins)}",
                onSelectTab = { tab = it },
                onToggleRadio = { app.playback.toggleCairoRadio() },
                onToggleFavSurah = {
                    currentSurah?.let { s ->
                        scope.launch {
                            app.preferences.update { p ->
                                p.copy(favorites = if (p.favorites.contains(s.n)) p.favorites - s.n else p.favorites + s.n)
                            }
                        }
                    }
                },
                onTogglePlay = { playOrToggleCurrent() },
                onPrevSurah = { stepSurah(-1) },
                onNextSurah = { stepSurah(1) },
                onSeekBy = { if (!pb.isRadio) app.playback.seekBy(it) },
                onExitStage = { tab = TvTab.HOME },
            )
        } else {
            // Strict 5% Android TV overscan-safe margins: 48dp left/right, 27dp top/bottom.
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(horizontal = 48.dp, vertical = 27.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                TvTopBar(
                    hazeState = hazeState,
                    selected = tab,
                    isPlaying = pb.isPlaying,
                    isRadio = pb.isRadio,
                    onSelect = { tab = it },
                    onToggleRadio = { app.playback.toggleCairoRadio() },
                )

                Box(modifier = Modifier.weight(1f)) {
                    when (tab) {
                        TvTab.HOME -> TvHomeScreen(
                            hazeState = hazeState,
                            prefs = prefs,
                            currentSurah = currentSurah,
                            currentReciter = currentReciter,
                            reciters = reciters,
                            pb = pb,
                            update = availableUpdate,
                            shouldRequestInitialFocus = !hasFocusedHomeOnce,
                            onInitialFocusHandled = { hasFocusedHomeOnce = true },
                            onPlayCurrent = { playOrToggleCurrent() },
                            onOpenAyahStage = { tab = TvTab.AYAH_STAGE },
                            onToggleRadio = { app.playback.toggleCairoRadio() },
                            onSelectReciter = { rec ->
                                val tSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                                scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = tSurah) } }
                                surahs.firstOrNull { it.n == tSurah }?.let { s ->
                                    app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true)
                                }
                            },
                            onOpenAllReciters = { tab = TvTab.RECITERS },
                            onQuickPlaySurah = { n -> playSurahNum(n, 0L, jumpToStage = true) },
                        )

                        TvTab.SURAHS -> TvSurahsScreen(
                            surahs = surahs,
                            prefs = prefs,
                            onPlaySurah = { n -> playSurahNum(n, 0L, jumpToStage = true) },
                            onToggleFavSurah = { n ->
                                scope.launch {
                                    app.preferences.update { p ->
                                        p.copy(favorites = if (p.favorites.contains(n)) p.favorites - n else p.favorites + n)
                                    }
                                    Toast.makeText(context, "تم تحديث المفضلة", Toast.LENGTH_SHORT).show()
                                }
                            },
                        )

                        TvTab.RECITERS -> TvRecitersScreen(
                            reciters = reciters,
                            selectedId = prefs.lastReciterId,
                            favoriteIds = prefs.favoriteReciters,
                            onSelectReciter = { rec ->
                                val tSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                                scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = tSurah) } }
                                surahs.firstOrNull { it.n == tSurah }?.let { s ->
                                    app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true)
                                }
                                tab = TvTab.AYAH_STAGE
                            },
                            onToggleFavReciter = { rid ->
                                scope.launch {
                                    app.preferences.update { p ->
                                        p.copy(favoriteReciters = if (p.favoriteReciters.contains(rid)) p.favoriteReciters - rid else p.favoriteReciters + rid)
                                    }
                                    Toast.makeText(context, "تم تحديث قرائك المفضلين", Toast.LENGTH_SHORT).show()
                                }
                            },
                        )

                        TvTab.SETTINGS -> TvSettingsScreen(
                            hazeState = hazeState,
                            prefs = prefs,
                            onSelectTheme = { k -> scope.launch { app.preferences.update { it.copy(themeKey = k) } } },
                            onSelectBg = { id -> scope.launch { app.preferences.update { it.copy(backgroundId = id) } } },
                            onFontScaleChange = { fs -> scope.launch { app.preferences.update { it.copy(fontScale = fs) } } },
                            onSyncOffsetChange = { ms ->
                                app.playback.setSyncOffsetMs(ms)
                                scope.launch { app.preferences.update { it.copy(syncOffsetMs = ms) } }
                            },
                            onCycleCity = {
                                val idx = PrayerCalculator.CITIES.indexOfFirst { it.id == prefs.prayerCity }.coerceAtLeast(0)
                                val next = PrayerCalculator.CITIES[(idx + 1) % PrayerCalculator.CITIES.size]
                                scope.launch { app.preferences.update { it.copy(prayerCity = next.id) } }
                            },
                            onCycleRepeat = {
                                scope.launch {
                                    app.preferences.update { p ->
                                        p.copy(
                                            repeatMode = when (p.repeatMode) {
                                                "auto_next" -> "repeat_one"
                                                "repeat_one" -> "stop_end"
                                                else -> "auto_next"
                                            },
                                        )
                                    }
                                }
                            },
                            onCheckUpdates = {
                                scope.launch {
                                    val upd = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-TV.apk")
                                    availableUpdate = upd
                                    Toast.makeText(
                                        context,
                                        if (upd != null) "تحديث جديد متاح: ${upd.tagName}" else "أنت على أحدث إصدار ✓",
                                        Toast.LENGTH_SHORT,
                                    ).show()
                                }
                            },
                        )

                        TvTab.AYAH_STAGE -> Unit
                    }
                }

                TvMiniNowPlayingBar(
                    hazeState = hazeState,
                    surah = currentSurah,
                    reciter = currentReciter,
                    pb = pb,
                    onTogglePlay = {
                        if (!pb.isPlaying && pb.durationMs == 0L && !pb.isRadio) {
                            currentSurah?.let { playSurahNum(it.n, prefs.lastPositionMs) }
                        } else {
                            app.playback.togglePlayPause()
                        }
                    },
                    onOpenStage = { tab = TvTab.AYAH_STAGE },
                )
            }
        }
    }
}
