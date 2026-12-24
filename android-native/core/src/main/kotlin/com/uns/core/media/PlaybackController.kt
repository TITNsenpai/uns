package com.uns.core.media

import android.content.ComponentName
import android.content.Context
import android.os.Bundle
import androidx.core.content.ContextCompat
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionToken
import com.google.common.util.concurrent.ListenableFuture
import com.uns.core.data.ActiveSync
import com.uns.core.data.MultiPlatformCatalog
import com.uns.core.data.Reciter
import com.uns.core.data.Surah
import com.uns.core.data.SyncEngine
import com.uns.core.data.SyncKind
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

data class PlaybackUiState(
    val isPlaying: Boolean = false,
    val isBuffering: Boolean = false,
    val isRadio: Boolean = false,
    val playingSurahNum: Int? = null,
    val playingReciterId: String? = null,
    val positionMs: Long = 0L,
    val durationMs: Long = 0L,
    val speed: Float = 1.0f,
    val activeSync: ActiveSync? = null,
    val sleepRemainingSecs: Int? = null,
    val selectedSleepMins: Int? = null,
    val abLoopStartMs: Long? = null,
    val abLoopEndMs: Long? = null,
    val errorMessage: String? = null,
)

class PlaybackController(
    private val context: Context,
    private val scope: CoroutineScope,
    private val syncEngine: SyncEngine,
    private val onTrackEnded: () -> Unit,
    private val onSleepExpired: () -> Unit = {},
    private val onPersistPosition: (Int, Long) -> Unit = { _, _ -> },
) {
    private var controllerFuture: ListenableFuture<MediaController>? = null
    private var controller: MediaController? = null
    private var pendingCommand: Pair<SessionCommand, Bundle>? = null
    private var syncJob: Job? = null
    private var errorJob: Job? = null
    private var activeSurah: Surah? = null
    private var lastRebuiltEstimatedDurMs: Long = 0L
    private var lastPersistedAtMs: Long = 0L
    private var sleepEndAtMs: Long? = null
    private var currentOffsetMs: Int = 75

    private val _state = MutableStateFlow(PlaybackUiState())
    val state: StateFlow<PlaybackUiState> = _state.asStateFlow()

    init {
        val token = SessionToken(context, ComponentName(context, UnsPlaybackService::class.java))
        val future = MediaController.Builder(context, token).buildAsync()
        controllerFuture = future
        future.addListener({
            runCatching {
                val ctrl = future.get()
                controller = ctrl
                ctrl.setPlaybackSpeed(_state.value.speed)
                pendingCommand?.let { (cmd, args) ->
                    pendingCommand = null
                    ctrl.sendCustomCommand(cmd, args)
                }
                ctrl.addListener(object : Player.Listener {
                    override fun onIsPlayingChanged(isPlaying: Boolean) {
                        val cur = _state.value
                        if (isPlaying) {
                            errorJob?.cancel()
                            _state.value = cur.copy(isPlaying = true, errorMessage = null)
                        } else {
                            _state.value = cur.copy(isPlaying = false)
                        }
                        if (!isPlaying && !cur.isRadio) {
                            cur.playingSurahNum?.let { s ->
                                onPersistPosition(s, ctrl.currentPosition.coerceAtLeast(0L))
                            }
                        }
                    }

                    override fun onPlaybackStateChanged(playbackState: Int) {
                        val buff = playbackState == Player.STATE_BUFFERING
                        val cur = _state.value
                        if (playbackState == Player.STATE_BUFFERING || playbackState == Player.STATE_READY) {
                            errorJob?.cancel()
                        }
                        _state.value = cur.copy(isBuffering = buff)
                        if (playbackState == Player.STATE_IDLE && cur.isRadio && !ctrl.playWhenReady) {
                            errorJob?.cancel()
                            _state.value = cur.copy(
                                isPlaying = false,
                                isBuffering = false,
                                isRadio = false,
                                errorMessage = "تعذر الاتصال ببث إذاعة القرآن الكريم — تأكد من اتصال الإنترنت",
                            )
                        } else if (playbackState == Player.STATE_ENDED && !cur.isRadio) {
                            val a = cur.abLoopStartMs
                            val b = cur.abLoopEndMs
                            if (a != null && b != null && b > a + 500L) {
                                ctrl.seekTo(a)
                                ctrl.play()
                            } else {
                                onTrackEnded()
                            }
                        }
                    }

                    override fun onPlayerError(error: PlaybackException) {
                        errorJob?.cancel()
                        errorJob = scope.launch(Dispatchers.Main) {
                            delay(1200L)
                            val activeCtrl = controller
                            if (activeCtrl != null && (
                                    activeCtrl.isPlaying ||
                                        activeCtrl.playbackState == Player.STATE_BUFFERING ||
                                        activeCtrl.playbackState == Player.STATE_READY
                                )
                            ) {
                                return@launch
                            }
                            val cur = _state.value
                            val wasRadio = cur.isRadio
                            _state.value = cur.copy(
                                isPlaying = false,
                                isBuffering = false,
                                isRadio = false,
                                errorMessage = if (wasRadio) {
                                    "تعذر الاتصال ببث إذاعة القرآن الكريم — تأكد من اتصال الإنترنت"
                                } else {
                                    "تعذر تشغيل التلاوة من المصدر الحالي — جرّب قارئًا آخر أو تحقق من الإنترنت"
                                },
                            )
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

                    // Rebuild estimated timings once real media duration becomes available for active surah
                    val sRef = activeSurah
                    if (!cur.isRadio && sRef != null && cur.playingSurahNum == sRef.n &&
                        dur > 1000L && syncEngine.kind == SyncKind.ESTIMATED &&
                        kotlin.math.abs(dur - lastRebuiltEstimatedDurMs) > 1500L
                    ) {
                        lastRebuiltEstimatedDurMs = dur
                        syncEngine.buildEstimated(sRef, dur)
                    }

                    // Enforce A-B loop only while actively playing
                    if (!cur.isRadio && ctrl.isPlaying && cur.abLoopStartMs != null && cur.abLoopEndMs != null && pos >= cur.abLoopEndMs) {
                        ctrl.seekTo(cur.abLoopStartMs)
                    }

                    // Persist listening position periodically while playing
                    val nowMs = System.currentTimeMillis()
                    if (!cur.isRadio && ctrl.isPlaying && cur.playingSurahNum != null && nowMs - lastPersistedAtMs >= 5000L) {
                        lastPersistedAtMs = nowMs
                        onPersistPosition(cur.playingSurahNum, pos)
                    }

                    // Sleep timer countdown
                    var sleepRem: Int? = null
                    var selMins = cur.selectedSleepMins
                    sleepEndAtMs?.let { endAt ->
                        val rem = ((endAt - nowMs) / 1000L).toInt()
                        if (rem <= 0) {
                            sleepEndAtMs = null
                            selMins = null
                            ctrl.pause()
                            onSleepExpired()
                        } else {
                            sleepRem = rem
                        }
                    }

                    val sync = if (!cur.isRadio && cur.playingSurahNum != null) {
                        syncEngine.evaluate(pos, currentOffsetMs, cur.playingSurahNum)
                    } else {
                        null
                    }
                    _state.value = cur.copy(
                        positionMs = pos,
                        durationMs = dur,
                        isPlaying = ctrl.isPlaying,
                        activeSync = sync,
                        sleepRemainingSecs = sleepRem,
                        selectedSleepMins = selMins,
                    )
                }
                delay(250L)
            }
        }
    }

    fun setSyncOffsetMs(offset: Int) {
        currentOffsetMs = offset
    }

    fun clearError() {
        _state.value = _state.value.copy(errorMessage = null)
    }

    fun playRecitation(
        reciter: Reciter,
        surah: Surah,
        localFile: File?,
        startMs: Long = 0L,
        autoplay: Boolean = true,
        startAyah: Int? = null,
    ) {
        val urls = MultiPlatformCatalog.buildSurahUrls(reciter, surah.n, localFile)
        if (urls.isEmpty()) {
            _state.value = _state.value.copy(errorMessage = "لا توجد روابط بث متاحة لهذه السورة")
            return
        }
        val safeStart = startMs.coerceAtLeast(0L)
        errorJob?.cancel()
        activeSurah = surah
        lastRebuiltEstimatedDurMs = 0L
        val args = Bundle().apply {
            putStringArrayList(UnsPlaybackService.ARG_URLS, ArrayList(urls))
            putString(UnsPlaybackService.ARG_TITLE, surah.name)
            putString(UnsPlaybackService.ARG_ARTIST, "${reciter.name} — ${reciter.riwaya}")
            putLong(UnsPlaybackService.ARG_START_MS, safeStart)
            putBoolean(UnsPlaybackService.ARG_AUTOPLAY, autoplay)
            putBoolean(UnsPlaybackService.ARG_IS_RADIO, false)
        }
        _state.value = _state.value.copy(
            isRadio = false,
            playingSurahNum = surah.n,
            playingReciterId = reciter.id,
            positionMs = safeStart,
            durationMs = 0L,
            activeSync = null,
            errorMessage = null,
            abLoopStartMs = null,
            abLoopEndMs = null,
        )
        val cmd = SessionCommand(UnsPlaybackService.CMD_LOAD_MIRRORS, Bundle.EMPTY)
        val ctrl = controller
        if (ctrl != null) {
            ctrl.sendCustomCommand(cmd, args)
        } else {
            pendingCommand = cmd to args
        }

        syncJob?.cancel()
        syncJob = scope.launch(Dispatchers.IO) {
            syncEngine.clear()
            val tid = reciter.timingId
            val loaded = if (tid != null) syncEngine.fetchMp3QuranTimings(tid, surah.n) else false
            if (!isActive || _state.value.playingSurahNum != surah.n) return@launch
            if (!loaded) {
                val estDur = (surah.ayahs.size * 7000L).coerceAtLeast(15_000L)
                lastRebuiltEstimatedDurMs = estDur
                syncEngine.buildEstimated(surah, estDur)
            }
            if (startAyah != null) {
                val t = syncEngine.currentTimings(surah.n).firstOrNull { it.ayah == startAyah }
                if (t != null) {
                    withContext(Dispatchers.Main) {
                        seekTo(t.startMs)
                    }
                }
            }
        }
    }

    fun toggleCairoRadio() {
        errorJob?.cancel()
        if (_state.value.isRadio) {
            _state.value = _state.value.copy(isRadio = false, isPlaying = false, isBuffering = false)
            controller?.stop()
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
        _state.value = _state.value.copy(isRadio = true, isBuffering = true, errorMessage = null, activeSync = null)
        val cmd = SessionCommand(UnsPlaybackService.CMD_LOAD_MIRRORS, Bundle.EMPTY)
        val ctrl = controller
        if (ctrl != null) {
            ctrl.sendCustomCommand(cmd, args)
        } else {
            pendingCommand = cmd to args
        }
    }

    fun togglePlayPause() {
        val ctrl = controller ?: return
        when {
            ctrl.isPlaying -> ctrl.pause()
            ctrl.playbackState == Player.STATE_ENDED -> {
                ctrl.seekTo(0L)
                ctrl.play()
            }
            ctrl.playbackState == Player.STATE_IDLE && ctrl.mediaItemCount > 0 -> {
                ctrl.prepare()
                ctrl.play()
            }
            else -> ctrl.play()
        }
    }

    fun pause() {
        controller?.pause()
    }

    fun seekTo(ms: Long) {
        val safe = ms.coerceAtLeast(0L)
        controller?.seekTo(safe)
        _state.value = _state.value.copy(positionMs = safe)
    }

    fun seekBy(deltaMs: Long) {
        val ctrl = controller ?: return
        val next = (ctrl.currentPosition + deltaMs).coerceAtLeast(0L)
        ctrl.seekTo(next)
        _state.value = _state.value.copy(positionMs = next)
    }

    fun setSpeed(speed: Float) {
        val clamped = speed.coerceIn(0.5f, 2.0f)
        controller?.setPlaybackSpeed(clamped)
        _state.value = _state.value.copy(speed = clamped)
    }

    fun setSleepMinutes(minutes: Int?) {
        val clean = minutes?.takeIf { it > 0 }
        sleepEndAtMs = clean?.let { System.currentTimeMillis() + it * 60_000L }
        _state.value = _state.value.copy(
            sleepRemainingSecs = clean?.times(60),
            selectedSleepMins = clean,
        )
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
        errorJob?.cancel()
        syncJob?.cancel()
        controller?.release()
        controller = null
        controllerFuture?.let { MediaController.releaseFuture(it) }
        controllerFuture = null
    }
}
