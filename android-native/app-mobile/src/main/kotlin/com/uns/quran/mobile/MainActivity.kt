package com.uns.quran.mobile

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.uns.core.data.UnsPreferences
import com.uns.core.theme.UnsTheme
import com.uns.quran.mobile.ui.MobileRoot

class MainActivity : ComponentActivity() {
    private val notifPerm = registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            notifPerm.launch(Manifest.permission.POST_NOTIFICATIONS)
        }

        val app = application as UnsMobileApp
        setContent {
            val prefs by app.preferences.flow.collectAsStateWithLifecycle(initialValue = UnsPreferences())
            UnsTheme(themeKey = prefs.themeKey) {
                MobileRoot(app = app, prefs = prefs)
            }
        }
    }
}
