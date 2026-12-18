package app.dolisty.ui

import android.content.ClipboardManager
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.automirrored.filled.Redo
import androidx.compose.material.icons.automirrored.filled.Sort
import androidx.compose.material.icons.automirrored.filled.Undo
import androidx.compose.material.icons.automirrored.outlined.Notes
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Archive
import androidx.compose.material.icons.outlined.Block
import androidx.compose.material.icons.outlined.HourglassEmpty
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Unarchive
import androidx.compose.material.icons.outlined.Alarm
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.BarChart
import androidx.compose.material.icons.outlined.CalendarMonth
import androidx.compose.material.icons.outlined.CalendarViewMonth
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.ContentPaste
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.outlined.EmojiEvents
import androidx.compose.material.icons.outlined.FilterList
import androidx.compose.material.icons.outlined.Flag
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.GridView
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.outlined.Inbox
import androidx.compose.material.icons.automirrored.outlined.Label
import androidx.compose.material.icons.outlined.LibraryAddCheck
import androidx.compose.material.icons.outlined.LocationOn
import androidx.compose.material.icons.outlined.Palette
import androidx.compose.material.icons.outlined.Checklist
import androidx.compose.material.icons.outlined.Print
import androidx.compose.material.icons.outlined.Delete
import androidx.compose.material.icons.outlined.Repeat
import androidx.compose.material.icons.outlined.Sell
import androidx.compose.material.icons.outlined.TaskAlt
import androidx.compose.material.icons.outlined.Timer
import androidx.compose.material.icons.outlined.Today
import androidx.compose.material.icons.outlined.ViewKanban
import androidx.compose.material.icons.outlined.ViewTimeline
import androidx.compose.material.icons.outlined.WbSunny
import androidx.compose.material.icons.outlined.WbTwilight
import androidx.compose.material.icons.outlined.Widgets
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberDrawerState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.dolisty.R
import app.dolisty.core.Column as BoardColumnData
import app.dolisty.core.ListItem
import app.dolisty.core.TaskRow
import kotlinx.coroutines.launch

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ListScreen(state: AppState) {
    val drawer = rememberDrawerState(DrawerValue.Closed)
    val scope = rememberCoroutineScope()
    val snackbar = remember { SnackbarHostState() }
    val rev = state.rev
    val lists = remember(rev) { state.core.lists() }
    val searching = state.search
    val listId = state.listId
    val page = listId.startsWith("page:")

    LaunchedEffect(Unit) {
        if (state.drawerFirst) {
            state.drawerFirst = false
            drawer.open()
        }
    }
    LaunchedEffect(state.message) {
        state.message?.let {
            snackbar.showSnackbar(it)
            state.message = null
        }
    }

    ModalNavigationDrawer(
        drawerState = drawer,
        drawerContent = {
            ModalDrawerSheet {
                Drawer(state, lists) {
                    state.show(it)
                    scope.launch { drawer.close() }
                }
            }
        },
    ) {
        Scaffold(
            topBar = {
                if (searching != null) {
                    TopAppBar(
                        title = {
                            TextField(
                                value = searching,
                                onValueChange = { state.search = it },
                                placeholder = { Text(stringResource(R.string.search_hint)) },
                                singleLine = true,
                                colors = TextFieldDefaults.colors(
                                    focusedContainerColor = Color.Transparent,
                                    unfocusedContainerColor = Color.Transparent,
                                ),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        },
                        navigationIcon = {
                            IconButton(onClick = { state.search = null }) {
                                Icon(Icons.Filled.Close, stringResource(R.string.close))
                            }
                        },
                    )
                } else {
                    TopAppBar(
                        title = { Text(state.listName(listId), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                        navigationIcon = {
                            IconButton(onClick = { scope.launch { drawer.open() } }) {
                                Icon(Icons.Filled.Menu, stringResource(R.string.lists))
                            }
                        },
                        actions = {
                            if (listId == "today") {
                                IconButton(onClick = { state.planning = true }) { Icon(Icons.Outlined.WbSunny, T("Plan my day")) }
                            }
                            if (!page) {
                                IconButton(onClick = { state.search = "" }) {
                                    Icon(Icons.Filled.Search, stringResource(R.string.search))
                                }
                                OptionsMenu(state, listId)
                            }
                            IconButton(onClick = { state.open(Screen.Settings) }) {
                                Icon(Icons.Filled.Settings, stringResource(R.string.settings))
                            }
                        },
                        colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background),
                    )
                }
            },
            snackbarHost = { SnackbarHost(snackbar) },
        ) { padding ->
            Box(Modifier.padding(padding).fillMaxSize().imePadding()) {
                if (page && searching == null) {
                    PageContent(state, listId)
                } else {
                    TasksArea(state, listId, searching)
                }
            }
        }
    }
}

/** One list's tasks, under the view switch, Group by, Sort by and quick add (or the bulk actions while tasks are picked). */
@Composable
private fun TasksArea(state: AppState, listId: String, searching: String?) {
    val rev = state.rev
    val look = remember(rev, listId) { state.look(listId) }
    val showCompleted = look.showCompleted
    val id = if (searching != null) "search:$searching" else listId
    val isProject = listId.startsWith("project:")
    val mode = if (searching == null && listId != "logbook") look.mode else "list"
    val board = mode == "board"
    val group = if (board) (if (isProject) "section" else look.boardGroup) else look.group
    val columns = remember(rev, id, group, look.sort, showCompleted, board) {
        if (mode == "list" || board) state.core.columns(id, group, look.sort, showCompleted, board) else emptyList()
    }
    var selecting by remember(listId) { mutableStateOf(false) }
    var selection by remember(listId) { mutableStateOf(setOf<String>()) }
    fun endSelecting() {
        selecting = false
        selection = emptySet()
    }

    Column(Modifier.fillMaxSize()) {
        Surface(tonalElevation = 0.dp, color = MaterialTheme.colorScheme.background) {
            Column {
                if (listId != "logbook" && searching == null) {
                    Controls(state, listId, look, mode, selecting) {
                        if (selecting) endSelecting() else selecting = true
                    }
                }
                if (selecting) {
                    BulkBar(state, selection, done = { endSelecting() })
                } else if (listId != "logbook" && searching == null && !listId.startsWith("query:") && !listId.startsWith("search:")) {
                    QuickAdd(state, listId, parentId = null, text = state.quickText, onText = { state.quickText = it }, top = true)
                }
                HorizontalDivider()
                val archivedProject = if (isProject && searching == null) remember(rev, listId) { state.core.projectArchived(listId.removePrefix("project:")) } else false
                if (archivedProject) {
                    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Outlined.Archive, null, Modifier.size(16.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
                        Spacer(Modifier.width(8.dp))
                        Text(
                            T("This project is archived: its tasks stay out of the other lists and do not remind."),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(onClick = { state.archiveProject(listId.removePrefix("project:"), false) }) { Text(T("Unarchive project")) }
                    }
                }
            }
        }
        Box(Modifier.weight(1f)) {
            when (mode) {
                "board" -> BoardView(state, listId, columns)
                "calendar" -> CalendarView(state, listId, showCompleted)
                "matrix" -> MatrixView(state, listId)
                "timeline" -> TimelineView(state, listId)
                else -> if (columns.isEmpty()) {
                    EmptyState(
                        stringResource(if (searching != null) R.string.empty_search else R.string.empty_list),
                        if (searching != null) Icons.Filled.Search else Icons.Outlined.TaskAlt,
                    )
                } else {
                    TaskList(
                        state, columns,
                        manual = look.sort == "default" && searching == null,
                        selecting = selecting,
                        selection = selection,
                        onSelect = { rowId -> selection = if (rowId in selection) selection - rowId else selection + rowId },
                        startSelecting = { rowId ->
                            selecting = true
                            selection = setOf(rowId)
                        },
                    )
                }
            }
        }
    }
}

private val modes: List<Triple<String, String, ImageVector>>
    @Composable get() = listOf(
        Triple("list", T("List"), Icons.AutoMirrored.Filled.List),
        Triple("board", T("Board"), Icons.Outlined.ViewKanban),
        Triple("calendar", T("Calendar"), Icons.Outlined.CalendarViewMonth),
        Triple("matrix", T("Matrix"), Icons.Outlined.GridView),
        Triple("timeline", T("Timeline"), Icons.Outlined.ViewTimeline),
    )

/** List, Board, Calendar, Matrix, Timeline; Group by and Sort by; Select for the bulk actions. */
@Composable
private fun Controls(state: AppState, listId: String, look: ListLook, mode: String, selecting: Boolean, onSelect: () -> Unit) {
    val isProject = listId.startsWith("project:")
    val grouping = mode == "list" || (mode == "board" && !isProject)
    val sorting = mode == "list" || mode == "board"
    // Group by and Sort by offer the same choices (None and Default aside).
    val shared = buildList {
        add("date" to T("Date"))
        add("project" to T("Project"))
        if (isProject) add("section" to T("Section"))
        add("priority" to T("Priority"))
        add("name" to T("Name"))
    }
    val groupChoices = shared + ("none" to T("None"))
    val sortChoices = listOf("default" to T("Default")) + shared
    Row(
        Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 12.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            Modifier.background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.07f), CircleShape).padding(2.dp),
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            for ((key, label, icon) in modes) {
                val active = look.mode == key
                Row(
                    Modifier
                        .background(if (active) MaterialTheme.colorScheme.primary else Color.Transparent, CircleShape)
                        .clickable { state.saveLook(listId, look.copy(mode = key)) }
                        .padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(icon, label, Modifier.size(18.dp), tint = if (active) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface)
                    if (active) {
                        Spacer(Modifier.width(4.dp))
                        Text(label, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onPrimary, maxLines = 1)
                    }
                }
            }
        }
        if (grouping) {
            Dropdown(groupChoices.firstOrNull { it.first == look.group }?.second ?: look.group, Icons.Outlined.Widgets, T("Group by"), groupChoices) {
                state.saveLook(listId, look.copy(group = it))
            }
        }
        val colourChoices = listOf("project" to T("Project"), "priority" to T("Priority"))
        Dropdown(if (state.colourByPriority) T("Priority") else T("Project"), Icons.Outlined.Palette, T("Color by"), colourChoices) {
            state.setColourByPriority(it == "priority")
        }
        if (sorting) {
            Dropdown(sortChoices.firstOrNull { it.first == look.sort }?.second ?: look.sort, Icons.AutoMirrored.Filled.Sort, T("Sort by"), sortChoices) {
                state.saveLook(listId, look.copy(sort = it))
            }
        }
        if (mode == "list") {
            TextButton(onClick = onSelect) {
                Icon(Icons.Outlined.LibraryAddCheck, null, Modifier.size(18.dp))
                Spacer(Modifier.width(4.dp))
                Text(if (selecting) T("Done") else T("Select"))
            }
        }
    }
}

@Composable
private fun Dropdown(title: String, icon: ImageVector, help: String, choices: List<Pair<String, String>>, pick: (String) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        Row(
            Modifier
                .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.07f), CircleShape)
                .clickable { open = true }
                .padding(start = 10.dp, end = 6.dp, top = 6.dp, bottom = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(icon, help, Modifier.size(16.dp))
            Spacer(Modifier.width(4.dp))
            Text(title, style = MaterialTheme.typography.labelLarge, maxLines = 1)
            Icon(Icons.Filled.ArrowDropDown, null, Modifier.size(18.dp))
        }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            Text(help, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp))
            for ((key, label) in choices) {
                DropdownMenuItem(text = { Text(label) }, onClick = { open = false; pick(key) })
            }
        }
    }
}

/** The rest of a list's options: completed tasks, paste, undo, the project or filter. */
@Composable
private fun OptionsMenu(state: AppState, listId: String) {
    var open by remember { mutableStateOf(false) }
    val context = LocalContext.current
    val notUnderstood = stringResource(R.string.not_understood)
    val look = remember(state.rev, listId) { state.look(listId) }
    val undo = remember(state.rev) { state.core.undoInfo() }
    Box {
        IconButton(onClick = { open = true }) { Icon(Icons.Filled.MoreVert, T("More")) }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(T("Show completed")) },
                leadingIcon = { Checkbox(checked = look.showCompleted, onCheckedChange = null) },
                onClick = {
                    state.saveLook(listId, look.copy(showCompleted = !look.showCompleted))
                    open = false
                },
            )
            if (listId != "logbook") {
                DropdownMenuItem(
                    text = { Text(T("Add pasted tasks")) },
                    leadingIcon = { Icon(Icons.Outlined.ContentPaste, null) },
                    onClick = {
                        open = false
                        val clip = context.getSystemService(ClipboardManager::class.java)?.primaryClip
                        val text = clip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(context)?.toString() ?: ""
                        if (state.core.addPasted(text, listId, null) > 0u) state.changed() else state.toast(notUnderstood)
                    },
                )
            }
            DropdownMenuItem(
                text = { Text(T("Print or save as PDF…")) },
                leadingIcon = { Icon(Icons.Outlined.Print, null) },
                onClick = {
                    open = false
                    printList(context, state, listId, look.showCompleted, state.listName(listId))
                },
            )
            HorizontalDivider()
            DropdownMenuItem(
                text = { Text(T("Undo")) }, enabled = undo.canUndo,
                leadingIcon = { Icon(Icons.AutoMirrored.Filled.Undo, null) },
                onClick = { open = false; state.undo() },
            )
            DropdownMenuItem(
                text = { Text(T("Redo")) }, enabled = undo.canRedo,
                leadingIcon = { Icon(Icons.AutoMirrored.Filled.Redo, null) },
                onClick = { open = false; state.redo() },
            )
            if (listId.startsWith("project:")) {
                val pid = listId.removePrefix("project:")
                HorizontalDivider()
                DropdownMenuItem(text = { Text(T("Add section")) }, onClick = { open = false; state.organize = Organize.NewSection(pid) })
                DropdownMenuItem(text = { Text(T("Edit")) }, leadingIcon = { Icon(Icons.Outlined.Edit, null) }, onClick = { open = false; state.organize = Organize.EditProject(pid) })
                DropdownMenuItem(text = { Text(T("Save as template")) }, onClick = {
                    open = false
                    state.saveTemplate("project", pid, state.data.project(pid)?.name ?: "")
                })
                DropdownMenuItem(text = { Text(T("Share project…")) }, onClick = { open = false; state.sharing = pid })
                DropdownMenuItem(text = { Text(T("Delete project")) }, leadingIcon = { Icon(Icons.Filled.Delete, null) }, onClick = { open = false; state.deleteProject(pid) })
            }
            if (listId.startsWith("filter:")) {
                HorizontalDivider()
                DropdownMenuItem(text = { Text(T("Edit filter")) }, onClick = { open = false; state.organize = Organize.EditFilter(listId.removePrefix("filter:")) })
                DropdownMenuItem(text = { Text(T("Delete filter")) }, onClick = {
                    open = false
                    state.remove("filter", listId.removePrefix("filter:"), T("Delete filter"))
                })
            }
            if (listId.startsWith("query:")) {
                HorizontalDivider()
                DropdownMenuItem(text = { Text(T("Save filter")) }, onClick = { open = false; state.organize = Organize.NewFilter(listId.removePrefix("query:")) })
            }
        }
    }
}

@Composable
private fun TaskList(
    state: AppState,
    columns: List<BoardColumnData>,
    manual: Boolean,
    selecting: Boolean,
    selection: Set<String>,
    onSelect: (String) -> Unit,
    startSelecting: (String) -> Unit,
) {
    LazyColumn(contentPadding = PaddingValues(bottom = 24.dp), modifier = Modifier.fillMaxSize()) {
        for (column in columns) {
            if (column.title.isNotEmpty()) {
                item(key = "h:" + column.key) { ColumnHeading(state, column) }
            }
            val tasks = column.tasks
            items(tasks, key = { column.key + ":" + it.id }) { row ->
                val i = tasks.indexOf(row)
                if (selecting) {
                    TaskRowView(state, row, selected = row.id in selection, onOpen = { onSelect(row.id) }, compact = state.compactList)
                } else {
                    SwipeRow(
                        state, row,
                        moveUp = if (manual && i > 0) ({ if (state.core.reorder(row.id, tasks[i - 1].id)) state.changed() }) else null,
                        moveDown = if (manual && i < tasks.size - 1) ({
                            if (state.core.reorder(row.id, tasks.getOrNull(i + 2)?.id)) state.changed()
                        }) else null,
                        startSelecting = { startSelecting(row.id) },
                    )
                }
            }
        }
    }
}

@Composable
private fun ColumnHeading(state: AppState, column: BoardColumnData) {
    Row(
        Modifier
            .fillMaxWidth()
            .padding(start = 16.dp, end = 4.dp, top = 12.dp)
            .dropTarget { id -> if (column.target.isNotEmpty() && state.core.dropOn(id, column.target)) state.changed() },
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            column.title,
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold,
            color = if (column.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.weight(1f).padding(vertical = 4.dp),
        )
        SectionMenu(state, column.target)
    }
}

/** Rename or delete a section, from its heading. */
@Composable
fun SectionMenu(state: AppState, target: String) {
    if (!target.startsWith("section:") || target.length <= "section:".length) return
    val section = target.removePrefix("section:")
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }, modifier = Modifier.size(32.dp)) { Icon(Icons.Filled.MoreVert, T("More"), Modifier.size(18.dp)) }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(text = { Text(T("Rename section")) }, onClick = { open = false; state.organize = Organize.RenameSection(section) })
            DropdownMenuItem(text = { Text(T("Delete section")) }, onClick = { open = false; state.deleteSection(section) })
        }
    }
}

// -- The drawer ---------------------------------------------------------------

@Composable
private fun Drawer(state: AppState, lists: List<ListItem>, pick: (String) -> Unit) {
    val rev = state.rev
    val karma = remember(rev) { state.core.karma() }
    val data = state.data
    val counts = lists.associateBy { it.id }
    val groups = data.orderedGroups
    val undo = remember(rev) { state.core.undoInfo() }
    LazyColumn(Modifier.padding(horizontal = 12.dp)) {
        item {
            Row(Modifier.padding(start = 12.dp, top = 16.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                DolistyLogo(Modifier.weight(1f))
                IconButton(onClick = { state.undo() }, enabled = undo.canUndo) { Icon(Icons.AutoMirrored.Filled.Undo, T("Undo")) }
                IconButton(onClick = { state.redo() }, enabled = undo.canRedo) { Icon(Icons.AutoMirrored.Filled.Redo, T("Redo")) }
                AddMenu(state)
            }
            if (data.prefs.gameMode) {
                Column(Modifier.padding(horizontal = 12.dp).padding(bottom = 8.dp).clickable { pick("page:karma") }) {
                    Text(
                        stringResource(R.string.karma_line, karma.level.toString(), karma.points.toString(), karma.streak.toString()),
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Spacer(Modifier.height(4.dp))
                    LinearProgressIndicator(progress = { karma.progress }, modifier = Modifier.fillMaxWidth())
                }
            }
        }
        items(lists.filter { it.kind == "smart" }, key = { it.id }) { item ->
            DrawerRow(state, item.id, state.listName(item.id), { ListIcon(item) }, item.count.toInt(), pick)
        }
        for (g in groups) {
            val projects = data.projectsIn(g.id)
            if (g.id != "default" || projects.isNotEmpty() || groups.size == 1) {
                item(key = "g:" + g.id) { GroupHeading(state, g, single = groups.size == 1) }
                items(projects, key = { "p:" + it.id }) { p ->
                    val id = "project:" + p.id
                    DrawerRow(
                        state, id, p.name,
                        { Box(Modifier.size(12.dp).background(parseColor(p.color), CircleShape)) },
                        counts[id]?.count?.toInt() ?: 0, pick,
                    ) { close ->
                        DropdownMenuItem(text = { Text(T("Edit")) }, onClick = { close(); state.organize = Organize.EditProject(p.id) })
                        DropdownMenuItem(text = { Text(T("Add section")) }, onClick = { close(); state.organize = Organize.NewSection(p.id) })
                        if (groups.size > 1) {
                            for (other in groups.filter { it.id != (p.parentId ?: "default") }) {
                                DropdownMenuItem(text = { Text(T("Move to group") + ": " + other.name) }, onClick = {
                                    close()
                                    state.patch("project", p.id, mapOf("parentId" to other.id), T("Move project"))
                                })
                            }
                        }
                        DropdownMenuItem(text = { Text(T("Save as template")) }, onClick = { close(); state.saveTemplate("project", p.id, p.name) })
                        DropdownMenuItem(text = { Text(T("Archive project")) }, leadingIcon = { Icon(Icons.Outlined.Archive, null) }, onClick = { close(); state.archiveProject(p.id, true) })
                        DropdownMenuItem(text = { Text(T("Delete project")) }, onClick = { close(); state.deleteProject(p.id) })
                    }
                }
            }
        }
        val archived = lists.filter { it.kind == "archived" }
        if (archived.isNotEmpty()) {
            item(key = "archived") {
                Column {
                    HorizontalDivider(Modifier.padding(vertical = 6.dp))
                    Row(
                        Modifier.fillMaxWidth().height(36.dp).clickable { state.showArchived = !state.showArchived },
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            T("Archived projects") + " (" + archived.size + ")",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.weight(1f).padding(start = 16.dp),
                        )
                        Icon(
                            if (state.showArchived) Icons.Filled.KeyboardArrowDown else Icons.AutoMirrored.Filled.KeyboardArrowRight,
                            null,
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }
            if (state.showArchived) {
                items(archived, key = { "a:" + it.id }) { item ->
                    DrawerRow(
                        state, item.id, item.name,
                        { Box(Modifier.size(12.dp).background(parseColor(item.color).copy(alpha = 0.5f), CircleShape)) },
                        0, pick,
                    ) { close ->
                        val pid = item.id.removePrefix("project:")
                        DropdownMenuItem(text = { Text(T("Unarchive project")) }, leadingIcon = { Icon(Icons.Outlined.Unarchive, null) }, onClick = { close(); state.archiveProject(pid, false) })
                        DropdownMenuItem(text = { Text(T("Delete project")) }, onClick = { close(); state.deleteProject(pid) })
                    }
                }
            }
        }
        item(key = "filters") {
            Heading(T("Filters")) { state.organize = Organize.NewFilter("") }
        }
        items(data.filters, key = { "f:" + it.id }) { f ->
            val id = "filter:" + f.id
            DrawerRow(state, id, f.name, { Icon(Icons.Outlined.FilterList, null, tint = parseColor(f.color)) }, counts[id]?.count?.toInt() ?: 0, pick) { close ->
                DropdownMenuItem(text = { Text(T("Edit filter")) }, onClick = { close(); state.organize = Organize.EditFilter(f.id) })
                DropdownMenuItem(text = { Text(T("Delete filter")) }, onClick = { close(); state.remove("filter", f.id, T("Delete filter")) })
            }
        }
        item(key = "tags") { Heading(T("Tags"), null) }
        items(lists.filter { it.kind == "tag" }, key = { it.id }) { item ->
            DrawerRow(state, item.id, item.name, { Icon(Icons.AutoMirrored.Outlined.Label, null, tint = MaterialTheme.colorScheme.tertiary) }, item.count.toInt(), pick) { close ->
                DropdownMenuItem(text = { Text(T("Rename tag")) }, onClick = { close(); state.organize = Organize.RenameTag(item.name) })
                DropdownMenuItem(text = { Text(T("Remove this tag from all tasks")) }, onClick = { close(); state.deleteTag(item.name) })
            }
        }
        item(key = "page:tags") {
            DrawerRow(state, "page:tags", T("Tags"), { Icon(Icons.Outlined.Sell, null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }, 0, pick)
            HorizontalDivider(Modifier.padding(vertical = 8.dp))
        }
        val pages = buildList {
            add(Triple("page:focus", if (Focus.active) T("Focus") + " " + mmss(Focus.left(state)) else T("Focus"), Icons.Outlined.Timer))
            add(Triple("page:review", if (state.core.reviewDue()) T("Weekly review") + " •" else T("Weekly review"), Icons.Outlined.Checklist))
            add(Triple("page:habits", T("Habits"), Icons.Outlined.Repeat))
            if (data.prefs.gameMode) add(Triple("page:karma", T("Karma & Activity"), Icons.Outlined.EmojiEvents))
            add(Triple("page:stats", T("Statistics"), Icons.Outlined.BarChart))
            add(Triple("page:templates", T("Templates"), Icons.Outlined.ContentCopy))
            add(Triple("page:assistant", T("Assistant"), Icons.Outlined.AutoAwesome))
            add(Triple("page:history", T("History Log"), Icons.Outlined.History))
            add(Triple("page:trash", T("Trash"), Icons.Outlined.Delete))
        }
        items(pages, key = { it.first }) { (id, name, icon) ->
            DrawerRow(state, id, name, { Icon(icon, null, tint = MaterialTheme.colorScheme.primary) }, 0, pick)
        }
        item { Spacer(Modifier.height(24.dp)) }
    }
}

@Composable
private fun AddMenu(state: AppState) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) { Icon(Icons.Outlined.Add, T("Add project")) }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(text = { Text(T("New project")) }, onClick = { open = false; state.organize = Organize.NewProject("default") })
            DropdownMenuItem(text = { Text(T("New project group")) }, onClick = { open = false; state.organize = Organize.NewGroup })
            DropdownMenuItem(text = { Text(T("New filter")) }, onClick = { open = false; state.organize = Organize.NewFilter("") })
        }
    }
}

@Composable
private fun GroupHeading(state: AppState, g: DGroup, single: Boolean) {
    var open by remember { mutableStateOf(false) }
    Column {
        HorizontalDivider(Modifier.padding(vertical = 6.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                if (single) T("Projects") else g.name,
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.weight(1f).padding(start = 16.dp),
            )
            Box {
                IconButton(onClick = { open = true }, modifier = Modifier.size(36.dp)) { Icon(Icons.Filled.MoreVert, g.name, Modifier.size(18.dp)) }
                DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                    DropdownMenuItem(text = { Text(T("New project here")) }, onClick = { open = false; state.organize = Organize.NewProject(g.id) })
                    DropdownMenuItem(text = { Text(T("Rename group")) }, onClick = { open = false; state.organize = Organize.RenameGroup(g.id) })
                    if (g.id != "default") {
                        DropdownMenuItem(text = { Text(T("Delete group")) }, onClick = { open = false; state.remove("group", g.id, T("Delete group")) })
                    }
                }
            }
        }
    }
}

@Composable
private fun Heading(title: String, add: (() -> Unit)?) {
    Column {
        HorizontalDivider(Modifier.padding(vertical = 6.dp))
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.height(36.dp)) {
            Text(title, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f).padding(start = 16.dp))
            if (add != null) IconButton(onClick = add, modifier = Modifier.size(36.dp)) { Icon(Icons.Outlined.Add, title, Modifier.size(18.dp)) }
        }
    }
}

/** A list in the drawer; a long press opens its menu, when it has one. */
@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun DrawerRow(
    state: AppState,
    id: String,
    name: String,
    icon: @Composable () -> Unit,
    count: Int,
    pick: (String) -> Unit,
    menu: (@Composable (close: () -> Unit) -> Unit)? = null,
) {
    var open by remember { mutableStateOf(false) }
    val selected = state.listId == id
    Box {
        Row(
            Modifier
                .fillMaxWidth()
                .height(48.dp)
                .background(if (selected) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent, RoundedCornerShape(24.dp))
                .combinedClickable(onClick = { pick(id) }, onLongClick = if (menu != null) ({ open = true }) else null)
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(Modifier.size(24.dp), contentAlignment = Alignment.Center) { icon() }
            Spacer(Modifier.width(12.dp))
            Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge, modifier = Modifier.weight(1f))
            if (count > 0) Text(count.toString(), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        if (menu != null) {
            DropdownMenu(expanded = open, onDismissRequest = { open = false }) { menu { open = false } }
        }
    }
}

@Composable
private fun ListIcon(item: ListItem) {
    val icon: ImageVector = when (item.id) {
        "inbox" -> Icons.Outlined.Inbox
        "today" -> Icons.Outlined.Today
        "upcoming" -> Icons.Outlined.CalendarMonth
        "someday" -> Icons.Outlined.WbTwilight
        else -> Icons.Outlined.TaskAlt
    }
    Icon(icon, null, tint = if (item.color.isNotEmpty()) parseColor(item.color) else MaterialTheme.colorScheme.onSurfaceVariant)
}

@Composable
fun listName(item: ListItem): String = when (item.id) {
    "inbox" -> stringResource(R.string.list_inbox)
    "today" -> stringResource(R.string.list_today)
    "upcoming" -> stringResource(R.string.list_upcoming)
    "someday" -> stringResource(R.string.list_someday)
    "logbook" -> stringResource(R.string.list_logbook)
    else -> item.name
}

// -- Task rows ----------------------------------------------------------------

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SwipeRow(state: AppState, row: TaskRow, moveUp: (() -> Unit)?, moveDown: (() -> Unit)?, startSelecting: () -> Unit) {
    val swipe = rememberSwipeToDismissBoxState(
        confirmValueChange = { value ->
            when (value) {
                SwipeToDismissBoxValue.StartToEnd -> {
                    state.toggle(row.id)
                    false
                }
                SwipeToDismissBoxValue.EndToStart -> {
                    state.delete(row.id)
                    false
                }
                else -> false
            }
        },
    )
    SwipeToDismissBox(
        state = swipe,
        backgroundContent = {
            val toRight = swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd
            Box(
                Modifier.fillMaxSize().background(if (toRight) Color(0xFF1E9E6A) else MaterialTheme.colorScheme.error).padding(horizontal = 20.dp),
                contentAlignment = if (toRight) Alignment.CenterStart else Alignment.CenterEnd,
            ) {
                Icon(if (toRight) Icons.Filled.Check else Icons.Filled.Delete, null, tint = Color.White)
            }
        },
    ) {
        TaskRowView(state, row, moveUp = moveUp, moveDown = moveDown, startSelecting = startSelecting, compact = state.compactList)
    }
}

/**
 * A task in a list: the round checkbox in its priority's colour, the title,
 * and a line of what it has. A tap opens it, a long press shows its menu.
 * With [selected] set the row picks instead.
 */
@OptIn(ExperimentalFoundationApi::class)
@Composable
fun TaskRowView(
    state: AppState,
    row: TaskRow,
    selected: Boolean? = null,
    onOpen: (() -> Unit)? = null,
    moveUp: (() -> Unit)? = null,
    moveDown: (() -> Unit)? = null,
    startSelecting: (() -> Unit)? = null,
    showCollapser: Boolean = true,
    /** The checkbox follows the color switch; false keeps the priority (the task screen's subtasks). */
    switched: Boolean = true,
    /** One line: the title, then the date and the project's dot (Settings → Compact mode). */
    compact: Boolean = false,
) {
    var menu by remember { mutableStateOf(false) }
    val pad = if (compact) 5.dp else 10.dp
    Box {
        Row(
            Modifier
                .fillMaxWidth()
                .background(
                    if (selected == true) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.background,
                )
                .combinedClickable(
                    onClick = { (onOpen ?: { state.openTask(row.id) })() },
                    onLongClick = if (selected == null) ({ menu = true }) else null,
                )
                .padding(start = (16 + row.depth.toInt() * 24).dp, end = 8.dp, top = pad, bottom = pad),
            verticalAlignment = if (compact) Alignment.CenterVertically else Alignment.Top,
        ) {
            if (selected != null) {
                Checkbox(checked = selected, onCheckedChange = { (onOpen ?: {})() }, modifier = Modifier.size(24.dp))
                Spacer(Modifier.width(12.dp))
            }
            TaskCheck(state, row, switched)
            Spacer(Modifier.width(12.dp))
            if (compact) {
                Row(Modifier.weight(1f), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        row.title,
                        Modifier.weight(1f),
                        style = MaterialTheme.typography.bodyMedium,
                        fontWeight = if (row.isNote) FontWeight.SemiBold else FontWeight.Normal,
                        textDecoration = if (row.checked) TextDecoration.LineThrough else null,
                        color = if (row.checked || row.blockedLabel != null) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Spacer(Modifier.width(8.dp))
                    CompactMeta(row)
                }
            } else {
                Column(Modifier.weight(1f)) {
                    Text(
                        row.title,
                        style = MaterialTheme.typography.bodyLarge,
                        fontWeight = if (row.isNote) FontWeight.SemiBold else FontWeight.Normal,
                        textDecoration = if (row.checked) TextDecoration.LineThrough else null,
                        color = if (row.checked || row.blockedLabel != null) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
                    )
                    TaskMeta(row)
                }
            }
            if (showCollapser && row.subtasksTotal > 0u) {
                val what = if (row.collapsed) T("Show subtasks of {title}", "title" to row.title) else T("Hide subtasks of {title}", "title" to row.title)
                IconButton(onClick = { state.core.toggleCollapsed(row.id); state.changed() }, modifier = Modifier.size(28.dp)) {
                    Icon(if (row.collapsed) Icons.AutoMirrored.Filled.KeyboardArrowRight else Icons.Filled.KeyboardArrowDown, what, tint = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            } else {
                Spacer(Modifier.width(8.dp))
            }
        }
        TaskMenu(state, row, menu, { menu = false }, moveUp, moveDown, startSelecting)
    }
}

/** The round checkbox in the project's or the priority's color, as the color switch says; by priority alone when not [switched] (notes have none). */
@Composable
fun TaskCheck(state: AppState, row: TaskRow, switched: Boolean = true) {
    if (row.isNote) {
        Spacer(Modifier.width(22.dp))
        return
    }
    val ring = if (switched) state.checkColour(row) else if (row.priority < 4u) priorityColor(row.priority.toInt()) else null
    val color = ring ?: priorityColor(4)
    Box(
        Modifier
            .padding(top = 1.dp)
            .size(22.dp)
            .border(2.dp, color, CircleShape)
            .background(if (row.checked) color else color.copy(alpha = if (ring != null) 0.12f else 0f), CircleShape)
            .clickable { state.toggle(row.id) },
        contentAlignment = Alignment.Center,
    ) {
        if (row.checked) Icon(Icons.Filled.Check, stringResource(R.string.done), tint = Color.White, modifier = Modifier.size(14.dp))
    }
}

/** In a compact row, after the title: the date (or deadline), a repeat mark and the project's dot. */
@Composable
private fun CompactMeta(row: TaskRow) {
    val small = MaterialTheme.typography.labelSmall
    val muted = MaterialTheme.colorScheme.onSurfaceVariant
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
        val due = row.dueLabel
        if (due != null) {
            val c = if (row.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary
            Text(due, style = small, color = c, maxLines = 1)
        } else {
            row.deadlineLabel?.let {
                Icon(Icons.Outlined.Flag, T("Deadline"), Modifier.size(11.dp), tint = muted)
                Text(it, style = small, color = muted, maxLines = 1)
            }
        }
        if (row.cancelled) Icon(Icons.Outlined.Block, T("Won't do"), Modifier.size(12.dp), tint = muted)
        if (row.blockedLabel != null) Icon(Icons.Outlined.Lock, row.blockedLabel, Modifier.size(12.dp), tint = muted)
        if (row.startLabel != null) Icon(Icons.Outlined.HourglassEmpty, row.startLabel, Modifier.size(12.dp), tint = muted)
        if (row.recurring) Icon(Icons.Outlined.Repeat, stringResource(R.string.repeats), Modifier.size(12.dp), tint = muted)
        if (row.subtasksTotal > 0u) Text("${row.subtasksDone}/${row.subtasksTotal}", style = small, color = muted)
        if (row.projectName.isNotEmpty()) {
            Box(Modifier.size(7.dp).background(parseColor(row.projectColor), CircleShape))
        }
    }
}

/** What a task has, in one small line. */
@Composable
fun TaskMeta(row: TaskRow) {
    val has = row.dueLabel != null || row.projectName.isNotEmpty() || row.tags.isNotEmpty() || row.assignee != null || row.recurring ||
        row.hasLocation || row.hasNotes || row.subtasksTotal > 0u || row.deadlineLabel != null ||
        row.cancelled || row.blockedLabel != null || row.startLabel != null || row.spentLabel != null
    if (!has) return
    val small = MaterialTheme.typography.labelMedium
    val muted = MaterialTheme.colorScheme.onSurfaceVariant
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 2.dp)) {
        row.dueLabel?.let {
            val c = if (row.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary
            Icon(if (row.hasReminder) Icons.Outlined.Alarm else Icons.Outlined.CalendarMonth, null, Modifier.size(13.dp), tint = c)
            Text(it, style = small, color = c, maxLines = 1)
        }
        if (row.cancelled) {
            Icon(Icons.Outlined.Block, null, Modifier.size(13.dp), tint = muted)
            Text(T("Won't do"), style = small, color = muted, maxLines = 1)
        }
        row.blockedLabel?.let {
            Icon(Icons.Outlined.Lock, it, Modifier.size(13.dp), tint = MaterialTheme.colorScheme.tertiary)
            Text(T("Blocked"), style = small, color = MaterialTheme.colorScheme.tertiary, maxLines = 1)
        }
        row.startLabel?.let {
            Icon(Icons.Outlined.HourglassEmpty, null, Modifier.size(13.dp), tint = muted)
            Text(it, style = small, color = muted, maxLines = 1)
        }
        if (row.recurring) Icon(Icons.Outlined.Repeat, stringResource(R.string.repeats), Modifier.size(14.dp), tint = muted)
        row.deadlineLabel?.let {
            Icon(Icons.Outlined.Flag, T("Deadline"), Modifier.size(13.dp), tint = muted)
            Text(it, style = small, color = muted, maxLines = 1)
        }
        if (row.subtasksTotal > 0u) Text("${row.subtasksDone}/${row.subtasksTotal}", style = small, color = muted)
        row.spentLabel?.let {
            val c = if (row.timerRunning) MaterialTheme.colorScheme.primary else if (row.overEstimate) MaterialTheme.colorScheme.error else muted
            Icon(Icons.Outlined.Timer, T("Time spent"), Modifier.size(13.dp), tint = c)
            Text(it, style = small, color = c, maxLines = 1)
        }
        if (row.hasLocation) Icon(Icons.Outlined.LocationOn, stringResource(R.string.location), Modifier.size(14.dp), tint = muted)
        if (row.hasNotes) Icon(Icons.AutoMirrored.Outlined.Notes, null, Modifier.size(14.dp), tint = muted)
        row.assignee?.let { Text("+$it", style = small, color = MaterialTheme.colorScheme.secondary, maxLines = 1) }
        for (tag in row.tags.take(3)) Text("@$tag", style = small, color = MaterialTheme.colorScheme.tertiary, maxLines = 1)
        Spacer(Modifier.weight(1f))
        if (row.projectName.isNotEmpty()) {
            Text(row.projectName, style = small, color = muted, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Box(Modifier.size(8.dp).background(parseColor(row.projectColor), CircleShape))
        }
    }
}

/** A task's menu: done, priority, move to a project or section, focus, template, duplicate, delete. */
@Composable
fun TaskMenu(
    state: AppState,
    row: TaskRow,
    open: Boolean,
    close: () -> Unit,
    moveUp: (() -> Unit)? = null,
    moveDown: (() -> Unit)? = null,
    startSelecting: (() -> Unit)? = null,
) {
    var sub by remember { mutableStateOf<String?>(null) }
    DropdownMenu(expanded = open, onDismissRequest = { sub = null; close() }) {
        fun done() {
            sub = null
            close()
        }
        when (sub) {
            "priority" -> for (p in 1..4) {
                DropdownMenuItem(
                    text = { Text(if (p == 4) T("No priority") else T("Priority {n}", "n" to p.toString())) },
                    leadingIcon = { Icon(Icons.Outlined.Flag, null, tint = priorityColor(p)) },
                    onClick = { done(); if (state.core.setPriority(row.id, p.toUByte())) state.changed() },
                )
            }
            "move" -> {
                DropdownMenuItem(text = { Text(stringResource(R.string.list_inbox)) }, onClick = { done(); state.moveTo(row.id, null, null) })
                val d = state.data
                for (g in d.orderedGroups) for (p in d.projectsIn(g.id)) {
                    DropdownMenuItem(
                        text = { Text(p.name) },
                        leadingIcon = { Box(Modifier.size(10.dp).background(parseColor(p.color), CircleShape)) },
                        onClick = { done(); state.moveTo(row.id, p.id, null) },
                    )
                    for (s in d.sectionsOf(p.id)) {
                        DropdownMenuItem(text = { Text("    " + s.name) }, onClick = { done(); state.moveTo(row.id, p.id, s.id) })
                    }
                }
            }
            else -> {
                DropdownMenuItem(text = { Text(stringResource(R.string.done)) }, leadingIcon = { Icon(Icons.Filled.Check, null) }, onClick = { done(); state.toggle(row.id) })
                if (!row.checked && !row.isNote) {
                    DropdownMenuItem(text = { Text(T("Won't do")) }, leadingIcon = { Icon(Icons.Outlined.Block, null) }, onClick = { done(); state.cancel(row.id) })
                }
                DropdownMenuItem(text = { Text(T("Priority")) }, leadingIcon = { Icon(Icons.Outlined.Flag, null) }, onClick = { sub = "priority" })
                DropdownMenuItem(text = { Text(T("Move to")) }, leadingIcon = { Icon(Icons.Outlined.Folder, null) }, onClick = { sub = "move" })
                if (moveUp != null) DropdownMenuItem(text = { Text(T("Move up")) }, onClick = { done(); moveUp() })
                if (moveDown != null) DropdownMenuItem(text = { Text(T("Move down")) }, onClick = { done(); moveDown() })
                DropdownMenuItem(text = { Text(T("Focus on this")) }, leadingIcon = { Icon(Icons.Outlined.Timer, null) }, onClick = {
                    done()
                    Focus.focusOn(state, row.id)
                })
                DropdownMenuItem(text = { Text(T("Save as template")) }, onClick = { done(); state.saveTemplate("task", row.id, row.title) })
                DropdownMenuItem(text = { Text(stringResource(R.string.duplicate)) }, leadingIcon = { Icon(Icons.Outlined.ContentCopy, null) }, onClick = {
                    done()
                    state.core.duplicate(row.id)?.let { state.changed(); state.openTask(it) }
                })
                if (startSelecting != null) {
                    DropdownMenuItem(text = { Text(T("Select")) }, leadingIcon = { Icon(Icons.Outlined.LibraryAddCheck, null) }, onClick = { done(); startSelecting() })
                }
                DropdownMenuItem(text = { Text(stringResource(R.string.delete)) }, leadingIcon = { Icon(Icons.Filled.Delete, null) }, onClick = {
                    done()
                    state.delete(row.id)
                })
            }
        }
    }
}

/** One change to every picked task: complete, date, priority, move, delete. Undo takes it back as one. */
@Composable
private fun BulkBar(state: AppState, selection: Set<String>, done: () -> Unit) {
    var menu by remember { mutableStateOf<String?>(null) }
    fun apply(action: String) {
        menu = null
        if (state.core.bulk(selection.toList(), action) > 0u) {
            state.changed()
            if (action == "complete") done()
        }
    }
    val enabled = selection.isNotEmpty()
    Row(
        Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(T("{n} selected", "n" to selection.size.toString()), style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
        IconButton(onClick = { apply("complete") }, enabled = enabled) { Icon(Icons.Outlined.TaskAlt, T("Complete")) }
        IconButton(onClick = { apply("cancel"); done() }, enabled = enabled) { Icon(Icons.Outlined.Block, T("Won't do")) }
        Box {
            IconButton(onClick = { menu = "date" }, enabled = enabled) { Icon(Icons.Outlined.CalendarMonth, T("Date")) }
            DropdownMenu(expanded = menu == "date", onDismissRequest = { menu = null }) {
                DropdownMenuItem(text = { Text(T("Today")) }, onClick = { apply("date:" + today()) })
                DropdownMenuItem(text = { Text(T("Tomorrow")) }, onClick = { apply("date:" + addDays(today(), 1)) })
                DropdownMenuItem(text = { Text(T("Next week")) }, onClick = { apply("date:" + addDays(today(), 7)) })
                DropdownMenuItem(text = { Text(stringResource(R.string.list_someday)) }, onClick = { apply("someday") })
                DropdownMenuItem(text = { Text(T("No date")) }, onClick = { apply("date:") })
            }
        }
        Box {
            IconButton(onClick = { menu = "priority" }, enabled = enabled) { Icon(Icons.Outlined.Flag, T("Priority")) }
            DropdownMenu(expanded = menu == "priority", onDismissRequest = { menu = null }) {
                for (p in 1..4) {
                    DropdownMenuItem(
                        text = { Text(if (p == 4) T("No priority") else T("Priority {n}", "n" to p.toString())) },
                        leadingIcon = { Icon(Icons.Outlined.Flag, null, tint = priorityColor(p)) },
                        onClick = { apply("priority:$p") },
                    )
                }
            }
        }
        Box {
            IconButton(onClick = { menu = "move" }, enabled = enabled) { Icon(Icons.Outlined.Folder, T("Move to")) }
            DropdownMenu(expanded = menu == "move", onDismissRequest = { menu = null }) {
                DropdownMenuItem(text = { Text(stringResource(R.string.list_inbox)) }, onClick = { apply("move:/") })
                val d = state.data
                for (g in d.orderedGroups) for (p in d.projectsIn(g.id)) {
                    DropdownMenuItem(text = { Text(p.name) }, onClick = { apply("move:${p.id}/") })
                    for (s in d.sectionsOf(p.id)) {
                        DropdownMenuItem(text = { Text("    " + s.name) }, onClick = { apply("move:${p.id}/${s.id}") })
                    }
                }
            }
        }
        IconButton(onClick = {
            val ids = selection.toList()
            state.confirm = Confirm(T("Delete {n} tasks?", "n" to ids.size.toString()), button = T("Delete")) {
                if (state.core.bulk(ids, "delete") > 0u) state.changed()
                done()
            }
        }, enabled = enabled) { Icon(Icons.Filled.Delete, T("Delete the selected tasks")) }
        IconButton(onClick = done) { Icon(Icons.Filled.Close, T("Deselect")) }
    }
}
