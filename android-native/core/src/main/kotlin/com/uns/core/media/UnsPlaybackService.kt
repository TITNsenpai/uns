package com.uns.core.media

import android.app.PendingIntent
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionResult
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture

/**
 * Genuine Android Media3 MediaSessionService powering background Quran playback,
 * lock-screen media controls, Bluetooth/headset keys, and seamless multi-mirror failover.
 */
@OptIn(UnstableApi::class)
class UnsPlaybackService : MediaSessionService() {
    private var player: ExoPlayer? = null
    private var mediaSession: MediaSession? = null
    private var candidateUrls: List<String> = emptyList()
    private var candidateIndex: Int = 0
    private var currentTitle: String = "أُنس — القرآن الكريم"
    private var currentArtist: String = ""
    private var isRadio: Boolean = false

    companion object {
        const val CMD_LOAD_MIRRORS = "com.uns.CMD_LOAD_MIRRORS"
        const val ARG_URLS = "urls"
        const val ARG_TITLE = "title"
        const val ARG_ARTIST = "artist"
        const val ARG_START_MS = "start_ms"
        const val ARG_AUTOPLAY = "autoplay"
        const val ARG_IS_RADIO = "is_radio"

        val CAIRO_RADIO_URLS = arrayListOf(
            "https://stream.radiojar.com/8s5u5tpdtwzuv",
            "https://n0a.radiojar.com/8s5u5tpdtwzuv",
        )
    }

    override fun onCreate() {
        super.onCreate()
        val audioAttrs = AudioAttributes.Builder()
            .setUsage(C.USAGE_MEDIA)
            .setContentType(C.AUDIO_CONTENT_TYPE_SPEECH)
            .build()

        val exo = ExoPlayer.Builder(this)
            .setAudioAttributes(audioAttrs, true)
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_NETWORK)
            .build()

        exo.addListener(object : Player.Listener {
            override fun onPlayerError(error: PlaybackException) {
                if (candidateIndex + 1 < candidateUrls.size) {
                    candidateIndex++
                    val nextUrl = candidateUrls[candidateIndex]
                    loadSingleUrl(nextUrl, currentTitle, currentArtist, if (isRadio) 0L else exo.currentPosition, true)
                }
            }
        })

        val launchIntent = packageManager.getLaunchIntentForPackage(packageName)?.apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        val sessionActivity = launchIntent?.let {
            PendingIntent.getActivity(this, 0, it, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        }

        val callback = object : MediaSession.Callback {
            override fun onConnect(
                session: MediaSession,
                controller: MediaSession.ControllerInfo,
            ): MediaSession.ConnectionResult {
                val cmds = MediaSession.ConnectionResult.DEFAULT_SESSION_COMMANDS.buildUpon()
                    .add(SessionCommand(CMD_LOAD_MIRRORS, Bundle.EMPTY))
                    .build()
                return MediaSession.ConnectionResult.AcceptedResultBuilder(session)
                    .setAvailableSessionCommands(cmds)
                    .build()
            }

            override fun onCustomCommand(
                session: MediaSession,
                controller: MediaSession.ControllerInfo,
                customCommand: SessionCommand,
                args: Bundle,
            ): ListenableFuture<SessionResult> {
                if (customCommand.customAction == CMD_LOAD_MIRRORS) {
                    val urls = args.getStringArrayList(ARG_URLS).orEmpty()
                    val title = args.getString(ARG_TITLE).orEmpty()
                    val artist = args.getString(ARG_ARTIST).orEmpty()
                    val startMs = args.getLong(ARG_START_MS, 0L)
                    val autoplay = args.getBoolean(ARG_AUTOPLAY, true)
                    val radio = args.getBoolean(ARG_IS_RADIO, false)
                    if (urls.isNotEmpty()) {
                        candidateUrls = urls
                        candidateIndex = 0
                        currentTitle = title
                        currentArtist = artist
                        isRadio = radio
                        loadSingleUrl(urls.first(), title, artist, startMs, autoplay)
                    }
                    return Futures.immediateFuture(SessionResult(SessionResult.RESULT_SUCCESS))
                }
                return super.onCustomCommand(session, controller, customCommand, args)
            }
        }

        val builder = MediaSession.Builder(this, exo).setCallback(callback)
        if (sessionActivity != null) builder.setSessionActivity(sessionActivity)
        mediaSession = builder.build()
        player = exo
    }

    private fun loadSingleUrl(url: String, title: String, artist: String, startMs: Long, autoplay: Boolean) {
        val exo = player ?: return
        val metadata = MediaMetadata.Builder()
            .setTitle(title)
            .setArtist(artist)
            .setAlbumTitle("أُنس — القرآن الكريم")
            .build()
        val item = MediaItem.Builder()
            .setUri(Uri.parse(url))
            .setMediaMetadata(metadata)
            .build()
        exo.setMediaItem(item, if (isRadio) 0L else startMs.coerceAtLeast(0L))
        exo.prepare()
        exo.playWhenReady = autoplay
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = mediaSession

    override fun onTaskRemoved(rootIntent: Intent?) {
        val p = player
        if (p == null || !p.playWhenReady || p.mediaItemCount == 0) {
            stopSelf()
        }
    }

    override fun onDestroy() {
        mediaSession?.run {
            player.release()
            release()
        }
        mediaSession = null
        player = null
        super.onDestroy()
    }
}
