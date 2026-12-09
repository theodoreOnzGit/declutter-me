package com.dunblur.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.graphics.Color
import com.dunblur.app.ThemePreference
import com.dunblur.app.VaultProfile

private val WorkLightColors = lightColorScheme(
    primary = Color(0xFF3A5A78),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFDCE7F2),
    onPrimaryContainer = Color(0xFF162A3D),
    secondary = Color(0xFF5A6B7A),
    secondaryContainer = Color(0xFFE7EEF4),
    surface = Color(0xFFF7F8FA),
    surfaceVariant = Color(0xFFEBEEF2),
    background = Color(0xFFF7F8FA),
    onSurface = Color(0xFF1C232B),
    onSurfaceVariant = Color(0xFF5C6773),
    outline = Color(0xFFB8C2CC),
)

private val HomeLightColors = lightColorScheme(
    primary = Color(0xFF3E6B5C),
    onPrimary = Color(0xFFFFFFFF),
    primaryContainer = Color(0xFFD9ECE4),
    onPrimaryContainer = Color(0xFF153027),
    secondary = Color(0xFF5B736A),
    secondaryContainer = Color(0xFFE6F0EC),
    surface = Color(0xFFF6F8F7),
    surfaceVariant = Color(0xFFE8EEEC),
    background = Color(0xFFF6F8F7),
    onSurface = Color(0xFF1B2420),
    onSurfaceVariant = Color(0xFF596A63),
    outline = Color(0xFFB5C4BE),
)

private val WorkDarkColors = darkColorScheme(
    primary = Color(0xFF9AB8D6),
    onPrimary = Color(0xFF0E2030),
    primaryContainer = Color(0xFF243B52),
    onPrimaryContainer = Color(0xFFDCE7F2),
    secondary = Color(0xFF9EB0C0),
    secondaryContainer = Color(0xFF232F3B),
    surface = Color(0xFF12161B),
    surfaceVariant = Color(0xFF1C222A),
    background = Color(0xFF12161B),
    onSurface = Color(0xFFE3E8EE),
    onSurfaceVariant = Color(0xFF9AA5B1),
    outline = Color(0xFF3D4854),
)

private val HomeDarkColors = darkColorScheme(
    primary = Color(0xFF96C7B6),
    onPrimary = Color(0xFF0E241C),
    primaryContainer = Color(0xFF223D34),
    onPrimaryContainer = Color(0xFFD9ECE4),
    secondary = Color(0xFF9AB5AB),
    secondaryContainer = Color(0xFF202E29),
    surface = Color(0xFF111614),
    surfaceVariant = Color(0xFF1B2320),
    background = Color(0xFF111614),
    onSurface = Color(0xFFE2EAE6),
    onSurfaceVariant = Color(0xFF96A6A0),
    outline = Color(0xFF3B4A44),
)

// Gruvbox Dark (warm retro charcoal + cream fg, subtle blue vs aqua/green Work/Home accent)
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

// Gruvbox Light (warm parchment bg + soft dark ink, subtle blue vs sage Work/Home accent)
private val GruvboxLightWorkColors = lightColorScheme(
    primary = Color(0xFF458588),
    onPrimary = Color(0xFFFBF1C7),
    primaryContainer = Color(0xFFD5E1D9),
    onPrimaryContainer = Color(0xFF1D2021),
    secondary = Color(0xFFB57614),
    secondaryContainer = Color(0xFFEBDBB2),
    surface = Color(0xFFF9F5D7),
    surfaceVariant = Color(0xFFF2E5BC),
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
    secondaryContainer = Color(0xFFEBDBB2),
    surface = Color(0xFFF9F5D7),
    surfaceVariant = Color(0xFFF2E5BC),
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
    val systemDark = isSystemInDarkTheme()
    val useDarkSystemBars = when (themePreference) {
        ThemePreference.LIGHT, ThemePreference.GRUVBOX_LIGHT -> false
        ThemePreference.DARK, ThemePreference.GRUVBOX_DARK -> true
        ThemePreference.SYSTEM -> systemDark
    }

    LaunchedEffect(useDarkSystemBars) {
        onDarkThemeResolved(useDarkSystemBars)
    }

    val colors = when (themePreference) {
        ThemePreference.GRUVBOX_DARK ->
            if (profile == VaultProfile.WORK) GruvboxDarkWorkColors else GruvboxDarkHomeColors
        ThemePreference.GRUVBOX_LIGHT ->
            if (profile == VaultProfile.WORK) GruvboxLightWorkColors else GruvboxLightHomeColors
        ThemePreference.DARK ->
            if (profile == VaultProfile.WORK) WorkDarkColors else HomeDarkColors
        ThemePreference.LIGHT ->
            if (profile == VaultProfile.WORK) WorkLightColors else HomeLightColors
        ThemePreference.SYSTEM -> when {
            systemDark && profile == VaultProfile.WORK -> WorkDarkColors
            systemDark -> HomeDarkColors
            profile == VaultProfile.WORK -> WorkLightColors
            else -> HomeLightColors
        }
    }
    MaterialTheme(
        colorScheme = colors,
        content = content,
    )
}
