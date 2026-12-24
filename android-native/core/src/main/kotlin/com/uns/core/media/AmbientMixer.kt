package com.uns.core.media

import android.content.Context
import android.media.MediaPlayer
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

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
    private val _levels = MutableStateFlow<Map<String, Float>>(emptyMap())
    val levels: StateFlow<Map<String, Float>> = _levels.asStateFlow()

    fun setLevel(trackId: String, level: Float) {
        val clamped = level.coerceIn(0f, 1f)
        _levels.value = _levels.value + (trackId to clamped)
        if (clamped <= 0.01f) {
            players.remove(trackId)?.run {
                runCatching { stop() }
                runCatching { release() }
            }
            return
        }
        val track = TRACKS.firstOrNull { it.id == trackId } ?: return
        val existing = players[trackId]
        if (existing != null) {
            existing.setVolume(clamped, clamped)
            return
        }
        runCatching {
            val afd = context.assets.openFd(track.assetFile)
            val mp = MediaPlayer().apply {
                setDataSource(afd.fileDescriptor, afd.startOffset, afd.length)
                afd.close()
                isLooping = true
                setVolume(clamped, clamped)
                prepare()
                start()
            }
            players[trackId] = mp
        }
    }

    fun muteAll() {
        players.values.forEach { mp ->
            runCatching { mp.stop() }
            runCatching { mp.release() }
        }
        players.clear()
        _levels.value = emptyMap()
    }

    fun release() = muteAll()
}
