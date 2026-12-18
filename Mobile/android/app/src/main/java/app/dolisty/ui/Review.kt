package app.dolisty.ui

import androidx.compose.foundation.background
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
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.dolisty.core.ReviewProject

/** The guided weekly review: one step at a time, as on the desktop. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ReviewPage(state: AppState) {
    val info = remember(state.rev) { state.core.review() }
    var at by rememberSaveable { mutableIntStateOf(0) }
    val index = at.coerceIn(0, info.steps.lastIndex)
    val step = info.steps[index]
    var dayMenu by remember { mutableStateOf(false) }
    LazyColumn(contentPadding = PaddingValues(bottom = 88.dp)) {
        item {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(info.lastDone, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(T("Review day"), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Spacer(Modifier.width(8.dp))
                    Box {
                        TextButton(onClick = { dayMenu = true }) { Text(info.dayNames[info.reviewDay.toInt()]) }
                        DropdownMenu(expanded = dayMenu, onDismissRequest = { dayMenu = false }) {
                            info.dayNames.forEachIndexed { i, name ->
                                DropdownMenuItem(text = { Text(name) }, onClick = {
                                    dayMenu = false
                                    state.core.setReviewDay(i.toUByte())
                                    state.changed()
                                })
                            }
                        }
                    }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    info.steps.forEachIndexed { i, s ->
                        val label = if (s.id == "finish" || s.count == 0u) "${i + 1}. ${s.title}" else "${i + 1}. ${s.title} (${s.count})"
                        FilterChip(selected = i == index, onClick = { at = i }, label = { Text(label) })
                    }
                }
                Text(
                    T("Step {n} of {total}: {title}", "n" to (index + 1).toString(), "total" to info.steps.size.toString(), "title" to step.title),
                    style = MaterialTheme.typography.titleLarge,
                )
                Text(step.hint, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        when (step.id) {
            "projects" -> {
                if (step.projects.isEmpty()) item { Empty(step.empty) }
                items(step.projects, key = { it.id }) { p ->
                    ProjectCheckRow(p) { state.show("project:" + p.id) }
                    HorizontalDivider()
                }
            }
            "finish" -> item {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    for (s in info.steps.filter { it.id != "finish" }) Text("${s.title}: ${s.count}")
                    Spacer(Modifier.size(8.dp))
                    Button(onClick = {
                        state.toast(state.core.finishReview())
                        state.changed()
                        at = 0
                        state.show("today")
                    }) { Text(T("Finish the review")) }
                }
            }
            else -> {
                if (step.tasks.isEmpty()) item { Empty(step.empty) }
                items(step.tasks, key = { "review." + it.id }) { row ->
                    TaskRowView(state, row, showCollapser = false)
                }
            }
        }
        item {
            Row(Modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (index > 0) OutlinedButton(onClick = { at = index - 1 }) { Text(T("Back")) }
                if (index < info.steps.lastIndex) Button(onClick = { at = index + 1 }) { Text(T("Next step")) }
            }
        }
    }
}

@Composable
private fun Empty(text: String) {
    Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
}

@Composable
private fun ProjectCheckRow(p: ReviewProject, open: () -> Unit) {
    Column(Modifier.fillMaxWidth().clickable(onClick = open).padding(horizontal = 16.dp, vertical = 10.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(10.dp).background(parseColor(p.color), CircleShape))
            Spacer(Modifier.width(8.dp))
            Text(p.name, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            Text(TN("{n} open", "{n} open", p.open.toInt()).replace("{n}", p.open.toString()), style = MaterialTheme.typography.labelMedium)
            if (p.overdue > 0u) {
                Spacer(Modifier.width(8.dp))
                Text(
                    TN("{n} overdue", "{n} overdue", p.overdue.toInt()).replace("{n}", p.overdue.toString()),
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.error,
                )
            }
        }
        val next = p.next
        if (next != null) {
            Text(T("Next: {task}", "task" to next), color = MaterialTheme.colorScheme.onSurfaceVariant)
        } else {
            Text(T("No next step"), color = MaterialTheme.colorScheme.error)
        }
    }
}
