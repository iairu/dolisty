package app.dolisty.ui

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import app.dolisty.DolistyApp
import app.dolisty.R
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

/** Beside the lists' looks; no list id starts with "~". */
private const val COMPACT_KEY = "~compact"

/** A question before something is deleted. */
class Confirm(val title: String, val message: String? = null, val button: String, val action: () -> Unit)

/**
 * What the screens share. The data itself lives in the Rust core; [rev]
 * goes up after every change, and screens read the core again when it does.
 */
class AppState(val app: DolistyApp) {
    val core get() = app.core
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var ticker: Job? = null
    private val looks = app.getSharedPreferences("looks", Context.MODE_PRIVATE)

    init {
        Texts.core = app.core
        // A task ticked off or dictated on the watch (WearLink.kt).
        app.onOutsideChange = { rev++ }
    }

    var rev by mutableIntStateOf(0)
        private set
    var listId by mutableStateOf("today")
    var stack by mutableStateOf(listOf<Screen>(Screen.Lists))
        private set
    var message by mutableStateOf<String?>(null)
    var quickText by mutableStateOf("")
    /** Goes up to put the cursor in the add field (the widget's add button). */
    var quickFocus by mutableIntStateOf(0)
    var search by mutableStateOf<String?>(null)
    var confirm by mutableStateOf<Confirm?>(null)
    var organize by mutableStateOf<Organize?>(null)
    /** The Share dialog: a project's id, or empty to join one. */
    var sharing by mutableStateOf<String?>(null)
    /** An invitation link to join with, filled into the Join dialog. */
    var invitation by mutableStateOf("")
    var planning by mutableStateOf(false)
    /** The drawer lists the archived projects. */
    var showArchived by mutableStateOf(false)
    /** A task opened on its mind map (for the store screenshots). */
    var mindMapFirst = false
    /** Start with the lists drawer open (for the store screenshots). */
    var drawerFirst = false
    /** Goes up with each completed task, for the sparkle. */
    var sparkle by mutableIntStateOf(0)
        private set

    val screen get() = stack.last()

    private var cache: Pair<Int, DData>? = null

    /** The data at this revision (read again after a change). */
    val data: DData
        get() {
            cache?.let { if (it.first == rev) return it.second }
            val d = DData.parse(core.dataJson())
            cache = rev to d
            return d
        }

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

    /** Show a list (or page), with the task screens closed. */
    fun show(list: String) {
        listId = list
        search = null
        stack = listOf(Screen.Lists)
    }

    fun back(): Boolean {
        if (stack.size <= 1) return false
        stack = stack.dropLast(1)
        return true
    }

    // -- Changes ------------------------------------------------------------

    /** Add a record (task, project, group, section, filter, habit, template); `label` names it for undo. */
    fun create(kind: String, fields: Map<String, Any?>, label: String): String? {
        val id = core.createRecord(kind, jsonText(fields), label)
        if (id != null) changed()
        return id
    }

    /** Change some fields of a record; null clears a field. */
    fun patch(kind: String, id: String, fields: Map<String, Any?>, label: String): Boolean {
        val ok = core.patchRecord(kind, id, jsonText(fields), label)
        if (ok) changed()
        return ok
    }

    fun remove(kind: String, id: String, label: String): Boolean {
        val ok = core.deleteRecord(kind, id, label)
        if (ok) {
            if (kind == "project" && listId == "project:$id") listId = "inbox"
            if (kind == "filter" && listId == "filter:$id") listId = "today"
            changed()
        }
        return ok
    }

    fun patchSettings(fields: Map<String, Any?>) {
        if (core.patchSettings(jsonText(fields))) changed()
    }

    fun undo() {
        core.undo()?.let {
            toast(T("Undone: {label}.", "label" to it))
            changed()
        }
    }

    fun redo() {
        core.redo()?.let {
            toast(T("Redone: {label}.", "label" to it))
            changed()
        }
    }

    /** Mark a task done (or not), with the toast that says what happened. */
    fun toggle(id: String) {
        val got = core.toggle(id)
        if (got.completed) {
            toast(got.nextDue?.let { app.getString(R.string.toast_repeat, it) } ?: app.getString(R.string.toast_done))
            val prefs = data.prefs
            if (prefs.gameMode && prefs.sparkles && prefs.animations) sparkle++
            if (prefs.completionSound) Sounds.done()
        }
        changed()
    }

    /** Close a task without doing it ("won't do"): no karma, not counted as done. */
    fun cancel(id: String) {
        val got = core.cancel(id)
        toast(got.nextDue?.let { T("Won't do") + " · " + app.getString(R.string.toast_repeat, it) } ?: T("Won't do"))
        changed()
    }

    /** Put a finished project away, or bring it back. */
    fun archiveProject(id: String, archived: Boolean) {
        if (core.archiveProject(id, archived)) {
            toast(if (archived) T("Archive project") else T("Unarchive project"))
            changed()
        }
    }

    /** Delete a task, asking first when Settings say so. */
    fun delete(id: String, after: () -> Unit = {}) {
        if (data.prefs.confirmDelete) {
            val title = core.task(id)?.title ?: ""
            confirm = Confirm(T("Delete \"{title}\"?", "title" to title), button = T("Delete")) {
                deleteNow(id)
                after()
            }
        } else {
            deleteNow(id)
            after()
        }
    }

    fun deleteNow(id: String) {
        core.delete(id)
        toast(app.getString(R.string.toast_deleted))
        changed()
    }

    fun moveTo(id: String, project: String?, section: String?) {
        if (core.moveTo(id, project, section)) changed()
    }

    // -- How each list is shown, kept on this phone -------------------------

    /** Compact list rows: one line each, so more tasks fit on screen. Kept on this phone. */
    var compactList by mutableStateOf(looks.getBoolean(COMPACT_KEY, false))
        private set

    fun setCompact(on: Boolean) {
        compactList = on
        looks.edit().putBoolean(COMPACT_KEY, on).apply()
    }

    fun look(list: String): ListLook {
        val prefs = data.prefs
        val stored = looks.getString(list, null)?.split("|")
        var mode = stored?.getOrNull(0) ?: prefs.defaultView
        if (mode !in ListLook.modes) mode = "list"
        var group = stored?.getOrNull(1) ?: ListLook.defaultGroup(list, prefs)
        if (group.isEmpty()) group = "none"
        val sort = stored?.getOrNull(2) ?: prefs.defaultSort
        // Completed tasks and colours are the page's own once picked there;
        // until then they follow the settings, as they all did before.
        val showCompleted = when (stored?.getOrNull(3)) {
            "1" -> true
            "0" -> false
            else -> core.preferences().showCompleted
        }
        val colour = lookColour(list)
        if (list.startsWith("project:")) {
            // A project's list or board choice is its own, and syncs.
            val style = data.project(list.removePrefix("project:"))?.viewStyle
            if (style == "board") mode = "board" else if (mode == "board") mode = "list"
        }
        return ListLook(mode, group, sort, showCompleted, colour)
    }

    /** What colours a list's tasks, `project` or `priority`, read on its own (it is asked for every row). */
    fun lookColour(list: String): String =
        looks.getString(list, null)?.split("|")?.getOrNull(4)?.takeIf { it == "priority" || it == "project" }
            ?: data.prefs.calendarColour

    fun saveLook(list: String, look: ListLook) {
        val completed = if (look.showCompleted) "1" else "0"
        looks.edit().putString(list, "${look.mode}|${look.group}|${look.sort}|$completed|${look.colour}").apply()
        if (list.startsWith("project:") && (look.mode == "list" || look.mode == "board")) {
            val id = list.removePrefix("project:")
            if ((data.project(id)?.viewStyle == "board") != (look.mode == "board")) {
                patch("project", id, mapOf("viewStyle" to look.mode), T("View"))
                return
            }
        }
        rev++
    }

    /** The name a list shows. */
    fun listName(id: String): String = when (id) {
        "inbox" -> app.getString(R.string.list_inbox)
        "today" -> app.getString(R.string.list_today)
        "upcoming" -> app.getString(R.string.list_upcoming)
        "someday" -> app.getString(R.string.list_someday)
        "logbook" -> app.getString(R.string.list_logbook)
        else -> pageName(id) ?: if (id.startsWith("query:")) id.removePrefix("query:")
        else core.lists().firstOrNull { it.id == id }?.name ?: app.getString(R.string.list_today)
    }

    /** On screen: sync runs and is polled; off screen: it stops. */
    fun setActive(active: Boolean) {
        ticker?.cancel()
        Focus.onScreen = if (active) this else null
        scope.launch(Dispatchers.IO) { core.setActive(active) }
        if (!active) return
        if (core.planDayDue()) planning = true
        // A period that ended while the app was away is finished.
        Focus.check(app)
        Focus.refresh(app)
        ticker = scope.launch {
            while (isActive) {
                val changed = withContext(Dispatchers.IO) { core.tick() }
                if (changed) {
                    changed()
                    CalendarFeeds.refreshSynced(this@AppState)
                }
                Focus.check(app)
                delay(1000)
            }
        }
    }

    /** Work that may wait on the network, off the main thread. */
    fun <T> background(work: () -> T, then: (T) -> Unit) {
        scope.launch {
            val got = withContext(Dispatchers.IO) { work() }
            then(got)
        }
    }
}

/** List, board, calendar, matrix or timeline; grouping, sorting, completed tasks and colours: each list's own. */
data class ListLook(
    val mode: String,
    val group: String,
    val sort: String,
    val showCompleted: Boolean = false,
    /** `project` or `priority`. */
    val colour: String = "project",
) {
    /** What a board's columns are: a project's sections, otherwise the list's grouping (by priority when it has none). */
    val boardGroup: String get() = if (group == "none" || group == "section" || group == "name") "priority" else group

    companion object {
        val modes = listOf("list", "board", "calendar", "matrix", "timeline")

        fun defaultGroup(list: String, prefs: DSettings): String = when {
            list.startsWith("project:") -> "section"
            list == "inbox" || list == "someday" -> "none"
            else -> prefs.defaultGroupBy
        }
    }
}

/** The pages under the lists, as in the desktop's sidebar. */
fun pageName(id: String): String? = when (id) {
    "page:tags" -> T("Tags")
    "page:history" -> T("History Log")
    "page:focus" -> T("Focus")
    "page:habits" -> T("Habits")
    "page:review" -> T("Weekly review")
    "page:karma" -> T("Karma & Activity")
    "page:stats" -> T("Statistics")
    "page:templates" -> T("Templates")
    "page:assistant" -> T("Assistant")
    "page:trash" -> T("Trash")
    else -> null
}
