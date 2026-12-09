package com.dunblur.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import com.dunblur.app.VaultProfile

// Calm, zero-red-badge palette with subtle Work (slate-indigo) vs Home (sage-teal) accent shift.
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

@Composable
fun DunBlurTheme(
    profile: VaultProfile,
    content: @Composable () -> Unit,
) {
    val colors = when (profile) {
        VaultProfile.WORK -> WorkLightColors
        VaultProfile.HOME -> HomeLightColors
    }
    MaterialTheme(
        colorScheme = colors,
        content = content,
    )
}
