package app.dolisty.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.ui.Modifier
import android.Manifest
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.platform.LocalContext
import app.dolisty.Reminders

@Composable
fun DolistyRoot(state: AppState) {
    val context = LocalContext.current
    // Reminders are the point of a to-do app on a phone: ask once, at the start.
    val ask = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    LaunchedEffect(Unit) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && !Reminders.canNotify(context)) {
            ask.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
    BackHandler(enabled = state.stack.size > 1) { state.back() }
    val animate = state.data.prefs.animations
    Surface(color = MaterialTheme.colorScheme.background, modifier = Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxSize()) {
            AnimatedContent(
                targetState = state.screen,
                label = "screen",
                transitionSpec = {
                    if (animate) fadeIn() togetherWith fadeOut() else EnterTransition.None togetherWith ExitTransition.None
                },
            ) { screen ->
                when (screen) {
                    Screen.Lists -> ListScreen(state)
                    is Screen.Task -> TaskScreen(state, screen.id)
                    Screen.Settings -> SettingsScreen(state)
                }
            }
            Sparkle(state)
        }
    }
    Dialogs(state)
}
