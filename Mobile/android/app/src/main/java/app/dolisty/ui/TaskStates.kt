package app.dolisty.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.outlined.Block
import androidx.compose.material3.AssistChip
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.InputChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import app.dolisty.R
import app.dolisty.core.TaskDetail
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

/** The day a task starts: until then the lists leave it out (Upcoming shows it). */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun StartDateField(state: AppState, task: TaskDetail) {
    var picking by remember { mutableStateOf(false) }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.Center) {
        AssistChip(onClick = { picking = true }, label = { Text(task.startLabel ?: T("Hidden from the lists until then")) })
        if (task.startDate != null) {
            AssistChip(onClick = { if (state.core.setStart(task.id, null)) state.changed() }, label = { Text(stringResource(R.string.clear)) })
        }
    }
    if (picking) {
        val initial = LocalDate.parse(task.startDate ?: today())
        val picker = rememberDatePickerState(initialSelectedDateMillis = initial.atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli())
        DatePickerDialog(
            onDismissRequest = { picking = false },
            confirmButton = {
                TextButton(onClick = {
                    picker.selectedDateMillis?.let {
                        val day = Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()
                        if (state.core.setStart(task.id, day)) state.changed()
                    }
                    picking = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = { TextButton(onClick = { picking = false }) { Text(stringResource(R.string.cancel)) } },
        ) { DatePicker(picker) }
    }
}

/** The tasks this one waits on, a search to add one, and the tasks that wait on it. */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun BlockersField(state: AppState, task: TaskDetail) {
    val core = state.core
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        for (b in task.blockedBy) {
            InputChip(
                selected = false,
                onClick = { state.openTask(b.id) },
                label = { Text(b.title, textDecoration = if (b.done) TextDecoration.LineThrough else null) },
            )
            TextButton(onClick = { if (core.removeBlocker(task.id, b.id)) state.changed() }) {
                Icon(Icons.Filled.Close, T("It no longer waits on this task"), Modifier.size(16.dp))
            }
        }
    }
    var query by remember(task.id) { mutableStateOf("") }
    OutlinedTextField(
        value = query,
        onValueChange = { query = it },
        placeholder = { Text(T("Search a task it waits on")) },
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
    )
    if (query.isNotBlank()) {
        val found = remember(state.rev, task.id, query) { core.blockerCandidates(task.id, query).take(6) }
        if (found.isEmpty()) {
            Text(T("No open task matches."), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Column {
            for (c in found) {
                TextButton(onClick = {
                    if (core.addBlocker(task.id, c.id)) state.changed()
                    query = ""
                }) { Text(c.title) }
            }
        }
    }
    if (task.blocking.isNotEmpty()) {
        Text(T("Blocks"), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 6.dp))
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for (b in task.blocking) {
                AssistChip(onClick = { state.openTask(b.id) }, label = { Text(b.title, textDecoration = if (b.done) TextDecoration.LineThrough else null) })
            }
        }
    }
}

/** "Won't do": close the task without doing it, or say it was and reopen it. */
@Composable
fun WontDoRow(state: AppState, task: TaskDetail) {
    if (task.title.startsWith("!")) return
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(top = 4.dp)) {
        if (task.cancelled) {
            Icon(Icons.Outlined.Block, null, Modifier.size(16.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
            Text(" " + T("Won't do"), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            TextButton(onClick = { state.toggle(task.id) }) { Text(T("Reopen")) }
        } else if (!task.checked) {
            OutlinedButton(onClick = { state.cancel(task.id) }) {
                Icon(Icons.Outlined.Block, null, Modifier.size(16.dp))
                Text(" " + T("Won't do"))
            }
        }
    }
}
