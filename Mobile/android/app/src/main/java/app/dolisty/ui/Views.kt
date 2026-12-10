package app.dolisty.ui

import android.content.ClipData
import android.content.ClipDescription
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.draganddrop.dragAndDropSource
import androidx.compose.foundation.draganddrop.dragAndDropTarget
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ChevronLeft
import androidx.compose.material.icons.filled.ChevronRight
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Flag
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AddCircle
import androidx.compose.material.icons.outlined.ViewTimeline
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draganddrop.DragAndDropEvent
import androidx.compose.ui.draganddrop.DragAndDropTarget
import androidx.compose.ui.draganddrop.DragAndDropTransferData
import androidx.compose.ui.draganddrop.mimeTypes
import androidx.compose.ui.draganddrop.toAndroidDragEvent
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.dolisty.R
import app.dolisty.core.Column as BoardColumnData
import app.dolisty.core.TaskRow
import java.time.LocalDate
import java.time.temporal.ChronoUnit
import kotlin.math.roundToInt

// -- Dragging tasks -------------------------------------------------------------

/** A long press picks the task up, to drop on a column, a day or a box. */
@OptIn(ExperimentalFoundationApi::class)
fun Modifier.dragTask(id: String): Modifier =
    dragAndDropSource { _ -> DragAndDropTransferData(ClipData.newPlainText("task", id)) }

/** Where a dragged task can be dropped; [hover] says when one is over it. */
@OptIn(ExperimentalFoundationApi::class)
fun Modifier.dropTarget(hover: ((Boolean) -> Unit)? = null, drop: (String) -> Unit): Modifier = composed {
    val onDrop by rememberUpdatedState(drop)
    val onHover by rememberUpdatedState(hover)
    val target = remember {
        object : DragAndDropTarget {
            override fun onDrop(event: DragAndDropEvent): Boolean {
                onHover?.invoke(false)
                val clip = event.toAndroidDragEvent().clipData ?: return false
                if (clip.itemCount == 0) return false
                val id = clip.getItemAt(0).text?.toString() ?: return false
                onDrop(id)
                return true
            }

            override fun onEntered(event: DragAndDropEvent) {
                onHover?.invoke(true)
            }

            override fun onExited(event: DragAndDropEvent) {
                onHover?.invoke(false)
            }

            override fun onEnded(event: DragAndDropEvent) {
                onHover?.invoke(false)
            }
        }
    }
    dragAndDropTarget(shouldStartDragAndDrop = { it.mimeTypes().contains(ClipDescription.MIMETYPE_TEXT_PLAIN) }, target = target)
}

/** A task as a card, on a board, a calendar day or in the matrix. */
@Composable
fun TaskCard(state: AppState, row: TaskRow, modifier: Modifier = Modifier) {
    val mark = state.colourMark(row)?.let { if (row.checked) it.copy(alpha = 0.45f) else it }
    Row(
        modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(10.dp))
            .background(MaterialTheme.colorScheme.background, RoundedCornerShape(10.dp))
            // The colour switch's bar, down the card's left edge.
            .drawBehind { if (mark != null) drawRect(mark, size = Size(4.dp.toPx(), size.height)) }
            .border(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.6f), RoundedCornerShape(10.dp))
            .dragTask(row.id)
            .clickable { state.openTask(row.id) }
            .padding(10.dp),
        verticalAlignment = Alignment.Top,
    ) {
        TaskCheck(state, row)
        Spacer(Modifier.width(10.dp))
        Column(Modifier.weight(1f)) {
            Text(
                row.title,
                style = MaterialTheme.typography.bodyMedium,
                textDecoration = if (row.checked) TextDecoration.LineThrough else null,
                color = if (row.checked) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.onSurface,
            )
            TaskMeta(row)
        }
    }
}

// -- Board ----------------------------------------------------------------------

/** Columns side by side, one per section (or date, priority, project); cards are dragged between them and added at the bottom of each. */
@Composable
fun BoardView(state: AppState, listId: String, columns: List<BoardColumnData>) {
    LazyRow(
        contentPadding = PaddingValues(12.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxSize(),
    ) {
        items(columns, key = { it.key }) { BoardColumn(state, listId, it) }
        if (listId.startsWith("project:")) {
            item {
                OutlinedButton(onClick = { state.organize = Organize.NewSection(listId.removePrefix("project:")) }, modifier = Modifier.width(200.dp)) {
                    Icon(Icons.Outlined.Add, null)
                    Spacer(Modifier.width(6.dp))
                    Text(T("Add section"))
                }
            }
        }
    }
}

@Composable
private fun BoardColumn(state: AppState, listId: String, column: BoardColumnData) {
    var adding by remember { mutableStateOf(false) }
    var text by remember { mutableStateOf("") }
    var targeted by remember { mutableStateOf(false) }
    fun add() {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) {
            adding = false
            return
        }
        val id = state.core.add(trimmed, listId, null)
        if (id != null && column.target.isNotEmpty()) state.core.dropOn(id, column.target)
        text = ""
        state.changed()
    }
    Column(
        Modifier
            .width(280.dp)
            .fillMaxHeight()
            .background(
                if (targeted) MaterialTheme.colorScheme.primary.copy(alpha = 0.12f) else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.05f),
                RoundedCornerShape(14.dp),
            )
            .dropTarget({ targeted = it }) { id -> if (column.target.isNotEmpty() && state.core.dropOn(id, column.target)) state.changed() }
            .padding(10.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                column.title.ifEmpty { T("None") },
                style = MaterialTheme.typography.titleSmall,
                fontWeight = FontWeight.SemiBold,
                color = if (column.overdue) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )
            Spacer(Modifier.width(6.dp))
            Text(column.tasks.size.toString(), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Spacer(Modifier.weight(1f))
            SectionMenu(state, column.target)
            if (listId != "logbook") {
                IconButton(onClick = { adding = !adding }, modifier = Modifier.size(32.dp)) {
                    Icon(if (adding) Icons.Filled.Close else Icons.Outlined.Add, T("Add task"))
                }
            }
        }
        Spacer(Modifier.height(8.dp))
        LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.weight(1f, fill = false)) {
            items(column.tasks, key = { it.id }) { row ->
                TaskCard(
                    state, row,
                    Modifier.dropTarget { id ->
                        var moved = false
                        if (column.target.isNotEmpty()) moved = state.core.dropOn(id, column.target)
                        if (id != row.id && state.core.reorder(id, row.id)) moved = true
                        if (moved) state.changed()
                    },
                )
            }
            if (adding) {
                item {
                    OutlinedTextField(
                        value = text,
                        onValueChange = { text = it },
                        placeholder = { Text(stringResource(R.string.quick_add_hint)) },
                        singleLine = true,
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { add() }),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
    }
}

// -- Calendar -------------------------------------------------------------------

private fun minutesOf(time: String?): Int {
    val parts = (time ?: "0:0").split(":").mapNotNull { it.toIntOrNull() }
    return (parts.getOrNull(0) ?: 0) * 60 + (parts.getOrNull(1) ?: 0)
}

/**
 * The calendar: a month of days with their tasks (the picked day's listed
 * below), or a week as an hourly timetable where tasks take as long as
 * their duration. Drag a task onto a day or an hour to move it there; tap
 * an hour, or + on a day, to add there.
 */
@Composable
fun CalendarView(state: AppState, listId: String, showCompleted: Boolean) {
    var week by remember { mutableStateOf(false) }
    var anchor by remember { mutableStateOf(today()) }
    var picked by remember { mutableStateOf(today()) }
    var adding by remember { mutableStateOf<Pair<String, String?>?>(null) }
    LaunchedEffect(Unit) { CalendarFeeds.refreshIfOld(state) }
    val weekStart = remember(anchor, state.rev) { state.core.weekStart(anchor) }
    fun shift(by: Long) {
        val d = LocalDate.parse(anchor)
        anchor = (if (week) d.plusWeeks(by) else d.plusMonths(by)).toString()
    }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { shift(-1) }) { Icon(Icons.Filled.ChevronLeft, T("Earlier")) }
            TextButton(onClick = { anchor = today(); picked = anchor }) { Text(T("Today")) }
            IconButton(onClick = { shift(1) }) { Icon(Icons.Filled.ChevronRight, T("Later")) }
            Text(
                if (week) dayLong(weekStart) + " – " + dayLong(addDays(weekStart, 6)) else monthTitle(anchor),
                style = MaterialTheme.typography.titleSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            SingleChoiceSegmentedButtonRow {
                SegmentedButton(selected = !week, onClick = { week = false }, shape = SegmentedButtonDefaults.itemShape(0, 2)) { Text(T("Month")) }
                SegmentedButton(selected = week, onClick = { week = true }, shape = SegmentedButtonDefaults.itemShape(1, 2)) { Text(T("Week")) }
            }
        }
        HorizontalDivider()
        if (week) {
            WeekGrid(state, listId, weekStart, showCompleted) { day, time -> adding = day to time }
        } else {
            MonthGrid(state, listId, anchor, picked, showCompleted, { picked = it }) { adding = it to null }
        }
    }
    adding?.let { (day, time) -> AddTaskDialog(state, listId, day, time) { adding = null } }
}

@Composable
private fun MonthGrid(
    state: AppState,
    listId: String,
    anchor: String,
    picked: String,
    showCompleted: Boolean,
    pick: (String) -> Unit,
    add: (String) -> Unit,
) {
    val first = anchor.take(8) + "01"
    val start = remember(first, state.rev) { state.core.weekStart(first) }
    val days = (0 until 42).map { addDays(start, it.toLong()) }
    val tasks = remember(state.rev, start, listId, showCompleted) { state.core.calendar(listId, days[0], days[41], showCompleted) }
    val byDay = tasks.groupBy { it.dueDate ?: "" }
    val month = anchor.take(7)
    val now = today()
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 6.dp)) {
        Row(Modifier.padding(vertical = 4.dp)) {
            for (i in 0 until 7) {
                Text(weekdayShort(days[i]), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f), textAlign = androidx.compose.ui.text.style.TextAlign.Center)
            }
        }
        for (r in 0 until 6) {
            Row {
                for (c in 0 until 7) {
                    val day = days[r * 7 + c]
                    var targeted by remember(day) { mutableStateOf(false) }
                    val dayTasks = byDay[day] ?: emptyList()
                    val events = CalendarFeeds.on(day)
                    Column(
                        Modifier
                            .weight(1f)
                            .heightIn(min = 52.dp)
                            .padding(1.5.dp)
                            .background(
                                when {
                                    targeted || day == picked -> MaterialTheme.colorScheme.primary.copy(alpha = 0.14f)
                                    day.startsWith(month) -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.05f)
                                    else -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.02f)
                                },
                                RoundedCornerShape(6.dp),
                            )
                            .dropTarget({ targeted = it }) { id -> if (state.core.dropOn(id, "date:$day")) state.changed() }
                            .clickable { pick(day) }
                            .padding(3.dp),
                    ) {
                        Text(
                            dayNumber(day),
                            style = MaterialTheme.typography.labelSmall,
                            fontWeight = if (day == now) FontWeight.Bold else FontWeight.Normal,
                            color = when {
                                day == now -> MaterialTheme.colorScheme.onPrimary
                                day.startsWith(month) -> MaterialTheme.colorScheme.onSurface
                                else -> MaterialTheme.colorScheme.onSurfaceVariant
                            },
                            modifier = Modifier
                                .background(if (day == now) MaterialTheme.colorScheme.primary else Color.Transparent, CircleShape)
                                .padding(horizontal = 5.dp, vertical = 1.dp),
                        )
                        Row(horizontalArrangement = Arrangement.spacedBy(2.dp), modifier = Modifier.padding(top = 3.dp)) {
                            for (t in dayTasks.take(4)) Box(Modifier.size(6.dp).background(state.taskColour(t.priority, t.projectColor), CircleShape))
                            for (e in events.take(2)) Box(Modifier.size(6.dp).background(MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.5f), CircleShape))
                        }
                    }
                }
            }
        }
        // The picked day's tasks under the month.
        Row(Modifier.fillMaxWidth().padding(top = 12.dp, start = 6.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(dayLong(picked), style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            IconButton(onClick = { add(picked) }) { Icon(Icons.Outlined.AddCircle, T("Add task"), tint = MaterialTheme.colorScheme.primary) }
        }
        for (e in CalendarFeeds.on(picked)) {
            Row(
                Modifier.fillMaxWidth().padding(vertical = 3.dp).background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.06f), RoundedCornerShape(8.dp)).padding(8.dp),
            ) {
                Text(e.time ?: "", style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.width(48.dp))
                Text(e.title, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        val pickedTasks = byDay[picked] ?: emptyList()
        if (pickedTasks.isEmpty() && CalendarFeeds.on(picked).isEmpty()) {
            Text(stringResource(R.string.empty_list), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(6.dp))
        }
        Column(verticalArrangement = Arrangement.spacedBy(6.dp), modifier = Modifier.padding(bottom = 24.dp)) {
            for (t in pickedTasks) TaskCard(state, t)
        }
    }
}

/** Seven days side by side, hour by hour. */
@Composable
private fun WeekGrid(state: AppState, listId: String, start: String, showCompleted: Boolean, add: (String, String?) -> Unit) {
    val days = (0 until 7).map { addDays(start, it.toLong()) }
    val tasks = remember(state.rev, start, listId, showCompleted) { state.core.calendar(listId, days[0], days[6], showCompleted) }
    val byDay = tasks.groupBy { it.dueDate ?: "" }
    val hour = 48.dp
    val gutter = 32.dp
    val now = today()
    val scroll = rememberScrollState()
    val density = LocalDensity.current
    LaunchedEffect(Unit) { scroll.scrollTo(with(density) { (hour * 8).roundToPx() }) }
    Column(Modifier.fillMaxSize()) {
        // Day names, and the tasks without a time.
        Row(Modifier.padding(vertical = 4.dp)) {
            Spacer(Modifier.width(gutter))
            for (day in days) {
                Column(
                    Modifier
                        .weight(1f)
                        .heightIn(min = 36.dp)
                        .dropTarget { id -> if (state.core.setDue(id, day, null)) state.changed() }
                        .clickable { add(day, null) },
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        weekdayShort(day) + " " + dayNumber(day),
                        style = MaterialTheme.typography.labelSmall,
                        fontWeight = if (day == now) FontWeight.Bold else FontWeight.Normal,
                        color = if (day == now) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                    )
                    for (t in (byDay[day] ?: emptyList()).filter { it.dueTime == null }.take(3)) {
                        Text(
                            t.title, fontSize = 10.sp, maxLines = 1, overflow = TextOverflow.Ellipsis,
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 1.dp, vertical = 1.dp)
                                .background(MaterialTheme.colorScheme.primary.copy(alpha = 0.15f), RoundedCornerShape(3.dp))
                                .dragTask(t.id)
                                .clickable { state.openTask(t.id) }
                                .padding(horizontal = 2.dp),
                        )
                    }
                }
            }
        }
        HorizontalDivider()
        Box(Modifier.fillMaxSize().verticalScroll(scroll)) {
            Column {
                for (h in 0 until 24) {
                    Row(Modifier.height(hour)) {
                        Text("%02d".format(h), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.width(gutter).padding(end = 4.dp), textAlign = androidx.compose.ui.text.style.TextAlign.End)
                        for (day in days) {
                            val time = "%02d:00".format(h)
                            Box(
                                Modifier
                                    .weight(1f)
                                    .fillMaxHeight()
                                    .border(0.5.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
                                    .dropTarget { id -> if (state.core.setDue(id, day, time)) state.changed() }
                                    .clickable { add(day, time) },
                            )
                        }
                    }
                }
            }
            Row(Modifier.height(hour * 24)) {
                Spacer(Modifier.width(gutter))
                for (day in days) {
                    Box(Modifier.weight(1f).fillMaxHeight()) {
                        for (e in CalendarFeeds.on(day).filter { it.time != null }) {
                            Text(
                                e.title, fontSize = 10.sp, maxLines = 2, color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier
                                    .offset(y = hour * (minutesOf(e.time) / 60f))
                                    .fillMaxWidth()
                                    .height(hour * (e.minutes / 60f) - 2.dp)
                                    .padding(horizontal = 1.dp)
                                    .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.10f), RoundedCornerShape(4.dp))
                                    .padding(2.dp),
                            )
                        }
                        for (t in (byDay[day] ?: emptyList()).filter { it.dueTime != null }) {
                            val length = maxOf((t.duration ?: 30u).toInt(), 20)
                            Row(
                                Modifier
                                    .offset(y = hour * (minutesOf(t.dueTime) / 60f))
                                    .fillMaxWidth()
                                    .height(hour * (length / 60f) - 2.dp)
                                    .padding(horizontal = 1.dp)
                                    .background((if (t.projectColor.isEmpty() && !state.colourByPriority) Brand else state.taskColour(t.priority, t.projectColor)).copy(alpha = 0.28f), RoundedCornerShape(4.dp))
                                    .dragTask(t.id)
                                    .clickable { state.openTask(t.id) },
                            ) {
                                Box(Modifier.width(2.dp).fillMaxHeight().background(priorityColor(t.priority.toInt())))
                                Text(
                                    t.title, fontSize = 10.sp, maxLines = maxOf(1, length / 15),
                                    textDecoration = if (t.checked) TextDecoration.LineThrough else null,
                                    modifier = Modifier.padding(2.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

/** Add a task on a day (and hour) picked in the calendar. */
@Composable
fun AddTaskDialog(state: AppState, listId: String, day: String, time: String?, close: () -> Unit) {
    var text by remember { mutableStateOf("") }
    fun save() {
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return
        val list = if (listId.startsWith("project:")) listId else "inbox"
        state.core.add(trimmed, list, null)?.let { id ->
            state.core.setDue(id, day, time ?: state.core.task(id)?.dueTime)
        }
        state.changed()
        close()
    }
    AlertDialog(
        onDismissRequest = close,
        title = { Text(T("Add task")) },
        text = {
            Column {
                OutlinedTextField(
                    value = text,
                    onValueChange = { text = it },
                    placeholder = { Text(stringResource(R.string.quick_add_hint)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { save() }),
                    modifier = Modifier.fillMaxWidth(),
                )
                Text(listOfNotNull(dayLong(day), time).joinToString(" "), color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 8.dp))
            }
        },
        confirmButton = { TextButton(onClick = { save() }, enabled = text.isNotBlank()) { Text(T("Add")) } },
        dismissButton = { TextButton(onClick = close) { Text(T("Cancel")) } },
    )
}

// -- Matrix ---------------------------------------------------------------------

/** The Eisenhower matrix: important against urgent, four boxes; drag a task to another box to change its priority or date. */
@Composable
fun MatrixView(state: AppState, listId: String) {
    val boxes = remember(state.rev, listId) { state.core.matrix(listId) }
    LazyColumn(contentPadding = PaddingValues(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxSize()) {
        items(boxes, key = { it.key }) { column ->
            val subtitle = column.key.split("|", limit = 2).getOrNull(1) ?: ""
            val parts = column.target.split(":")
            val important = parts.size == 3 && parts[1] == "1"
            val urgent = parts.size == 3 && parts[2] == "1"
            val colour = when (column.target) {
                "matrix:1:1" -> priorityColor(1)
                "matrix:1:0" -> priorityColor(3)
                "matrix:0:1" -> priorityColor(2)
                else -> MaterialTheme.colorScheme.onSurfaceVariant
            }
            var targeted by remember { mutableStateOf(false) }
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = 80.dp)
                    .background(colour.copy(alpha = if (targeted) 0.2f else 0.08f), RoundedCornerShape(14.dp))
                    .dropTarget({ targeted = it }) { id -> if (state.core.matrixDrop(id, important, urgent)) state.changed() }
                    .padding(10.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Row(verticalAlignment = Alignment.Bottom) {
                    Text(column.title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold, color = colour)
                    Spacer(Modifier.width(6.dp))
                    Text(subtitle, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f))
                    Text(column.tasks.size.toString(), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                for (t in column.tasks) TaskCard(state, t)
            }
        }
    }
}

// -- Timeline -------------------------------------------------------------------

/** Five weeks across: each dated task as a bar from its date to its deadline. Drag a bar to move it, or its ends to stretch it. */
@Composable
fun TimelineView(state: AppState, listId: String) {
    var anchor by remember { mutableStateOf(today()) }
    val days = 35
    val start = remember(anchor, state.rev) { state.core.weekStart(anchor) }
    val bars = remember(state.rev, start, listId) { state.core.timeline(listId, start, days.toUInt()) }
    val dayWidth = 34.dp
    val rowHeight = 30.dp
    val now = today()
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { anchor = addDays(anchor, -7) }) { Icon(Icons.Filled.ChevronLeft, T("Earlier")) }
            TextButton(onClick = { anchor = today() }) { Text(T("Today")) }
            IconButton(onClick = { anchor = addDays(anchor, 7) }) { Icon(Icons.Filled.ChevronRight, T("Later")) }
            Text(dayLong(start) + " – " + dayLong(addDays(start, (days - 1).toLong())), style = MaterialTheme.typography.titleSmall)
        }
        HorizontalDivider()
        if (bars.isEmpty()) {
            EmptyState(T("No dated tasks in these five weeks. Give tasks a date and a deadline to see them as bars."), Icons.Outlined.ViewTimeline)
            return
        }
        Box(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).horizontalScroll(rememberScrollState()).padding(8.dp)) {
            Column {
                Row(Modifier.padding(bottom = 4.dp)) {
                    for (i in 0 until days) {
                        val day = addDays(start, i.toLong())
                        Column(Modifier.width(dayWidth), horizontalAlignment = Alignment.CenterHorizontally) {
                            val c = if (day == now) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant
                            Text(weekdayShort(day), fontSize = 9.sp, color = c)
                            Text(dayNumber(day), fontSize = 11.sp, color = c, fontWeight = if (day == now) FontWeight.Bold else FontWeight.Normal)
                        }
                    }
                }
                Box(Modifier.height(rowHeight * bars.size + 6.dp)) {
                    Row(Modifier.fillMaxHeight()) {
                        for (i in 0 until days) {
                            val day = addDays(start, i.toLong())
                            val weekend = LocalDate.parse(day).dayOfWeek.value >= 6
                            Box(
                                Modifier
                                    .width(dayWidth)
                                    .fillMaxHeight()
                                    .background(
                                        when {
                                            day == now -> MaterialTheme.colorScheme.primary.copy(alpha = 0.10f)
                                            weekend -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.06f)
                                            else -> MaterialTheme.colorScheme.onSurface.copy(alpha = 0.02f)
                                        },
                                    )
                                    .border(0.5.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.3f)),
                            )
                        }
                    }
                    bars.forEachIndexed { i, bar ->
                        val from = ChronoUnit.DAYS.between(LocalDate.parse(start), LocalDate.parse(bar.from)).toInt()
                        val length = ChronoUnit.DAYS.between(LocalDate.parse(bar.from), LocalDate.parse(bar.to)).toInt() + 1
                        TimelineBarView(state, bar, from, length, dayWidth, Modifier.offset(y = rowHeight * i + 3.dp))
                    }
                }
            }
        }
    }
}

@Composable
private fun TimelineBarView(state: AppState, bar: app.dolisty.core.TimelineBar, from: Int, length: Int, dayWidth: androidx.compose.ui.unit.Dp, modifier: Modifier) {
    var drag by remember(bar) { mutableStateOf(0f) }
    var part by remember(bar) { mutableStateOf("move") }
    val density = LocalDensity.current
    val dayPx = with(density) { dayWidth.toPx() }
    val x = dayPx * from
    val width = dayPx * length - with(density) { 4.dp.toPx() }
    val shownX = if (part == "end") x else x + drag
    val shownWidth = maxOf(dayPx - with(density) { 4.dp.toPx() }, if (part == "move") width else if (part == "start") width - drag else width + drag)
    fun gesture(which: String) = Modifier.pointerInput(bar, which) {
        detectHorizontalDragGestures(
            onDragStart = { part = which },
            onDragEnd = {
                val moved = (drag / dayPx).roundToInt()
                drag = 0f
                if (moved != 0 && state.core.timelineDrag(bar.id, which, moved)) state.changed()
                part = "move"
            },
            onDragCancel = { drag = 0f; part = "move" },
        ) { change, amount ->
            change.consume()
            drag += amount
        }
    }
    Row(
        modifier
            .offset { IntOffset((shownX + 2.dp.toPx()).roundToInt(), 0) }
            .width(with(density) { shownWidth.toDp() })
            .height(24.dp)
            .background(state.taskColour(bar.priority, bar.color), RoundedCornerShape(6.dp))
            .clickable { state.openTask(bar.id) }
            .then(gesture("move")),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(10.dp).fillMaxHeight().then(gesture("start")), contentAlignment = Alignment.CenterStart) {
            Box(Modifier.padding(vertical = 3.dp).width(3.dp).fillMaxHeight().background(priorityColor(bar.priority.toInt()), RoundedCornerShape(2.dp)))
        }
        Text(bar.title, fontSize = 12.sp, color = Color.White, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f).padding(horizontal = 2.dp))
        if (bar.hasDeadline) Icon(Icons.Filled.Flag, T("Deadline"), Modifier.size(10.dp), tint = Color.White)
        Box(Modifier.width(10.dp).fillMaxHeight().then(gesture("end")))
    }
}

/** A button-like start for empty pages. */
@Composable
fun PrimaryButton(text: String, onClick: () -> Unit) {
    Button(onClick = onClick) { Text(text) }
}
