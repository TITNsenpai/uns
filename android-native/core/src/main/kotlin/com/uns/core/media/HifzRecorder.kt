package com.uns.core.media

import android.content.Context
import android.media.MediaPlayer
import android.media.MediaRecorder
import android.os.Build
import java.io.File
import java.util.Locale

/**
 * Local AAC/M4A recitation voice recorder & playback helper for Hifz self-comparison
 * alongside the active Sheikh.
 */
class HifzRecorder(private val context: Context) {
    private var recorder: MediaRecorder? = null
    private var player: MediaPlayer? = null

    var isRecording: Boolean = false
        private set
    var isPlayingBack: Boolean = false
        private set

    fun fileFor(surah: Int, ayah: Int): File {
        val dir = File(context.filesDir, "hifz_recordings").apply { mkdirs() }
        return File(dir, String.format(Locale.US, "take_%03d_%03d.m4a", surah, ayah))
    }

    fun startRecording(surah: Int, ayah: Int): Result<File> = runCatching {
        stopPlayback()
        stopRecording()
        val outFile = fileFor(surah, ayah)
        val rec = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            MediaRecorder(context)
        } else {
            @Suppress("DEPRECATION")
            MediaRecorder()
        }
        try {
            rec.setAudioSource(MediaRecorder.AudioSource.MIC)
            rec.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
            rec.setAudioEncoder(MediaRecorder.AudioEncoder.AAC)
            rec.setAudioSamplingRate(16_000)
            rec.setAudioEncodingBitRate(48_000)
            rec.setOutputFile(outFile.absolutePath)
            rec.prepare()
            rec.start()
        } catch (t: Throwable) {
            runCatching { rec.release() }
            throw t
        }
        recorder = rec
        isRecording = true
        outFile
    }

    fun stopRecording() {
        val r = recorder ?: return
        recorder = null
        isRecording = false
        runCatching { r.stop() }
        runCatching { r.release() }
    }

    fun playRecording(surah: Int, ayah: Int, onDone: () -> Unit): Result<Unit> = runCatching {
        val f = fileFor(surah, ayah)
        require(f.exists() && f.length() > 512L) { "لا يوجد تسجيل لهذه الآية بعد" }
        stopRecording()
        stopPlayback()
        val mp = MediaPlayer()
        try {
            mp.setDataSource(f.absolutePath)
            mp.setOnCompletionListener { finished ->
                runCatching { finished.release() }
                if (player === finished) player = null
                isPlayingBack = false
                onDone()
            }
            mp.setOnErrorListener { failed, _, _ ->
                runCatching { failed.release() }
                if (player === failed) player = null
                isPlayingBack = false
                onDone()
                true
            }
            mp.prepare()
            mp.start()
        } catch (t: Throwable) {
            runCatching { mp.release() }
            throw t
        }
        player = mp
        isPlayingBack = true
    }

    fun stopPlayback() {
        val p = player ?: return
        player = null
        isPlayingBack = false
        runCatching { p.stop() }
        runCatching { p.release() }
    }

    fun release() {
        stopRecording()
        stopPlayback()
    }
}
