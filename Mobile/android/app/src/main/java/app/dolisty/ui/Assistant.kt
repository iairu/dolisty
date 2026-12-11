package app.dolisty.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

/**
 * The assistant: a chat with a model in Ollama, on another computer on the
 * network (or this phone). Its suggested tasks ("+ ") and changes ("/done
 * t3") come with Add and Apply buttons; nothing changes until pressed,
 * unless Settings allow it. Nothing leaves your network.
 */
object Assistant {
    class Message(val role: String, text: String) {
        var text by mutableStateOf(text)
        var applied by mutableStateOf(setOf<Int>())
    }

    val messages = mutableStateListOf<Message>()
    var models by mutableStateOf(listOf<String>())
    var model by mutableStateOf("")
    var status by mutableStateOf<String?>(null)
    var busy by mutableStateOf(false)
    private var address = ""
    private var call: Thread? = null

    /** The addresses tried, in order: the one in Settings, then this phone. */
    private fun candidates(state: AppState): List<String> {
        val out = mutableListOf<String>()
        val typed = state.data.prefs.assistant.str("url")?.trim() ?: ""
        if (typed.isNotEmpty()) {
            var u = if ("://" in typed) typed else "http://$typed"
            if (!Regex(":\\d+$").containsMatchIn(u.removeSuffix("/"))) u = u.removeSuffix("/") + ":11434"
            out += u
        }
        out += "http://127.0.0.1:11434"
        return out
    }

    fun find(state: AppState) {
        status = T("Looking for Ollama…")
        models = emptyList()
        if (model.isEmpty()) model = state.data.prefs.assistant.str("model") ?: ""
        val list = candidates(state)
        state.background({
            for (url in list) {
                val names = runCatching {
                    val c = URL("$url/api/tags").openConnection() as HttpURLConnection
                    c.connectTimeout = 3000
                    c.readTimeout = 3000
                    if (c.responseCode != 200) null
                    else {
                        val o = JSONObject(c.inputStream.bufferedReader().readText())
                        o.objects("models").map { it.optString("name") }
                    }
                }.getOrNull()
                if (names != null) return@background url to names
            }
            null
        }) { found ->
            if (found == null) {
                status = T("Ollama is not running, or could not be reached.")
            } else {
                address = found.first
                models = found.second
                if (model !in models) model = models.firstOrNull() ?: ""
                status = if (models.isEmpty()) T("Download one in a terminal, for example: ollama pull llama3.2") else null
            }
        }
    }

    fun newChat(state: AppState) {
        stop()
        messages.clear()
        state.core.assistantReset()
    }

    fun stop() {
        call?.interrupt()
        call = null
        busy = false
    }

    fun send(state: AppState, text: String) {
        val trimmed = text.trim()
        if (trimmed.isEmpty() || model.isEmpty()) return
        val prefs = state.data.prefs.assistant
        val share = prefs.bool("shareTasks") ?: true
        val open = (state.screen as? Screen.Task)?.id
        val brief = state.core.assistantBrief(share, open)
        messages += Message("user", trimmed)
        val history = JSONArray().put(JSONObject().put("role", "system").put("content", brief))
        for (m in messages) history.put(JSONObject().put("role", m.role).put("content", m.text))
        val reply = Message("assistant", "")
        messages += reply
        val body = JSONObject().put("model", model).put("messages", history).put("stream", false).toString()
        busy = true
        val url = "$address/api/chat"
        state.background({
            runCatching {
                val c = URL(url).openConnection() as HttpURLConnection
                c.requestMethod = "POST"
                c.doOutput = true
                c.connectTimeout = 5000
                c.readTimeout = 600_000
                c.setRequestProperty("Content-Type", "application/json")
                c.outputStream.use { it.write(body.toByteArray()) }
                val stream = if (c.responseCode in 200..299) c.inputStream else c.errorStream
                val o = JSONObject(stream.bufferedReader().readText())
                o.optJSONObject("message")?.optString("content") ?: o.optString("error", T("Ollama is not running, or could not be reached."))
            }.getOrElse { T("Ollama is not running, or could not be reached.") }
        }) { text ->
            busy = false
            reply.text = text
            if (prefs.bool("autoApply") == true) applyAll(state, reply)
        }
    }

    fun apply(state: AppState, message: Message, line: app.dolisty.core.AssistantLine) {
        if (state.core.assistantApply(line.text)) {
            message.applied = message.applied + line.line.toInt()
            state.changed()
        }
    }

    fun applyAll(state: AppState, message: Message) {
        for (line in state.core.assistantLines(message.text)) {
            if (line.ok && line.line.toInt() !in message.applied) apply(state, message, line)
        }
    }
}

@Composable
fun AssistantPage(state: AppState) {
    var typed by remember { mutableStateOf("") }
    var picking by remember { mutableStateOf(false) }
    val list = rememberLazyListState()
    LaunchedEffect(Unit) { if (Assistant.models.isEmpty()) Assistant.find(state) }
    LaunchedEffect(Assistant.messages.size) { if (Assistant.messages.isNotEmpty()) list.animateScrollToItem(Assistant.messages.size) }
    fun send() {
        val text = typed
        typed = ""
        Assistant.send(state, text)
    }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            if (Assistant.models.isNotEmpty()) {
                Box {
                    OutlinedButton(onClick = { picking = true }) { Text(Assistant.model, maxLines = 1) }
                    DropdownMenu(expanded = picking, onDismissRequest = { picking = false }) {
                        for (m in Assistant.models) DropdownMenuItem(text = { Text(m) }, onClick = {
                            Assistant.model = m
                            picking = false
                            val a = state.data.prefs.assistant
                            state.patchSettings(mapOf("assistant" to assistantFields(a) + ("model" to m)))
                        })
                    }
                }
            }
            Assistant.status?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f).padding(horizontal = 8.dp)) }
                ?: Spacer(Modifier.weight(1f))
            IconButton(onClick = { Assistant.find(state) }) { Icon(Icons.Filled.Refresh, T("Look for Ollama and its models again")) }
            TextButton(onClick = { Assistant.newChat(state) }) { Text(T("New chat")) }
        }
        HorizontalDivider()
        LazyColumn(state = list, contentPadding = PaddingValues(12.dp), verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.weight(1f)) {
            if (Assistant.messages.isEmpty()) {
                item {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        for (s in listOf(T("Plan my day"), T("What is overdue or due soon?"), T("Break the open task into subtasks"), T("Reschedule what is overdue"))) {
                            OutlinedButton(onClick = { typed = s; send() }, enabled = Assistant.models.isNotEmpty()) { Text(s) }
                        }
                    }
                }
            }
            itemsIndexed(Assistant.messages) { _, m -> Bubble(state, m) }
        }
        HorizontalDivider()
        Row(Modifier.fillMaxWidth().padding(10.dp), verticalAlignment = Alignment.CenterVertically) {
            OutlinedTextField(
                value = typed,
                onValueChange = { typed = it },
                placeholder = { Text(if (Assistant.models.isEmpty()) T("Waiting for Ollama…") else T("Ask anything")) },
                enabled = Assistant.models.isNotEmpty(),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Send),
                keyboardActions = KeyboardActions(onSend = { send() }),
                modifier = Modifier.weight(1f),
            )
            Spacer(Modifier.width(8.dp))
            if (Assistant.busy) {
                OutlinedButton(onClick = { Assistant.stop() }) { Text(T("Stop")) }
            } else {
                Button(onClick = { send() }, enabled = typed.isNotBlank() && Assistant.models.isNotEmpty()) { Text(T("Send")) }
            }
        }
    }
}

@Composable
private fun Bubble(state: AppState, m: Assistant.Message) {
    val mine = m.role == "user"
    Column(Modifier.fillMaxWidth(), horizontalAlignment = if (mine) Alignment.End else Alignment.Start) {
        if (m.text.isEmpty() && Assistant.busy) {
            CircularProgressIndicator(Modifier.size(24.dp).padding(4.dp))
        } else {
            Box(
                Modifier
                    .background(
                        if (mine) MaterialTheme.colorScheme.primary.copy(alpha = 0.14f) else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.07f),
                        RoundedCornerShape(12.dp),
                    )
                    .padding(10.dp),
            ) { MarkdownText(m.text) }
        }
        if (!mine && m.text.isNotEmpty()) {
            val lines = remember(m.text) { state.core.assistantLines(m.text) }
            for (line in lines) {
                val done = line.line.toInt() in m.applied
                val adds = line.text.trim().startsWith("+") || line.text.contains("+ ")
                Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        line.describe, maxLines = 2, style = MaterialTheme.typography.bodyMedium,
                        color = if (line.ok) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = { Assistant.apply(state, m, line) }, enabled = !done && line.ok) {
                        Text(if (done) (if (adds) T("Added") else T("Applied")) else (if (adds) T("Add") else T("Apply")))
                    }
                }
            }
            if (lines.count { it.ok } > 1) TextButton(onClick = { Assistant.applyAll(state, m) }) { Text(T("Apply all")) }
        }
    }
}

/** The assistant settings are one object; keep the other fields. */
fun assistantFields(a: JSONObject): Map<String, Any?> {
    val out = mutableMapOf<String, Any?>(
        "url" to (a.str("url") ?: ""),
        "model" to (a.str("model") ?: ""),
        "shareTasks" to (a.bool("shareTasks") ?: true),
        "autoApply" to (a.bool("autoApply") ?: false),
        "open" to (a.bool("open") ?: false),
    )
    a.dbl("width")?.let { out["width"] = it }
    return out
}
