package com.uns.quran.tablet

import android.Manifest
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.uns.core.data.UnsPreferences
import com.uns.core.theme.UnsTheme
import com.uns.quran.tablet.ui.TabletRoot

class MainActivity : ComponentActivity() {
    private val notifPerm = registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val granted = ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED
            if (!granted) {
                notifPerm.launch(Manifest.permission.POST_NOTIFICATIONS)
            }
        }
        val app = application as UnsTabletApp
        setContent {
            val prefs by app.preferences.flow.collectAsStateWithLifecycle(initialValue = UnsPreferences())
            UnsTheme(themeKey = prefs.themeKey) {
                TabletRoot(app = app, prefs = prefs)
            }
        }
    }
}
