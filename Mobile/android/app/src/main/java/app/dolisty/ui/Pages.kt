package app.dolisty.ui

import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.size
import androidx.compose.ui.unit.sp
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Redo
import androidx.compose.material.icons.automirrored.filled.Undo
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import app.dolisty.R
import org.json.JSONArray
import java.io.File
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

/** A page from the drawer, in place of a list. */
@Composable
fun PageContent(state: AppState, id: String) {
    when (id) {
        "page:tags" -> TagsPage(state)
        "page:history" -> HistoryPage(state)
        "page:focus" -> FocusPage(state)
        "page:habits" -> HabitsPage(state)
        "page:review" -> ReviewPage(state)
        "page:karma" -> KarmaPage(state)
        "page:stats" -> StatsPage(state)
        "page:templates" -> TemplatesPage(state)
        "page:assistant" -> AssistantPage(state)
        "page:trash" -> TrashPage(state)
    }
}

/** The Dolisty mark from the brand book: a ring with a gap and the tick that leaves through it (120-unit box). */
@Composable
fun DolistyMark(modifier: Modifier, color: Color = Brand) {
    Canvas(modifier.graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)) {
        val k = size.minDimension / 120f
        fun p(x: Float, y: Float) = Offset(x * k, y * k)
        drawCircle(color, radius = 34f * k, center = p(56f, 70f), style = Stroke(12f * k))
        // The gap the tick leaves through.
        drawLine(Color.Black, p(64f, 66f), p(98f, 4.8f), strokeWidth = 23f * k, blendMode = BlendMode.Clear)
        val tick = Path().apply { moveTo(40f * k, 63f * k); lineTo(54f * k, 84f * k); lineTo(94f * k, 12f * k) }
        drawPath(tick, color, style = Stroke(12f * k, cap = StrokeCap.Round, join = StrokeJoin.Round))
    }
}

/** The logo: the mark, then "dolisty" in lower case with "do" heavy and "listy" light. */
@Composable
fun DolistyLogo(modifier: Modifier = Modifier, size: Int = 30) {
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        DolistyMark(Modifier.size(size.dp))
        Spacer(Modifier.width((size / 3).dp))
        Text(
            buildAnnotatedString {
                withStyle(SpanStyle(fontWeight = FontWeight.ExtraBold)) { append("do") }
                withStyle(SpanStyle(fontWeight = FontWeight.Light)) { append("listy") }
            },
            fontSize = (size * 0.8f).sp,
            color = MaterialTheme.colorScheme.onSurface,
        )
    }
}

// -- History Log --------------------------------------------------------------------

/** What happened to tasks, newest first, with undo and redo for this session's changes. */
@Composable
fun HistoryPage(state: AppState) {
    val logs = state.data.logs.reversed()
    val undo = remember(state.rev) { state.core.undoInfo() }
    var shown by remember { mutableIntStateOf(200) }
    LazyColumn {
        item {
            Row(Modifier.padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { state.undo() }, enabled = undo.canUndo) {
                    Icon(Icons.AutoMirrored.Filled.Undo, null)
                    Spacer(Modifier.width(6.dp))
                    Text(T("Undo"))
                }
                OutlinedButton(onClick = { state.redo() }, enabled = undo.canRedo) {
                    Icon(Icons.AutoMirrored.Filled.Redo, null)
                    Spacer(Modifier.width(6.dp))
                    Text(T("Redo"))
                }
            }
        }
        if (logs.isEmpty()) item { Text(T("Nothing has happened yet."), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(16.dp)) }
        items(logs.take(shown), key = { it.id }) { log ->
            Row(
                Modifier
                    .fillMaxWidth()
                    .clickable { log.taskId?.let { if (state.data.task(it) != null) state.openTask(it) } }
                    .padding(horizontal = 16.dp, vertical = 8.dp),
            ) {
                Text(what(log.actionType), style = MaterialTheme.typography.labelMedium, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.width(92.dp))
                Column(Modifier.weight(1f)) {
                    Text(log.taskName.ifEmpty { T("(no name)") }, maxLines = 2)
                    log.fieldChanged?.takeIf { it.isNotEmpty() }?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                }
                Text(shortStamp(log.timestamp), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        if (logs.size > shown) item { TextButton(onClick = { shown += 200 }, modifier = Modifier.padding(8.dp)) { Text(T("Show more")) } }
    }
}

private fun what(type: String) = when (type) {
    "created" -> T("Created")
    "completed" -> T("Completed")
    "uncompleted" -> T("Reopened")
    "deleted" -> T("Deleted")
    "restored" -> T("Restored")
    "updated" -> T("Updated")
    "renamed" -> T("Renamed")
    "moved" -> T("Moved")
    "undo" -> T("Undid")
    "redo" -> T("Redid")
    else -> type
}

// -- Templates ----------------------------------------------------------------------

/** Saved projects and tasks (with subtasks), used again with their dates moved to the day they are used. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TemplatesPage(state: AppState) {
    val templates = state.data.templates
    var start by remember { mutableStateOf(today()) }
    var picking by remember { mutableStateOf(false) }
    fun use(tpl: DTemplate, project: String?) {
        val made = state.core.useTemplate(tpl.id, start, project) ?: return
        state.changed()
        if (made.startsWith("project:")) state.show(made) else state.openTask(made)
    }
    LazyColumn {
        item {
            Column(Modifier.padding(16.dp)) {
                Row {
                    Text(T("Start"), modifier = Modifier.weight(1f).padding(top = 10.dp))
                    OutlinedButton(onClick = { picking = true }) { Text(dayMedium(start)) }
                }
                Text(
                    T("Save a task with its subtasks, or a whole project, from its right-click menu. Dates are kept relative to the day you use the template."),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 6.dp),
                )
            }
            HorizontalDivider()
        }
        if (templates.isEmpty()) item { Text(T("No templates yet."), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(16.dp)) }
        items(templates, key = { it.id }) { tpl ->
            var menu by remember { mutableStateOf(false) }
            ListItem(
                leadingContent = { Icon(if (tpl.kind == "project") Icons.Outlined.Folder else Icons.Outlined.Checklist, null) },
                headlineContent = { Text(tpl.name) },
                trailingContent = {
                    Box {
                        Row {
                            TextButton(onClick = { if (tpl.kind == "project") use(tpl, null) else menu = true }) { Text(T("Use template")) }
                            IconButton(onClick = { menu = true }) { Icon(Icons.Filled.MoreVert, T("More")) }
                        }
                        DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                            if (tpl.kind != "project") {
                                DropdownMenuItem(text = { Text(stringResource(R.string.list_inbox)) }, onClick = { menu = false; use(tpl, null) })
                                for (p in state.data.projects) {
                                    DropdownMenuItem(text = { Text(p.name) }, onClick = { menu = false; use(tpl, p.id) })
                                }
                                HorizontalDivider()
                            }
                            DropdownMenuItem(text = { Text(T("Delete template")) }, onClick = { menu = false; state.remove("template", tpl.id, T("Delete template")) })
                        }
                    }
                },
            )
        }
    }
    if (picking) {
        val picker = rememberDatePickerState(initialSelectedDateMillis = LocalDate.parse(start).atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli())
        DatePickerDialog(
            onDismissRequest = { picking = false },
            confirmButton = {
                TextButton(onClick = {
                    picker.selectedDateMillis?.let { start = Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString() }
                    picking = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = { TextButton(onClick = { picking = false }) { Text(T("Cancel")) } },
        ) { DatePicker(picker) }
    }
}

// -- Plan my day --------------------------------------------------------------------

/** Late, due and important tasks one at a time, each sent to today, tomorrow, next week or some day, or done. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PlanDayDialog(state: AppState) {
    val tasks = remember { state.core.planDay() }
    var at by remember { mutableIntStateOf(0) }
    var planned by remember { mutableIntStateOf(0) }
    fun run(what: String, id: String) {
        if (state.core.planStep(id, what)) {
            planned++
            state.changed()
        }
        at++
    }
    AlertDialog(
        onDismissRequest = { state.planning = false },
        title = { Text(T("Plan my day")) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                val task = tasks.getOrNull(at)
                if (task != null) {
                    Text(T("{at} of {total}", "at" to (at + 1).toString(), "total" to tasks.size.toString()), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text(task.title, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.SemiBold)
                    TaskMeta(task)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Button(onClick = { run("today", task.id) }) { Text(T("Today")) }
                        OutlinedButton(onClick = { run("tomorrow", task.id) }) { Text(T("Tomorrow")) }
                        OutlinedButton(onClick = { run("next week", task.id) }) { Text(T("Next week")) }
                        OutlinedButton(onClick = { run("someday", task.id) }) { Text(stringResource(R.string.list_someday)) }
                        OutlinedButton(onClick = { run("done", task.id) }) { Text(T("Done")) }
                        TextButton(onClick = { at++ }) { Text(T("Skip")) }
                    }
                } else {
                    Text(
                        if (tasks.isEmpty()) T("Nothing to plan: no late, due or undated important tasks.")
                        else TN("Done. {n} task planned.", "Done. {n} tasks planned.", planned),
                        style = MaterialTheme.typography.titleMedium,
                    )
                }
            }
        },
        confirmButton = {
            if (at >= tasks.size) {
                TextButton(onClick = { state.planning = false; state.show("today") }) { Text(T("Show Today")) }
            }
        },
        dismissButton = { TextButton(onClick = { state.planning = false }) { Text(T("Stop planning")) } },
    )
}

// -- Calendar files -----------------------------------------------------------------

/** Calendars from .ics files, copied into Dolisty when added, shown greyed in the calendar and read again every 10 minutes. */
object CalendarFeeds {
    class Event(val id: String, val title: String, val start: String, val end: String?, val allDay: Boolean) {
        val day get() = start.take(10)
        /** `HH:MM`, or null for a whole day. */
        val time: String? get() = if (allDay || start.length < 16) null else start.substring(11, 16)
        val minutes: Int
            get() = runCatching {
                val s = java.time.LocalDateTime.parse(start.take(19))
                val e = java.time.LocalDateTime.parse(end!!.take(19))
                maxOf(15, java.time.Duration.between(s, e).toMinutes().toInt())
            }.getOrDefault(60)
    }

    private var events by mutableStateOf(listOf<Event>())
    /** Other apps' events in the calendars synced in Settings → Calendar sync. */
    private var synced by mutableStateOf(listOf<Event>())
    private var loadedAt = 0L

    private fun parse(json: String): List<Event> = runCatching {
        val a = JSONArray(json)
        (0 until a.length()).map { i ->
            val o = a.getJSONObject(i)
            Event(o.str("id") ?: "", o.str("title") ?: "", o.str("start") ?: "", o.str("end"), o.bool("allDay") ?: false)
        }
    }.getOrDefault(emptyList())

    /** Read the synced calendars' events again (after sync brought something). */
    fun refreshSynced(state: AppState) {
        state.background({ parse(state.core.calendarSyncEvents()) }) { synced = it }
    }

    fun folder(state: AppState): File = File(state.app.filesDir, "calendars").also { it.mkdirs() }

    fun files(state: AppState): List<File> =
        folder(state).listFiles()?.filter { it.name.lowercase().endsWith(".ics") }?.sortedBy { it.name } ?: emptyList()

    fun refreshIfOld(state: AppState) {
        refreshSynced(state)
        if (System.currentTimeMillis() - loadedAt < 600_000) return
        reload(state)
    }

    fun reload(state: AppState) {
        loadedAt = System.currentTimeMillis()
        val files = files(state)
        state.background({
            files.flatMap { f ->
                runCatching { parse(state.core.calendarEvents(f.readText(), f.path)) }.getOrDefault(emptyList())
            }
        }) { events = it }
        refreshSynced(state)
    }

    fun on(day: String): List<Event> = events.filter { it.day == day } + synced.filter { it.day == day }

    fun add(state: AppState, name: String, text: String) {
        val safe = name.replace(Regex("[^A-Za-z0-9._ -]"), "_").let { if (it.lowercase().endsWith(".ics")) it else "$it.ics" }
        File(folder(state), safe).writeText(text)
        reload(state)
    }

    fun remove(state: AppState, file: File) {
        file.delete()
        reload(state)
    }
}
