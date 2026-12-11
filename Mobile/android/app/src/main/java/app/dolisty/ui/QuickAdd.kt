package app.dolisty.ui

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.Mic
import androidx.compose.material.icons.filled.Stop
import androidx.compose.material3.AssistChip
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import app.dolisty.R
import app.dolisty.Voice
import app.dolisty.core.normaliseSpoken

/**
 * Quick add: type or speak "Call Anna tomorrow 9am p1 #Work"; the chips
 * show what Dolisty reads before it is added.
 */
@Composable
fun QuickAdd(
    state: AppState,
    listId: String,
    parentId: String?,
    text: String,
    onText: (String) -> Unit,
    modifier: Modifier = Modifier,
    /** Above a list, under its controls, rather than at the bottom of the screen. */
    top: Boolean = false,
) {
    val context = LocalContext.current
    val voice = remember { Voice(context) }
    var listening by remember { mutableStateOf(false) }
    val chips = remember(text) { if (text.isBlank()) emptyList() else state.core.preview(text) }
    val noVoice = stringResource(R.string.voice_unavailable)
    val voiceFailed = stringResource(R.string.voice_failed)
    val micDenied = stringResource(R.string.mic_denied)
    DisposableEffect(Unit) { onDispose { voice.stop() } }
    // "Add a task" on the home-screen widget: straight to typing.
    val focus = remember { FocusRequester() }
    LaunchedEffect(state.quickFocus) {
        if (state.quickFocus > 0 && parentId == null) runCatching { focus.requestFocus() }
    }

    fun startVoice() {
        if (!voice.available()) return state.toast(noVoice)
        val before = text.trim()
        listening = true
        voice.start(
            onPartial = { onText(listOf(before, it).filter(String::isNotBlank).joinToString(" ")) },
            onDone = { heard ->
                listening = false
                if (heard != null) {
                    onText(listOf(before, normaliseSpoken(heard)).filter(String::isNotBlank).joinToString(" "))
                }
            },
            onError = {
                listening = false
                state.toast(voiceFailed)
            },
        )
    }
    val askMic = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        if (ok) startVoice() else state.toast(micDenied)
    }

    fun submit() {
        if (text.isBlank()) return
        state.core.add(text, listId, parentId)
        onText("")
        state.changed()
    }

    Surface(tonalElevation = if (top) 0.dp else 3.dp, color = if (top) MaterialTheme.colorScheme.background else MaterialTheme.colorScheme.surface, modifier = modifier.fillMaxWidth()) {
        Column((if (top) Modifier else Modifier.navigationBarsPadding()).padding(horizontal = 12.dp, vertical = if (top) 4.dp else 8.dp)) {
            if (chips.isNotEmpty()) {
                Row(
                    Modifier.horizontalScroll(rememberScrollState()).padding(bottom = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    for (c in chips) AssistChip(onClick = {}, label = { Text(c) })
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedTextField(
                    value = text,
                    onValueChange = onText,
                    placeholder = {
                        Text(
                            stringResource(if (listening) R.string.listening else if (parentId != null) R.string.add_subtask_hint else R.string.quick_add_hint),
                            maxLines = 1,
                            overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                        )
                    },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { submit() }),
                    modifier = Modifier.weight(1f).focusRequester(focus),
                )
                IconButton(onClick = {
                    if (listening) {
                        voice.stop()
                        listening = false
                    } else if (ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) {
                        startVoice()
                    } else {
                        askMic.launch(Manifest.permission.RECORD_AUDIO)
                    }
                }) {
                    Icon(
                        if (listening) Icons.Filled.Stop else Icons.Filled.Mic,
                        stringResource(R.string.voice),
                        tint = if (listening) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                FilledIconButton(
                    onClick = { submit() },
                    enabled = text.isNotBlank(),
                    colors = IconButtonDefaults.filledIconButtonColors(),
                ) {
                    Icon(Icons.AutoMirrored.Filled.Send, stringResource(R.string.add))
                }
            }
        }
    }
}
