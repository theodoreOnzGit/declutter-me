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

// Calm, zero-red-badge palettes with subtle Work (slate-indigo) vs Home (sage-teal) accent shift.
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

@Composable
fun DunBlurTheme(
    profile: VaultProfile,
    themePreference: ThemePreference,
    onDarkThemeResolved: (Boolean) -> Unit = {},
    content: @Composable () -> Unit,
) {
    val systemDark = isSystemInDarkTheme()
    val useDark = when (themePreference) {
        ThemePreference.LIGHT -> false
        ThemePreference.DARK -> true
        ThemePreference.SYSTEM -> systemDark
    }

    LaunchedEffect(useDark) {
        onDarkThemeResolved(useDark)
    }

    val colors = when {
        useDark && profile == VaultProfile.WORK -> WorkDarkColors
        useDark && profile == VaultProfile.HOME -> HomeDarkColors
        profile == VaultProfile.WORK -> WorkLightColors
        else -> HomeLightColors
    }
    MaterialTheme(
        colorScheme = colors,
        content = content,
    )
}
