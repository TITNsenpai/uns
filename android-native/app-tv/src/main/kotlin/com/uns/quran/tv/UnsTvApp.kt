package com.uns.quran.tv

import android.app.Application
import com.uns.core.data.AppPreferences
import com.uns.core.data.MultiPlatformCatalog
import com.uns.core.data.OfflineStorage
import com.uns.core.data.QuranRepository
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.SyncEngine
import com.uns.core.media.PlaybackController
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

class UnsTvApp : Application() {
    val appScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    lateinit var preferences: AppPreferences
    lateinit var quranRepo: QuranRepository
    lateinit var offlineStorage: OfflineStorage
    lateinit var syncEngine: SyncEngine
    lateinit var playback: PlaybackController

    private val _surahs = MutableStateFlow<List<Surah>>(emptyList())
    val surahs: StateFlow<List<Surah>> = _surahs.asStateFlow()

    private val _reciters = MutableStateFlow<List<Reciter>>(MultiPlatformCatalog.fallbackReciters())
    val reciters: StateFlow<List<Reciter>> = _reciters.asStateFlow()

    override fun onCreate() {
        super.onCreate()
        preferences = AppPreferences(this)
        quranRepo = QuranRepository(this)
        offlineStorage = OfflineStorage(this, appScope)
        syncEngine = SyncEngine()
        playback = PlaybackController(
            context = this,
            scope = appScope,
            syncEngine = syncEngine,
            onTrackEnded = { handleTrackEnded() },
            onPersistPosition = { surahNum, posMs ->
                appScope.launch {
                    preferences.update { p ->
                        if (p.lastSurah == surahNum) p.copy(lastPositionMs = posMs) else p
                    }
                }
            },
        )

        appScope.launch {
            _surahs.value = quranRepo.loadSurahs()
            val prefs = preferences.flow.first()
            playback.setSyncOffsetMs(prefs.syncOffsetMs)
            playback.setSpeed(prefs.speed)
            _reciters.value = MultiPlatformCatalog.loadOrFetchCatalog(this@UnsTvApp)
        }
    }

    fun playLastOrToggle() {
        appScope.launch {
            val pb = playback.state.value
            val prefs = preferences.flow.first()
            val target = _surahs.value.firstOrNull { it.n == prefs.lastSurah } ?: return@launch
            val rec = _reciters.value.firstOrNull { it.id == prefs.lastReciterId } ?: _reciters.value.firstOrNull() ?: return@launch
            if (pb.isRadio || pb.playingSurahNum != target.n || (!pb.isPlaying && pb.durationMs == 0L)) {
                val start = if (pb.playingSurahNum == target.n && !pb.isRadio) pb.positionMs else prefs.lastPositionMs
                playback.playRecitation(rec, target, offlineStorage.localSurahFile(rec.id, target.n), start, true)
            } else {
                playback.togglePlayPause()
            }
        }
    }

    fun stepSurah(delta: Int) {
        appScope.launch {
            val prefs = preferences.flow.first()
            val rec = _reciters.value.firstOrNull { it.id == prefs.lastReciterId } ?: _reciters.value.firstOrNull() ?: return@launch
            val list = if (rec.surahs.isNotEmpty()) rec.surahs else (1..114).toList()
            val curNum = playback.state.value.playingSurahNum ?: prefs.lastSurah
            val idx = list.indexOf(curNum).coerceAtLeast(0)
            val nextNum = list[(idx + delta + list.size) % list.size]
            val nextSurah = _surahs.value.firstOrNull { it.n == nextNum } ?: return@launch
            preferences.update { it.copy(lastSurah = nextNum, lastPositionMs = 0L) }
            playback.playRecitation(rec, nextSurah, offlineStorage.localSurahFile(rec.id, nextNum), 0L, true)
        }
    }

    private fun handleTrackEnded() {
        appScope.launch {
            val prefs = preferences.flow.first()
            val finishedSurahNum = playback.state.value.playingSurahNum ?: prefs.lastSurah
            val curSurah = _surahs.value.firstOrNull { it.n == finishedSurahNum } ?: return@launch
            val finishedRecId = playback.state.value.playingReciterId ?: prefs.lastReciterId
            val curRec = _reciters.value.firstOrNull { it.id == finishedRecId } ?: _reciters.value.firstOrNull() ?: return@launch
            when (prefs.repeatMode) {
                "repeat_one" -> playback.playRecitation(curRec, curSurah, offlineStorage.localSurahFile(curRec.id, curSurah.n), 0L, true)
                "stop_end" -> playback.pause()
                else -> {
                    val idx = curRec.surahs.indexOf(curSurah.n)
                    val nextNum = if (idx >= 0 && idx + 1 < curRec.surahs.size) curRec.surahs[idx + 1] else curRec.surahs.firstOrNull() ?: 1
                    val nextSurah = _surahs.value.firstOrNull { it.n == nextNum } ?: return@launch
                    preferences.update { it.copy(lastSurah = nextNum, lastPositionMs = 0L) }
                    playback.playRecitation(curRec, nextSurah, offlineStorage.localSurahFile(curRec.id, nextNum), 0L, true)
                }
            }
        }
    }
}
