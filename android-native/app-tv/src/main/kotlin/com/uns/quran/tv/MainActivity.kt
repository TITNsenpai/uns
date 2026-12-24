package com.uns.quran.tv

import android.os.Bundle
import android.view.KeyEvent
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.uns.core.data.UnsPreferences
import com.uns.core.theme.UnsTheme
import com.uns.quran.tv.ui.TvRoot

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        // Keep TV display awake during live Quran listening & fullscreen Ayah display.
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        val app = application as UnsTvApp
        setContent {
            val prefs by app.preferences.flow.collectAsStateWithLifecycle(initialValue = UnsPreferences())
            UnsTheme(themeKey = prefs.themeKey) {
                TvRoot(app = app, prefs = prefs)
            }
        }
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent?): Boolean {
        val app = application as UnsTvApp
        when (keyCode) {
            KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE -> {
                app.playLastOrToggle()
                return true
            }
            KeyEvent.KEYCODE_MEDIA_PLAY -> {
                if (!app.playback.state.value.isPlaying) app.playLastOrToggle()
                return true
            }
            KeyEvent.KEYCODE_MEDIA_PAUSE -> {
                app.playback.pause()
                return true
            }
            KeyEvent.KEYCODE_MEDIA_STOP -> {
                app.playback.pause()
                return true
            }
            KeyEvent.KEYCODE_MEDIA_NEXT -> {
                app.stepSurah(1)
                return true
            }
            KeyEvent.KEYCODE_MEDIA_PREVIOUS -> {
                app.stepSurah(-1)
                return true
            }
            KeyEvent.KEYCODE_MEDIA_FAST_FORWARD -> {
                if (!app.playback.state.value.isRadio) app.playback.seekBy(10_000L)
                return true
            }
            KeyEvent.KEYCODE_MEDIA_REWIND -> {
                if (!app.playback.state.value.isRadio) app.playback.seekBy(-10_000L)
                return true
            }
        }
        return super.onKeyDown(keyCode, event)
    }
}
