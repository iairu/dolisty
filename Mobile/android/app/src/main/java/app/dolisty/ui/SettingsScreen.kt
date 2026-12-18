package app.dolisty.ui

import android.Manifest
import android.app.AlarmManager
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import app.dolisty.BuildConfig
import app.dolisty.R
import app.dolisty.Reminders
import kotlinx.coroutines.delay

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsScreen(state: AppState) {
    val context = LocalContext.current
    val core = state.core
    var tick by remember { mutableIntStateOf(0) }
    val prefs = remember(state.rev, tick) { core.preferences() }
    val sync = remember(state.rev, tick) { core.syncInfo() }
    var code by remember { mutableStateOf(sync.code) }
    var deviceName by remember { mutableStateOf(sync.deviceName) }
    var newPeer by remember { mutableStateOf("") }
    var reminderTime by remember { mutableStateOf(prefs.defaultReminderTime) }

    // The sync status changes on its own; look again every two seconds.
    LaunchedEffect(Unit) {
        while (true) {
            delay(2000)
            tick++
        }
    }
    val notifyPermission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { tick++ }
    fun saveSync(enabled: Boolean = sync.enabled, peers: List<String> = sync.peers) {
        core.setSync(enabled, code, deviceName, peers)
        state.changed()
    }

    Scaffold(topBar = {
        TopAppBar(
            title = { Text(stringResource(R.string.settings)) },
            navigationIcon = { IconButton(onClick = { state.back() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back)) } },
        )
    }) { padding ->
        Column(Modifier.padding(padding).fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp)) {
            Heading(stringResource(R.string.reminders))
            Toggle(stringResource(R.string.notifications), prefs.notifications) {
                core.setPreferences(prefs.copy(notifications = it)); state.changed()
            }
            Toggle(T("Skip reminders of tasks completed before their time"), prefs.skipDoneReminders) {
                core.setPreferences(prefs.copy(skipDoneReminders = it)); state.changed()
            }
            if (!Reminders.canNotify(context) && Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                OutlinedButton(onClick = { notifyPermission.launch(Manifest.permission.POST_NOTIFICATIONS) }) {
                    Text(stringResource(R.string.allow_notifications))
                }
            }
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S &&
                !context.getSystemService(AlarmManager::class.java).canScheduleExactAlarms()
            ) {
                Text(stringResource(R.string.exact_alarms_explain), style = MaterialTheme.typography.bodySmall)
                OutlinedButton(onClick = {
                    context.startActivity(Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:" + context.packageName)))
                }) { Text(stringResource(R.string.allow_exact_alarms)) }
            }
            OutlinedTextField(
                value = reminderTime,
                onValueChange = { reminderTime = it },
                label = { Text(stringResource(R.string.default_reminder_time)) },
                placeholder = { Text("09:00") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = {
                    core.setPreferences(prefs.copy(defaultReminderTime = reminderTime)); state.changed()
                    reminderTime = core.preferences().defaultReminderTime
                }),
                modifier = Modifier.fillMaxWidth(),
            )

            Heading(stringResource(R.string.lists))
            Toggle(stringResource(R.string.show_completed), prefs.showCompleted) {
                core.setPreferences(prefs.copy(showCompleted = it)); state.changed()
            }
            Toggle(T("Compact mode"), state.compactList) { state.setCompact(it) }

            Heading(T("Appearance"))
            AppearanceSection(state)

            Heading(T("Preferences"))
            PreferencesSection(state)

            Heading(stringResource(R.string.sync))
            Text(stringResource(R.string.sync_explain), style = MaterialTheme.typography.bodySmall)
            Toggle(stringResource(R.string.sync_on), sync.enabled) { saveSync(enabled = it) }
            OutlinedTextField(
                value = code,
                onValueChange = { code = it },
                label = { Text(stringResource(R.string.sync_code)) },
                singleLine = true,
                isError = code.isNotBlank() && !sync.codeOk,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { saveSync() }),
                modifier = Modifier.fillMaxWidth(),
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 4.dp)) {
                OutlinedButton(onClick = { code = core.newSyncCode(); saveSync() }) { Text(stringResource(R.string.new_code)) }
                OutlinedButton(onClick = { saveSync(); core.syncNow() }) { Text(stringResource(R.string.sync_now)) }
            }
            if (code.isNotBlank() && !sync.codeOk) {
                Text(stringResource(R.string.code_short), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodySmall)
            }
            OutlinedTextField(
                value = deviceName,
                onValueChange = { deviceName = it },
                label = { Text(stringResource(R.string.device_name)) },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { saveSync() }),
                modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
            )
            Text(stringResource(R.string.computers), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 12.dp))
            Text(stringResource(R.string.computers_explain), style = MaterialTheme.typography.bodySmall)
            for (peer in sync.peers) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(peer, Modifier.weight(1f))
                    IconButton(onClick = { saveSync(peers = sync.peers - peer) }) { Icon(Icons.Filled.Close, stringResource(R.string.remove)) }
                }
            }
            OutlinedTextField(
                value = newPeer,
                onValueChange = { newPeer = it },
                placeholder = { Text("192.168.1.20") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = {
                    if (newPeer.isNotBlank()) saveSync(peers = sync.peers + newPeer.trim())
                    newPeer = ""
                }),
                modifier = Modifier.fillMaxWidth(),
            )
            if (sync.enabled) {
                Spacer(Modifier.height(8.dp))
                sync.address?.let { Text(stringResource(R.string.this_phone_at, it), style = MaterialTheme.typography.bodySmall) }
                sync.error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
                if (sync.devices.isEmpty()) {
                    Text(stringResource(R.string.looking), style = MaterialTheme.typography.bodySmall)
                }
                for (d in sync.devices) {
                    Text(
                        "${d.name}: " + (d.error ?: d.lastSync ?: "…"),
                        style = MaterialTheme.typography.bodySmall,
                        color = if (d.error != null) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface,
                    )
                }
            }

            Heading(stringResource(R.string.cloud_sync))
            CloudSection(state)

            Heading(T("Shared projects"))
            SharesSection(state)

            Heading(T("Calendar sync"))
            CalendarSyncSection(state)

            Heading(T("Calendars"))
            CalendarsSection(state)

            Heading(T("Assistant"))
            AssistantSection(state)

            Heading(T("App lock"))
            LockSection(state)

            Heading(T("Data"))
            DataSection(state)

            Heading(T("Help"))
            Text(
                T("Questions, problems and ideas go to GitHub Issues. Open a new issue and we will get back to you."),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.padding(top = 8.dp)) {
                OutlinedButton(onClick = { openLink(context, GET_HELP_URL) }) { Text(T("Get help on GitHub")) }
                OutlinedButton(onClick = { openLink(context, feedbackUrl()) }) { Text(T("Submit feedback…")) }
            }
            Spacer(Modifier.height(24.dp))
            Text(stringResource(R.string.about), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}

/** GitHub Issues is where people get help: the issue chooser (bug, idea, question). */
private const val GET_HELP_URL = "https://github.com/iairu/dolisty/issues/new/choose"

/** A new feedback issue with the version field filled in, like "0.5.7 on Android". */
private fun feedbackUrl(): String =
    "https://github.com/iairu/dolisty/issues/new?template=feedback.yml&version=" +
        Uri.encode("${BuildConfig.VERSION_NAME} on Android")

private fun openLink(context: android.content.Context, url: String) {
    runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
}

@Composable
private fun Heading(text: String) {
    HorizontalDivider(Modifier.padding(top = 16.dp, bottom = 8.dp))
    Text(text, style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.primary)
}

@Composable
private fun Toggle(label: String, value: Boolean, onChange: (Boolean) -> Unit) {
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
        Text(label, Modifier.weight(1f))
        Switch(checked = value, onCheckedChange = onChange)
    }
}
