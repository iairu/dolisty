package app.dolisty.ui

import app.dolisty.core.Dolisty
import org.json.JSONArray
import org.json.JSONObject
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

// Text from the desktop app's translations, by its English wording (the
// same catalogs as Windows, Linux, the web app and the Apple apps).

internal object Texts {
    lateinit var core: Dolisty
    val cache = HashMap<String, String>()
}

/** A text by its English wording: T("Rename tag"). */
fun T(english: String): String = Texts.cache.getOrPut(english) { Texts.core.translate(english) }

/** With `{slots}`: T("{count} open", "count" to "3"). */
fun T(english: String, vararg args: Pair<String, String>): String {
    var out = T(english)
    for ((key, value) in args) out = out.replace("{$key}", value)
    return out
}

/** A plural text by its English forms: TN("{n} task", "{n} tasks", 3). */
fun TN(one: String, other: String, n: Int): String = Texts.core.translateN(one, other, n.toLong())

// The data as the screens read it: Dolisty's JSON (data.json), read once
// per change. Every field may be missing, so newer data from another
// device still reads.

internal fun JSONObject.str(key: String): String? = if (has(key) && !isNull(key)) optString(key) else null
internal fun JSONObject.bool(key: String): Boolean? = if (has(key) && !isNull(key)) optBoolean(key) else null
internal fun JSONObject.int(key: String): Int? = if (has(key) && !isNull(key)) optInt(key) else null
internal fun JSONObject.dbl(key: String): Double? = if (has(key) && !isNull(key)) optDouble(key) else null
internal fun JSONObject.objects(key: String): List<JSONObject> {
    val a = optJSONArray(key) ?: return emptyList()
    return (0 until a.length()).mapNotNull { a.optJSONObject(it) }
}
internal fun JSONObject.strings(key: String): List<String> {
    val a = optJSONArray(key) ?: return emptyList()
    return (0 until a.length()).mapNotNull { if (a.isNull(it)) null else a.optString(it) }
}
internal fun JSONObject.ints(key: String): List<Int> {
    val a = optJSONArray(key) ?: return emptyList()
    return (0 until a.length()).map { a.optInt(it) }
}

class DTask(o: JSONObject) {
    val id = o.optString("id")
    val title = o.str("title") ?: ""
    val checked = o.bool("isChecked") ?: false
    val priority = o.int("priority") ?: 4
    val dueDate = o.str("dueDate")
    val projectId = o.str("projectId")
    val sectionId = o.str("sectionId")
    val parentId = o.str("parentId")
    val attachments = o.strings("attachments")
    val comments = o.objects("comments").map { DComment(it) }
}

class DComment(o: JSONObject) {
    val id = o.optString("id")
    val text = o.str("text") ?: ""
    val createdAt = o.str("createdAt")
    val author = o.str("author")
}

class DProject(o: JSONObject) {
    val id = o.optString("id")
    val name = o.str("name") ?: ""
    val color = o.str("color") ?: "#6B6163"
    val viewStyle = o.str("viewStyle")
    val parentId = o.str("parentId")
    val sortOrder = o.dbl("sortOrder")
}

class DGroup(val id: String, val name: String, val sortOrder: Double?)

class DSection(o: JSONObject) {
    val id = o.optString("id")
    val name = o.str("name") ?: ""
    val projectId = o.str("projectId")
    val sortOrder = o.dbl("sortOrder")
}

class DFilter(o: JSONObject) {
    val id = o.optString("id")
    val name = o.str("name") ?: ""
    val query = o.str("query") ?: ""
    val color = o.str("color") ?: "#2468D8"
    val sortOrder = o.dbl("sortOrder")
}

class DHabit(o: JSONObject) {
    val id = o.optString("id")
    val name = o.str("name") ?: ""
    val color = o.str("color") ?: "#1E9E6A"
    val daysOfWeek = o.ints("daysOfWeek")
    val done = o.strings("done").toSet()
    val archived = o.bool("archived") ?: false
    val sortOrder = o.dbl("sortOrder")
}

class DFocus(o: JSONObject) {
    val id = o.optString("id")
    val taskName = o.str("taskName") ?: ""
    val startedAt = o.str("startedAt")
    val minutes = o.int("minutes") ?: 0
}

class DTemplate(o: JSONObject) {
    val id = o.optString("id")
    val name = o.str("name") ?: ""
    val kind = o.str("kind") ?: "task"
}

class DLog(o: JSONObject) {
    val id = o.optString("id")
    val taskId = o.str("taskId")
    val actionType = o.str("actionType") ?: ""
    val timestamp = o.str("timestamp")
    val taskName = o.str("taskName") ?: ""
    val fieldChanged = o.str("fieldChanged")
}

/** The settings the phone reads (Settings in model.rs), with the desktop's defaults. */
class DSettings(o: JSONObject) {
    val theme = o.str("theme") ?: "system"
    val lastLightTheme = o.str("lastLightTheme") ?: "light"
    val lastDarkTheme = o.str("lastDarkTheme") ?: "dark"
    val fontSize = o.str("fontSize") ?: "medium"
    val gameMode = o.bool("gameMode") ?: true
    val sparkles = o.bool("sparkles") ?: true
    val animations = o.bool("animations") ?: true
    val confirmDelete = o.bool("confirmDelete") ?: true
    val completionSound = o.bool("completionSound") ?: false
    val notificationSound = o.bool("notificationSound") ?: true
    val defaultView = o.str("defaultView") ?: "list"
    val defaultSort = o.str("defaultSort") ?: "default"
    val defaultGroupBy = o.str("defaultGroupBy") ?: "date"
    val firstDayOfWeek = o.int("firstDayOfWeek") ?: 1
    val focusLength = maxOf(1, o.int("focusMinutes") ?: 25)
    val breakLength = maxOf(1, o.int("breakMinutes") ?: 5)
    val planDayPrompt = o.bool("planDayPrompt") ?: false
    /** What colours tasks in every view: `project` or `priority` (named for the desktop calendar, where the switch started). */
    val calendarColour = o.str("calendarColour") ?: "project"
    val assistant: JSONObject = o.optJSONObject("assistant") ?: JSONObject()
}

class DData(root: JSONObject) {
    val tasks = root.objects("tasks").map { DTask(it) }
    val projects = root.objects("projects").map { DProject(it) }
    val groups = root.objects("projectGroups").map { DGroup(it.optString("id"), it.str("name") ?: "", it.dbl("sortOrder")) }
    val sections = root.objects("sections").map { DSection(it) }
    val filters = root.objects("filters").map { DFilter(it) }.sortedBy { it.sortOrder ?: 0.0 }
    val habits = root.objects("habits").map { DHabit(it) }.filter { !it.archived }.sortedBy { it.sortOrder ?: 0.0 }
    val focusSessions = root.objects("focusSessions").map { DFocus(it) }
    val templates = root.objects("templates").map { DTemplate(it) }
    val logs = root.objects("actionLogs").map { DLog(it) }
    val prefs = DSettings(root.optJSONObject("settings") ?: JSONObject())

    fun task(id: String?) = id?.let { i -> tasks.firstOrNull { it.id == i } }
    fun project(id: String?) = id?.let { i -> projects.firstOrNull { it.id == i } }

    fun sectionsOf(project: String?): List<DSection> =
        if (project == null) emptyList() else sections.filter { it.projectId == project }.sortedBy { it.sortOrder ?: 0.0 }

    /** Groups in their order, Default first (the desktop's rules). */
    val orderedGroups: List<DGroup> by lazy {
        val sorted = groups.sortedWith(compareBy({ it.id != "default" }, { it.sortOrder ?: 0.0 }))
        if (sorted.any { it.id == "default" }) sorted else listOf(DGroup("default", T("Default"), 0.0)) + sorted
    }

    /** A group's projects; those of an unknown group are in Default. */
    fun projectsIn(group: String): List<DProject> {
        val known = groups.map { it.id }.toSet()
        return projects.filter { p ->
            val g = p.parentId
            if (g != null && g in known) g == group else group == "default"
        }.sortedBy { it.sortOrder ?: 0.0 }
    }

    companion object {
        fun parse(json: String): DData = try {
            DData(JSONObject(json))
        } catch (_: Exception) {
            DData(JSONObject())
        }

        /** The next sort order after every record's. */
        fun nextOrder(orders: List<Double?>): Double = (orders.filterNotNull().maxOrNull() ?: 0.0) + 1
    }
}

/** Fields as JSON; null clears a field. */
fun jsonText(fields: Map<String, Any?>): String {
    val o = JSONObject()
    for ((k, v) in fields) o.put(k, toJson(v))
    return o.toString()
}

private fun toJson(v: Any?): Any = when (v) {
    null -> JSONObject.NULL
    is Map<*, *> -> JSONObject().also { o -> v.forEach { (k, x) -> o.put(k.toString(), toJson(x)) } }
    is Collection<*> -> JSONArray().also { a -> v.forEach { a.put(toJson(it)) } }
    else -> v
}

// Days as the core writes them: YYYY-MM-DD.

fun today(): String = LocalDate.now().toString()
fun addDays(day: String, n: Long): String = runCatching { LocalDate.parse(day).plusDays(n).toString() }.getOrDefault(day)
fun dayLong(day: String): String = runCatching {
    LocalDate.parse(day).format(DateTimeFormatter.ofPattern("EEE d MMM"))
}.getOrDefault(day)
fun dayMedium(day: String): String = runCatching {
    LocalDate.parse(day).format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM))
}.getOrDefault(day)
fun weekdayShort(day: String): String = runCatching { LocalDate.parse(day).format(DateTimeFormatter.ofPattern("EEE")) }.getOrDefault("")
fun weekdayLetter(day: String): String = runCatching { LocalDate.parse(day).format(DateTimeFormatter.ofPattern("EEEEE")) }.getOrDefault("")
fun dayNumber(day: String): String = day.takeLast(2).toIntOrNull()?.toString() ?: ""
fun monthTitle(day: String): String = runCatching { LocalDate.parse(day).format(DateTimeFormatter.ofPattern("LLLL yyyy")) }.getOrDefault(day)

/** A stored time ("2026-12-09T08:30:00Z", UTC) in this phone's time zone. */
fun localStamp(stamp: String?): java.time.LocalDateTime? {
    if (stamp == null) return null
    return runCatching {
        java.time.OffsetDateTime.parse(stamp).atZoneSameInstant(java.time.ZoneId.systemDefault()).toLocalDateTime()
    }.getOrNull() ?: runCatching { java.time.LocalDateTime.parse(stamp.take(19)) }.getOrNull()
}

/** A stored time, short: the time today, otherwise the day and time. */
fun shortStamp(stamp: String?): String {
    val t = localStamp(stamp) ?: return stamp ?: ""
    val time = "%02d:%02d".format(t.hour, t.minute)
    val day = t.toLocalDate().toString()
    return if (day == today()) time else dayLong(day) + " " + time
}

fun hoursMinutes(minutes: Int): String = if (minutes >= 60) "${minutes / 60}h ${minutes % 60}m" else "${minutes}m"
