package app.dolisty.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Notes
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Menu
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.outlined.Inbox
import androidx.compose.material.icons.outlined.CalendarMonth
import androidx.compose.material.icons.outlined.Today
import androidx.compose.material.icons.outlined.WbTwilight
import androidx.compose.material.icons.outlined.TaskAlt
import androidx.compose.material.icons.outlined.FilterList
import androidx.compose.material.icons.outlined.Label
import androidx.compose.material.icons.outlined.LocationOn
import androidx.compose.material.icons.outlined.Repeat
import androidx.compose.material.icons.outlined.Alarm
import androidx.compose.material3.DrawerValue
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalDrawerSheet
import androidx.compose.material3.ModalNavigationDrawer
import androidx.compose.material3.NavigationDrawerItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.rememberDrawerState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.dolisty.R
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
    val showCompleted = remember(rev) { state.core.preferences().showCompleted }
    val searching = state.search
    val listId = if (searching != null) "search:$searching" else state.listId
    val groups = remember(rev, listId, showCompleted) { state.core.tasks(listId, showCompleted) }
    val current = lists.firstOrNull { it.id == state.listId }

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
                    state.listId = it
                    state.search = null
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
                        title = { Text(current?.let { listName(it) } ?: stringResource(R.string.list_today)) },
                        navigationIcon = {
                            IconButton(onClick = { scope.launch { drawer.open() } }) {
                                Icon(Icons.Filled.Menu, stringResource(R.string.lists))
                            }
                        },
                        actions = {
                            IconButton(onClick = { state.search = "" }) {
                                Icon(Icons.Filled.Search, stringResource(R.string.search))
                            }
                            IconButton(onClick = { state.open(Screen.Settings) }) {
                                Icon(Icons.Filled.Settings, stringResource(R.string.settings))
                            }
                        },
                    )
                }
            },
            snackbarHost = { SnackbarHost(snackbar) },
            bottomBar = {
                if (listId != "logbook" && searching == null) {
                    QuickAdd(state, listId, parentId = null, text = state.quickText, onText = { state.quickText = it }, modifier = Modifier.imePadding())
                }
            },
        ) { padding ->
            if (groups.isEmpty()) {
                Box(Modifier.padding(padding).fillMaxSize(), contentAlignment = Alignment.Center) {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Icon(
                            Icons.Outlined.TaskAlt, null,
                            Modifier.size(56.dp),
                            tint = MaterialTheme.colorScheme.primary.copy(alpha = 0.5f),
                        )
                        Spacer(Modifier.height(12.dp))
                        Text(
                            stringResource(if (searching != null) R.string.empty_search else R.string.empty_list),
                            style = MaterialTheme.typography.bodyLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            } else {
                LazyColumn(
                    contentPadding = PaddingValues(top = padding.calculateTopPadding(), bottom = padding.calculateBottomPadding() + 8.dp),
                    modifier = Modifier.fillMaxSize(),
                ) {
                    for (g in groups) {
                        if (g.title.isNotEmpty()) {
                            item(key = "h:" + g.title) {
                                Text(
                                    g.title,
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.SemiBold,
                                    color = if (g.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
                                    modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 4.dp),
                                )
                            }
                        }
                        items(g.tasks, key = { g.title + ":" + it.id }) { row ->
                            SwipeRow(state, row)
                        }
                    }
                }
            }
        }
    }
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

@Composable
private fun Drawer(state: AppState, lists: List<ListItem>, pick: (String) -> Unit) {
    val karma = remember(state.rev) { state.core.karma() }
    LazyColumn(Modifier.padding(horizontal = 12.dp)) {
        item {
            Column(Modifier.padding(16.dp)) {
                Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineSmall, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                if (state.core.preferences().gameMode) {
                    Spacer(Modifier.height(8.dp))
                    Text(
                        stringResource(R.string.karma_line, karma.level.toString(), karma.points.toString(), karma.streak.toString()),
                        style = MaterialTheme.typography.bodySmall,
                    )
                    Spacer(Modifier.height(4.dp))
                    LinearProgressIndicator(progress = { karma.progress }, modifier = Modifier.fillMaxWidth())
                }
            }
        }
        var lastKind = ""
        for (item in lists) {
            if (item.kind != lastKind && item.kind != "smart") {
                val heading = when (item.kind) {
                    "project" -> R.string.projects
                    "filter" -> R.string.filters
                    else -> R.string.tags
                }
                item(key = "k:" + item.kind) {
                    HorizontalDivider(Modifier.padding(vertical = 8.dp))
                    Text(stringResource(heading), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(start = 16.dp, bottom = 4.dp))
                }
            }
            lastKind = item.kind
            item(key = item.id) {
                NavigationDrawerItem(
                    icon = { ListIcon(item) },
                    label = { Text(listName(item), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                    badge = { if (item.count > 0u) Text(item.count.toString()) },
                    selected = item.id == state.listId,
                    onClick = { pick(item.id) },
                )
            }
        }
    }
}

@Composable
private fun ListIcon(item: ListItem) {
    val icon: ImageVector? = when (item.id) {
        "inbox" -> Icons.Outlined.Inbox
        "today" -> Icons.Outlined.Today
        "upcoming" -> Icons.Outlined.CalendarMonth
        "someday" -> Icons.Outlined.WbTwilight
        "logbook" -> Icons.Outlined.TaskAlt
        else -> when (item.kind) {
            "filter" -> Icons.Outlined.FilterList
            "tag" -> Icons.Outlined.Label
            else -> null
        }
    }
    if (icon != null) {
        Icon(icon, null, tint = if (item.color.isNotEmpty()) parseColor(item.color) else MaterialTheme.colorScheme.onSurfaceVariant)
    } else {
        Box(Modifier.size(12.dp).background(parseColor(item.color), CircleShape))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SwipeRow(state: AppState, row: TaskRow) {
    val doneText = stringResource(R.string.toast_done)
    val againText = stringResource(R.string.toast_repeat)
    val deletedText = stringResource(R.string.toast_deleted)
    val swipe = rememberSwipeToDismissBoxState(
        confirmValueChange = { value ->
            when (value) {
                SwipeToDismissBoxValue.StartToEnd -> {
                    toggle(state, row.id, doneText, againText)
                    false
                }
                SwipeToDismissBoxValue.EndToStart -> {
                    state.core.delete(row.id)
                    state.toast(deletedText)
                    state.changed()
                    true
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
        TaskRowView(row, onToggle = { toggle(state, row.id, doneText, againText) }, onOpen = { state.openTask(row.id) })
    }
}

fun toggle(state: AppState, id: String, doneText: String, againText: String) {
    val got = state.core.toggle(id)
    if (got.completed) {
        state.toast(got.nextDue?.let { againText.format(it) } ?: doneText)
    }
    state.changed()
}

@Composable
fun TaskRowView(row: TaskRow, onToggle: () -> Unit, onOpen: () -> Unit) {
    val dark = isSystemInDarkTheme()
    Row(
        Modifier
            .fillMaxWidth()
            .background(MaterialTheme.colorScheme.surface)
            .clickable(onClick = onOpen)
            .padding(start = (16 + row.depth.toInt() * 24).dp, end = 16.dp, top = 10.dp, bottom = 10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        if (row.isNote) {
            Spacer(Modifier.width(26.dp))
        } else {
            val color = priorityColor(row.priority, dark)
            Box(
                Modifier
                    .padding(top = 1.dp)
                    .size(22.dp)
                    .border(2.dp, color, CircleShape)
                    .background(if (row.checked) color else color.copy(alpha = if (row.priority < 4u) 0.1f else 0f), CircleShape)
                    .clickable(onClick = onToggle),
                contentAlignment = Alignment.Center,
            ) {
                if (row.checked) Icon(Icons.Filled.Check, stringResource(R.string.done), tint = Color.White, modifier = Modifier.size(14.dp))
            }
            Spacer(Modifier.width(12.dp))
        }
        Column(Modifier.weight(1f)) {
            Text(
                row.title,
                style = MaterialTheme.typography.bodyLarge,
                fontWeight = if (row.isNote) FontWeight.SemiBold else FontWeight.Normal,
                textDecoration = if (row.checked) TextDecoration.LineThrough else null,
                color = if (row.checked) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
            )
            val meta = row.dueLabel != null || row.projectName.isNotEmpty() || row.tags.isNotEmpty() ||
                row.recurring || row.hasLocation || row.hasNotes || row.subtasksTotal > 0u || row.deadlineLabel != null
            if (meta) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 2.dp)) {
                    val small = MaterialTheme.typography.labelMedium
                    row.dueLabel?.let {
                        if (row.hasReminder) Icon(Icons.Outlined.Alarm, null, Modifier.size(13.dp), tint = if (row.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary)
                        Text(it, style = small, color = if (row.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.primary)
                    }
                    if (row.recurring) Icon(Icons.Outlined.Repeat, stringResource(R.string.repeats), Modifier.size(14.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    row.deadlineLabel?.let { Text("⚑ $it", style = small, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                    if (row.subtasksTotal > 0u) Text("${row.subtasksDone}/${row.subtasksTotal}", style = small, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    if (row.hasLocation) Icon(Icons.Outlined.LocationOn, stringResource(R.string.location), Modifier.size(14.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    if (row.hasNotes) Icon(Icons.AutoMirrored.Outlined.Notes, null, Modifier.size(14.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    for (tag in row.tags.take(3)) Text("@$tag", style = small, color = MaterialTheme.colorScheme.tertiary, maxLines = 1)
                    Spacer(Modifier.weight(1f))
                    if (row.projectName.isNotEmpty()) {
                        Text(row.projectName, style = small, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Box(Modifier.size(8.dp).background(parseColor(row.projectColor), CircleShape))
                    }
                }
            }
        }
    }
}
