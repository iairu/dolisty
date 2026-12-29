package app.dolisty.ui

import android.content.Context
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AssistChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import app.dolisty.core.TaskDetail
import app.dolisty.core.NoteLink
import kotlinx.coroutines.delay

// Links between tasks, the trash, printing a list and time tracking. The
// rules live in the Rust core; these are the phone screens for them.

/** Titles to finish a `[[` typed at the end of the notes with. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun LinkSuggestions(state: AppState, id: String, notes: String, onPick: (String) -> Unit) {
    val found = remember(notes, state.rev) { state.core.linkSuggestions(notes, id) }
    if (found.isEmpty()) return
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Text(T("Link to"), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 14.dp))
        for (title in found) {
            AssistChip(onClick = {
                val start = notes.lastIndexOf("[[")
                if (start >= 0) onPick(notes.substring(0, start + 2) + title + "]]")
            }, label = { Text(title) })
        }
    }
}

/** The tasks this one links to with `[[Title]]`, and those linking to it. */
@Composable
fun TaskLinks(state: AppState, task: TaskDetail) {
    if (task.links.isEmpty() && task.backlinks.isEmpty()) return
    @Composable
    fun row(link: NoteLink, create: Boolean) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
            val target = link.id
            Text(
                link.title,
                color = if (target != null) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                textDecoration = if (link.checked) TextDecoration.LineThrough else null,
                modifier = Modifier.weight(1f)
                    .clickable(enabled = target != null) { target?.let { state.openTask(it) } }
                    .padding(vertical = 8.dp),
            )
            if (target == null && create) {
                TextButton(onClick = {
                    state.core.createLinked(task.id, link.title)?.let { state.changed(); state.openTask(it) }
                }) { Text(T("Create")) }
            }
        }
    }
    if (task.links.isNotEmpty()) {
        Text(T("Links"), style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 12.dp))
        for (link in task.links) row(link, true)
    }
    if (task.backlinks.isNotEmpty()) {
        Text(T("Linked from"), style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(top = 12.dp))
        for (link in task.backlinks) row(link, false)
    }
}

/** `12:05` or `1:02:05`. */
fun clock(seconds: Long): String {
    val h = seconds / 3600
    val m = seconds / 60 % 60
    val s = seconds % 60
    return if (h > 0) "%d:%02d:%02d".format(h, m, s) else "%d:%02d".format(m, s)
}

/** Time spent next to the estimate, a start/stop timer and logging by hand. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun TimeSpentField(state: AppState, task: TaskDetail) {
    val core = state.core
    val id = task.id
    val started = task.timerStarted
    var now by remember { mutableLongStateOf(System.currentTimeMillis() / 1000) }
    if (started != null) {
        LaunchedEffect(started) {
            while (true) {
                now = System.currentTimeMillis() / 1000
                delay(1000)
            }
        }
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(
            task.spentLabel ?: T("None yet"),
            color = if (task.overEstimate) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.padding(top = 14.dp),
        )
        if (started != null) {
            Text(clock((now - started).coerceAtLeast(0)), fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(top = 14.dp))
            OutlinedButton(onClick = {
                core.stopTimer(id)?.let { state.toast(T("Logged {time}", "time" to minutesLabel(it.toInt()))) }
                state.changed()
            }) { Text(T("Stop timer")) }
        } else if (!task.checked) {
            OutlinedButton(onClick = { if (TaskTimer.start(state.app, id)) state.changed() }) { Text(T("Start timer")) }
        }
        if (task.loggedMinutes > 0u) {
            TextButton(onClick = { if (core.clearLoggedTime(id)) state.changed() }) { Text(T("Clear logged time")) }
        }
    }
    var typed by remember(id) { mutableStateOf("") }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        placeholder = { Text(T("Log time: 15m, 1h 30m")) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = {
            val minutes = core.parseDuration(typed.trim().trimStart('+'))
            if (minutes != null && core.logTime(id, minutes)) {
                typed = ""
                state.changed()
            } else {
                state.toast(T("\"{text}\" is not a length. Try 45m or 1h 30m.", "text" to typed.trim()))
            }
        }),
        modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
    )
}

/** "1h 5m" for a count of minutes, as the core writes it. */
private fun minutesLabel(minutes: Int): String = when {
    minutes >= 60 && minutes % 60 == 0 -> "${minutes / 60}h"
    minutes >= 60 -> "${minutes / 60}h ${minutes % 60}m"
    else -> "${minutes}m"
}

/** Deleted tasks, kept for 30 days. */
@Composable
fun TrashPage(state: AppState) {
    val items = remember(state.rev) { state.core.trash() }
    LazyColumn {
        item {
            Column(Modifier.padding(16.dp)) {
                Text(T("Deleted tasks stay here for {days} days, then go for good.", "days" to "30"), color = MaterialTheme.colorScheme.onSurfaceVariant)
                if (items.isNotEmpty()) {
                    OutlinedButton(onClick = {
                        state.confirm = Confirm(T("Empty the trash?"), T("The tasks in it will be gone for good."), T("Empty trash")) {
                            state.core.emptyTrash()
                            state.changed()
                        }
                    }, modifier = Modifier.padding(top = 8.dp)) { Text(T("Empty trash")) }
                }
            }
        }
        if (items.isEmpty()) item { Text(T("The trash is empty."), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(16.dp)) }
        items(items, key = { it.id }) { item ->
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                Column(Modifier.weight(1f)) {
                    Text(item.title)
                    val meta = buildList {
                        add(item.deletedLabel)
                        if (item.subtasks > 0u) add(TN("{n} subtask", "{n} subtasks", item.subtasks.toInt()))
                        add(TN("{n} day left", "{n} days left", item.daysLeft.toInt()))
                    }
                    Text(meta.joinToString(" · "), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                TextButton(onClick = {
                    if (state.core.restore(item.id) > 0u) {
                        state.toast(T("Restored from the trash"))
                        state.changed()
                    }
                }) { Text(T("Restore")) }
                TextButton(onClick = { if (state.core.deleteForever(item.id)) state.changed() }) { Text(T("Delete for good")) }
            }
        }
    }
}

// The WebView must live until printing has read it.
private var printing: WebView? = null

/** Print a list with the system's print dialog, which can also save a PDF. */
fun printList(context: Context, state: AppState, listId: String, showCompleted: Boolean, title: String) {
    val html = state.core.printHtml(listId, showCompleted, title)
    val view = WebView(context)
    view.webViewClient = object : WebViewClient() {
        override fun onPageFinished(view: WebView, url: String?) {
            val manager = context.getSystemService(Context.PRINT_SERVICE) as? PrintManager ?: return
            val job = "Dolisty - $title"
            manager.print(job, view.createPrintDocumentAdapter(job), PrintAttributes.Builder().build())
        }
    }
    view.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null)
    printing = view
}
