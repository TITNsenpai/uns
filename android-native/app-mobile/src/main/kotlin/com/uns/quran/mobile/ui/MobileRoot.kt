package com.uns.quran.mobile.ui

import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import coil3.compose.AsyncImage
import com.uns.core.data.AdhkarRepository
import com.uns.core.data.Ayah
import com.uns.core.data.BUILTIN_BACKGROUNDS
import com.uns.core.data.KhatmaPlan
import com.uns.core.data.Surah
import com.uns.core.data.UnsPreferences
import com.uns.core.data.todayEpochDay
import com.uns.core.updater.ReleaseUpdate
import com.uns.core.updater.UpdateChecker
import com.uns.quran.mobile.BuildConfig
import com.uns.quran.mobile.UnsMobileApp
import com.uns.quran.mobile.ui.components.AyahDetailSheet
import com.uns.quran.mobile.ui.components.FloatingBottomNav
import com.uns.quran.mobile.ui.components.FullPlayerSheet
import com.uns.quran.mobile.ui.components.MiniPlayerBar
import com.uns.quran.mobile.ui.components.MobileTab
import com.uns.quran.mobile.ui.components.ShareCardSheet
import com.uns.quran.mobile.ui.screens.AdhkarScreen
import com.uns.quran.mobile.ui.screens.DownloadsScreen
import com.uns.quran.mobile.ui.screens.HelpSupportScreen
import com.uns.quran.mobile.ui.screens.HifzScreen
import com.uns.quran.mobile.ui.screens.HomeScreen
import com.uns.quran.mobile.ui.screens.KhatmaScreen
import com.uns.quran.mobile.ui.screens.Mushaf3dMobileScreen
import com.uns.quran.mobile.ui.screens.PrayerQiblaScreen
import com.uns.quran.mobile.ui.screens.ReaderScreen
import com.uns.quran.mobile.ui.screens.RecitersSheet
import com.uns.quran.mobile.ui.screens.SettingsScreen
import com.uns.quran.mobile.ui.screens.ToolPage
import com.uns.quran.mobile.ui.screens.ToolsHubScreen
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import kotlinx.coroutines.launch

@Composable
fun MobileRoot(app: UnsMobileApp, prefs: UnsPreferences) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val hazeState = rememberHazeState()

    val surahs by app.surahs.collectAsStateWithLifecycle()
    val reciters by app.reciters.collectAsStateWithLifecycle()
    val pb by app.playback.state.collectAsStateWithLifecycle()
    val ambLevels by app.ambientMixer.levels.collectAsStateWithLifecycle()
    val cacheRev by app.offlineStorage.cachedRevision.collectAsStateWithLifecycle()

    var tab by remember { mutableStateOf(MobileTab.HOME) }
    var toolPage by remember { mutableStateOf(ToolPage.HUB) }
    var showFullPlayer by remember { mutableStateOf(false) }
    var showReciters by remember { mutableStateOf(false) }
    var detailTarget by remember { mutableStateOf<Pair<Surah, Ayah>?>(null) }
    var shareTarget by remember { mutableStateOf<Pair<Surah, Ayah>?>(null) }
    var availableUpdate by remember { mutableStateOf<ReleaseUpdate?>(null) }
    var helpOpenedFromSettings by remember { mutableStateOf(false) }
    val adhkarCounts = remember { mutableStateMapOf<String, Int>() }

    val currentSurah = surahs.firstOrNull { it.n == prefs.lastSurah } ?: surahs.firstOrNull()
    val currentReciter = reciters.firstOrNull { it.id == prefs.lastReciterId } ?: reciters.firstOrNull()
    val bgAsset = BUILTIN_BACKGROUNDS.firstOrNull { it.id == prefs.backgroundId }?.assetPath
        ?: BUILTIN_BACKGROUNDS.first().assetPath
    val usedBytes = remember(cacheRev) { app.offlineStorage.totalUsedBytes() }

    LaunchedEffect(Unit) {
        availableUpdate = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-Mobile.apk")
    }

    LaunchedEffect(pb.errorMessage) {
        val err = pb.errorMessage
        if (!err.isNullOrBlank()) {
            Toast.makeText(context, err, Toast.LENGTH_LONG).show()
            app.playback.clearError()
        }
    }

    BackHandler(enabled = tab != MobileTab.HOME || toolPage != ToolPage.HUB) {
        when {
            tab == MobileTab.TOOLS && toolPage == ToolPage.HELP && helpOpenedFromSettings -> {
                helpOpenedFromSettings = false
                toolPage = ToolPage.HUB
                tab = MobileTab.SETTINGS
            }
            tab == MobileTab.TOOLS && toolPage != ToolPage.HUB -> toolPage = ToolPage.HUB
            else -> {
                toolPage = ToolPage.HUB
                tab = MobileTab.HOME
            }
        }
    }

    fun playSurahNum(surahNum: Int, startMs: Long = 0L, startAyah: Int? = null) {
        val s = surahs.firstOrNull { it.n == surahNum } ?: return
        val r = currentReciter ?: return
        if (r.surahs.isNotEmpty() && !r.surahs.contains(surahNum)) {
            Toast.makeText(context, "هذه السورة غير متوفرة لهذا القارئ", Toast.LENGTH_SHORT).show()
            return
        }
        scope.launch { app.preferences.update { it.copy(lastSurah = surahNum) } }
        app.playback.playRecitation(r, s, app.offlineStorage.localSurahFile(r.id, s.n), startMs, true, startAyah)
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

    fun openExternalUpdate(upd: ReleaseUpdate) {
        runCatching {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(upd.downloadUrl)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }.onFailure {
            Toast.makeText(context, "تعذر فتح رابط التحديث", Toast.LENGTH_SHORT).show()
        }
    }

    fun stepSurah(delta: Int) {
        val cur = currentSurah ?: return
        val r = currentReciter ?: return
        val list = if (r.surahs.isNotEmpty()) r.surahs else (1..114).toList()
        val idx = list.indexOf(cur.n).coerceAtLeast(0)
        val next = list[(idx + delta + list.size) % list.size]
        playSurahNum(next, 0L)
    }

    Box(modifier = Modifier.fillMaxSize()) {
        // Full-bleed Backdrop marked as Haze Source for real Liquid Glass refraction/blur!
        Box(modifier = Modifier.fillMaxSize().hazeSource(hazeState)) {
            AsyncImage(
                model = "file:///android_asset/$bgAsset",
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize(),
            )
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(
                        Brush.verticalGradient(
                            colors = listOf(
                                Color(0xFF050A12).copy(alpha = 0.42f),
                                Color(0xFF050A12).copy(alpha = 0.25f),
                                Color(0xFF050A12).copy(alpha = 0.65f),
                            ),
                        ),
                    ),
            )
        }

        // Active screen
        when (tab) {
            MobileTab.HOME -> HomeScreen(
                hazeState = hazeState,
                prefs = prefs,
                currentSurah = currentSurah,
                currentReciter = currentReciter,
                reciters = reciters,
                pb = pb,
                update = availableUpdate,
                onSelectReciter = { rec ->
                    val targetSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                    scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = targetSurah) } }
                    surahs.firstOrNull { it.n == targetSurah }?.let { s ->
                        app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true)
                    }
                },
                onOpenReciters = { showReciters = true },
                onSelectSurah = { n -> playSurahNum(n, 0L) },
                onPlayCurrent = { playOrToggleCurrent() },
                onToggleRadio = { app.playback.toggleCairoRadio() },
                onOpenPrayer = { toolPage = ToolPage.PRAYER; tab = MobileTab.TOOLS },
                onOpenAdhkar = { toolPage = ToolPage.ADHKAR; tab = MobileTab.TOOLS },
                onOpenSettings = { tab = MobileTab.SETTINGS },
                onOpenUpdate = { upd -> openExternalUpdate(upd) },
            )
            MobileTab.READER -> ReaderScreen(
                hazeState = hazeState,
                surahs = surahs,
                surah = currentSurah,
                prefs = prefs,
                activeAyah = if (!pb.isRadio && pb.playingSurahNum == currentSurah?.n) pb.activeSync?.ayahNum else null,
                onSelectSurah = { n -> scope.launch { app.preferences.update { it.copy(lastSurah = n) } } },
                onToggleFavSurah = { n ->
                    scope.launch {
                        app.preferences.update { p ->
                            val next = if (p.favorites.contains(n)) p.favorites - n else p.favorites + n
                            p.copy(favorites = next)
                        }
                    }
                },
                onFontScaleChange = { fs -> scope.launch { app.preferences.update { it.copy(fontScale = fs) } } },
                onAyahTap = { s, a -> detailTarget = s to a },
            )
            MobileTab.MUSHAF3D -> Mushaf3dMobileScreen(
                hazeState = hazeState,
                quranRepo = app.quranRepo,
                surahCount = surahs.size,
                prefs = prefs,
                onCycleLightMode = {
                    scope.launch { app.preferences.update { it.copy(mushafLightMode = (it.mushafLightMode + 1) % 3) } }
                },
            )
            MobileTab.TOOLS -> when (toolPage) {
                ToolPage.HUB -> ToolsHubScreen(hazeState, prefs, usedBytes) { toolPage = it }
                ToolPage.KHATMA -> KhatmaScreen(
                    hazeState = hazeState,
                    surahs = surahs,
                    prefs = prefs,
                    onBack = { toolPage = ToolPage.HUB },
                    onCreatePlan = { d ->
                        val curPlan = prefs.khatma
                        if (curPlan != null && curPlan.days == d && curPlan.doneDays.isNotEmpty()) {
                            Toast.makeText(context, "خطة ${d} يوم نشطة بالفعل", Toast.LENGTH_SHORT).show()
                        } else {
                            scope.launch { app.preferences.update { it.copy(khatma = KhatmaPlan(d, todayEpochDay(), emptyList())) } }
                        }
                    },
                    onToggleDayDone = { dayIdx ->
                        scope.launch {
                            app.preferences.update { p ->
                                val plan = p.khatma ?: KhatmaPlan(30, todayEpochDay(), emptyList())
                                val already = plan.doneDays.contains(dayIdx)
                                val nextDays = if (already) plan.doneDays - dayIdx else plan.doneDays + dayIdx
                                val updated = p.copy(khatma = plan.copy(doneDays = nextDays))
                                if (!already) AdhkarRepository.applyDailyActivity(updated, p.dailyWirdGoalAyahs) else updated
                            }
                        }
                    },
                    onStartWird = { sNum ->
                        scope.launch { app.preferences.update { it.copy(lastSurah = sNum) } }
                        tab = MobileTab.READER
                    },
                )
                ToolPage.HIFZ -> HifzScreen(
                    hazeState = hazeState,
                    surahs = surahs,
                    prefs = prefs,
                    recorder = app.hifzRecorder,
                    onBack = { toolPage = ToolPage.HUB },
                    onPlaySurahAyah = { sNum, aNum -> playSurahNum(sNum, 0L, startAyah = aNum) },
                )
                ToolPage.ADHKAR -> AdhkarScreen(
                    hazeState = hazeState,
                    prefs = prefs,
                    counts = adhkarCounts,
                    onBack = { toolPage = ToolPage.HUB },
                    onCompleteDhikr = { scope.launch { app.preferences.update { AdhkarRepository.applyDailyActivity(it, 1) } } },
                    onCycleWirdGoal = {
                        scope.launch {
                            app.preferences.update { p ->
                                val next = when (p.dailyWirdGoalAyahs) { 10 -> 20; 20 -> 40; 40 -> 100; else -> 10 }
                                p.copy(dailyWirdGoalAyahs = next)
                            }
                        }
                    },
                )
                ToolPage.PRAYER -> PrayerQiblaScreen(
                    hazeState = hazeState,
                    prefs = prefs,
                    onBack = { toolPage = ToolPage.HUB },
                    onCityChange = { cid -> scope.launch { app.preferences.update { it.copy(prayerCity = cid) } } },
                )
                ToolPage.DOWNLOADS -> DownloadsScreen(
                    hazeState = hazeState,
                    surahs = surahs,
                    reciter = currentReciter,
                    storage = app.offlineStorage,
                    onBack = { toolPage = ToolPage.HUB },
                )
                ToolPage.HELP -> HelpSupportScreen(
                    hazeState = hazeState,
                    onBack = {
                        if (helpOpenedFromSettings) {
                            helpOpenedFromSettings = false
                            toolPage = ToolPage.HUB
                            tab = MobileTab.SETTINGS
                        } else {
                            toolPage = ToolPage.HUB
                        }
                    },
                )
            }
            MobileTab.SETTINGS -> SettingsScreen(
                hazeState = hazeState,
                prefs = prefs,
                update = availableUpdate,
                onSelectTheme = { k -> scope.launch { app.preferences.update { it.copy(themeKey = k) } } },
                onSelectBackground = { id -> scope.launch { app.preferences.update { it.copy(backgroundId = id) } } },
                onFontScaleChange = { fs -> scope.launch { app.preferences.update { it.copy(fontScale = fs) } } },
                onSyncOffsetChange = { ms ->
                    app.playback.setSyncOffsetMs(ms)
                    scope.launch { app.preferences.update { it.copy(syncOffsetMs = ms) } }
                },
                onCheckUpdates = {
                    scope.launch {
                        val upd = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-Mobile.apk")
                        availableUpdate = upd
                        Toast.makeText(context, if (upd != null) "تحديث جديد متاح: ${upd.tagName}" else "أنت على أحدث إصدار ✓", Toast.LENGTH_SHORT).show()
                    }
                },
                onOpenUpdate = { upd -> openExternalUpdate(upd) },
                onOpenHelp = {
                    helpOpenedFromSettings = true
                    toolPage = ToolPage.HELP
                    tab = MobileTab.TOOLS
                },
            )
        }

        // Persistent Floating Mini-Player + Bottom Liquid Glass Nav Bar
        Column(modifier = Modifier.align(Alignment.BottomCenter)) {
            MiniPlayerBar(
                hazeState = hazeState,
                surah = currentSurah,
                reciter = currentReciter,
                pb = pb,
                onOpenFull = { showFullPlayer = true },
                onTogglePlay = { playOrToggleCurrent() },
                onNext = { stepSurah(1) },
            )
            Spacer(Modifier.height(8.dp))
            FloatingBottomNav(
                hazeState = hazeState,
                selected = tab,
                onSelect = { tab = it },
            )
        }
    }

    if (showFullPlayer) {
        FullPlayerSheet(
            bgAsset = bgAsset,
            surah = currentSurah,
            reciter = currentReciter,
            pb = pb,
            repeatMode = prefs.repeatMode,
            ambientLevels = ambLevels,
            onDismiss = { showFullPlayer = false },
            onTogglePlay = { playOrToggleCurrent() },
            onPrev = { stepSurah(-1) },
            onNext = { stepSurah(1) },
            onSeek = { app.playback.seekTo(it) },
            onSeekBy = { app.playback.seekBy(it) },
            onCycleRepeat = {
                scope.launch {
                    app.preferences.update { p ->
                        val next = when (p.repeatMode) { "auto_next" -> "repeat_one"; "repeat_one" -> "stop_end"; else -> "auto_next" }
                        p.copy(repeatMode = next)
                    }
                }
            },
            onCycleSpeed = {
                val next = when {
                    pb.speed < 0.9f -> 1.0f
                    pb.speed < 1.15f -> 1.25f
                    pb.speed < 1.4f -> 1.5f
                    else -> 0.75f
                }
                app.playback.setSpeed(next)
                scope.launch { app.preferences.update { it.copy(speed = next) } }
            },
            onCycleAbLoop = { app.playback.cycleAbLoop() },
            onToggleRadio = { app.playback.toggleCairoRadio() },
            onSetSleep = { app.playback.setSleepMinutes(it) },
            onSetAmbient = { id, lvl -> app.ambientMixer.setLevel(id, lvl) },
            onMuteAmbient = { app.ambientMixer.muteAll() },
            onOpenReciters = { showFullPlayer = false; showReciters = true },
        )
    }

    if (showReciters) {
        RecitersSheet(
            reciters = reciters,
            selectedId = prefs.lastReciterId,
            favoriteIds = prefs.favoriteReciters,
            onDismiss = { showReciters = false },
            onSelect = { rec ->
                showReciters = false
                val targetSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = targetSurah) } }
                surahs.firstOrNull { it.n == targetSurah }?.let { s ->
                    app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true)
                }
            },
            onToggleFav = { rid ->
                scope.launch {
                    app.preferences.update { p ->
                        val next = if (p.favoriteReciters.contains(rid)) p.favoriteReciters - rid else p.favoriteReciters + rid
                        p.copy(favoriteReciters = next)
                    }
                }
            },
        )
    }

    detailTarget?.let { (s, a) ->
        val key = "${s.n}:${a.n}"
        AyahDetailSheet(
            surah = s,
            ayah = a,
            currentBookmarkColor = prefs.coloredBookmarks[key],
            tafsirRepo = app.tafsirRepo,
            onDismiss = { detailTarget = null },
            onSetBookmarkColor = { col ->
                scope.launch {
                    app.preferences.update { p ->
                        val map = p.coloredBookmarks.toMutableMap()
                        if (col == null) map.remove(key) else map[key] = col
                        p.copy(coloredBookmarks = map)
                    }
                }
            },
            onListenFromHere = {
                detailTarget = null
                playSurahNum(s.n, 0L, startAyah = a.n)
            },
            onOpenShareCard = {
                detailTarget = null
                shareTarget = s to a
            },
        )
    }

    shareTarget?.let { (s, a) ->
        ShareCardSheet(surah = s, ayah = a, onDismiss = { shareTarget = null })
    }
}
