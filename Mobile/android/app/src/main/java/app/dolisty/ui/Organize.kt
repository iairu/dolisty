package app.dolisty.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.automirrored.outlined.Label
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp

/** What an organising dialog is about: projects, groups, sections, filters and tags, made and changed as on the desktop. */
sealed interface Organize {
    data class NewProject(val group: String) : Organize
    data class EditProject(val id: String) : Organize
    data object NewGroup : Organize
    data class RenameGroup(val id: String) : Organize
    data class NewSection(val project: String) : Organize
    data class RenameSection(val id: String) : Organize
    data class NewFilter(val query: String) : Organize
    data class EditFilter(val id: String) : Organize
    data class RenameTag(val tag: String) : Organize
}

fun AppState.deleteProject(id: String) {
    val name = data.project(id)?.name ?: ""
    confirm = Confirm(T("Delete project \"{name}\"?", "name" to name), button = T("Delete")) {
        remove("project", id, T("Delete project"))
    }
}

fun AppState.deleteSection(id: String) {
    remove("section", id, T("Delete section"))
}

fun AppState.deleteTag(tag: String) {
    if (core.deleteTag(tag)) {
        if (listId == "tag:$tag") listId = "today"
        changed()
    }
}

fun AppState.saveTemplate(kind: String, id: String, name: String) {
    if (core.saveTemplate(kind, id) != null) {
        toast(T("Saved \"{name}\" as a template. Find it under Templates.", "name" to name))
        changed()
    }
}

/** The dialogs of the app: questions before deleting, and the organising dialogs. */
@Composable
fun Dialogs(state: AppState) {
    state.confirm?.let { c ->
        AlertDialog(
            onDismissRequest = { state.confirm = null },
            title = { Text(c.title) },
            text = c.message?.let { m -> { Text(m) } },
            confirmButton = {
                TextButton(onClick = {
                    state.confirm = null
                    c.action()
                }) { Text(c.button, color = MaterialTheme.colorScheme.error) }
            },
            dismissButton = { TextButton(onClick = { state.confirm = null }) { Text(T("Cancel")) } },
        )
    }
    state.organize?.let { OrganizeDialog(state, it) }
    state.sharing?.let { ShareDialog(state, it) }
    if (state.planning) PlanDayDialog(state)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun OrganizeDialog(state: AppState, what: Organize) {
    val d = remember(what) { state.data }
    val isProject = what is Organize.NewProject || what is Organize.EditProject
    val isFilter = what is Organize.NewFilter || what is Organize.EditFilter
    var name by remember(what) {
        mutableStateOf(
            when (what) {
                is Organize.EditProject -> d.project(what.id)?.name ?: ""
                is Organize.RenameGroup -> d.groups.firstOrNull { it.id == what.id }?.name ?: ""
                is Organize.RenameSection -> d.sections.firstOrNull { it.id == what.id }?.name ?: ""
                is Organize.EditFilter -> d.filters.firstOrNull { it.id == what.id }?.name ?: ""
                is Organize.RenameTag -> what.tag
                else -> ""
            },
        )
    }
    var colour by remember(what) {
        mutableStateOf(
            when (what) {
                is Organize.NewProject -> {
                    val used = d.projects.map { it.color.uppercase() }.toSet()
                    state.core.palette().firstOrNull { it.uppercase() !in used } ?: "#E8321F"
                }
                is Organize.EditProject -> d.project(what.id)?.color ?: "#E8321F"
                is Organize.EditFilter -> d.filters.firstOrNull { it.id == what.id }?.color ?: "#2468D8"
                else -> "#2468D8"
            },
        )
    }
    var group by remember(what) {
        mutableStateOf(
            when (what) {
                is Organize.NewProject -> what.group
                is Organize.EditProject -> d.project(what.id)?.parentId ?: "default"
                else -> "default"
            },
        )
    }
    var query by remember(what) {
        mutableStateOf(
            when (what) {
                is Organize.NewFilter -> what.query
                is Organize.EditFilter -> d.filters.firstOrNull { it.id == what.id }?.query ?: ""
                else -> ""
            },
        )
    }
    val problem = if (isFilter && query.isNotEmpty()) state.core.checkQuery(query) else null
    val trimmed = name.trim()
    val canSave = trimmed.isNotEmpty() && (!isFilter || (query.isNotEmpty() && problem == null))
    val title = when (what) {
        is Organize.NewProject -> T("New project")
        is Organize.EditProject -> T("Edit")
        Organize.NewGroup -> T("New project group")
        is Organize.RenameGroup -> T("Rename group")
        is Organize.NewSection -> T("New section")
        is Organize.RenameSection -> T("Rename section")
        is Organize.NewFilter -> T("New filter")
        is Organize.EditFilter -> T("Edit filter")
        is Organize.RenameTag -> T("Rename tag")
    }

    fun save() {
        if (!canSave) return
        when (what) {
            is Organize.NewProject -> {
                val order = DData.nextOrder(d.projects.map { it.sortOrder })
                state.create(
                    "project",
                    mapOf("name" to trimmed, "color" to colour, "parentId" to group, "sortOrder" to order, "viewStyle" to "list"),
                    T("Add project"),
                )?.let { state.show("project:$it") }
            }
            is Organize.EditProject ->
                state.patch("project", what.id, mapOf("name" to trimmed, "color" to colour, "parentId" to group), T("Edit"))
            Organize.NewGroup ->
                state.create("group", mapOf("name" to trimmed, "sortOrder" to DData.nextOrder(d.groups.map { it.sortOrder })), T("Add group"))
            is Organize.RenameGroup -> state.patch("group", what.id, mapOf("name" to trimmed), T("Rename group"))
            is Organize.NewSection -> {
                val order = DData.nextOrder(d.sectionsOf(what.project).map { it.sortOrder })
                state.create("section", mapOf("name" to trimmed, "projectId" to what.project, "sortOrder" to order), T("Add section"))
            }
            is Organize.RenameSection -> state.patch("section", what.id, mapOf("name" to trimmed), T("Rename section"))
            is Organize.NewFilter -> {
                val order = DData.nextOrder(d.filters.map { it.sortOrder })
                state.create("filter", mapOf("name" to trimmed, "query" to query, "color" to colour, "sortOrder" to order), T("Save filter"))
                    ?.let { state.show("filter:$it") }
            }
            is Organize.EditFilter ->
                state.patch("filter", what.id, mapOf("name" to trimmed, "query" to query, "color" to colour), T("Edit filter"))
            is Organize.RenameTag -> if (state.core.renameTag(what.tag, trimmed)) {
                if (state.listId == "tag:" + what.tag) state.listId = "tag:" + trimmed.replace("@", "").replace(" ", "-")
                state.changed()
            }
        }
        state.organize = null
    }

    AlertDialog(
        onDismissRequest = { state.organize = null },
        title = { Text(title) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text(T("Name")) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Sentences),
                    modifier = Modifier.fillMaxWidth(),
                )
                if (isFilter) {
                    Spacer(Modifier.height(8.dp))
                    OutlinedTextField(
                        value = query,
                        onValueChange = { query = it },
                        label = { Text(T("Filter")) },
                        placeholder = { Text("(today | overdue) & p1") },
                        textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
                        isError = problem != null,
                        modifier = Modifier.fillMaxWidth(),
                    )
                    val matches = remember(query, problem) {
                        if (query.isEmpty() || problem != null) 0
                        else state.core.columns("query:$query", "none", "default", false, false).sumOf { it.tasks.size }
                    }
                    Text(
                        problem ?: if (query.isNotEmpty()) T("{count} open", "count" to matches.toString()) else "",
                        style = MaterialTheme.typography.bodySmall,
                        color = if (problem != null) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Text(
                        T("Join with & (and), | (or), ! (not), brackets. Conditions: today, tomorrow, overdue, no date, next 7 days, this week, date before: friday, deadline, p1 to p4, #Project, /Section, @tag, assigned to me, +Name, unassigned, recurring, someday, subtask, has notes, duration, completed, or words to search for."),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                }
                if (isProject || isFilter) {
                    Text(T("Color"), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 12.dp, bottom = 6.dp))
                    ColourGrid(state, colour) { colour = it }
                }
                if (isProject && d.orderedGroups.size > 1) {
                    Text(T("Move to group"), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 12.dp, bottom = 6.dp))
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (g in d.orderedGroups) {
                            FilterChip(selected = g.id == group, onClick = { group = g.id }, label = { Text(g.name) })
                        }
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = { save() }, enabled = canSave) { Text(T("Save")) } },
        dismissButton = { TextButton(onClick = { state.organize = null }) { Text(T("Cancel")) } },
    )
}

/** The 20 project colours, as dots. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColourGrid(state: AppState, selected: String, pick: (String) -> Unit) {
    val palette = remember { state.core.palette() }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (hex in palette) {
            Box(
                Modifier.size(28.dp).background(parseColor(hex), CircleShape).clickable { pick(hex) },
                contentAlignment = Alignment.Center,
            ) {
                if (hex.equals(selected, ignoreCase = true)) Icon(Icons.Filled.Check, hex, tint = Color.White, modifier = Modifier.size(16.dp))
            }
        }
    }
}

/** Every tag: open one, rename or remove it, or pick several and see the tasks that carry all of them (and save that as a filter). */
@Composable
fun TagsPage(state: AppState) {
    val tags = remember(state.rev) { state.core.tagCounts() }
    var picked by remember { mutableStateOf(setOf<String>()) }
    val query = picked.sorted().joinToString(" & ") { "@$it" }
    if (tags.isEmpty()) {
        EmptyState(T("No tags yet."), Icons.AutoMirrored.Outlined.Label)
        return
    }
    LazyColumn {
        item {
            Text(
                T("Type @name in a task to tag it. Click a tag to see its tasks."),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(16.dp),
            )
        }
        if (picked.isNotEmpty()) {
            item {
                Row(Modifier.padding(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { state.show("query:$query") }) { Text(T("Show") + " " + query) }
                    OutlinedButton(onClick = { state.organize = Organize.NewFilter(query) }) { Text(T("Save filter")) }
                }
            }
        }
        items(tags, key = { it.name }) { tag ->
            var menu by remember { mutableStateOf(false) }
            ListItem(
                leadingContent = {
                    Checkbox(checked = tag.name in picked, onCheckedChange = { on -> picked = if (on) picked + tag.name else picked - tag.name })
                },
                headlineContent = { Text("@" + tag.name) },
                supportingContent = { Text(T("{count} open", "count" to tag.count.toString())) },
                trailingContent = {
                    Box {
                        IconButton(onClick = { menu = true }) { Icon(Icons.Filled.MoreVert, T("More")) }
                        DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                            DropdownMenuItem(text = { Text(T("Rename tag")) }, onClick = { menu = false; state.organize = Organize.RenameTag(tag.name) })
                            DropdownMenuItem(text = { Text(T("Remove this tag from all tasks")) }, onClick = { menu = false; state.deleteTag(tag.name) })
                        }
                    }
                },
                modifier = Modifier.clickable { state.show("tag:" + tag.name) },
            )
        }
    }
}

@Composable
fun EmptyState(text: String, icon: androidx.compose.ui.graphics.vector.ImageVector) {
    Box(Modifier.fillMaxWidth().padding(top = 80.dp, start = 24.dp, end = 24.dp), contentAlignment = Alignment.TopCenter) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Icon(icon, null, Modifier.size(56.dp), tint = MaterialTheme.colorScheme.primary.copy(alpha = 0.5f))
            Spacer(Modifier.height(12.dp))
            Text(text, style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}
