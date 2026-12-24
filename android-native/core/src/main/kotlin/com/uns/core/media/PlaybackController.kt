package com.uns.core.media

import android.content.ComponentName
import android.content.Context
import android.os.Bundle
import androidx.core.content.ContextCompat
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionToken
import com.uns.core.data.ActiveSync
import com.uns.core.data.MultiPlatformCatalog
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.SyncEngine
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import java.io.File

data class PlaybackUiState(
    val isPlaying: Boolean = false,
    val isBuffering: Boolean = false,
    val isRadio: Boolean = false,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val speed: Float = 1.0f,
    val activeSync: ActiveSync? = null,
    val sleepRemainingSecs: Int? = null,
    val abLoopStartMs: Long? = null,
    val abLoopEndMs: Long? = null,
    val errorMessage: String? = null,
)

class PlaybackController(
    private val context: Context,
    private val scope: CoroutineScope,
    private val syncEngine: SyncEngine,
    private val onTrackEnded: () -> Unit,
) {
    private var controller: MediaController? = null
    private var sleepEndAtMs: Long? = null
    private var currentOffsetMs: Int = 75

    private val _state = MutableStateFlow(PlaybackUiState())
    val state: StateFlow<PlaybackUiState> = _state.asStateFlow()

    init {
        val token = SessionToken(context, ComponentName(context, UnsPlaybackService::class.java))
        val future = MediaController.Builder(context, token).buildAsync()
        future.addListener({
            runCatching {
                val ctrl = future.get()
                controller = ctrl
                ctrl.addListener(object : Player.Listener {
                    override fun onIsPlayingChanged(isPlaying: Boolean) {
                        _state.value = _state.value.copy(isPlaying = isPlaying)
                    }

                    override fun onPlaybackStateChanged(playbackState: Int) {
                        val buff = playbackState == Player.STATE_BUFFERING
                        _state.value = _state.value.copy(isBuffering = buff)
                        if (playbackState == Player.STATE_ENDED && !_state.value.isRadio) {
                            onTrackEnded()
                        }
                    }
                })
            }
        }, ContextCompat.getMainExecutor(context))

        scope.launch(Dispatchers.Main) {
            while (isActive) {
                val ctrl = controller
                if (ctrl != null) {
                    val pos = ctrl.currentPosition.coerceAtLeast(0L)
                    val dur = ctrl.duration.takeIf { it > 0L } ?: 0L
                    val cur = _state.value

                    // Enforce A-B loop when active
                    if (!cur.isRadio && cur.abLoopStartMs != null && cur.abLoopEndMs != null && pos >= cur.abLoopEndMs) {
                        ctrl.seekTo(cur.abLoopStartMs)
                    }

                    // Sleep timer countdown
                    var sleepRem: Int? = null
                    sleepEndAtMs?.let { endAt ->
                        val rem = ((endAt - System.currentTimeMillis()) / 1000L).toInt()
                        if (rem <= 0) {
                            sleepEndAtMs = null
                            ctrl.pause()
                        } else {
                            sleepRem = rem
                        }
                    }

                    val sync = if (!cur.isRadio) syncEngine.evaluate(pos, currentOffsetMs) else null
                    _state.value = cur.copy(
                        positionMs = pos,
                        durationMs = dur,
                        isPlaying = ctrl.isPlaying,
                        activeSync = sync,
                        sleepRemainingSecs = sleepRem,
                    )
                }
                delay(250L)
            }
        }
    }

    fun setSyncOffsetMs(offset: Int) {
        currentOffsetMs = offset
    }

    fun playRecitation(
        reciter: Reciter,
        surah: Surah,
        localFile: File?,
        startMs: Long = 0L,
        autoplay: Boolean = true,
    ) {
        val urls = MultiPlatformCatalog.buildSurahUrls(reciter, surah.n, localFile)
        if (urls.isEmpty()) {
            _state.value = _state.value.copy(errorMessage = "لا توجد روابط بث متاحة لهذه السورة")
            return
        }
        val args = Bundle().apply {
            putStringArrayList(UnsPlaybackService.ARG_URLS, ArrayList(urls))
            putString(UnsPlaybackService.ARG_TITLE, surah.name)
            putString(UnsPlaybackService.ARG_ARTIST, "${reciter.name} — ${reciter.riwaya}")
            putLong(UnsPlaybackService.ARG_START_MS, startMs)
            putBoolean(UnsPlaybackService.ARG_AUTOPLAY, autoplay)
            putBoolean(UnsPlaybackService.ARG_IS_RADIO, false)
        }
        _state.value = _state.value.copy(isRadio = false, errorMessage = null, abLoopStartMs = null, abLoopEndMs = null)
        controller?.sendCustomCommand(SessionCommand(UnsPlaybackService.CMD_LOAD_MIRRORS, Bundle.EMPTY), args)

        scope.launch(Dispatchers.IO) {
            syncEngine.clear()
            val tid = reciter.timingId
            val loaded = if (tid != null) syncEngine.fetchMp3QuranTimings(tid, surah.n) else false
            if (!loaded) {
                val estDur = (_state.value.durationMs).takeIf { it > 10_000L } ?: (surah.ayahs.size * 7000L)
                syncEngine.buildEstimated(surah, estDur)
            }
        }
    }

    fun toggleCairoRadio() {
        if (_state.value.isRadio && _state.value.isPlaying) {
            pause()
            _state.value = _state.value.copy(isRadio = false)
            return
        }
        val args = Bundle().apply {
            putStringArrayList(UnsPlaybackService.ARG_URLS, UnsPlaybackService.CAIRO_RADIO_URLS)
            putString(UnsPlaybackService.ARG_TITLE, "إذاعة القرآن الكريم من القاهرة")
            putString(UnsPlaybackService.ARG_ARTIST, "بث مباشر على الهواء")
            putLong(UnsPlaybackService.ARG_START_MS, 0L)
            putBoolean(UnsPlaybackService.ARG_AUTOPLAY, true)
            putBoolean(UnsPlaybackService.ARG_IS_RADIO, true)
        }
        _state.value = _state.value.copy(isRadio = true, errorMessage = null)
        controller?.sendCustomCommand(SessionCommand(UnsPlaybackService.CMD_LOAD_MIRRORS, Bundle.EMPTY), args)
    }

    fun togglePlayPause() {
        val ctrl = controller ?: return
        if (ctrl.isPlaying) ctrl.pause() else ctrl.play()
    }

    fun pause() {
        controller?.pause()
    }

    fun seekTo(ms: Long) {
        controller?.seekTo(ms.coerceAtLeast(0L))
    }

    fun seekBy(deltaMs: Long) {
        val ctrl = controller ?: return
        val next = (ctrl.currentPosition + deltaMs).coerceAtLeast(0L)
        ctrl.seekTo(next)
    }

    fun setSpeed(speed: Float) {
        val clamped = speed.coerceIn(0.5f, 2.0f)
        controller?.setPlaybackSpeed(clamped)
        _state.value = _state.value.copy(speed = clamped)
    }

    fun setSleepMinutes(minutes: Int?) {
        sleepEndAtMs = minutes?.takeIf { it > 0 }?.let { System.currentTimeMillis() + it * 60_000L }
        _state.value = _state.value.copy(sleepRemainingSecs = minutes?.times(60))
    }

    fun cycleAbLoop() {
        val cur = _state.value
        val pos = cur.positionMs
        _state.value = when {
            cur.abLoopStartMs == null -> cur.copy(abLoopStartMs = pos, abLoopEndMs = null)
            cur.abLoopEndMs == null && pos > cur.abLoopStartMs + 1000L -> cur.copy(abLoopEndMs = pos)
            else -> cur.copy(abLoopStartMs = null, abLoopEndMs = null)
        }
    }

    fun release() {
        controller?.release()
        controller = null
    }
}
