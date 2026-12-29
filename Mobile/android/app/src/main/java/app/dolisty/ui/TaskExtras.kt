package app.dolisty.ui

import android.content.Intent
import android.graphics.BitmapFactory
import android.net.Uri
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.outlined.AttachFile
import androidx.compose.material.icons.outlined.CheckBox
import androidx.compose.material.icons.outlined.CheckBoxOutlineBlank
import androidx.compose.material.icons.outlined.Description
import androidx.compose.material.icons.outlined.SaveAlt
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import app.dolisty.R
import app.dolisty.core.TaskDetail
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneOffset

/** Deadline and duration: the day it must be done by, and how long it takes. */
@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun DeadlineAndDuration(state: AppState, task: TaskDetail) {
    var picking by remember { mutableStateOf(false) }
    var typed by remember(task.id) { mutableStateOf("") }
    val notUnderstood = stringResource(R.string.not_understood)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalArrangement = Arrangement.Center) {
        AssistChip(onClick = { picking = true }, label = { Text(task.deadline?.let { T("Deadline") + ": " + dayMedium(it) } ?: T("Deadline")) })
        if (task.deadline != null) {
            AssistChip(onClick = { if (state.core.setDeadline(task.id, null)) state.changed() }, label = { Text(stringResource(R.string.clear)) })
        }
    }
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(top = 4.dp)) {
        OutlinedTextField(
            value = typed,
            onValueChange = { typed = it },
            label = { Text(T("Duration")) },
            placeholder = { Text(task.durationLabel ?: "30m, 1h 30m") },
            singleLine = true,
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = {
                val text = typed.trim()
                if (text.isEmpty()) return@KeyboardActions
                val minutes = state.core.parseDuration(text)
                if (minutes != null && state.core.setDuration(task.id, minutes)) {
                    typed = ""
                    state.changed()
                } else {
                    state.toast(notUnderstood)
                }
            }),
            modifier = Modifier.weight(1f),
        )
        task.durationLabel?.let {
            Spacer(Modifier.width(6.dp))
            AssistChip(
                onClick = { if (state.core.setDuration(task.id, null)) state.changed() },
                label = { Text(it) },
                trailingIcon = { Icon(Icons.Filled.Close, stringResource(R.string.clear), Modifier.size(16.dp)) },
            )
        }
    }
    if (picking) {
        val initial = LocalDate.parse(task.deadline ?: task.dueDate ?: today())
        val picker = rememberDatePickerState(initialSelectedDateMillis = initial.atStartOfDay(ZoneOffset.UTC).toInstant().toEpochMilli())
        DatePickerDialog(
            onDismissRequest = { picking = false },
            confirmButton = {
                TextButton(onClick = {
                    picker.selectedDateMillis?.let {
                        val day = Instant.ofEpochMilli(it).atZone(ZoneOffset.UTC).toLocalDate().toString()
                        if (state.core.setDeadline(task.id, day)) state.changed()
                    }
                    picking = false
                }) { Text(stringResource(R.string.ok)) }
            },
            dismissButton = { TextButton(onClick = { picking = false }) { Text(stringResource(R.string.cancel)) } },
        ) { DatePicker(picker) }
    }
}

/** A repeat in words, for what the presets do not cover: "every 2 weeks on mon, fri until 1.3.". */
@Composable
fun CustomRepeatField(state: AppState, task: TaskDetail) {
    var typed by remember(task.id) { mutableStateOf("") }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        placeholder = { Text(task.repeat ?: T("Every {n} weeks", "n" to "2")) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = {
            val text = typed.trim()
            if (text.isEmpty()) return@KeyboardActions
            if (state.core.setRepeat(task.id, text)) {
                typed = ""
                state.changed()
            } else {
                state.toast(T("\"{text}\" is not a repeat rule. Try \"every 3 days\".", "text" to text))
            }
        }),
        modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
    )
}

/** The section of the task's project, when the project has sections. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SectionPicker(state: AppState, task: TaskDetail) {
    val data = state.data
    val sections = data.sectionsOf(task.projectId)
    if (sections.isEmpty()) return
    val current = data.task(task.id)?.sectionId
    Text(T("Section"), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 8.dp))
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        FilterChip(selected = current == null, onClick = { state.moveTo(task.id, task.projectId, null) }, label = { Text(T("No section")) })
        for (s in sections) {
            FilterChip(selected = current == s.id, onClick = { state.moveTo(task.id, task.projectId, s.id) }, label = { Text(s.name) })
        }
    }
}

/** Pick the task a task goes under (or none, for the top level). */
@Composable
fun ParentPicker(state: AppState, taskId: String, close: () -> Unit) {
    var search by remember { mutableStateOf("") }
    val data = state.data
    val me = data.task(taskId)
    val below = remember(taskId, state.rev) {
        val out = mutableSetOf<String>()
        val frontier = mutableListOf(taskId)
        while (frontier.isNotEmpty()) {
            val next = frontier.removeAt(frontier.size - 1)
            for (t in data.tasks) if (t.parentId == next && t.id !in out) {
                out += t.id
                frontier += t.id
            }
        }
        out
    }
    val candidates = data.tasks.filter { t ->
        t.id != taskId && !t.checked && t.id !in below && (search.isEmpty() || t.title.contains(search, ignoreCase = true))
    }.sortedWith(compareBy({ if (it.projectId == me?.projectId) 0 else 1 }, { it.title }))
    fun pick(parent: String?) {
        if (state.core.setParent(taskId, parent)) state.changed() else state.toast(T("A task cannot go under one of its own subtasks."))
        close()
    }
    AlertDialog(
        onDismissRequest = close,
        title = { Text(T("Move to")) },
        text = {
            Column {
                OutlinedTextField(value = search, onValueChange = { search = it }, placeholder = { Text(stringResource(R.string.search_hint)) }, singleLine = true, modifier = Modifier.fillMaxWidth())
                LazyColumn(Modifier.height(320.dp)) {
                    if (me?.parentId != null) {
                        item { TextButton(onClick = { pick(null) }) { Text(T("Make a top-level task")) } }
                    }
                    items(candidates.take(200), key = { it.id }) { t ->
                        Column(Modifier.fillMaxWidth().clickable { pick(t.id) }.padding(vertical = 8.dp)) {
                            Text(t.title)
                            data.project(t.projectId)?.let { Text(it.name, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant) }
                        }
                    }
                }
            }
        },
        confirmButton = {},
        dismissButton = { TextButton(onClick = close) { Text(stringResource(R.string.cancel)) } },
    )
}

/** Notes in Markdown, read with headings, lists, checkboxes, bold, italics and code shown. */
@Composable
fun MarkdownText(text: String) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        for (line in text.split("\n")) {
            val trimmed = line.trim()
            val indent = line.takeWhile { it == ' ' || it == '\t' }.length * 6
            when {
                trimmed.startsWith("### ") -> Text(inline(trimmed.drop(4)), style = MaterialTheme.typography.titleSmall)
                trimmed.startsWith("## ") -> Text(inline(trimmed.drop(3)), style = MaterialTheme.typography.titleMedium)
                trimmed.startsWith("# ") -> Text(inline(trimmed.drop(2)), style = MaterialTheme.typography.titleLarge)
                trimmed.startsWith("- [ ] ") || trimmed.startsWith("- [x] ") -> Row(Modifier.padding(start = indent.dp)) {
                    Icon(if (trimmed.startsWith("- [x] ")) Icons.Outlined.CheckBox else Icons.Outlined.CheckBoxOutlineBlank, null, Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text(inline(trimmed.drop(6)))
                }
                trimmed.startsWith("- ") || trimmed.startsWith("* ") -> Row(Modifier.padding(start = indent.dp)) {
                    Text("•  ")
                    Text(inline(trimmed.drop(2)))
                }
                trimmed.isEmpty() -> Spacer(Modifier.height(4.dp))
                else -> Text(inline(line))
            }
        }
    }
}

/**
 * **bold**, *italic*, `code` and links in a line: `[label](https://…)` and
 * bare web addresses, which open in the browser when tapped.
 */
@Composable
private fun inline(text: String) = buildAnnotatedString {
    val code = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f)
    val linkStyle = TextLinkStyles(
        SpanStyle(color = MaterialTheme.colorScheme.primary, textDecoration = TextDecoration.Underline),
    )
    // Addresses first, so a `_` or `*` inside one is not read as emphasis.
    val links = findWebLinks(text).associateBy { it.start }
    var i = 0
    while (i < text.length) {
        val link = links[i]
        val close = if (text[i] == '[') text.indexOf("](", i) else -1
        val shut = if (close > i + 1) text.indexOf(')', close + 2) else -1
        val target = if (shut > close) text.substring(close + 2, shut) else ""
        when {
            link != null -> {
                withLink(LinkAnnotation.Url(link.url, linkStyle)) { append(text.substring(link.start, link.end)) }
                i = link.end
            }
            shut > close && close > i + 1 && !text.substring(i + 1, close).contains('[') && target.none { it.isWhitespace() } &&
                (target.startsWith("https://", true) || target.startsWith("http://", true) || target.startsWith("mailto:", true)) -> {
                withLink(LinkAnnotation.Url(target, linkStyle)) { append(text.substring(i + 1, close)) }
                i = shut + 1
            }
            text.startsWith("**", i) && text.indexOf("**", i + 2) > i -> {
                val end = text.indexOf("**", i + 2)
                withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { append(text.substring(i + 2, end)) }
                i = end + 2
            }
            text[i] == '`' && text.indexOf('`', i + 1) > i -> {
                val end = text.indexOf('`', i + 1)
                withStyle(SpanStyle(fontFamily = FontFamily.Monospace, background = code)) { append(text.substring(i + 1, end)) }
                i = end + 1
            }
            (text[i] == '*' || text[i] == '_') && text.indexOf(text[i], i + 1) > i + 1 -> {
                val end = text.indexOf(text[i], i + 1)
                withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { append(text.substring(i + 1, end)) }
                i = end + 1
            }
            else -> {
                append(text[i])
                i++
            }
        }
    }
}

/** Comments on a task, newest last, with who wrote them. */
@Composable
fun Comments(state: AppState, taskId: String) {
    val comments = state.data.task(taskId)?.comments ?: emptyList()
    var typed by remember(taskId) { mutableStateOf("") }
    val author = remember { state.core.syncInfo().deviceName }
    for (c in comments) {
        Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalAlignment = Alignment.Top) {
            Column(
                Modifier.weight(1f).background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.06f), RoundedCornerShape(10.dp)).padding(10.dp),
            ) {
                Text(listOfNotNull(c.author, shortStamp(c.createdAt).takeIf { it.isNotEmpty() }).joinToString(" · "), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                MarkdownText(c.text)
            }
            IconButton(onClick = { if (state.core.deleteComment(taskId, c.id)) state.changed() }) { Icon(Icons.Filled.Close, T("Delete")) }
        }
    }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        placeholder = { Text(T("Add a comment")) },
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = {
            if (typed.isNotBlank() && state.core.addComment(taskId, typed.trim(), author)) {
                typed = ""
                state.changed()
            }
        }),
        modifier = Modifier.fillMaxWidth(),
    )
}

/** Files and photos on a task, kept in Dolisty's attachments folder (the desktop's, when synced). */
@Composable
fun Attachments(state: AppState, taskId: String) {
    val context = LocalContext.current
    val stored = state.data.task(taskId)?.attachments ?: emptyList()
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris: List<Uri> ->
        var added = 0
        for (uri in uris) {
            val name = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) c.getString(0) else null
            } ?: uri.lastPathSegment ?: "file"
            val bytes = runCatching { context.contentResolver.openInputStream(uri)?.use { it.readBytes() } }.getOrNull() ?: continue
            if (state.core.attachBytes(taskId, name, bytes) != null) added++
        }
        if (added > 0) state.changed()
    }
    // Goes up while a file is on its way, to draw its progress.
    var beat by remember { mutableIntStateOf(0) }
    LaunchedEffect(taskId, stored) {
        while (true) {
            delay(1000)
            if (stored.any { state.core.attachmentState(it).label != null }) beat++
        }
    }
    var saving by rememberSaveable { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val save = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri: Uri? ->
        val source = saving?.let { File(state.core.attachmentPath(it)) }
        saving = null
        if (uri == null || source == null) return@rememberLauncherForActivityResult
        scope.launch {
            val failed = withContext(Dispatchers.IO) {
                runCatching {
                    context.contentResolver.openOutputStream(uri, "wt")!!.use { out -> source.inputStream().use { it.copyTo(out) } }
                }.exceptionOrNull()
            }
            failed?.let { state.toast(it.localizedMessage ?: it.toString()) }
        }
    }
    for (s in stored) {
        val file = File(state.core.attachmentPath(s))
        val here = remember(s, beat, state.rev) { state.core.attachmentState(s) }
        val name = file.name.substringAfter('-', file.name)
        fun ifHere(action: () -> Unit) {
            if (state.core.attachmentState(s).here) {
                action()
            } else {
                state.toast(state.core.fetchAttachment(s))
                beat++
            }
        }
        val ext = file.extension.lowercase()
        val image = remember(file.path, here.here) {
            if (ext in listOf("png", "jpg", "jpeg", "gif", "webp", "bmp", "heic")) {
                runCatching {
                    val o = BitmapFactory.Options().apply { inSampleSize = 4 }
                    BitmapFactory.decodeFile(file.path, o)?.asImageBitmap()
                }.getOrNull()
            } else {
                null
            }
        }
        Row(
            Modifier.fillMaxWidth().clickable {
                ifHere {
                    runCatching {
                        val uri = FileProvider.getUriForFile(context, context.packageName + ".files", file)
                        val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext) ?: "*/*"
                        context.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
                    }
                }
            }.padding(vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (image != null) {
                Image(image, file.name, Modifier.size(56.dp), contentScale = ContentScale.Crop)
            } else {
                Icon(Icons.Outlined.Description, null, Modifier.size(32.dp))
            }
            Spacer(Modifier.width(10.dp))
            Column(Modifier.weight(1f)) {
                Text(name, maxLines = 2)
                here.progress?.let { p -> LinearProgressIndicator(progress = { p }, modifier = Modifier.fillMaxWidth().padding(vertical = 3.dp)) }
                here.label?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant) }
            }
            IconButton(onClick = {
                ifHere {
                    saving = s
                    save.launch(name)
                }
            }) { Icon(Icons.Outlined.SaveAlt, T("Save as…")) }
            IconButton(onClick = { if (state.core.detach(taskId, s)) state.changed() }) { Icon(Icons.Filled.Close, T("Remove")) }
        }
    }
    OutlinedButton(onClick = { pick.launch(arrayOf("*/*")) }) {
        Icon(Icons.Outlined.AttachFile, null)
        Spacer(Modifier.width(6.dp))
        Text(T("Attach files…"))
    }
}
