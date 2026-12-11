package app.dolisty.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AssistChip
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.dolisty.core.TaskDetail
import kotlinx.coroutines.delay

/** The task screen's "Assigned to": whoever it is for, or a pick of people and a typed name. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AssigneeField(state: AppState, task: TaskDetail, edit: (() -> Unit) -> Unit) {
    val id = task.id
    val assignee = task.assignee
    if (assignee != null) {
        InputChip(
            selected = false,
            onClick = { edit { state.core.setAssignee(id, null) } },
            label = { Text(assignee) },
            trailingIcon = { Icon(Icons.Filled.Close, T("Unassign")) },
        )
        return
    }
    val people = remember(state.rev) { state.core.people() }
    var typed by remember(id) { mutableStateOf("") }
    if (people.isNotEmpty()) {
        FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for (name in people) {
                AssistChip(onClick = { edit { state.core.setAssignee(id, name) } }, label = { Text(name) })
            }
        }
    }
    OutlinedTextField(
        value = typed,
        onValueChange = { typed = it },
        placeholder = { Text(T("Type a name, press Enter")) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = {
            val name = typed.trim()
            if (name.isNotEmpty()) edit { state.core.setAssignee(id, name) }
            typed = ""
        }),
        modifier = Modifier.fillMaxWidth(),
    )
}

/** The fields a share needs; `projectId` empty joins one. */
@Composable
private fun ShareForm(state: AppState, projectId: String, onDone: () -> Unit) {
    val existing = remember(projectId) { state.core.shares().firstOrNull { projectId.isNotEmpty() && it.projectId == projectId } }
    var address by remember { mutableStateOf(existing?.address ?: "") }
    var user by remember { mutableStateOf(existing?.user ?: state.core.cloudInfo().let { if (it.provider == "webdav") it.webdavUser else "" }) }
    var password by remember { mutableStateOf("") }
    var passphrase by remember { mutableStateOf("") }
    var show by remember { mutableStateOf(false) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    var name by remember { mutableStateOf(state.core.yourName()) }
    val joining = projectId.isEmpty()
    val done = if (joining) T("Joined. The project appears once it has been read.") else T("Shared. Send the others the address and the passphrase.")

    Text(
        if (joining) T("Paste the address and the passphrase the person who shared it sent you. You need a sign-in to the same WebDAV server or shared folder.")
        else T("Everyone who opens this project's file sees its tasks and sections and can change them. The file is encrypted with the passphrase, kept in a WebDAV folder you all can reach (a shared Nextcloud folder, a NAS and others). Your other projects are not shared."),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    OutlinedTextField(
        value = name, onValueChange = { name = it },
        label = { Text(T("Your name")) },
        placeholder = { Text(T("How the others see you")) },
        singleLine = true,
        modifier = Modifier.fillMaxWidth(),
    )
    OutlinedTextField(
        value = address, onValueChange = { address = it },
        label = { Text(T("File address")) },
        placeholder = { Text("https://cloud.example.com/remote.php/dav/files/me/Shared/Party.dolisty") },
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
        modifier = Modifier.fillMaxWidth(),
    )
    OutlinedTextField(value = user, onValueChange = { user = it }, label = { Text(T("User name")) }, singleLine = true, modifier = Modifier.fillMaxWidth())
    OutlinedTextField(
        value = password, onValueChange = { password = it },
        label = { Text(T("App password")) },
        singleLine = true,
        visualTransformation = PasswordVisualTransformation(),
        modifier = Modifier.fillMaxWidth(),
    )
    OutlinedTextField(
        value = passphrase, onValueChange = { passphrase = it },
        label = { Text(T("Passphrase")) },
        placeholder = { Text(T("At least 8 characters")) },
        singleLine = true,
        visualTransformation = if (show) VisualTransformation.None else PasswordVisualTransformation(),
        trailingIcon = { IconButton(onClick = { show = !show }) { Icon(if (show) Icons.Filled.VisibilityOff else Icons.Filled.Visibility, null) } },
        modifier = Modifier.fillMaxWidth(),
    )
    error?.let { Text(it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall) }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        OutlinedButton(
            onClick = {
                working = true
                error = null
                if (name.trim() != state.core.yourName()) state.core.setYourName(name)
                val core = state.core
                val args = listOf(address.trim(), user, password, passphrase)
                state.background({ core.shareProject(projectId, args[0], args[1], args[2], args[3]) }) { problem ->
                    working = false
                    error = problem
                    if (problem == null) {
                        state.toast(done)
                        onDone()
                    }
                    state.changed()
                }
            },
            enabled = !working && address.isNotBlank() && passphrase.trim().length >= 8,
        ) { Text(if (joining) T("Join") else if (existing != null) T("Save") else T("Share")) }
        if (existing != null) {
            TextButton(onClick = {
                state.core.stopShare(projectId)
                state.toast(T("Stopped sharing. The tasks stay here."))
                state.changed()
                onDone()
            }) { Text(T("Stop sharing"), color = MaterialTheme.colorScheme.error) }
        }
        if (working) CircularProgressIndicator(Modifier.size(20.dp))
    }
}

/** The Share dialog of a project, or the Join dialog with an empty id. */
@Composable
fun ShareDialog(state: AppState, projectId: String) {
    val title = if (projectId.isEmpty()) T("Join a shared project")
    else T("Share \"{project}\"", "project" to (state.data.project(projectId)?.name ?: ""))
    AlertDialog(
        onDismissRequest = { state.sharing = null },
        title = { Text(title) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                ShareForm(state, projectId) { state.sharing = null }
            }
        },
        confirmButton = {},
        dismissButton = { TextButton(onClick = { state.sharing = null }) { Text(T("Close")) } },
    )
}

/** Settings → Shared projects. */
@Composable
fun SharesSection(state: AppState) {
    var tick by remember { mutableStateOf(0) }
    LaunchedEffect(Unit) {
        while (true) {
            delay(2000)
            tick++
        }
    }
    val shares = remember(state.rev, tick) { state.core.shares() }
    var name by remember { mutableStateOf(state.core.yourName()) }
    Text(
        T("Share a project from its menu. Type +Name in a task to assign it; filter with \"assigned to me\"."),
        style = MaterialTheme.typography.bodySmall,
    )
    OutlinedTextField(
        value = name,
        onValueChange = { name = it },
        label = { Text(T("Your name")) },
        placeholder = { Text(T("How the others see you")) },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
        keyboardActions = KeyboardActions(onDone = { state.core.setYourName(name); state.changed() }),
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
    )
    for (s in shares) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(vertical = 4.dp)) {
            Column(Modifier.weight(1f)) {
                Text(s.projectName, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(
                    s.error ?: if (s.busy) T("Syncing…") else s.lastSync ?: T("Waiting to sync."),
                    style = MaterialTheme.typography.bodySmall,
                    color = if (s.error != null) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (s.members.isNotEmpty()) {
                    Text(T("Members: {names}", "names" to s.members.joinToString(", ")), style = MaterialTheme.typography.bodySmall)
                }
            }
            if (s.projectId.isNotEmpty()) TextButton(onClick = { state.sharing = s.projectId }) { Text(T("Edit…")) }
        }
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedButton(onClick = { state.sharing = "" }) { Text(T("Join a shared project…")) }
        if (shares.isNotEmpty()) OutlinedButton(onClick = { state.core.shareSyncNow() }) { Text(T("Sync now")) }
    }
}
