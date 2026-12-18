package app.dolisty.ui

import android.app.Activity
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Fingerprint
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import app.dolisty.AppLock

/** Shown in place of the app while it is locked. */
@Composable
fun LockScreen(state: AppState, activity: Activity) {
    val app = state.app
    var code by remember { mutableStateOf("") }
    var error by remember { mutableStateOf<String?>(null) }
    val focus = remember { FocusRequester() }
    // A fingerprint or face works only once the passcode is on this phone.
    val biometrics = !app.needsPasscode && AppLock.biometricsWanted(activity) && AppLock.biometricsAvailable(activity)
    fun open() {
        AppLock.unlocked()
        state.changed()
        state.setActive(true)
    }
    fun tryCode() {
        if (code.isEmpty()) return
        val right = if (app.needsPasscode) app.unlock(code) else app.core.checkPasscode(code)
        if (right) {
            code = ""
            error = null
            app.core.takeNote()?.let { state.toast(it) }
            open()
        } else {
            code = ""
            error = T("That is not the passcode.")
        }
    }
    fun askBiometrics() = AppLock.askBiometrics(activity, T("Unlock Dolisty"), T("Use passcode")) { open() }
    LaunchedEffect(Unit) {
        if (biometrics) askBiometrics() else runCatching { focus.requestFocus() }
    }
    Surface(color = MaterialTheme.colorScheme.background, modifier = Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
            Column(
                Modifier.widthIn(max = 360.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                DolistyMark(Modifier.size(56.dp))
                Text(T("Dolisty is locked"), style = MaterialTheme.typography.headlineSmall)
                Text(T("Type your passcode to open your tasks."), color = MaterialTheme.colorScheme.onSurfaceVariant)
                OutlinedTextField(
                    value = code,
                    onValueChange = { code = it; error = null },
                    label = { Text(T("Passcode")) },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { tryCode() }),
                    isError = error != null,
                    supportingText = error?.let { { Text(it) } },
                    modifier = Modifier.fillMaxWidth().focusRequester(focus),
                )
                Button(onClick = { tryCode() }, modifier = Modifier.fillMaxWidth()) { Text(T("Unlock")) }
                if (biometrics) {
                    OutlinedButton(onClick = { askBiometrics() }, modifier = Modifier.fillMaxWidth()) {
                        Icon(Icons.Outlined.Fingerprint, null)
                        Spacer(Modifier.size(8.dp))
                        Text(T("Use fingerprint or face"))
                    }
                }
                Text(
                    T("A forgotten passcode cannot be recovered: without it the data file cannot be read."),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

/** "Immediately", "5 minutes", "1 hour". */
fun lockAfterLabel(minutes: Int): String = when {
    minutes == 0 -> T("Immediately")
    minutes % 60 == 0 -> TN("{n} hour", "{n} hours", minutes / 60).replace("{n}", (minutes / 60).toString())
    else -> TN("{n} minute", "{n} minutes", minutes).replace("{n}", minutes.toString())
}

/** Settings → App lock. */
@Composable
fun LockSection(state: AppState) {
    val context = LocalContext.current
    val core = state.core
    var tick by remember { mutableIntStateOf(0) }
    val enabled = remember(state.rev, tick) { core.lockEnabled() }
    var current by remember { mutableStateOf("") }
    var code by remember { mutableStateOf("") }
    var again by remember { mutableStateOf("") }
    var message by remember { mutableStateOf<String?>(null) }
    var changing by remember { mutableStateOf(false) }
    var afterMenu by remember { mutableStateOf(false) }
    var biometrics by remember { mutableStateOf(AppLock.biometricsWanted(context)) }
    @Composable
    fun Field(value: String, label: String, change: (String) -> Unit) {
        OutlinedTextField(
            value = value,
            onValueChange = change,
            label = { Text(label) },
            singleLine = true,
            visualTransformation = PasswordVisualTransformation(),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
            modifier = Modifier.fillMaxWidth(),
        )
    }
    fun apply(old: String?, new: String?) {
        if (new != null && new != again) {
            message = T("The two passcodes are not the same.")
            return
        }
        val error = core.setPasscode(old, new)
        if (error != null) {
            message = error
            return
        }
        if (new != null) AppLock.savePasscode(context, new) else AppLock.forgetPasscode(context)
        message = when {
            new == null -> T("App lock is off. The data file is plain JSON again.")
            enabled -> T("The passcode is changed.")
            else -> T("App lock is on. The data file is encrypted.")
        }
        AppLock.unlocked()
        current = ""; code = ""; again = ""; changing = false
        tick++
        state.changed()
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (!enabled) {
            Text(
                T("Lock Dolisty with a passcode. The data file is then encrypted with it, and Dolisty asks for it when it starts and after you have been away."),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Field(code, T("New passcode")) { code = it }
            Field(again, T("Repeat it")) { again = it }
            OutlinedButton(onClick = { apply(null, code) }) { Text(T("Turn on app lock")) }
        } else {
            Text(
                T("The data file on this device is encrypted with your passcode."),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            if (AppLock.biometricsAvailable(context)) {
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                    Text(T("Unlock with fingerprint or face"), Modifier.weight(1f))
                    Switch(checked = biometrics, onCheckedChange = {
                        biometrics = it
                        AppLock.setBiometricsWanted(context, it)
                    })
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(T("Ask again after"), Modifier.weight(1f))
                Box {
                    val minutes = remember(state.rev, tick) { core.lockAfterMinutes().toInt() }
                    TextButton(onClick = { afterMenu = true }) { Text(lockAfterLabel(minutes)) }
                    DropdownMenu(expanded = afterMenu, onDismissRequest = { afterMenu = false }) {
                        for (m in core.lockAfterChoices()) {
                            DropdownMenuItem(text = { Text(lockAfterLabel(m.toInt())) }, onClick = {
                                afterMenu = false
                                core.setLockAfterMinutes(m)
                                tick++
                                state.changed()
                            })
                        }
                    }
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = { AppLock.locked = true }) { Text(T("Lock now")) }
                OutlinedButton(onClick = { changing = !changing; message = null }) { Text(T("Change or turn off…")) }
            }
            if (changing) {
                Field(current, T("Current passcode")) { current = it }
                Field(code, T("New passcode")) { code = it }
                Field(again, T("Repeat it")) { again = it }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = { apply(current, code) }) { Text(T("Change passcode")) }
                    TextButton(onClick = { apply(current, null) }) {
                        Text(T("Turn off app lock"), color = MaterialTheme.colorScheme.error)
                    }
                }
            }
        }
        message?.let { Text(it, style = MaterialTheme.typography.bodyMedium) }
        Spacer(Modifier.height(2.dp))
        Text(
            T("A forgotten passcode cannot be recovered: without it the data file cannot be read. Exports, auto export, .ics copies and attached files are not encrypted."),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
