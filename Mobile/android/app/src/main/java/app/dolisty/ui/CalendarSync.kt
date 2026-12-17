package app.dolisty.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.dolisty.core.CalendarChoice
import app.dolisty.core.CalendarFound
import kotlinx.coroutines.delay

@Composable
private fun Note(text: String, error: Boolean = false) {
    Text(
        text,
        style = MaterialTheme.typography.bodySmall,
        color = if (error) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun NumberField(label: String, value: UInt, modifier: Modifier, set: (UInt) -> Unit) {
    var text by remember(value) { mutableStateOf(value.toString()) }
    OutlinedTextField(
        value = text,
        onValueChange = { t ->
            text = t.filter { it.isDigit() }.take(4)
            text.toUIntOrNull()?.let(set)
        },
        label = { Text(label) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        modifier = modifier,
    )
}

/**
 * Settings → Calendar sync: calendar views kept in step with Google Calendar,
 * iCloud, Fastmail, Nextcloud or any CalDAV calendar, both ways. The same
 * sync as the desktop app's (in the Rust core); it runs while Dolisty is on
 * screen, and edits made meanwhile go out the next time.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun CalendarSyncSection(state: AppState) {
    var tick by remember { mutableIntStateOf(0) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(2000)
            tick++
        }
    }
    val syncs = remember(state.rev, tick) { state.core.calendarSyncs() }
    val services = remember { state.core.calendarServices() }
    var adding by remember { mutableStateOf(false) }

    Note(T("Keep any calendar view (Upcoming, Today, a project, a tag or a filter) in step with Google Calendar, iCloud, Fastmail, Nextcloud or any CalDAV calendar, both ways. Moving, renaming, ticking off or deleting a task there changes it here too. Dolisty talks to the calendar itself: there is no Dolisty server and no account. It syncs while Dolisty is open."))

    for (s in syncs) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(top = 8.dp)) {
            Column(Modifier.weight(1f)) {
                Text("${s.serviceName}: ${s.calendarName}", maxLines = 1, overflow = TextOverflow.Ellipsis)
                Note(s.viewName + " · " + T("{n} in the calendar", "n" to s.linked.toString()))
                when {
                    s.service == "file" -> Note(T("A live .ics file of the desktop app: kept up to date there."))
                    s.error != null -> Note(s.error!!, error = true)
                    s.busy -> Note(T("Syncing…"))
                    s.lastSync != null -> Note(s.lastSync!!)
                }
            }
            if (s.busy) CircularProgressIndicator(Modifier.size(18.dp))
            Switch(checked = s.enabled, onCheckedChange = { on ->
                state.core.calendarSetEnabled(s.id, on)
                state.changed()
            })
            IconButton(onClick = {
                state.core.calendarRemove(s.id)
                state.changed()
            }) { Icon(Icons.Filled.Close, T("Remove")) }
        }
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
        if (syncs.any { it.running }) OutlinedButton(onClick = { state.core.calendarSyncNow() }) { Text(T("Sync now")) }
        if (!adding) OutlinedButton(onClick = { adding = true }) { Text(T("Add a calendar sync…")) }
    }
    if (adding) AddCalendarSync(state, services.map { it.id to it.name }) { adding = false }

    if (syncs.isNotEmpty()) CalendarSyncOptions(state)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun AddCalendarSync(state: AppState, services: List<Pair<String, String>>, done: () -> Unit) {
    val all = remember { state.core.calendarServices() }
    val views = remember(state.rev) { state.core.calendarViews() }
    var service by remember { mutableStateOf("google") }
    var server by remember { mutableStateOf("") }
    var user by remember { mutableStateOf(state.core.calendarSyncs().firstOrNull { it.service == "google" }?.user ?: "") }
    var password by remember { mutableStateOf("") }
    var googleIds by remember { mutableStateOf("") }
    var found by remember { mutableStateOf<CalendarFound?>(null) }
    var chosen by remember { mutableStateOf<CalendarChoice?>(null) }
    var view by remember { mutableStateOf("upcoming") }
    var todos by remember { mutableStateOf(false) }
    var onlyDated by remember { mutableStateOf(true) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var viewsOpen by remember { mutableStateOf(false) }
    val google = service == "google"
    val info = all.firstOrNull { it.id == service }
    val on = T("Calendar sync is on.")

    fun lookUp(work: (app.dolisty.core.Dolisty) -> CalendarFound) {
        working = true
        error = null
        val core = state.core
        state.background({ work(core) }) { got ->
            working = false
            error = got.error
            if (got.error == null) {
                val before = found?.calendars ?: emptyList()
                // A calendar just made joins the ones found.
                val list = if (found != null && got.calendars.size == 1 && before.none { it.url == got.calendars[0].url }) before + got.calendars else got.calendars
                found = CalendarFound(list, got.home.ifEmpty { found?.home ?: "" }, null)
                chosen = got.calendars.firstOrNull { !it.taken }
                chosen?.let { if (!it.events) todos = true else if (!it.todos) todos = false }
            }
        }
    }

    Column(Modifier.padding(top = 8.dp)) {
        Text(T("Calendar"), style = MaterialTheme.typography.labelLarge)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for ((id, name) in services) FilterChip(selected = id == service, onClick = {
                service = id
                server = all.firstOrNull { it.id == id }?.address ?: ""
                found = null
                chosen = null
                error = null
            }, label = { Text(name) })
        }
        info?.let { Note(it.help) }
        if (!google) {
            OutlinedTextField(
                value = server, onValueChange = { server = it },
                label = { Text(T("Server address")) },
                placeholder = { Text("https://cloud.example.com/remote.php/dav") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
                modifier = Modifier.fillMaxWidth(),
            )
        }
        OutlinedTextField(
            value = user, onValueChange = { user = it },
            label = { Text(if (google) T("Gmail address") else T("User name")) },
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email),
            modifier = Modifier.fillMaxWidth(),
        )
        OutlinedTextField(
            value = password, onValueChange = { password = it },
            label = { Text(T("App password")) },
            singleLine = true,
            visualTransformation = PasswordVisualTransformation(),
            modifier = Modifier.fillMaxWidth(),
        )
        if (google) {
            OutlinedTextField(
                value = googleIds, onValueChange = { googleIds = it },
                label = { Text(T("Other calendar IDs (optional)")) },
                modifier = Modifier.fillMaxWidth(),
            )
            Note(T("Your main calendar is found by itself. For others, tick them at calendar.google.com/calendar/u/0/syncselect and paste their IDs here (Google Calendar → Settings → the calendar → Integrate calendar → Calendar ID)."))
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedButton(onClick = {
                val (sv, sr, u, p, g) = listOf(service, server.trim(), user.trim(), password, googleIds)
                lookUp { it.calendarFind(sv, sr, u, p, g) }
            }, enabled = !working && user.isNotBlank() && (google || server.isNotBlank())) { Text(T("Find calendars")) }
            TextButton(onClick = done) { Text(T("Cancel")) }
            if (working) CircularProgressIndicator(Modifier.size(20.dp))
        }
        error?.let { Note(it, error = true) }

        found?.let { f ->
            if (f.calendars.isEmpty()) Note(T("No calendar here yet: make one for Dolisty."))
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (c in f.calendars) FilterChip(
                    selected = chosen?.url == c.url,
                    enabled = !c.taken,
                    onClick = {
                        chosen = c
                        if (!c.events) todos = true else if (!c.todos) todos = false
                    },
                    label = { Text(if (c.taken) c.name + " · " + T("synced") else c.name) },
                )
            }
            if (f.home.isNotEmpty() && f.calendars.none { it.name == "Dolisty" }) {
                TextButton(onClick = {
                    val (sv, sr, u, p, h) = listOf(service, server.trim(), user.trim(), password, f.home)
                    val t = todos
                    lookUp { it.calendarMake(sv, sr, u, p, h, t) }
                }, enabled = !working) { Text(T("Make a calendar named Dolisty")) }
            }
            chosen?.let { c ->
                Text(T("Tasks to sync"), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 8.dp))
                Box {
                    OutlinedButton(onClick = { viewsOpen = true }) {
                        Text(views.firstOrNull { it.id == view }?.name ?: view)
                    }
                    DropdownMenu(expanded = viewsOpen, onDismissRequest = { viewsOpen = false }) {
                        for (v in views) DropdownMenuItem(text = { Text(v.name) }, onClick = { view = v.id; viewsOpen = false })
                    }
                }
                if (!google && c.todos && c.events) {
                    Text(T("Show tasks as"), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 8.dp))
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        FilterChip(selected = !todos, onClick = { todos = false }, label = { Text(T("Events")) })
                        FilterChip(selected = todos, onClick = { todos = true }, label = { Text(T("To-dos with their tick")) })
                    }
                }
                if (todos && !google) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(T("Only tasks with a date"), Modifier.weight(1f))
                        Switch(checked = onlyDated, onCheckedChange = { onlyDated = it })
                    }
                }
                if (google) Note(T("Google Calendar keeps all-day, timed and multi-day events, not to-dos."))
                OutlinedButton(onClick = {
                    val problem = state.core.calendarAdd(service, server.trim(), user.trim(), password, c, view, todos && !google, onlyDated)
                    if (problem == null) {
                        state.toast(on)
                        state.changed()
                        done()
                    } else error = problem
                }, enabled = !working) { Text(T("Start syncing")) }
            }
        }
    }
}

@Composable
private fun CalendarSyncOptions(state: AppState) {
    var o by remember(state.rev) { mutableStateOf(state.core.calendarOptions()) }
    fun save(next: app.dolisty.core.CalendarSyncOptions) {
        o = next
        state.core.setCalendarOptions(next)
    }
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(top = 12.dp)) {
        Text(T("Every event is a task"), Modifier.weight(1f))
        Switch(checked = o.eventsAsTasks, onCheckedChange = { save(o.copy(eventsAsTasks = it)) })
    }
    Note(T("Every event is a task: events in synced calendars become tasks, and every task with a date is an event, all day when it has no time. Ticking a task off keeps its event."))
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
        NumberField(T("days back"), o.daysBack, Modifier.weight(1f)) { save(o.copy(daysBack = it)) }
        NumberField(T("days ahead"), o.daysAhead, Modifier.weight(1f)) { save(o.copy(daysAhead = it)) }
        NumberField(T("Send edits after"), o.sendDelay, Modifier.width(140.dp)) { save(o.copy(sendDelay = it)) }
    }
    Note(T("Google Calendar and CalDAV syncs only read and send tasks and events in these days; the rest of the calendar is left as it is. A task moved out of them is still updated there."))
}
