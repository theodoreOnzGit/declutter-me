package com.dunblur.app

import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import com.dunblur.app.ui.DunBlurApp
import kotlinx.browser.document
import kotlinx.browser.window
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

private const val THEME_STORAGE_KEY = "dunblur.theme"
private const val PROFILE_STORAGE_KEY = "dunblur.profile"

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    val savedTheme = runCatching {
        window.localStorage.getItem(THEME_STORAGE_KEY)?.let { ThemePreference.valueOf(it) }
    }.getOrNull() ?: ThemePreference.GRUVBOX_LIGHT
    val savedProfile = runCatching {
        window.localStorage.getItem(PROFILE_STORAGE_KEY)?.let { VaultProfile.valueOf(it) }
    }.getOrNull() ?: VaultProfile.WORK

    val controller = DeskController(
        backend = WasmRustBackend(),
        scope = scope,
        ioDispatcher = Dispatchers.Default,
        initialThemePreference = savedTheme,
        onPersistThemePreference = { pref ->
            runCatching { window.localStorage.setItem(THEME_STORAGE_KEY, pref.name) }
        },
        initialProfile = savedProfile,
        onPersistProfile = { profile ->
            runCatching { window.localStorage.setItem(PROFILE_STORAGE_KEY, profile.name) }
        },
    )
    ComposeViewport(document.body!!) {
        DunBlurApp(controller = controller)
    }
}
