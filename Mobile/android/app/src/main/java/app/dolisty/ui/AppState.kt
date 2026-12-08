package app.dolisty.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.dolisty.DolistyApp
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface Screen {
    data object Lists : Screen
    data class Task(val id: String) : Screen
    data object Settings : Screen
}

/**
 * What the screens share. The data itself lives in the Rust core; [rev]
 * goes up after every change, and screens read the core again when it does.
 */
class AppState(val app: DolistyApp) {
    val core get() = app.core
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var ticker: Job? = null

    var rev by mutableIntStateOf(0)
        private set
    var listId by mutableStateOf("today")
    var stack by mutableStateOf(listOf<Screen>(Screen.Lists))
        private set
    var message by mutableStateOf<String?>(null)
    var quickText by mutableStateOf("")
    var search by mutableStateOf<String?>(null)

    val screen get() = stack.last()

    /** Call after changing the data. */
    fun changed() {
        rev++
        app.refreshSystem()
    }

    fun toast(text: String) {
        message = text
    }

    fun openTask(id: String) {
        stack = stack.filter { it !is Screen.Task } + Screen.Task(id)
    }

    fun open(screen: Screen) {
        stack = stack + screen
    }

    fun back(): Boolean {
        if (stack.size <= 1) return false
        stack = stack.dropLast(1)
        return true
    }

    /** On screen: sync runs and is polled; off screen: it stops. */
    fun setActive(active: Boolean) {
        ticker?.cancel()
        scope.launch(Dispatchers.IO) { core.setActive(active) }
        if (!active) return
        ticker = scope.launch {
            while (isActive) {
                val changed = withContext(Dispatchers.IO) { core.tick() }
                if (changed) changed()
                delay(1500)
            }
        }
    }
}
