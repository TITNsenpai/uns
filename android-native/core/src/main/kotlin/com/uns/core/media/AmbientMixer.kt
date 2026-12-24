package com.uns.core.media

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.MediaPlayer
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

data class AmbientTrack(
    val id: String,
    val label: String,
    val assetFile: String,
)

/**
 * Genuine looping ambient nature sound mixer powered directly by real MP3 recordings
 * bundled under `assets/ambient/` — zero synthesized code noise.
 */
class AmbientMixer(private val context: Context) {
    companion object {
        val TRACKS: List<AmbientTrack> = listOf(
            AmbientTrack("rain", "مطر هادئ", "ambient/rain.mp3"),
            AmbientTrack("heavy_rain", "مطر غزير", "ambient/heavy_rain.mp3"),
            AmbientTrack("rain_window", "مطر على النافذة", "ambient/rain_window.mp3"),
            AmbientTrack("droplets", "قطرات ماء", "ambient/droplets.mp3"),
            AmbientTrack("thunder", "رعد بعيد", "ambient/thunder.mp3"),
            AmbientTrack("ocean", "أمواج البحر", "ambient/ocean.mp3"),
            AmbientTrack("river", "جريان النهر", "ambient/river.mp3"),
            AmbientTrack("waterfall", "شلال هادئ", "ambient/waterfall.mp3"),
            AmbientTrack("wind", "نسيم الريح", "ambient/wind.mp3"),
            AmbientTrack("birds", "زقزقة العصافير", "ambient/birds.mp3"),
            AmbientTrack("jungle", "غابة ليلية", "ambient/jungle.mp3"),
            AmbientTrack("campfire", "دفء الحطب", "ambient/campfire.mp3"),
        )
    }

    private val players = HashMap<String, MediaPlayer>()
    private val readyIds = HashSet<String>()
    private var noisyReceiverRegistered = false
    private val _levels = MutableStateFlow<Map<String, Float>>(emptyMap())
    val levels: StateFlow<Map<String, Float>> = _levels.asStateFlow()

    private val audioAttrs = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_MEDIA)
        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
        .build()

    private val noisyReceiver = object : BroadcastReceiver() {
        override fun onReceive(ctx: Context?, intent: Intent?) {
            if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY) {
                muteAll()
            }
        }
    }

    private fun ensureNoisyReceiver() {
        if (noisyReceiverRegistered) return
        runCatching {
            context.registerReceiver(noisyReceiver, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
            noisyReceiverRegistered = true
        }
    }

    private fun clearNoisyReceiver() {
        if (!noisyReceiverRegistered) return
        runCatching { context.unregisterReceiver(noisyReceiver) }
        noisyReceiverRegistered = false
    }

    fun setLevel(trackId: String, level: Float) {
        val clamped = level.coerceIn(0f, 1f)
        _levels.update { it + (trackId to clamped) }
        if (clamped <= 0.01f) {
            readyIds.remove(trackId)
            players.remove(trackId)?.run {
                runCatching { stop() }
                runCatching { release() }
            }
            if (players.isEmpty()) clearNoisyReceiver()
            return
        }
        val track = TRACKS.firstOrNull { it.id == trackId } ?: return
        val existing = players[trackId]
        if (existing != null) {
            if (trackId in readyIds) {
                runCatching { existing.setVolume(clamped, clamped) }
            }
            return
        }
        ensureNoisyReceiver()
        var mp: MediaPlayer? = null
        runCatching {
            val player = MediaPlayer()
            mp = player
            player.setAudioAttributes(audioAttrs)
            context.assets.openFd(track.assetFile).use { afd ->
                player.setDataSource(afd.fileDescriptor, afd.startOffset, afd.length)
            }
            player.isLooping = true
            player.setOnPreparedListener { ready ->
                if (players[trackId] !== ready) {
                    runCatching { ready.release() }
                    return@setOnPreparedListener
                }
                val liveVol = _levels.value[trackId] ?: clamped
                if (liveVol <= 0.01f) {
                    players.remove(trackId)
                    readyIds.remove(trackId)
                    runCatching { ready.release() }
                    return@setOnPreparedListener
                }
                readyIds.add(trackId)
                runCatching {
                    ready.setVolume(liveVol, liveVol)
                    ready.start()
                }
            }
            player.setOnErrorListener { failed, _, _ ->
                if (players[trackId] === failed) {
                    players.remove(trackId)
                    readyIds.remove(trackId)
                }
                runCatching { failed.release() }
                if (players.isEmpty()) clearNoisyReceiver()
                true
            }
            players[trackId] = player
            player.prepareAsync()
        }.onFailure {
            players.remove(trackId)
            readyIds.remove(trackId)
            runCatching { mp?.release() }
            if (players.isEmpty()) clearNoisyReceiver()
        }
    }

    fun muteAll() {
        players.values.forEach { mp ->
            runCatching { mp.stop() }
            runCatching { mp.release() }
        }
        players.clear()
        readyIds.clear()
        clearNoisyReceiver()
        _levels.value = emptyMap()
    }

    fun release() = muteAll()
}
