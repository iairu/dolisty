package app.dolisty.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.compositeOver
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import app.dolisty.core.ThemeColours
import app.dolisty.core.themeFor
import app.dolisty.core.themeList

/** The desktop app's colours: Dolisty red, and the priority colours. */
val Brand = Color(0xFFE8321F)
val BrandDark = Color(0xFFFF5B47)

/**
 * The desktop app's themes, from the Rust core (Native/src/core/theme.rs, the
 * one table for every Dolisty): each one's colours as 0xRRGGBB.
 */
class Palette(c: ThemeColours) {
    val dark = c.dark
    val bg = c.bg.toLong()
    val sidebar = c.sidebar.toLong()
    val line = c.line.toLong()
    val text = c.text.toLong()
    val muted = c.muted.toLong()
    val accent = c.accent.toLong()
    val onAccent = c.onAccent.toLong()
    val karma = c.karma.toLong()
    val p2 = c.p2.toLong()
    val p3 = c.p3.toLong()
}

class ThemeInfo(val id: String, val name: String, val pal: Palette)

fun rgb(v: Long) = Color(0xFF000000 or v)

/** Every theme, in the order of the settings. */
val themes: List<ThemeInfo> by lazy { themeList().map { ThemeInfo(it.id, it.name, Palette(it)) } }

fun findTheme(id: String) = themes.firstOrNull { it.id == id }

/** The palette on screen now (for colours read outside MaterialTheme). */
val LocalPalette = staticCompositionLocalOf { themes[0].pal }

@Composable
fun priorityColor(p: UByte, @Suppress("UNUSED_PARAMETER") dark: Boolean = false): Color = priorityColor(p.toInt())

@Composable
fun priorityColor(p: Int): Color {
    val pal = LocalPalette.current
    return when (p) {
        1 -> if (pal.dark) BrandDark else Brand
        2 -> rgb(pal.p2)
        3 -> rgb(pal.p3)
        else -> Color.Gray
    }
}

fun parseColor(hex: String, fallback: Color = Color.Gray): Color = try {
    Color(android.graphics.Color.parseColor(hex))
} catch (_: Exception) {
    fallback
}

/** The theme from Settings ("system" follows the phone between the light and dark theme picked last), and the text size. */
@Composable
fun DolistyTheme(state: AppState, content: @Composable () -> Unit) {
    state.rev
    val prefs = state.data.prefs
    val systemDark = isSystemInDarkTheme()
    // "system" follows the phone between the light and dark theme picked last (the core's rule, as on the desktop).
    val p = Palette(themeFor(prefs.theme, systemDark, prefs.lastLightTheme, prefs.lastDarkTheme))
    val bg = rgb(p.bg)
    val card = rgb(p.sidebar)
    val accent = rgb(p.accent)
    val onBg = rgb(p.text)
    val onAccent = rgb(p.onAccent)
    val scheme = if (p.dark) {
        darkColorScheme(
            primary = accent, onPrimary = onAccent, secondary = accent, onSecondary = onAccent,
            tertiary = rgb(p.p3), background = bg, onBackground = onBg, surface = bg, onSurface = onBg,
            surfaceVariant = card, onSurfaceVariant = rgb(p.muted), outline = rgb(p.line), outlineVariant = rgb(p.line),
            surfaceContainer = card, surfaceContainerLow = card, surfaceContainerHigh = card.blend(onBg, 0.05f),
            surfaceContainerHighest = card.blend(onBg, 0.08f), surfaceContainerLowest = bg,
            primaryContainer = accent.copy(alpha = 0.25f).compositeOver(bg), onPrimaryContainer = onBg,
            secondaryContainer = accent.copy(alpha = 0.22f).compositeOver(card), onSecondaryContainer = onBg,
            error = BrandDark,
        )
    } else {
        lightColorScheme(
            primary = accent, onPrimary = onAccent, secondary = accent, onSecondary = onAccent,
            tertiary = rgb(p.p3), background = bg, onBackground = onBg, surface = bg, onSurface = onBg,
            surfaceVariant = card, onSurfaceVariant = rgb(p.muted), outline = rgb(p.line), outlineVariant = rgb(p.line),
            surfaceContainer = card, surfaceContainerLow = card, surfaceContainerHigh = card.blend(onBg, 0.04f),
            surfaceContainerHighest = card.blend(onBg, 0.07f), surfaceContainerLowest = bg,
            primaryContainer = accent.copy(alpha = 0.16f).compositeOver(bg), onPrimaryContainer = onBg,
            secondaryContainer = accent.copy(alpha = 0.14f).compositeOver(card), onSecondaryContainer = onBg,
            error = Brand,
        )
    }
    val scale = when (prefs.fontSize) {
        "small" -> 0.9f
        "large" -> 1.15f
        else -> 1f
    }
    val density = LocalDensity.current
    CompositionLocalProvider(
        LocalPalette provides p,
        LocalDensity provides Density(density.density, density.fontScale * scale),
    ) {
        MaterialTheme(colorScheme = scheme, content = content)
    }
}

private fun Color.blend(other: Color, amount: Float) = other.copy(alpha = amount).compositeOver(this)

// -- Colour by project or priority (one switch for every view) ---------------

/** The open list's tasks are coloured by priority rather than by project, as on the desktop (each list keeps its own choice). */
val AppState.colourByPriority: Boolean
    // Reading rev redraws what uses this when a colour is picked.
    get() = rev >= 0 && lookColour(listId) == "priority"

fun AppState.setColourByPriority(on: Boolean) = saveLook(listId, look(listId).copy(colour = if (on) "priority" else "project"))

/** A task's colour in the calendar and on the timeline: its priority's, or its project's (grey outside any project). */
@Composable
fun AppState.taskColour(priority: UByte, projectColor: String): Color =
    if (colourByPriority) priorityColor(priority.toInt()) else parseColor(projectColor.ifEmpty { "#6B6163" })

/** The checkbox ring's color in the list, on the board and in the matrix: none (grey) outside any project, or without a priority. */
@Composable
fun AppState.checkColour(row: app.dolisty.core.TaskRow): Color? = when {
    colourByPriority -> if (row.priority < 4u) priorityColor(row.priority.toInt()) else null
    row.projectColor.isEmpty() -> null
    else -> parseColor(row.projectColor)
}
