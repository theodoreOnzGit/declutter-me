package com.dunblur.app

import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import com.dunblur.app.ui.DunBlurApp
import kotlinx.browser.document
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

@OptIn(ExperimentalComposeUiApi::class)
fun main() {
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    val controller = DeskController(
        backend = WebDemoBackend(),
        scope = scope,
        ioDispatcher = Dispatchers.Default,
    )
    ComposeViewport(document.body!!) {
        DunBlurApp(controller = controller)
    }
}
