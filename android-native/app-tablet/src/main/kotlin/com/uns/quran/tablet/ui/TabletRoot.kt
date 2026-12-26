package com.uns.quran.tablet.ui

import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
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
import com.uns.quran.tablet.BuildConfig
import com.uns.quran.tablet.UnsTabletApp
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import kotlinx.coroutines.launch

@Composable
fun TabletRoot(app: UnsTabletApp, prefs: UnsPreferences) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val hazeState = rememberHazeState()

    val surahs by app.surahs.collectAsStateWithLifecycle()
    val reciters by app.reciters.collectAsStateWithLifecycle()
    val pb by app.playback.state.collectAsStateWithLifecycle()
    val ambLevels by app.ambientMixer.levels.collectAsStateWithLifecycle()

    var tab by remember { mutableStateOf(TabletTab.HOME) }
    var showReciters by remember { mutableStateOf(false) }
    var showAmbient by remember { mutableStateOf(false) }
    var detailTarget by remember { mutableStateOf<Pair<Surah, Ayah>?>(null) }
    var availableUpdate by remember { mutableStateOf<ReleaseUpdate?>(null) }
    val adhkarCounts = remember { mutableStateMapOf<String, Int>() }

    val currentSurah = surahs.firstOrNull { it.n == prefs.lastSurah } ?: surahs.firstOrNull()
    val currentReciter = reciters.firstOrNull { it.id == prefs.lastReciterId } ?: reciters.firstOrNull()
    val bgAsset = BUILTIN_BACKGROUNDS.firstOrNull { it.id == prefs.backgroundId }?.assetPath ?: BUILTIN_BACKGROUNDS.first().assetPath

    LaunchedEffect(Unit) {
        availableUpdate = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-Tablet.apk")
    }

    LaunchedEffect(pb.errorMessage) {
        val err = pb.errorMessage
        if (!err.isNullOrBlank()) {
            Toast.makeText(context, err, Toast.LENGTH_LONG).show()
            app.playback.clearError()
        }
    }

    BackHandler(enabled = tab != TabletTab.HOME) {
        tab = TabletTab.HOME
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
        playSurahNum(list[(idx + delta + list.size) % list.size], 0L)
    }

    Box(Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxSize().hazeSource(hazeState)) {
            AsyncImage("file:///android_asset/$bgAsset", null, contentScale = ContentScale.Crop, modifier = Modifier.fillMaxSize())
            Box(Modifier.fillMaxSize().background(Brush.verticalGradient(listOf(Color(0x66050A12), Color(0x33050A12), Color(0x99050A12)))))
        }

        Row(Modifier.fillMaxSize()) {
            // RTL Start (Right Edge): Persistent Vertical Glass Nav Rail
            TabletNavRail(hazeState = hazeState, selected = tab, onSelect = { tab = it })

            // Wide Content Stage + Non-Overlapping Bottom Player Dock
            Column(Modifier.weight(1f).fillMaxHeight()) {
                Box(Modifier.weight(1f)) {
                    when (tab) {
                        TabletTab.HOME -> TabletHomeScreen(
                            hazeState, prefs, currentSurah, currentReciter, reciters, pb, availableUpdate,
                            onSelectReciter = { rec ->
                                val tSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                                scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = tSurah) } }
                                surahs.firstOrNull { it.n == tSurah }?.let { s -> app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true) }
                            },
                            onOpenReciters = { showReciters = true },
                            onSelectSurah = { playSurahNum(it, 0L) },
                            onPlayCurrent = { playOrToggleCurrent() },
                            onToggleRadio = { app.playback.toggleCairoRadio() },
                            onGoTab = { tab = it },
                            onOpenUpdate = { upd -> openExternalUpdate(upd) },
                        )
                        TabletTab.READER -> TabletSplitReaderScreen(
                            hazeState, surahs, currentSurah, prefs,
                            if (!pb.isRadio && pb.playingSurahNum == currentSurah?.n) pb.activeSync?.ayahNum else null,
                            tafsirRepo = app.tafsirRepo,
                            onSelectSurah = { n -> scope.launch { app.preferences.update { it.copy(lastSurah = n) } } },
                            onToggleFav = { n -> scope.launch { app.preferences.update { p -> p.copy(favorites = if (p.favorites.contains(n)) p.favorites - n else p.favorites + n) } } },
                            onFontScaleChange = { fs -> scope.launch { app.preferences.update { it.copy(fontScale = fs) } } },
                            onSetBookmarkColor = { sNum, aNum, col ->
                                val key = "$sNum:$aNum"
                                scope.launch { app.preferences.update { p -> val m = p.coloredBookmarks.toMutableMap(); if (col == null) m.remove(key) else m[key] = col; p.copy(coloredBookmarks = m) } }
                            },
                            onListenFromHere = { sNum, aNum -> playSurahNum(sNum, 0L, startAyah = aNum) },
                            onAyahTap = { s, a -> detailTarget = s to a },
                        )
                        TabletTab.MUSHAF3D -> TabletMushaf3dSpreadScreen(
                            hazeState, app.quranRepo, surahs.size, prefs,
                            onCycleLightMode = { scope.launch { app.preferences.update { it.copy(mushafLightMode = (it.mushafLightMode + 1) % 3) } } },
                        )
                        TabletTab.KHATMA -> TabletKhatmaView(
                            hazeState, surahs, prefs,
                            onCreatePlan = { d ->
                                val curPlan = prefs.khatma
                                if (curPlan != null && curPlan.days == d && curPlan.doneDays.isNotEmpty()) {
                                    Toast.makeText(context, "خطة ${d} يوم نشطة بالفعل", Toast.LENGTH_SHORT).show()
                                } else {
                                    scope.launch { app.preferences.update { it.copy(khatma = KhatmaPlan(d, todayEpochDay(), emptyList())) } }
                                }
                            },
                            onToggleDay = { idx ->
                                scope.launch {
                                    app.preferences.update { p ->
                                        val plan = p.khatma ?: KhatmaPlan(30, todayEpochDay(), emptyList())
                                        val already = plan.doneDays.contains(idx)
                                        val next = p.copy(khatma = plan.copy(doneDays = if (already) plan.doneDays - idx else plan.doneDays + idx))
                                        if (!already) AdhkarRepository.applyDailyActivity(next, p.dailyWirdGoalAyahs) else next
                                    }
                                }
                            },
                            onStartWird = { sNum -> scope.launch { app.preferences.update { it.copy(lastSurah = sNum) } }; tab = TabletTab.READER },
                        )
                        TabletTab.HIFZ -> TabletHifzView(hazeState, surahs, prefs, app.hifzRecorder) { sNum, aNum -> playSurahNum(sNum, 0L, startAyah = aNum) }
                        TabletTab.ADHKAR -> TabletAdhkarView(
                            hazeState, prefs, adhkarCounts,
                            onCompleteDhikr = { scope.launch { app.preferences.update { AdhkarRepository.applyDailyActivity(it, 1) } } },
                            onCycleWirdGoal = { scope.launch { app.preferences.update { p -> p.copy(dailyWirdGoalAyahs = when (p.dailyWirdGoalAyahs) { 10 -> 20; 20 -> 40; 40 -> 100; else -> 10 }) } } },
                        )
                        TabletTab.PRAYER -> TabletPrayerQiblaView(hazeState, prefs) { cid -> scope.launch { app.preferences.update { it.copy(prayerCity = cid) } } }
                        TabletTab.DOWNLOADS -> TabletDownloadsView(hazeState, surahs, currentReciter, app.offlineStorage)
                        TabletTab.SETTINGS -> TabletSettingsView(
                            hazeState, prefs, availableUpdate,
                            onSelectTheme = { k -> scope.launch { app.preferences.update { it.copy(themeKey = k) } } },
                            onSelectBg = { id -> scope.launch { app.preferences.update { it.copy(backgroundId = id) } } },
                            onFontScale = { fs -> scope.launch { app.preferences.update { it.copy(fontScale = fs) } } },
                            onSyncOffset = { ms -> app.playback.setSyncOffsetMs(ms); scope.launch { app.preferences.update { it.copy(syncOffsetMs = ms) } } },
                            onCheckUpdates = {
                                scope.launch {
                                    val upd = UpdateChecker.checkLatest(BuildConfig.VERSION_NAME, "Uns-Android-Tablet.apk")
                                    availableUpdate = upd
                                    Toast.makeText(context, if (upd != null) "تحديث جديد متاح: ${upd.tagName}" else "أنت على أحدث إصدار ✓", Toast.LENGTH_SHORT).show()
                                }
                            },
                            onOpenUpdate = { upd -> openExternalUpdate(upd) },
                        )
                    }
                }

                TabletPlayerDock(
                    hazeState = hazeState,
                    surah = currentSurah,
                    reciter = currentReciter,
                    pb = pb,
                    repeatMode = prefs.repeatMode,
                    ambientActive = ambLevels.values.any { it > 0.01f },
                    onTogglePlay = { playOrToggleCurrent() },
                    onPrev = { stepSurah(-1) },
                    onNext = { stepSurah(1) },
                    onSeek = { app.playback.seekTo(it) },
                    onSeekBy = { app.playback.seekBy(it) },
                    onCycleRepeat = { scope.launch { app.preferences.update { p -> p.copy(repeatMode = when (p.repeatMode) { "auto_next" -> "repeat_one"; "repeat_one" -> "stop_end"; else -> "auto_next" }) } } },
                    onCycleSpeed = {
                        val next = when { pb.speed < 0.9f -> 1.0f; pb.speed < 1.15f -> 1.25f; pb.speed < 1.4f -> 1.5f; else -> 0.75f }
                        app.playback.setSpeed(next); scope.launch { app.preferences.update { it.copy(speed = next) } }
                    },
                    onCycleAbLoop = {
                        app.playback.cycleAbLoop()
                        val st = app.playback.state.value
                        val msg = when {
                            st.abLoopStartMs != null && st.abLoopEndMs == null -> "تم تحديد بداية التكرار (أ)"
                            st.abLoopStartMs != null && st.abLoopEndMs != null -> "تم تفعيل تكرار المقطع (أ-ب)"
                            else -> "تم إلغاء تكرار المقطع"
                        }
                        Toast.makeText(context, msg, Toast.LENGTH_SHORT).show()
                    },
                    onToggleRadio = { app.playback.toggleCairoRadio() },
                    onOpenAmbient = { showAmbient = true },
                    onOpenSleep = {
                        val nextMins = if (pb.selectedSleepMins == null && pb.sleepRemainingSecs == null) 30 else null
                        app.playback.setSleepMinutes(nextMins)
                        Toast.makeText(context, if (nextMins != null) "مؤقت النوم: ٣٠ دقيقة" else "تم إلغاء مؤقت النوم", Toast.LENGTH_SHORT).show()
                    },
                    onOpenReciters = { showReciters = true },
                )
            }
        }
    }

    if (showAmbient) {
        TabletAmbientSheet(ambLevels, { id, lvl -> app.ambientMixer.setLevel(id, lvl) }, { app.ambientMixer.muteAll() }) { showAmbient = false }
    }

    if (showReciters) {
        TabletRecitersSheet(
            reciters, prefs.lastReciterId, prefs.favoriteReciters,
            onDismiss = { showReciters = false },
            onSelect = { rec ->
                showReciters = false
                val tSurah = if (rec.surahs.contains(prefs.lastSurah)) prefs.lastSurah else rec.surahs.firstOrNull() ?: 1
                scope.launch { app.preferences.update { it.copy(lastReciterId = rec.id, lastSurah = tSurah) } }
                surahs.firstOrNull { it.n == tSurah }?.let { s -> app.playback.playRecitation(rec, s, app.offlineStorage.localSurahFile(rec.id, s.n), 0L, true) }
            },
            onToggleFav = { rid -> scope.launch { app.preferences.update { p -> p.copy(favoriteReciters = if (p.favoriteReciters.contains(rid)) p.favoriteReciters - rid else p.favoriteReciters + rid) } } },
        )
    }

    detailTarget?.let { (s, a) ->
        val key = "${s.n}:${a.n}"
        TabletAyahDetailSheet(
            s, a, prefs.coloredBookmarks[key], app.tafsirRepo,
            onDismiss = { detailTarget = null },
            onSetBookmarkColor = { col ->
                scope.launch { app.preferences.update { p -> val m = p.coloredBookmarks.toMutableMap(); if (col == null) m.remove(key) else m[key] = col; p.copy(coloredBookmarks = m) } }
            },
            onListenFromHere = {
                detailTarget = null
                playSurahNum(s.n, 0L, startAyah = a.n)
            },
        )
    }
}
