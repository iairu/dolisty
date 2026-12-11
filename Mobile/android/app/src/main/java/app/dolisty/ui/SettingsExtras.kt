package app.dolisty.ui

import android.content.ClipboardManager
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material.icons.outlined.CalendarMonth
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.dolisty.R
import kotlinx.coroutines.delay

@Composable
private fun SwitchRow(label: String, value: Boolean, onChange: (Boolean) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
        Text(label, Modifier.weight(1f))
        Switch(checked = value, onCheckedChange = onChange)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Choice(label: String, choices: List<Pair<String, String>>, value: String, pick: (String) -> Unit) {
    Text(label, style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 8.dp))
    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        for ((key, name) in choices) FilterChip(selected = key == value, onClick = { pick(key) }, label = { Text(name) })
    }
}

/** Settings → Appearance: the 20 themes (or the system's light and dark with a favourite theme for each), text size and motion. */
@Composable
fun AppearanceSection(state: AppState) {
    val prefs = state.data.prefs
    fun pick(id: String) {
        val fields = mutableMapOf<String, Any?>("theme" to id)
        findTheme(id)?.let { fields[if (it.pal.dark) "lastDarkTheme" else "lastLightTheme"] = id }
        state.patchSettings(fields)
    }
    Row(Modifier.horizontalScroll(rememberScrollState()).padding(vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Swatch(T("Match the system"), null, prefs.theme == "system") { pick("system") }
        for (t in themes) Swatch(T(t.name), t, prefs.theme == t.id) { pick(t.id) }
    }
    if (prefs.theme == "system") {
        Choice(T("Light theme"), themes.filter { !it.pal.dark }.map { it.id to T(it.name) }, prefs.lastLightTheme) { state.patchSettings(mapOf("lastLightTheme" to it)) }
        Choice(T("Dark theme"), themes.filter { it.pal.dark }.map { it.id to T(it.name) }, prefs.lastDarkTheme) { state.patchSettings(mapOf("lastDarkTheme" to it)) }
    }
    Choice(T("Text size"), listOf("small" to T("Small"), "medium" to T("Medium"), "large" to T("Large")), prefs.fontSize) { state.patchSettings(mapOf("fontSize" to it)) }
    SwitchRow(T("Animations"), prefs.animations) { state.patchSettings(mapOf("animations" to it)) }
}

@Composable
private fun Swatch(name: String, theme: ThemeInfo?, on: Boolean, pick: () -> Unit) {
    val pal = theme?.pal
    val accent = pal?.let { rgb(it.accent) } ?: MaterialTheme.colorScheme.primary
    Column(Modifier.width(66.dp).clickable(onClick = pick), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(
            Modifier
                .size(58.dp, 44.dp)
                .background(pal?.let { rgb(it.bg) } ?: MaterialTheme.colorScheme.background, RoundedCornerShape(8.dp))
                .border(if (on) 2.5.dp else 1.dp, if (on) accent else MaterialTheme.colorScheme.outline, RoundedCornerShape(8.dp)),
        ) {
            if (pal != null) {
                Box(Modifier.padding(4.dp).size(22.dp, 34.dp).background(rgb(pal.sidebar), RoundedCornerShape(4.dp)))
                Box(Modifier.align(Alignment.BottomEnd).padding(6.dp).size(12.dp).background(accent, CircleShape))
            } else {
                Row(Modifier.fillMaxSize()) {
                    Box(Modifier.weight(1f).fillMaxSize().background(rgb(0xFFFFFF), RoundedCornerShape(topStart = 8.dp, bottomStart = 8.dp)))
                    Box(Modifier.weight(1f).fillMaxSize().background(rgb(0x171313), RoundedCornerShape(topEnd = 8.dp, bottomEnd = 8.dp)))
                }
            }
        }
        Text(name, style = MaterialTheme.typography.labelSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}

/** Settings → Preferences: game mode, sounds, deleting, defaults for lists, the week, focus lengths and "Plan my day". */
@Composable
fun PreferencesSection(state: AppState) {
    val prefs = state.data.prefs
    fun set(key: String, value: Any?) = state.patchSettings(mapOf(key to value))
    SwitchRow(T("Earn karma, levels and achievements for completed tasks"), prefs.gameMode) { set("gameMode", it) }
    if (prefs.gameMode) SwitchRow(T("Sparkle when a task is completed"), prefs.sparkles) { set("sparkles", it) }
    SwitchRow(T("Play a sound when a task is completed"), prefs.completionSound) {
        set("completionSound", it)
        if (it) Sounds.done()
    }
    SwitchRow(T("Play a sound with each reminder"), prefs.notificationSound) { set("notificationSound", it) }
    SwitchRow(T("Ask before deleting tasks"), prefs.confirmDelete) { set("confirmDelete", it) }
    Choice(
        T("Default view"),
        listOf("list" to T("List"), "board" to T("Board"), "calendar" to T("Calendar"), "matrix" to T("Matrix"), "timeline" to T("Timeline")),
        prefs.defaultView,
    ) { set("defaultView", it) }
    Choice(
        T("Default grouping"),
        listOf("date" to T("Date"), "priority" to T("Priority"), "project" to T("Project"), "none" to T("None")),
        prefs.defaultGroupBy,
    ) { set("defaultGroupBy", it) }
    Choice(
        T("Default sort"),
        listOf("default" to T("Default"), "date" to T("Date"), "priority" to T("Priority"), "name" to T("Name")),
        prefs.defaultSort,
    ) { set("defaultSort", it) }
    Choice(
        T("Week starts on"),
        listOf("1" to T("Monday"), "0" to T("Sunday"), "6" to T("Saturday")),
        prefs.firstDayOfWeek.toString(),
    ) { set("firstDayOfWeek", it.toInt()) }
    var focus by remember(prefs.focusLength) { mutableStateOf(prefs.focusLength.toFloat()) }
    var rest by remember(prefs.breakLength) { mutableStateOf(prefs.breakLength.toFloat()) }
    Text(T("Focus length: {minutes} min", "minutes" to focus.toInt().toString()), modifier = Modifier.padding(top = 8.dp))
    Slider(value = focus, onValueChange = { focus = ((it / 5).toInt() * 5).toFloat() }, onValueChangeFinished = { set("focusMinutes", focus.toInt()) }, valueRange = 5f..120f, steps = 22)
    Text(T("Break length: {minutes} min", "minutes" to rest.toInt().toString()))
    Slider(value = rest, onValueChange = { rest = it.toInt().toFloat() }, onValueChangeFinished = { set("breakMinutes", rest.toInt()) }, valueRange = 1f..60f)
    SwitchRow(T("Offer \"Plan my day\" on the first start of each day"), prefs.planDayPrompt) { set("planDayPrompt", it) }
}

/** Settings → Cloud sync: Dropbox or WebDAV, encrypted with a passphrase on this phone. */
@Composable
fun CloudSection(state: AppState) {
    val context = LocalContext.current
    var tick by remember { mutableStateOf(0) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(2000)
            tick++
        }
    }
    val info = remember(state.rev, tick) { state.core.cloudInfo() }
    var provider by remember { mutableStateOf(info.provider.ifEmpty { "dropbox" }) }
    var passphrase by remember { mutableStateOf("") }
    var show by remember { mutableStateOf(false) }
    var url by remember { mutableStateOf(info.webdavUrl) }
    var user by remember { mutableStateOf(info.webdavUser) }
    var password by remember { mutableStateOf("") }
    var code by remember { mutableStateOf("") }
    var waiting by remember { mutableStateOf(false) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var appKey by remember { mutableStateOf(info.dropboxAppKey) }
    var ownApp by remember { mutableStateOf(info.dropboxAppKey.isNotBlank()) }
    val cloudOn = stringResource(R.string.cloud_on)
    val passphraseOK = passphrase.trim().length >= 8

    fun run(work: (app.dolisty.core.Dolisty) -> String?) {
        working = true
        error = null
        val core = state.core
        state.background({ work(core) }) { problem ->
            working = false
            error = problem
            if (problem == null) {
                waiting = false
                code = ""
                password = ""
                state.toast(cloudOn)
            }
            state.changed()
        }
    }

    @Composable
    fun PassphraseField() {
        OutlinedTextField(
            value = passphrase,
            onValueChange = { passphrase = it },
            label = { Text(stringResource(R.string.passphrase)) },
            placeholder = { Text(stringResource(R.string.passphrase_hint)) },
            singleLine = true,
            visualTransformation = if (show) VisualTransformation.None else PasswordVisualTransformation(),
            trailingIcon = {
                IconButton(onClick = { show = !show }) { Icon(if (show) Icons.Filled.VisibilityOff else Icons.Filled.Visibility, null) }
            },
            modifier = Modifier.fillMaxWidth(),
        )
    }

    Text(stringResource(R.string.cloud_explain), style = MaterialTheme.typography.bodySmall)
    if (info.enabled) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(vertical = 8.dp)) {
            Column(Modifier.weight(1f)) {
                Text(if (info.provider == "dropbox") stringResource(R.string.cloud_dropbox) else info.webdavUrl, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (info.provider == "dropbox" && info.dropboxAppKey.isNotBlank()) {
                    Text(stringResource(R.string.own_dropbox_using, info.dropboxAppKey), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Text(
                    if (info.busy) stringResource(R.string.syncing) else info.lastSync ?: stringResource(R.string.waiting_sync),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            if (info.busy) CircularProgressIndicator(Modifier.size(20.dp))
        }
        info.error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
        if (info.wrongPassphrase) {
            PassphraseField()
            TextButton(onClick = { error = state.core.setCloudPassphrase(passphrase); state.changed() }) { Text(stringResource(R.string.use_passphrase)) }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(onClick = { state.core.cloudSyncNow() }) { Text(stringResource(R.string.sync_now)) }
            if (info.signedOut) {
                OutlinedButton(onClick = { provider = info.provider; state.core.cloudSignOut(); state.changed() }) { Text(stringResource(R.string.sign_in_again)) }
            }
        }
        TextButton(onClick = { state.core.cloudSignOut(); waiting = false; state.changed() }) {
            Text(stringResource(R.string.sign_out_cloud), color = MaterialTheme.colorScheme.error)
        }
    } else {
        Choice(stringResource(R.string.storage), listOf("dropbox" to stringResource(R.string.cloud_dropbox), "webdav" to stringResource(R.string.cloud_webdav)), provider) { provider = it }
        PassphraseField()
        Text(stringResource(R.string.passphrase_explain), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (passphrase.isNotEmpty() && !passphraseOK) {
            Text(stringResource(R.string.passphrase_short), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error)
        }
        if (provider == "webdav") {
            OutlinedTextField(
                value = url, onValueChange = { url = it },
                label = { Text(stringResource(R.string.folder_address)) },
                placeholder = { Text("https://cloud.example.com/remote.php/dav/files/me/Dolisty") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
                modifier = Modifier.fillMaxWidth(),
            )
            Text(stringResource(R.string.folder_explain), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            OutlinedTextField(value = user, onValueChange = { user = it }, label = { Text(stringResource(R.string.user_name)) }, singleLine = true, modifier = Modifier.fillMaxWidth())
            OutlinedTextField(
                value = password, onValueChange = { password = it },
                label = { Text(stringResource(R.string.app_password)) },
                singleLine = true,
                visualTransformation = PasswordVisualTransformation(),
                modifier = Modifier.fillMaxWidth(),
            )
            OutlinedButton(
                onClick = {
                    val (u, n, p, pass) = listOf(url.trim(), user, password, passphrase)
                    run { it.webdavConnect(u, n, p, pass) }
                },
                enabled = passphraseOK && url.isNotBlank() && !working,
            ) { Text(stringResource(R.string.connect)) }
        } else if (waiting) {
            Text(stringResource(R.string.dropbox_code_explain), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            OutlinedTextField(
                value = code, onValueChange = { code = it },
                label = { Text(stringResource(R.string.dropbox_code)) },
                singleLine = true,
                trailingIcon = {
                    IconButton(onClick = {
                        val clip = context.getSystemService(ClipboardManager::class.java)?.primaryClip
                        clip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(context)?.toString()?.trim()?.let { code = it }
                    }) { Icon(Icons.Filled.ContentPaste, null) }
                },
                keyboardActions = KeyboardActions(onDone = {}),
                modifier = Modifier.fillMaxWidth(),
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = {
                    val (c, pass) = code.trim() to passphrase
                    run { it.dropboxFinish(c, pass) }
                }, enabled = code.isNotBlank() && passphraseOK && !working) { Text(stringResource(R.string.finish_sign_in)) }
                TextButton(onClick = { waiting = false }) { Text(stringResource(R.string.cancel)) }
            }
        } else {
            OutlinedButton(onClick = {
                // The person's own Dropbox app, when they gave one (empty: Dolisty's).
                error = state.core.setDropboxAppKey(appKey)
                if (error == null) {
                    waiting = true
                    code = ""
                    runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(state.core.dropboxSignInUrl()))) }
                }
            }, enabled = passphraseOK) { Text(stringResource(R.string.sign_in_dropbox)) }
            TextButton(onClick = { ownApp = !ownApp }) { Text(stringResource(R.string.own_dropbox_app)) }
            if (ownApp) {
                Text(stringResource(R.string.own_dropbox_app_explain), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                for (step in remember { state.core.ownDropboxAppSteps() }) {
                    Text(step, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                TextButton(onClick = {
                    runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse("https://www.dropbox.com/developers/apps"))) }
                }) { Text(stringResource(R.string.open_app_console)) }
                OutlinedTextField(
                    value = appKey, onValueChange = { appKey = it },
                    label = { Text(stringResource(R.string.app_key)) },
                    placeholder = { Text(stringResource(R.string.app_key_hint)) },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Ascii),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
        if (working) CircularProgressIndicator(Modifier.size(24.dp))
    }
    error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
}

/** Settings → Calendars: .ics files, shown greyed in the calendar. */
@Composable
fun CalendarsSection(state: AppState) {
    val context = LocalContext.current
    var files by remember { mutableStateOf(CalendarFeeds.files(state)) }
    val pick = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris: List<Uri> ->
        for (uri in uris) {
            val name = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) c.getString(0) else null
            } ?: "calendar.ics"
            val text = runCatching { context.contentResolver.openInputStream(uri)?.use { it.readBytes().decodeToString() } }.getOrNull() ?: continue
            CalendarFeeds.add(state, name, text)
        }
        files = CalendarFeeds.files(state)
    }
    for (f in files) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Outlined.CalendarMonth, null)
            Spacer(Modifier.width(8.dp))
            Text(f.name, Modifier.weight(1f), maxLines = 1)
            IconButton(onClick = { CalendarFeeds.remove(state, f); files = CalendarFeeds.files(state) }) { Icon(Icons.Filled.Close, T("Remove")) }
        }
    }
    OutlinedButton(onClick = { pick.launch(arrayOf("text/calendar", "text/*", "application/octet-stream")) }) { Text(T("Add .ics file…")) }
    Text(
        T("Events show greyed in the calendar views, read again every 10 minutes. Export a calendar as .ics from Google, Outlook or Apple Calendar."),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

/** Settings → Assistant: where Ollama runs, and what it may do. */
@Composable
fun AssistantSection(state: AppState) {
    val a = state.data.prefs.assistant
    var url by remember { mutableStateOf(a.str("url") ?: "") }
    fun patch(key: String, value: Any?) = state.patchSettings(mapOf("assistant" to assistantFields(state.data.prefs.assistant) + (key to value)))
    OutlinedTextField(
        value = url,
        onValueChange = { url = it },
        label = { Text(T("Ollama address")) },
        placeholder = { Text("192.168.1.20:11434") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
        keyboardActions = KeyboardActions(onDone = {
            patch("url", url.trim())
            Assistant.find(state)
        }),
        modifier = Modifier.fillMaxWidth(),
    )
    SwitchRow(T("Tell the model about my open tasks, so it can plan with them"), a.bool("shareTasks") ?: true) { patch("shareTasks", it) }
    SwitchRow(T("Apply the assistant's changes without asking (Undo still takes them back)"), a.bool("autoApply") ?: false) { patch("autoApply", it) }
}

/** Settings → Data: import from Todoist, TickTick, CSV, .ics, text lists and backups; export a backup, CSV, a text list or a calendar file; delete everything. */
@Composable
fun DataSection(state: AppState) {
    val context = LocalContext.current
    var format by remember { mutableStateOf("json") }
    val exported = stringResource(R.string.exported)
    val export = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri: Uri? ->
        uri ?: return@rememberLauncherForActivityResult
        val text = if (format == "json") state.core.exportJson() else state.core.exportAs(format)
        context.contentResolver.openOutputStream(uri)?.use { it.write(text.toByteArray()) }
        state.toast(exported)
    }
    val import = rememberLauncherForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris: List<Uri> ->
        val said = mutableListOf<String>()
        for (uri in uris) {
            val name = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst()) c.getString(0) else null
            } ?: "import.txt"
            val text = runCatching { context.contentResolver.openInputStream(uri)?.use { it.readBytes().decodeToString() } }.getOrNull() ?: continue
            said += state.core.importFile(name, text)
        }
        state.changed()
        if (said.isNotEmpty()) state.toast(said.joinToString("\n"))
    }
    fun save(f: String, name: String) {
        format = f
        export.launch(name)
    }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        OutlinedButton(onClick = { import.launch(arrayOf("*/*")) }) { Text(T("Import…")) }
        OutlinedButton(onClick = { save("json", "dolisty-backup.json") }) { Text(T("Export JSON backup…")) }
        OutlinedButton(onClick = { save("csv", "dolisty.csv") }) { Text(T("Export CSV…")) }
        OutlinedButton(onClick = { save("outline", "dolisty.txt") }) { Text(T("Export text list…")) }
        OutlinedButton(onClick = { save("ics", "dolisty.ics") }) { Text(T("Export dated tasks as .ics…")) }
        Text(
            T("Dolisty and 2DoListy backups, Todoist and TickTick exports, CSV files from Microsoft To Do, Outlook and others, .ics to-do lists, and dashed or indented text lists (.txt, .md)"),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Spacer(Modifier.height(8.dp))
        TextButton(onClick = {
            val d = state.data
            state.confirm = Confirm(
                T("Delete all data?"),
                T(
                    "This removes {tasks} tasks, {projects} projects and all karma. Export a backup first if you might want them back. This cannot be undone.",
                    "tasks" to d.tasks.size.toString(), "projects" to d.projects.size.toString(),
                ),
                T("Delete everything"),
            ) {
                state.core.clearAll()
                state.show("today")
                state.changed()
            }
        }) { Text(T("Delete all data…"), color = MaterialTheme.colorScheme.error) }
    }
}
