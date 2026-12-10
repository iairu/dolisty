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

/** The desktop app's colours: Dolisty red, and the priority colours. */
val Brand = Color(0xFFE8321F)
val BrandDark = Color(0xFFFF5B47)

/**
 * The desktop app's themes (Native/src/ui/theme.rs): each one's background,
 * card, line, muted text and accent colours.
 */
class Palette(
    val dark: Boolean,
    val bg: Long,
    val sidebar: Long,
    val line: Long,
    val muted: Long,
    val accent: Long,
    val karma: Long,
    val p2: Long = if (dark) 0xF59A2E else 0xE07B00,
    val p3: Long = if (dark) 0x6BA2F5 else 0x2468D8,
)

class ThemeInfo(val id: String, val name: String, val pal: Palette)

fun rgb(v: Long) = Color(0xFF000000 or v)

val themes = listOf(
    ThemeInfo("light", "Dolisty Light", Palette(false, 0xFFFFFF, 0xF6F3F3, 0xE6E0E0, 0x6B6163, 0xE8321F, 0x6D4AE8)),
    ThemeInfo("dark", "Dolisty Dark", Palette(true, 0x171313, 0x211C1C, 0x352D2D, 0xA99E9F, 0xFF5B47, 0x9B86FF)),
    ThemeInfo("nord", "Nord", Palette(true, 0x2E3440, 0x3B4252, 0x4C566A, 0xB5BECD, 0x88C0D0, 0xB48EAD)),
    ThemeInfo("dracula", "Dracula", Palette(true, 0x282A36, 0x21222C, 0x44475A, 0xA7ABC4, 0xFF79C6, 0xBD93F9)),
    ThemeInfo("solarized", "Solarized", Palette(false, 0xFDF6E3, 0xEEE8D5, 0xD9D2BD, 0x586E75, 0xB5490F, 0x5B60B8)),
    ThemeInfo("sepia", "Sepia", Palette(false, 0xF8F1E3, 0xEFE5D0, 0xD8CBB0, 0x6F5F4F, 0x9A4A1F, 0x6D4AE8)),
    ThemeInfo("ocean", "Ocean", Palette(true, 0x0F1C2E, 0x14253B, 0x25405F, 0x9DB2CC, 0x4FC3F7, 0x9B86FF)),
    ThemeInfo("forest", "Forest", Palette(true, 0x141F17, 0x1A2A1F, 0x2D4635, 0xA3B8A8, 0x7BD88F, 0xC5A3FF)),
    ThemeInfo("sakura", "Sakura", Palette(false, 0xFFF7FA, 0xFFE9F0, 0xF7CAD8, 0x7A5967, 0xC2376E, 0x7A4AE8)),
    ThemeInfo("midnight", "Midnight", Palette(true, 0x0B0B14, 0x12121F, 0x26263D, 0xA0A0BC, 0x8C7BFF, 0x4FD1C5)),
    ThemeInfo("matrix", "Matrix", Palette(true, 0x030A04, 0x061208, 0x123317, 0x6FBF78, 0x00FF41, 0x00FF41)),
    ThemeInfo("arctic", "Arctic", Palette(false, 0xF7FAFC, 0xEAF1F6, 0xCFDCE7, 0x54687A, 0x1767B0, 0x6D4AE8)),
    ThemeInfo("cyberpunk", "Cyberpunk", Palette(true, 0x0D0D12, 0x15151E, 0x2B2B3B, 0xA8A8B8, 0xFCEE0A, 0x00F0FF)),
    ThemeInfo("pastel", "Pastel", Palette(false, 0xFBF8FF, 0xF1EAFB, 0xDCCFF0, 0x62577A, 0x7E44CF, 0xC4458A)),
    ThemeInfo("sunset", "Sunset", Palette(true, 0x1E1214, 0x281719, 0x44262A, 0xC2A39B, 0xFF8A4C, 0xFF5C8A)),
    ThemeInfo("space", "Deep Space", Palette(true, 0x0A0E1A, 0x10162A, 0x222C48, 0x9CA6C8, 0x7AA2FF, 0xC38BFF)),
    ThemeInfo("retro98", "Retro 98", Palette(false, 0xC0C0C0, 0xC0C0C0, 0x808080, 0x303030, 0x000080, 0x800080, p3 = 0x006060)),
    ThemeInfo("retroXP", "Retro XP", Palette(false, 0xFFFFFF, 0xD6DFF7, 0x7F9DB9, 0x3D4F6E, 0x1C4FC4, 0x6D4AE8, p3 = 0x2E7D32)),
    ThemeInfo("classic2012", "Classic 2012", Palette(false, 0xE9EBEE, 0xDFE3EE, 0xBDC7D8, 0x4B4F56, 0x3B5998, 0x6D4AE8, p3 = 0x2E7D32)),
    ThemeInfo("ponyhoof", "Ponyhoof", Palette(false, 0xFFF6FB, 0xFDE6F3, 0xF0BCDD, 0x74496A, 0xB0368A, 0x6D4AE8, p3 = 0x2468D8)),
)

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
    val theme = if (prefs.theme == "system") {
        findTheme(if (systemDark) prefs.lastDarkTheme else prefs.lastLightTheme) ?: themes[if (systemDark) 1 else 0]
    } else {
        findTheme(prefs.theme) ?: themes[0]
    }
    val p = theme.pal
    val bg = rgb(p.bg)
    val card = rgb(p.sidebar)
    val accent = rgb(p.accent)
    val onBg = if (p.dark) Color(0xFFF2ECEC) else Color(0xFF1D1718)
    val onAccent = if (accent.luminance() > 0.6f) Color.Black else Color.White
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
private fun Color.luminance(): Float = 0.2126f * red + 0.7152f * green + 0.0722f * blue

// -- Colour by project or priority (one switch for every view) ---------------

/** Tasks are coloured by priority rather than by project, as on the desktop. */
val AppState.colourByPriority: Boolean get() = data.prefs.calendarColour == "priority"

fun AppState.setColourByPriority(on: Boolean) = patchSettings(mapOf("calendarColour" to if (on) "priority" else "project"))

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
