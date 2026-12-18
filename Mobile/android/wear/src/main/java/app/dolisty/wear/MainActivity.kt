package app.dolisty.wear

import android.app.RemoteInput
import android.content.ActivityNotFoundException
import android.content.Intent
import android.os.Bundle
import android.speech.RecognizerIntent
import android.view.HapticFeedbackConstants
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.wear.compose.foundation.lazy.ScalingLazyColumn
import androidx.wear.compose.foundation.lazy.items
import androidx.wear.compose.foundation.lazy.rememberScalingLazyListState
import androidx.wear.compose.material.Chip
import androidx.wear.compose.material.ChipDefaults
import androidx.wear.compose.material.Colors
import androidx.wear.compose.material.Icon
import androidx.wear.compose.material.ListHeader
import androidx.wear.compose.material.MaterialTheme
import androidx.wear.compose.material.PositionIndicator
import androidx.wear.compose.material.Scaffold
import androidx.wear.compose.material.Text
import androidx.wear.compose.material.TimeText
import androidx.wear.input.RemoteInputIntentHelper

/**
 * Dolisty on Wear OS: today's tasks from the phone app, a tap to complete
 * one, and a new task by voice (or the watch's keyboard where it has no
 * speech recognition).
 */
class MainActivity : ComponentActivity() {
    private val store by lazy { WearStore(this) }

    private val spoken = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val data = result.data ?: return@registerForActivityResult
        val text = data.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)?.firstOrNull()
            ?: RemoteInput.getResultsFromIntent(data)?.getCharSequence(INPUT_KEY)?.toString()
        if (!text.isNullOrBlank()) store.add(text)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme(colors = Colors(primary = Accent, primaryVariant = Accent)) {
                TodayScreen(store, onAdd = ::speak)
            }
        }
    }

    override fun onResume() {
        super.onResume()
        store.start()
    }

    override fun onPause() {
        store.stop()
        super.onPause()
    }

    /** Speech recognition, or the system's text input (voice, keyboard). */
    private fun speak() {
        val prompt = store.label("speak", R.string.add)
        val voice = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            .putExtra(RecognizerIntent.EXTRA_PROMPT, prompt)
        try {
            spoken.launch(voice)
            return
        } catch (_: ActivityNotFoundException) {
        }
        val input = RemoteInputIntentHelper.createActionRemoteInputIntent()
        RemoteInputIntentHelper.putRemoteInputsExtra(
            input,
            listOf(RemoteInput.Builder(INPUT_KEY).setLabel(prompt).build()),
        )
        runCatching { spoken.launch(input) }
    }

    companion object {
        private const val INPUT_KEY = "task"
        private val Accent = Color(0xFFFF5B47)
    }
}

@Composable
fun TodayScreen(store: WearStore, onAdd: () -> Unit) {
    val list = rememberScalingLazyListState()
    val view = LocalView.current
    val tasks = store.visible
    Scaffold(
        timeText = { TimeText() },
        positionIndicator = { PositionIndicator(scalingLazyListState = list) },
    ) {
        ScalingLazyColumn(state = list, modifier = Modifier.fillMaxSize()) {
            item {
                ListHeader {
                    Text(store.label("today", R.string.today))
                }
            }
            item {
                Chip(
                    onClick = onAdd,
                    label = { Text(store.label("add", R.string.add)) },
                    icon = { Icon(painterResource(R.drawable.ic_mic), contentDescription = null) },
                    colors = ChipDefaults.primaryChipColors(),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            store.note?.let { added ->
                item {
                    Text(
                        "✓ $added",
                        color = Color(0xFF7BD88F),
                        style = MaterialTheme.typography.caption2,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.padding(horizontal = 8.dp),
                    )
                }
            }
            if (tasks.isEmpty()) {
                item {
                    Text(
                        if (store.hasFeed) store.label("empty", R.string.empty) else store.label("open", R.string.open_phone),
                        style = MaterialTheme.typography.caption1,
                        color = MaterialTheme.colors.onSurfaceVariant,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.padding(8.dp),
                    )
                }
            }
            items(tasks, key = { it.id }) { task ->
                Chip(
                    onClick = {
                        view.performHapticFeedback(HapticFeedbackConstants.CONFIRM)
                        store.complete(task)
                    },
                    enabled = !task.isNote,
                    label = { Text(task.title, maxLines = 3, overflow = TextOverflow.Ellipsis) },
                    secondaryLabel = task.detail.takeIf { it.isNotBlank() }?.let { detail ->
                        {
                            Text(
                                detail,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                color = if (task.overdue) Color(0xFFFF6B5B) else Color.Unspecified,
                            )
                        }
                    },
                    icon = if (task.isNote) null else {
                        { Icon(painterResource(R.drawable.ic_circle), contentDescription = null, tint = ring(task.priority)) }
                    },
                    colors = ChipDefaults.secondaryChipColors(),
                    modifier = Modifier.fillMaxWidth().semantics { contentDescription = task.title },
                )
            }
        }
    }
}

/** The priority's colour, as in the phone app and its widget. */
private fun ring(priority: Int): Color = when (priority) {
    1 -> Color(0xFFE8321F)
    2 -> Color(0xFFE68A00)
    3 -> Color(0xFF3A7BD5)
    else -> Color(0xFFB0B0B0)
}
