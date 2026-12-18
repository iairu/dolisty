package app.dolisty.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.outlined.Alarm
import androidx.compose.material.icons.outlined.CalendarMonth
import androidx.compose.material.icons.outlined.Flag
import androidx.compose.material.icons.outlined.HourglassEmpty
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.Person
import androidx.compose.material.icons.automirrored.outlined.Label
import androidx.compose.material.icons.outlined.LocationOn
import androidx.compose.material.icons.outlined.Repeat
import androidx.compose.material.icons.outlined.Schedule
import androidx.compose.material.icons.outlined.WbTwilight
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material.icons.outlined.Bookmarks
import androidx.compose.material.icons.outlined.LowPriority
import androidx.compose.material3.Tab
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import app.dolisty.R
import app.dolisty.core.TaskDetail
import kotlinx.coroutines.delay
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun TaskScreen(state: AppState, id: String) {
    val rev = state.rev
    val task = remember(rev, id) { state.core.task(id) }
    if (task == null) {
        LaunchedEffect(Unit) { state.back() }
        return
    }
    val core = state.core
    var title by remember(id) { mutableStateOf(task.title) }
    var notes by remember(id) { mutableStateOf(task.notes) }
    var subtaskText by remember(id) { mutableStateOf("") }
    var placeOpen by remember { mutableStateOf(false) }
    var dateOpen by remember { mutableStateOf(false) }
    var timeOpen by remember { mutableStateOf(false) }
    var tab by remember(id) { mutableStateOf(if (state.mindMapFirst) "map" else "details") }
    // Notes open as formatted text; a tap edits them.
    var preview by remember(id) { mutableStateOf(task.notes.isNotBlank()) }
    var parentOpen by remember { mutableStateOf(false) }
    val notUnderstood = stringResource(R.string.not_understood)

    // Typed text is saved half a second after the last key.
    LaunchedEffect(title) {
        delay(500)
        if (title.isNotBlank() && title != core.task(id)?.title) {
            core.setTitle(id, title)
            state.changed()
        }
    }
    LaunchedEffect(notes) {
        delay(500)
        if (notes != core.task(id)?.notes) {
            core.setNotes(id, notes)
            state.changed()
        }
    }
    fun edit(change: () -> Unit) {
        change()
        state.changed()
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.task)) },
                navigationIcon = {
                    IconButton(onClick = { state.back() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back)) }
                },
                actions = {
                    IconButton(onClick = { Focus.focusOn(state, id) }) { Icon(Icons.Outlined.Timer, T("Focus on this")) }
                    IconButton(onClick = { state.saveTemplate("task", id, task.title) }) { Icon(Icons.Outlined.Bookmarks, T("Save as template")) }
                    IconButton(onClick = { core.duplicate(id)?.let { state.changed(); state.openTask(it) } }) {
                        Icon(Icons.Filled.ContentCopy, stringResource(R.string.duplicate))
                    }
                    IconButton(onClick = { state.delete(id) { state.back() } }) { Icon(Icons.Filled.Delete, stringResource(R.string.delete)) }
                },
            )
        },
        bottomBar = {
            if (tab == "details") QuickAdd(state, "inbox", parentId = id, text = subtaskText, onText = { subtaskText = it }, modifier = Modifier.imePadding())
        },
    ) { padding ->
        Column(Modifier.padding(padding).fillMaxSize()) {
        PrimaryTabRow(selectedTabIndex = if (tab == "map") 1 else 0) {
            Tab(selected = tab == "details", onClick = { tab = "details" }, text = { Text(T("Details")) })
            Tab(selected = tab == "map", onClick = { tab = "map" }, text = { Text(T("Mind map")) })
        }
        if (tab == "map") {
            MindMap(state, id)
        } else Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(checked = task.checked, onCheckedChange = { state.toggle(id) })
                OutlinedTextField(
                    value = title,
                    onValueChange = { title = it },
                    modifier = Modifier.weight(1f),
                    textStyle = MaterialTheme.typography.titleMedium,
                )
            }
            WontDoRow(state, task)
            if (task.archivedProject) {
                Text(
                    T("This project is archived: its tasks stay out of the other lists and do not remind."),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            Spacer(Modifier.height(8.dp))
            if (preview && notes.isNotBlank()) {
                Column(Modifier.fillMaxWidth().clickable { preview = false }.padding(4.dp)) { MarkdownText(notes) }
            } else {
                OutlinedTextField(
                    value = notes,
                    onValueChange = { notes = it },
                    placeholder = { Text(stringResource(R.string.notes_hint)) },
                    minLines = 2,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            if (!preview) LinkSuggestions(state, id, notes) { notes = it }
            if (notes.isNotBlank()) {
                FilterChip(selected = preview, onClick = { preview = !preview }, label = { Text(T("Preview")) })
            }
            TaskLinks(state, task)

            Field(Icons.Outlined.CalendarMonth, stringResource(R.string.date)) {
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    AssistChip(onClick = { dateOpen = true }, label = { Text(task.dueLabel ?: stringResource(R.string.no_date)) })
                    AssistChip(
                        onClick = { timeOpen = true },
                        leadingIcon = { Icon(Icons.Outlined.Schedule, null) },
                        label = { Text(task.dueTime ?: stringResource(R.string.add_time)) },
                    )
                    if (task.dueDate != null) {
                        AssistChip(onClick = { edit { core.setDue(id, null, null) } }, label = { Text(stringResource(R.string.clear)) })
                    }
                }
                var typed by remember(id) { mutableStateOf("") }
                OutlinedTextField(
                    value = typed,
                    onValueChange = { typed = it },
                    placeholder = { Text(stringResource(R.string.date_hint)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = {
                        if (core.setDueText(id, typed)) {
                            typed = ""
                            state.changed()
                        } else {
                            state.toast(notUnderstood)
                        }
                    }),
                    modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                )
            }

            Field(Icons.Outlined.Flag, T("Deadline") + " · " + T("Duration")) {
                DeadlineAndDuration(state, task)
            }

            Field(Icons.Outlined.HourglassEmpty, T("Starts")) {
                StartDateField(state, task)
            }

            Field(Icons.Outlined.Lock, T("Blocked by")) {
                BlockersField(state, task)
            }

            Field(Icons.Outlined.Timer, T("Time spent")) {
                TimeSpentField(state, task)
            }

            Field(Icons.Outlined.Repeat, stringResource(R.string.repeat)) {
                task.repeat?.let { Text(it, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.primary) }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    val options = listOf(
                        null to R.string.repeat_none,
                        "daily" to R.string.repeat_daily,
                        "weekdays" to R.string.repeat_weekdays,
                        "weekly" to R.string.repeat_weekly,
                        "monthly" to R.string.repeat_monthly,
                        "yearly" to R.string.repeat_yearly,
                    )
                    for ((rule, label) in options) {
                        FilterChip(
                            selected = (rule == null && task.repeat == null),
                            onClick = { edit { core.setRepeat(id, rule) } },
                            label = { Text(stringResource(label)) },
                        )
                    }
                }
                CustomRepeatField(state, task)
                if (task.repeat != null) {
                    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(top = 4.dp)) {
                        Switch(
                            checked = task.repeatFromDue,
                            onCheckedChange = { on -> edit { core.setRepeatFromDue(id, on) } },
                        )
                        Spacer(Modifier.width(8.dp))
                        Text(
                            T("Count from the due date, not from completion"),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                        )
                    }
                    if (task.dueDate != null) {
                        TextButton(onClick = {
                            val next = core.skipOccurrence(id)
                            state.changed()
                            state.toast(next?.let { T("Skipped. Next: {date}", "date" to it) } ?: T("This repeat has no next date."))
                        }) { Text(T("Skip this one")) }
                    }
                }
            }

            Field(Icons.Outlined.LowPriority, stringResource(R.string.priority)) {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (p in 1..4) {
                        FilterChip(
                            selected = task.priority.toInt() == p,
                            onClick = { edit { core.setPriority(id, p.toUByte()) } },
                            label = { Text(if (p == 4) stringResource(R.string.priority_none) else "P$p") },
                        )
                    }
                }
            }

            Field(Icons.Outlined.Folder, stringResource(R.string.project)) {
                ProjectPicker(state, task)
                SectionPicker(state, task)
                TextButton(onClick = { parentOpen = true }) {
                    Text(if (task.parentId != null) T("Move to") + ": " + (core.task(task.parentId!!)?.title ?: "") else T("Move under another task"))
                }
            }

            Field(Icons.AutoMirrored.Outlined.Label, stringResource(R.string.tags)) {
                var tags by remember(id, rev) { mutableStateOf(task.tags.joinToString(", ")) }
                OutlinedTextField(
                    value = tags,
                    onValueChange = { tags = it },
                    placeholder = { Text(stringResource(R.string.tags_hint)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { edit { core.setTags(id, tags.split(',', ' ').filter { it.isNotBlank() }) } }),
                    modifier = Modifier.fillMaxWidth(),
                )
            }

            Field(Icons.Outlined.Person, T("Assigned to")) {
                AssigneeField(state, task) { change -> edit(change) }
            }

            Field(Icons.Outlined.Alarm, stringResource(R.string.reminders)) {
                if (task.dueDate == null) {
                    Text(stringResource(R.string.reminders_need_date), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                } else {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (r in task.reminders) {
                            InputChip(
                                selected = false,
                                onClick = { edit { core.removeReminder(id, r.minutes) } },
                                label = { Text(r.label) },
                                trailingIcon = { Icon(Icons.Filled.Close, stringResource(R.string.remove)) },
                            )
                        }
                    }
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((m, label) in listOf(0 to "+0", 10 to "+10m", 30 to "+30m", 60 to "+1h", 1440 to "+1d")) {
                            if (task.reminders.none { it.minutes == m }) {
                                AssistChip(onClick = { edit { core.addReminderMinutes(id, m) } }, label = { Text(label) })
                            }
                        }
                    }
                    if (task.dueTime == null) {
                        Text(stringResource(R.string.reminders_default_time), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
            }

            Field(Icons.Outlined.LocationOn, stringResource(R.string.location)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    AssistChip(
                        onClick = { placeOpen = true },
                        label = { Text(task.locationLabel ?: stringResource(R.string.add_place)) },
                    )
                    if (task.location != null) {
                        Spacer(Modifier.width(6.dp))
                        AssistChip(onClick = { edit { core.setLocation(id, null) } }, label = { Text(stringResource(R.string.remove)) })
                    }
                }
            }

            Field(Icons.Outlined.WbTwilight, stringResource(R.string.list_someday)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(stringResource(R.string.someday_explain), Modifier.weight(1f), style = MaterialTheme.typography.bodySmall)
                    Switch(checked = task.someday, onCheckedChange = { edit { core.setSomeday(id, it) } })
                }
            }

            if (task.subtasks.isNotEmpty()) {
                HorizontalDivider(Modifier.padding(vertical = 12.dp))
                Text(stringResource(R.string.subtasks), style = MaterialTheme.typography.titleSmall)
                task.subtasks.forEachIndexed { i, row ->
                    TaskRowView(
                        state, row,
                        moveUp = if (i > 0) ({ if (core.reorder(row.id, task.subtasks[i - 1].id)) state.changed() }) else null,
                        moveDown = if (i < task.subtasks.size - 1) ({ if (core.reorder(row.id, task.subtasks.getOrNull(i + 2)?.id)) state.changed() }) else null,
                        showCollapser = false,
                        switched = false,
                    )
                }
            }

            HorizontalDivider(Modifier.padding(vertical = 12.dp))
            Text(T("Comments"), style = MaterialTheme.typography.titleSmall)
            Comments(state, id)

            HorizontalDivider(Modifier.padding(vertical = 12.dp))
            Text(T("Attachments"), style = MaterialTheme.typography.titleSmall)
            Attachments(state, id)
            Spacer(Modifier.height(24.dp))
        }
        }
    }

    if (parentOpen) ParentPicker(state, id) { parentOpen = false }

    if (placeOpen) {
        PlaceSheet(state, task, onClose = { placeOpen = false })
    }
    if (dateOpen) {
        val initial = task.dueDate?.let { LocalDate.parse(it) } ?: LocalDate.now()
        val picker = rememberDatePickerState(initialSelectedDateMillis = initial.atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli())
        DatePickerDialog(
            onDismissRequest = { dateOpen = false },
            confirmButton = {
                TextButton(onClick = {
                    picker.selectedDateMillis?.let {
                        val day = Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()
                        edit { core.setDue(id, day, task.dueTime) }
                    }
                    dateOpen = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = { TextButton(onClick = { dateOpen = false }) { Text(stringResource(R.string.cancel)) } },
        ) { DatePicker(picker) }
    }
    if (timeOpen) {
        val (h, m) = task.dueTime?.split(":")?.mapNotNull { it.toIntOrNull() }?.takeIf { it.size == 2 }?.let { it[0] to it[1] } ?: (9 to 0)
        val picker = rememberTimePickerState(initialHour = h, initialMinute = m)
        AlertDialog(
            onDismissRequest = { timeOpen = false },
            confirmButton = {
                TextButton(onClick = {
                    val time = "%02d:%02d".format(picker.hour, picker.minute)
                    edit { core.setDue(id, task.dueDate ?: LocalDate.now().toString(), time) }
                    timeOpen = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = {
                Row {
                    if (task.dueTime != null) {
                        TextButton(onClick = {
                            edit { core.setDue(id, task.dueDate, null) }
                            timeOpen = false
                        }) { Text(stringResource(R.string.no_time)) }
                    }
                    TextButton(onClick = { timeOpen = false }) { Text(stringResource(R.string.cancel)) }
                }
            },
            text = { TimePicker(picker) },
        )
    }
}

@Composable
private fun Field(icon: ImageVector, label: String, content: @Composable () -> Unit) {
    Row(Modifier.padding(top = 16.dp)) {
        Icon(icon, null, Modifier.padding(top = 2.dp, end = 12.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
        Column(Modifier.weight(1f)) {
            Text(label, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Spacer(Modifier.height(4.dp))
            content()
        }
    }
}

@Composable
private fun ProjectPicker(state: AppState, task: TaskDetail) {
    var open by remember { mutableStateOf(false) }
    var naming by remember { mutableStateOf(false) }
    val projects = remember(state.rev) { state.core.projects() }
    AssistChip(onClick = { open = true }, label = { Text(task.projectName) })
    DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
        DropdownMenuItem(text = { Text(stringResource(R.string.list_inbox)) }, onClick = {
            state.core.setProject(task.id, null); state.changed(); open = false
        })
        for (p in projects) {
            DropdownMenuItem(text = { Text(p.name) }, onClick = {
                state.core.setProject(task.id, p.id); state.changed(); open = false
            })
        }
        DropdownMenuItem(text = { Text(stringResource(R.string.new_project)) }, onClick = { open = false; naming = true })
    }
    if (naming) {
        var name by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { naming = false },
            title = { Text(stringResource(R.string.new_project)) },
            text = { OutlinedTextField(value = name, onValueChange = { name = it }, singleLine = true) },
            confirmButton = {
                TextButton(onClick = {
                    state.core.addProject(name)?.let { state.core.setProject(task.id, it) }
                    state.changed()
                    naming = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = { TextButton(onClick = { naming = false }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}
