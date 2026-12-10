package com.dunblur.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.graphics.Color
import com.dunblur.app.ThemePreference
import com.dunblur.app.VaultProfile

// Gruvbox Dark (warm charcoal + cream fg, subtle blue vs aqua/green Work/Home accent)
private val GruvboxDarkWorkColors = darkColorScheme(
    primary = Color(0xFF83A598),
    onPrimary = Color(0xFF1D2021),
    primaryContainer = Color(0xFF3C4C47),
    onPrimaryContainer = Color(0xFFEBDBB2),
    secondary = Color(0xFFD79921),
    secondaryContainer = Color(0xFF3C3836),
    surface = Color(0xFF32302F),
    surfaceVariant = Color(0xFF3C3836),
    background = Color(0xFF282828),
    onSurface = Color(0xFFEBDBB2),
    onSurfaceVariant = Color(0xFFA89984),
    outline = Color(0xFF665C54),
)

private val GruvboxDarkHomeColors = darkColorScheme(
    primary = Color(0xFF8EC07C),
    onPrimary = Color(0xFF1D2021),
    primaryContainer = Color(0xFF3B4A38),
    onPrimaryContainer = Color(0xFFEBDBB2),
    secondary = Color(0xFFB8BB26),
    secondaryContainer = Color(0xFF3C3836),
    surface = Color(0xFF32302F),
    surfaceVariant = Color(0xFF3C3836),
    background = Color(0xFF282828),
    onSurface = Color(0xFFEBDBB2),
    onSurfaceVariant = Color(0xFFA89984),
    outline = Color(0xFF665C54),
)

// Gruvbox Light (warm parchment bg + tonal cream cards + soft dark ink, subtle blue vs sage Work/Home accent)
private val GruvboxLightWorkColors = lightColorScheme(
    primary = Color(0xFF458588),
    onPrimary = Color(0xFFFBF1C7),
    primaryContainer = Color(0xFFD5E1D9),
    onPrimaryContainer = Color(0xFF1D2021),
    secondary = Color(0xFFB57614),
    secondaryContainer = Color(0xFFE6D5A9),
    surface = Color(0xFFF2E5BC),
    surfaceVariant = Color(0xFFEBDBB2),
    background = Color(0xFFFBF1C7),
    onSurface = Color(0xFF3C3836),
    onSurfaceVariant = Color(0xFF665C54),
    outline = Color(0xFFBDAE93),
)

private val GruvboxLightHomeColors = lightColorScheme(
    primary = Color(0xFF689D6A),
    onPrimary = Color(0xFFFBF1C7),
    primaryContainer = Color(0xFFDCE5CF),
    onPrimaryContainer = Color(0xFF1D2021),
    secondary = Color(0xFF79740E),
    secondaryContainer = Color(0xFFE6D5A9),
    surface = Color(0xFFF2E5BC),
    surfaceVariant = Color(0xFFEBDBB2),
    background = Color(0xFFFBF1C7),
    onSurface = Color(0xFF3C3836),
    onSurfaceVariant = Color(0xFF665C54),
    outline = Color(0xFFBDAE93),
)

@Composable
fun DunBlurTheme(
    profile: VaultProfile,
    themePreference: ThemePreference,
    onDarkThemeResolved: (Boolean) -> Unit = {},
    content: @Composable () -> Unit,
) {
    val useDarkSystemBars = themePreference == ThemePreference.GRUVBOX_DARK

    LaunchedEffect(useDarkSystemBars) {
        onDarkThemeResolved(useDarkSystemBars)
    }

    val colors = when (themePreference) {
        ThemePreference.GRUVBOX_DARK ->
            if (profile == VaultProfile.WORK) GruvboxDarkWorkColors else GruvboxDarkHomeColors
        ThemePreference.GRUVBOX_LIGHT ->
            if (profile == VaultProfile.WORK) GruvboxLightWorkColors else GruvboxLightHomeColors
    }
    MaterialTheme(
        colorScheme = colors,
        content = content,
    )
}
