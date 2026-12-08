package app.dolisty.ui

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/** The desktop app's colours: Dolisty red, and the priority colours. */
val Brand = Color(0xFFE8321F)
val BrandDark = Color(0xFFFF5B47)
fun priorityColor(p: UByte, dark: Boolean): Color = when (p.toInt()) {
    1 -> if (dark) BrandDark else Brand
    2 -> if (dark) Color(0xFFF59A2E) else Color(0xFFE07B00)
    3 -> if (dark) Color(0xFF6BA2F5) else Color(0xFF2468D8)
    else -> Color.Gray
}

fun parseColor(hex: String, fallback: Color = Color.Gray): Color = try {
    Color(android.graphics.Color.parseColor(hex))
} catch (_: Exception) {
    fallback
}

@Composable
fun DolistyTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val scheme = if (dark) {
        darkColorScheme(primary = BrandDark, secondary = BrandDark, tertiary = Color(0xFF6BA2F5))
    } else {
        lightColorScheme(primary = Brand, secondary = Brand, tertiary = Color(0xFF2468D8))
    }
    MaterialTheme(colorScheme = scheme, content = content)
}
