package app.dolisty.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CenterFocusStrong
import androidx.compose.material.icons.filled.ZoomIn
import androidx.compose.material.icons.filled.ZoomOut
import androidx.compose.material.icons.outlined.AddBox
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONArray
import org.json.JSONObject
import java.util.UUID
import kotlin.math.roundToInt

/**
 * A task's mind map as stored with the task (`_nodeLayout`): the main node
 * is the task, each subtask has a node, and free nodes and links can be
 * added. The same layout the desktop, web and Apple apps draw. Fields this
 * app does not know are kept as they were.
 */
private class MMNode(val raw: JSONObject) {
    val id: String = raw.optString("id").ifEmpty { UUID.randomUUID().toString() }
    var title = raw.str("title") ?: ""
    var x = raw.dbl("x") ?: 0.0
    var y = raw.dbl("y") ?: 0.0
    val width = raw.dbl("width") ?: 190.0
    val height = raw.dbl("height") ?: 56.0
    val isMain = raw.bool("isMain") ?: false
    var color = raw.str("color") ?: ""
    val subTaskId = raw.str("subTaskId")

    fun json(): JSONObject = JSONObject(raw.toString()).put("id", id).put("title", title).put("x", x).put("y", y)
        .put("width", width).put("height", height).put("isMain", isMain).put("color", color)
}

private class MMLink(val raw: JSONObject) {
    val id: String = raw.optString("id")
    val from: String = raw.optString("fromId")
    val to: String = raw.optString("toId")
}

private fun parse(json: String?): Pair<List<MMNode>, List<MMLink>>? {
    json ?: return null
    return runCatching {
        val o = JSONObject(json)
        o.objects("nodes").map { MMNode(it) } to o.objects("connections").map { MMLink(it) }
    }.getOrNull()
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun MindMap(state: AppState, taskId: String) {
    var nodes by remember(taskId) { mutableStateOf(listOf<MMNode>()) }
    var links by remember(taskId) { mutableStateOf(listOf<MMLink>()) }
    var loaded by remember(taskId) { mutableStateOf(false) }
    var zoom by remember { mutableFloatStateOf(1f) }
    var offset by remember { mutableStateOf(Offset.Zero) }
    var fitted by remember(taskId) { mutableStateOf(false) }
    var dragging by remember { mutableStateOf<String?>(null) }
    var dragDelta by remember { mutableStateOf(Offset.Zero) }
    var linkFrom by remember { mutableStateOf<String?>(null) }
    var renaming by remember { mutableStateOf<MMNode?>(null) }
    var menuFor by remember { mutableStateOf<String?>(null) }
    var newSubtask by remember { mutableStateOf("") }
    var version by remember { mutableStateOf(0) }

    // Loaded, and again when a subtask is added or renamed elsewhere.
    LaunchedEffect(taskId, state.rev) {
        if (dragging != null) return@LaunchedEffect
        parse(state.core.mindMap(taskId))?.let { (n, l) ->
            nodes = n
            links = l
            loaded = true
        }
    }

    fun save() {
        if (!loaded) return
        val o = JSONObject()
            .put("nodes", JSONArray().also { a -> nodes.forEach { a.put(it.json()) } })
            .put("connections", JSONArray().also { a -> links.forEach { a.put(it.raw) } })
        version++
        if (state.core.setMindMap(taskId, o.toString())) state.changed()
    }

    fun newId() = UUID.randomUUID().toString().lowercase()

    fun connect(from: String, to: String) {
        if (links.any { (it.from == from && it.to == to) || (it.from == to && it.to == from) }) return
        links = links + MMLink(JSONObject().put("id", newId()).put("fromId", from).put("toId", to))
        save()
    }

    val density = LocalDensity.current.density

    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(T("Mind map"), style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f).padding(start = 12.dp))
            IconButton(onClick = {
                val node = MMNode(
                    JSONObject().put("id", newId()).put("title", T("New node"))
                        .put("x", (-offset.x / density / zoom - 95).toDouble()).put("y", (-offset.y / density / zoom + 90).toDouble())
                        .put("width", 190.0).put("height", 56.0),
                )
                nodes = nodes + node
                nodes.firstOrNull { it.isMain }?.let { main ->
                    links = links + MMLink(JSONObject().put("id", newId()).put("fromId", main.id).put("toId", node.id))
                }
                save()
                renaming = node
            }) { Icon(Icons.Outlined.AddBox, T("Add")) }
            IconButton(onClick = { zoom = (zoom / 1.25f).coerceIn(0.3f, 2.5f) }) { Icon(Icons.Filled.ZoomOut, "-") }
            IconButton(onClick = { zoom = (zoom * 1.25f).coerceIn(0.3f, 2.5f) }) { Icon(Icons.Filled.ZoomIn, "+") }
            IconButton(onClick = { fitted = false; version++ }) { Icon(Icons.Filled.CenterFocusStrong, T("Fit")) }
        }
        HorizontalDivider()
        BoxWithConstraints(
            Modifier
                .weight(1f)
                .fillMaxWidth()
                .clipToBounds()
                .background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.03f))
                .pointerInput(Unit) {
                    detectTransformGestures { _, pan, change, _ ->
                        offset += pan
                        zoom = (zoom * change).coerceIn(0.3f, 2.5f)
                    }
                },
            contentAlignment = AbsoluteAlignment.TopLeft,
        ) {
            val w = constraints.maxWidth.toFloat()
            val h = constraints.maxHeight.toFloat()
            // Zoom and pan so every node shows, centred, at most at full size.
            LaunchedEffect(loaded, version, w, h) {
                if (fitted || nodes.isEmpty() || w < 40 || h < 40) return@LaunchedEffect
                fitted = true
                val minX = nodes.minOf { it.x }
                val maxX = nodes.maxOf { it.x + it.width }
                val minY = nodes.minOf { it.y }
                val maxY = nodes.maxOf { it.y + it.height }
                val bw = maxOf(maxX - minX, 1.0).toFloat() * density
                val bh = maxOf(maxY - minY, 1.0).toFloat() * density
                zoom = minOf(1f, (w - 48 * density) / bw, (h - 48 * density) / bh).coerceIn(0.3f, 2.5f)
                offset = Offset(-((minX + maxX) / 2).toFloat() * density * zoom, -((minY + maxY) / 2).toFloat() * density * zoom)
            }
            val centre = Offset(w / 2 + offset.x, h / 2 + offset.y)
            fun topLeft(n: MMNode): Offset {
                var p = Offset(n.x.toFloat() * density * zoom + centre.x, n.y.toFloat() * density * zoom + centre.y)
                if (dragging == n.id) p += dragDelta
                return p
            }
            fun middle(n: MMNode) = topLeft(n) + Offset(n.width.toFloat() * density * zoom / 2, n.height.toFloat() * density * zoom / 2)
            val lineColour = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.5f)
            Canvas(Modifier.fillMaxSize()) {
                for (link in links) {
                    val a = nodes.firstOrNull { it.id == link.from } ?: continue
                    val b = nodes.firstOrNull { it.id == link.to } ?: continue
                    val p1 = middle(a)
                    val p2 = middle(b)
                    val mid = (p1.x + p2.x) / 2
                    val path = Path().apply {
                        moveTo(p1.x, p1.y)
                        cubicTo(mid, p1.y, mid, p2.y, p2.x, p2.y)
                    }
                    drawPath(path, lineColour, style = Stroke(1.5.dp.toPx()))
                }
            }
            val accent = MaterialTheme.colorScheme.primary
            val bg = MaterialTheme.colorScheme.background
            for (node in nodes) {
                val tint = if (node.color.isEmpty()) (if (node.isMain) accent else MaterialTheme.colorScheme.onSurfaceVariant) else parseColor(node.color)
                val p = topLeft(node)
                Box(
                    Modifier
                        // The map is a picture: it keeps its sides in right-to-left languages too.
                        .absoluteOffset { IntOffset(p.x.roundToInt(), p.y.roundToInt()) }
                        .size((node.width * zoom).dp, (node.height * zoom).dp)
                        .background(bg, RoundedCornerShape((12 * zoom).dp))
                        .background(if (node.isMain) tint.copy(alpha = 0.9f) else tint.copy(alpha = 0.14f), RoundedCornerShape((12 * zoom).dp))
                        .border(
                            if (linkFrom == node.id) 3.dp else 1.dp,
                            if (linkFrom == node.id) accent else tint.copy(alpha = 0.5f),
                            RoundedCornerShape((12 * zoom).dp),
                        )
                        .pointerInput(node.id, zoom) {
                            detectDragGestures(
                                onDragStart = { dragging = node.id; dragDelta = Offset.Zero },
                                onDragEnd = {
                                    node.x += (dragDelta.x / density / zoom).toDouble()
                                    node.y += (dragDelta.y / density / zoom).toDouble()
                                    dragging = null
                                    dragDelta = Offset.Zero
                                    save()
                                },
                                onDragCancel = { dragging = null; dragDelta = Offset.Zero },
                            ) { change, amount ->
                                change.consume()
                                dragDelta += amount
                            }
                        }
                        .combinedClickable(
                            onClick = {
                                val from = linkFrom
                                if (from != null && from != node.id) {
                                    connect(from, node.id)
                                    linkFrom = null
                                } else {
                                    node.subTaskId?.let { state.openTask(it) }
                                }
                            },
                            onDoubleClick = { renaming = node },
                            onLongClick = { menuFor = node.id },
                        )
                        .padding((8 * zoom).dp),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(
                        node.title.ifEmpty { " " },
                        fontSize = ((if (node.isMain) 15 else 13) * zoom).sp,
                        fontWeight = if (node.isMain) FontWeight.SemiBold else FontWeight.Normal,
                        color = if (node.isMain) Color.White else MaterialTheme.colorScheme.onSurface,
                        textAlign = TextAlign.Center,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                    DropdownMenu(expanded = menuFor == node.id, onDismissRequest = { menuFor = null }) {
                        DropdownMenuItem(text = { Text(T("Rename")) }, onClick = { menuFor = null; renaming = node })
                        DropdownMenuItem(text = { Text(T("Link")) }, onClick = { menuFor = null; linkFrom = node.id })
                        for (hex in state.core.palette().take(10)) {
                            DropdownMenuItem(
                                text = { Text(T("Color")) },
                                leadingIcon = { Box(Modifier.size(14.dp).background(parseColor(hex), RoundedCornerShape(7.dp))) },
                                onClick = { menuFor = null; node.color = hex; save() },
                            )
                        }
                        DropdownMenuItem(text = { Text(T("Default")) }, onClick = { menuFor = null; node.color = ""; save() })
                        DropdownMenuItem(text = { Text(T("Remove this node's links")) }, onClick = {
                            menuFor = null
                            links = links.filter { it.from != node.id && it.to != node.id }
                            save()
                        })
                        if (!node.isMain && node.subTaskId == null) {
                            DropdownMenuItem(text = { Text(T("Delete node")) }, onClick = {
                                menuFor = null
                                nodes = nodes.filter { it.id != node.id }
                                links = links.filter { it.from != node.id && it.to != node.id }
                                save()
                            })
                        }
                    }
                }
            }
        }
        HorizontalDivider()
        Row(Modifier.fillMaxWidth().padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
            val from = linkFrom?.let { id -> nodes.firstOrNull { it.id == id } }
            if (from != null) {
                Text("→ " + from.title, maxLines = 1, modifier = Modifier.weight(1f))
                TextButton(onClick = { linkFrom = null }) { Text(T("Cancel")) }
            } else {
                OutlinedTextField(
                    value = newSubtask,
                    onValueChange = { newSubtask = it },
                    placeholder = { Text(T("Add a subtask")) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = {
                        val text = newSubtask.trim()
                        if (text.isNotEmpty()) {
                            state.core.add(text, "inbox", taskId)
                            newSubtask = ""
                            state.changed()
                        }
                    }),
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }

    renaming?.let { node ->
        var title by remember(node.id) { mutableStateOf(node.title) }
        AlertDialog(
            onDismissRequest = { renaming = null },
            title = { Text(T("Rename")) },
            text = { OutlinedTextField(value = title, onValueChange = { title = it }, singleLine = true, label = { Text(T("Name")) }) },
            confirmButton = {
                TextButton(onClick = {
                    node.title = title.trim()
                    renaming = null
                    save()
                }) { Text(T("Save")) }
            },
            dismissButton = { TextButton(onClick = { renaming = null }) { Text(T("Cancel")) } },
        )
    }
}
