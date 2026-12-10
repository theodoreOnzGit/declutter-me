package com.dunblur.app

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.dunblur.app.ui.DunBlurApp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel

class MainActivity : ComponentActivity() {
    private val appScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private lateinit var controller: DeskController

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val prefs = getSharedPreferences("dunblur_prefs", MODE_PRIVATE)
        val savedTheme = runCatching {
            prefs.getString("theme", null)?.let { ThemePreference.valueOf(it) }
        }.getOrNull() ?: ThemePreference.GRUVBOX_LIGHT
        val savedProfile = runCatching {
            prefs.getString("profile", null)?.let { VaultProfile.valueOf(it) }
        }.getOrNull() ?: VaultProfile.WORK

        val initialBarStyle = if (savedTheme == ThemePreference.GRUVBOX_DARK) {
            SystemBarStyle.dark(Color.TRANSPARENT)
        } else {
            SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
        }
        enableEdgeToEdge(
            statusBarStyle = initialBarStyle,
            navigationBarStyle = initialBarStyle,
        )
        controller = DeskController(
            backend = AndroidRustBackend(filesDir.absolutePath),
            scope = appScope,
            ioDispatcher = Dispatchers.IO,
            initialThemePreference = savedTheme,
            onPersistThemePreference = { pref ->
                prefs.edit().putString("theme", pref.name).apply()
            },
            initialProfile = savedProfile,
            onPersistProfile = { profile ->
                prefs.edit().putString("profile", profile.name).apply()
            },
        )
        setContent {
            DunBlurApp(
                controller = controller,
                onSystemBarStyleChange = { darkTheme ->
                    val style = if (darkTheme) {
                        SystemBarStyle.dark(Color.TRANSPARENT)
                    } else {
                        SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT)
                    }
                    enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
                },
            )
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        controller.dispose()
        appScope.cancel()
    }
}
