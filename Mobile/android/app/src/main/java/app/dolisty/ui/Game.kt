package app.dolisty.ui

import android.content.Context
import android.media.AudioManager
import android.media.ToneGenerator
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.MoreVert
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.EmojiEvents
import androidx.compose.material.icons.outlined.LocalFireDepartment
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Repeat
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.dolisty.DolistyApp
import app.dolisty.LiveTimer
import app.dolisty.core.DayCount
import kotlin.math.cos
import kotlin.math.sin

// -- Focus timer ----------------------------------------------------------------

fun mmss(ms: Long): String {
    val s = (ms + 999) / 1000
    return "%d:%02d".format(s / 60, s % 60)
}

/**
 * The focus timer: a work period, then a break. Finished work periods are
 * kept as focus sessions (and earn karma). The timer runs across screens and
 * with the app closed: its state is kept on this phone, an alarm ends the
 * period, and [LiveTimer] shows it on the lock screen and in the shade.
 */
object Focus {
    var work by mutableStateOf(true)
        private set
    private var startedAt by mutableStateOf<Long?>(null)
    var banked by mutableLongStateOf(0L)
        private set
    var taskId by mutableStateOf<String?>(null)
        private set
    var now by mutableLongStateOf(System.currentTimeMillis())
        private set

    /** Its notification was swiped away: it stays away until the timer is started again. */
    private var dismissed = false

    /** The open screens, while the app is in front: a period's end shows there instead of as a notification. */
    var onScreen: AppState? = null

    val running get() = startedAt != null
    val active get() = running || banked > 0

    private fun elapsed() = banked + (startedAt?.let { now - it } ?: 0L)

    fun length(state: AppState): Long {
        val p = state.data.prefs
        return 60_000L * (if (work) p.focusLength else p.breakLength)
    }

    /** The same without the screens. */
    private fun length(app: DolistyApp): Long = 60_000L * app.core.focusLength(work).toLong()

    fun left(state: AppState): Long = maxOf(0L, length(state) - elapsed())

    /** Start a period, or carry on with a paused one. */
    fun start(app: DolistyApp) {
        if (running) return
        now = System.currentTimeMillis()
        startedAt = now
        dismissed = false
        LiveTimer.clearEnd(app)
        update(app)
    }

    fun pause(app: DolistyApp) {
        val started = startedAt ?: return
        now = System.currentTimeMillis()
        banked += maxOf(0L, now - started)
        startedAt = null
        update(app)
    }

    fun toggle(app: DolistyApp) = if (running) pause(app) else start(app)

    fun reset(app: DolistyApp) {
        startedAt = null
        banked = 0
        update(app)
    }

    /** What the period is for; null for no task. */
    fun pick(app: DolistyApp, id: String?) {
        taskId = id
        update(app)
    }

    fun focusOn(state: AppState, id: String) {
        taskId = id
        work = true
        reset(state.app)
        start(state.app)
        state.show("page:focus")
    }

    /** Skip to the break, or skip the break. */
    fun skip(app: DolistyApp) {
        work = !work
        reset(app)
    }

    /** Called every second while the app is on screen, and by the alarm at the period's end. */
    fun check(app: DolistyApp) {
        now = System.currentTimeMillis()
        // The locked stand-in data has no place for the finished period yet.
        if (!running || app.needsPasscode) return
        val length = onScreen?.let { length(it) } ?: length(app)
        if (elapsed() < length) return
        val minutes = (length / 60_000).toInt()
        val finished = work
        work = !work
        reset(app)
        if (finished) app.core.addFocus(taskId, minutes.toUInt())
        val screen = onScreen
        if (screen == null) {
            if (finished) {
                app.onOutsideChange?.invoke()
                app.refreshSystem()
            }
            LiveTimer.showEnd(app, finished, minutes)
            return
        }
        val prefs = screen.data.prefs
        if (finished) screen.changed()
        if (prefs.notificationSound) Sounds.reminder()
        screen.toast(
            if (!finished) T("Break over. Ready for the next focus period.")
            else if (prefs.gameMode) T("Focus done: {minutes} minutes, +{karma} karma. Time for a break.", "minutes" to minutes.toString(), "karma" to "5")
            else T("Focus done: {minutes} minutes. Time for a break.", "minutes" to minutes.toString()),
        )
    }

    /** A button on the timer's notification, or its removal. */
    fun act(app: DolistyApp, action: String) {
        val was = running
        check(app)
        // The period ended just before the tap: its end shows instead.
        if (was && !running) return
        when (action) {
            LiveTimer.START -> start(app)
            LiveTimer.PAUSE -> pause(app)
            LiveTimer.STOP -> reset(app)
            LiveTimer.SKIP -> {
                skip(app)
                start(app)
            }
            LiveTimer.DISMISSED -> {
                dismissed = true
                save(app)
            }
        }
    }

    // -- Kept on this phone, so the timer outlives the app's process ---------

    private fun store(app: DolistyApp) = app.getSharedPreferences("focus", Context.MODE_PRIVATE)

    private fun save(app: DolistyApp) {
        store(app).edit()
            .putBoolean("work", work)
            .putLong("startedAt", startedAt ?: 0L)
            .putLong("banked", banked)
            .putString("task", taskId)
            .putBoolean("dismissed", dismissed)
            .apply()
    }

    fun restore(app: DolistyApp) {
        val s = store(app)
        work = s.getBoolean("work", true)
        startedAt = s.getLong("startedAt", 0L).takeIf { it > 0 }
        banked = s.getLong("banked", 0L)
        taskId = s.getString("task", null)
        dismissed = s.getBoolean("dismissed", false)
    }

    private fun update(app: DolistyApp) {
        save(app)
        refresh(app)
    }

    /** Bring the alarm and the notification in step with the timer, also after a restart or a change in Settings. */
    fun refresh(app: DolistyApp) {
        if (app.needsPasscode) return
        val left = if (active) maxOf(0L, length(app) - banked - (startedAt?.let { System.currentTimeMillis() - it } ?: 0L)) else 0L
        LiveTimer.schedule(app, if (running) System.currentTimeMillis() + left else null)
        if (active && !dismissed) {
            LiveTimer.showFocus(app, work, running, left, taskId?.let { app.core.task(it)?.title })
        } else {
            LiveTimer.clearFocus(app)
        }
    }
}

/**
 * The start/stop timer of a task (Time spent), when it was started on this
 * phone: one started on another device is that device's to show, as this
 * phone may not hear for hours that it stopped.
 */
object TaskTimer {
    private fun store(app: DolistyApp) = app.getSharedPreferences("task-timer", Context.MODE_PRIVATE)

    fun start(app: DolistyApp, id: String): Boolean {
        if (!app.core.startTimer(id)) return false
        store(app).edit().putString("task", id).putBoolean("dismissed", false).apply()
        return true
    }

    fun act(app: DolistyApp, action: String) {
        val id = store(app).getString("task", null) ?: return
        when (action) {
            LiveTimer.STOP -> {
                app.core.stopTimer(id)
                app.onOutsideChange?.invoke()
                app.refreshSystem()
            }
            LiveTimer.DISMISSED -> store(app).edit().putBoolean("dismissed", true).apply()
        }
    }

    /** After any change: show the timer, or take it away once it stopped. */
    fun refresh(app: DolistyApp) {
        val id = store(app).getString("task", null) ?: return
        val task = app.core.task(id)
        val started = task?.timerStarted
        if (started == null) {
            store(app).edit().clear().apply()
            LiveTimer.clearTask(app)
        } else if (!store(app).getBoolean("dismissed", false)) {
            LiveTimer.showTask(app, id, task.title, started * 1000)
        }
    }
}

object Sounds {
    private fun beep(tone: Int, ms: Int) {
        runCatching {
            val g = ToneGenerator(AudioManager.STREAM_NOTIFICATION, 70)
            g.startTone(tone, ms)
            android.os.Handler(android.os.Looper.getMainLooper()).postDelayed({ g.release() }, ms + 200L)
        }
    }

    fun done() = beep(ToneGenerator.TONE_PROP_ACK, 160)
    fun reminder() = beep(ToneGenerator.TONE_PROP_BEEP2, 300)
}

@Composable
fun FocusPage(state: AppState) {
    val data = state.data
    val left = Focus.left(state)
    val total = Focus.length(state)
    val today = today()
    val candidates = data.tasks.filter { t -> !t.checked && ((t.dueDate?.let { it <= today } ?: false) || t.priority <= 2) }
        .let { list -> Focus.taskId?.let { id -> if (list.none { it.id == id }) listOfNotNull(data.task(id)) + list else list } ?: list }
    val sessions = data.focusSessions.filter { localStamp(it.startedAt)?.toLocalDate()?.toString() == today }.reversed()
    var picking by remember { mutableStateOf(false) }
    LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                Text(if (Focus.work) T("Focus") else T("Break"), style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Box(Modifier.size(220.dp).padding(8.dp), contentAlignment = Alignment.Center) {
                    val accent = if (Focus.work) MaterialTheme.colorScheme.primary else Color(0xFF1E9E6A)
                    val track = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.08f)
                    Canvas(Modifier.fillMaxSize()) {
                        drawArc(track, 0f, 360f, false, style = Stroke(14.dp.toPx()))
                        drawArc(accent, -90f, 360f * (1f - left.toFloat() / total.coerceAtLeast(1)), false, style = Stroke(14.dp.toPx(), cap = StrokeCap.Round))
                    }
                    Text(mmss(left), fontSize = 44.sp, fontWeight = FontWeight.Light)
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(onClick = { Focus.toggle(state.app) }) {
                        Text(if (Focus.running) T("Pause") else if (Focus.banked > 0) T("Carry on") else T("Start"))
                    }
                    OutlinedButton(onClick = { Focus.reset(state.app) }) { Text(T("Reset")) }
                    OutlinedButton(onClick = { Focus.skip(state.app) }) { Text(if (Focus.work) T("Skip to break") else T("Skip break")) }
                }
            }
        }
        item {
            Text(T("Working on"), style = MaterialTheme.typography.labelLarge)
            Box {
                OutlinedButton(onClick = { picking = true }, modifier = Modifier.fillMaxWidth()) {
                    Text(Focus.taskId?.let { data.task(it)?.title } ?: T("No task"), maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                DropdownMenu(expanded = picking, onDismissRequest = { picking = false }) {
                    DropdownMenuItem(text = { Text(T("No task")) }, onClick = { Focus.pick(state.app, null); picking = false })
                    for (t in candidates.take(40)) {
                        DropdownMenuItem(text = { Text(t.title, maxLines = 1) }, onClick = { Focus.pick(state.app, t.id); picking = false })
                    }
                }
            }
            Text(
                T("Lists tasks due today, overdue ones and P1 or P2. Any task can be picked from its menu: Focus on this."),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
        item { Text(T("Today"), style = MaterialTheme.typography.titleSmall) }
        if (sessions.isEmpty()) item { Text(T("No focus periods yet today."), color = MaterialTheme.colorScheme.onSurfaceVariant) }
        items(sessions, key = { it.id }) { s ->
            Row {
                Text(s.taskName.ifEmpty { T("No task") }, modifier = Modifier.weight(1f))
                Text(T("{minutes} min", "minutes" to s.minutes.toString()), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

// -- Habits -----------------------------------------------------------------------

@Composable
fun HabitsPage(state: AppState) {
    val habits = state.data.habits
    var editing by remember { mutableStateOf<DHabit?>(null) }
    var adding by remember { mutableStateOf(false) }
    val days = (6 downTo 0).map { addDays(today(), -it.toLong()) }
    Box(Modifier.fillMaxSize()) {
        if (habits.isEmpty()) {
            Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                EmptyState(T("Habits"), Icons.Outlined.Repeat)
                Button(onClick = { adding = true }) { Text(T("Add habit")) }
            }
        } else {
            LazyColumn(contentPadding = PaddingValues(bottom = 88.dp)) {
                items(habits, key = { it.id }) { h ->
                    HabitRow(state, h, days, edit = { editing = h })
                    HorizontalDivider()
                }
                item {
                    TextButton(onClick = { adding = true }, modifier = Modifier.padding(12.dp)) {
                        Icon(Icons.Outlined.Add, null)
                        Spacer(Modifier.width(6.dp))
                        Text(T("Add habit"))
                    }
                }
            }
        }
    }
    if (adding) HabitEditor(state, null) { adding = false }
    editing?.let { h -> HabitEditor(state, h) { editing = null } }
}

@Composable
private fun HabitRow(state: AppState, habit: DHabit, days: List<String>, edit: () -> Unit) {
    val streak = remember(state.rev, habit.id) { state.core.habitStreak(habit.id).toInt() }
    var menu by remember { mutableStateOf(false) }
    val colour = parseColor(habit.color)
    Column(Modifier.padding(horizontal = 16.dp, vertical = 10.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(10.dp).background(colour, CircleShape))
            Spacer(Modifier.width(8.dp))
            Text(habit.name, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
            if (streak > 0) {
                Icon(Icons.Outlined.LocalFireDepartment, null, Modifier.size(16.dp), tint = Color(0xFFE07B00))
                Text(TN("{n} day", "{n} days", streak), style = MaterialTheme.typography.labelMedium, color = Color(0xFFE07B00))
            }
            Box {
                IconButton(onClick = { menu = true }) { Icon(Icons.Filled.MoreVert, T("More")) }
                DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                    DropdownMenuItem(text = { Text(T("Edit")) }, onClick = { menu = false; edit() })
                    DropdownMenuItem(text = { Text(T("Delete habit")) }, onClick = {
                        menu = false
                        if (state.remove("habit", habit.id, T("Delete habit"))) state.toast(T("Habit deleted. Ctrl+Z brings it back."))
                    })
                }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            for (day in days) {
                val on = day in habit.done
                val weekday = java.time.LocalDate.parse(day).dayOfWeek.value % 7
                val planned = habit.daysOfWeek.isEmpty() || weekday in habit.daysOfWeek
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(weekdayLetter(day), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Box(
                        Modifier
                            .size(34.dp)
                            .background(if (on) colour else MaterialTheme.colorScheme.onSurface.copy(alpha = if (planned) 0.12f else 0.04f), CircleShape)
                            .clickable { if (state.core.toggleHabit(habit.id, day)) state.changed() },
                        contentAlignment = Alignment.Center,
                    ) {
                        if (on) Icon(Icons.Filled.Check, dayLong(day), tint = Color.White, modifier = Modifier.size(16.dp))
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun HabitEditor(state: AppState, habit: DHabit?, close: () -> Unit) {
    var name by remember { mutableStateOf(habit?.name ?: "") }
    var colour by remember { mutableStateOf(habit?.color ?: "#1E9E6A") }
    var days by remember { mutableStateOf(habit?.daysOfWeek?.toSet() ?: emptySet()) }
    val letters = listOf(T("Su"), T("Mo"), T("Tu"), T("We"), T("Th"), T("Fr"), T("Sa"))
    fun save() {
        val trimmed = name.trim()
        if (trimmed.isEmpty()) return
        // The core keeps the days as the desktop does (all seven is every day).
        val ok = if (habit != null) {
            state.core.editHabit(habit.id, trimmed, colour, days.sorted())
        } else {
            state.core.newHabit(trimmed, colour, days.sorted()) != null
        }
        if (ok) state.changed()
        close()
    }
    AlertDialog(
        onDismissRequest = close,
        title = { Text(if (habit == null) T("New habit") else T("Edit")) },
        text = {
            Column {
                OutlinedTextField(value = name, onValueChange = { name = it }, placeholder = { Text(T("Read 20 pages")) }, singleLine = true, modifier = Modifier.fillMaxWidth())
                FlowRow(horizontalArrangement = Arrangement.spacedBy(4.dp), modifier = Modifier.padding(top = 8.dp)) {
                    for (d in listOf(1, 2, 3, 4, 5, 6, 0)) {
                        FilterChip(selected = d in days, onClick = { days = if (d in days) days - d else days + d }, label = { Text(letters[d]) })
                    }
                }
                if (days.isEmpty()) Text(T("Every day"), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Text(T("Color"), style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(top = 12.dp, bottom = 6.dp))
                ColourGrid(state, colour) { colour = it }
            }
        },
        confirmButton = { TextButton(onClick = { save() }, enabled = name.isNotBlank()) { Text(T("Save")) } },
        dismissButton = { TextButton(onClick = close) { Text(T("Cancel")) } },
    )
}

// -- Karma, achievements, statistics ------------------------------------------------

@Composable
fun KarmaPage(state: AppState) {
    val rev = state.rev
    val karma = remember(rev) { state.core.karma() }
    val stats = remember(rev) { state.core.stats(7u) }
    val achievements = remember(rev) { state.core.achievements() }
    val unlocked = achievements.count { it.unlocked }
    LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if (!state.data.prefs.gameMode) {
            item { Text(T("Game mode is off. Turn it on in Settings to earn karma."), color = MaterialTheme.colorScheme.onSurfaceVariant) }
        }
        item {
            Row(verticalAlignment = Alignment.Bottom) {
                Text(T("LVL {level}", "level" to karma.level.toString()), style = MaterialTheme.typography.headlineMedium, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.primary, modifier = Modifier.weight(1f))
                Text(T("{points} karma", "points" to karma.points.toString()), style = MaterialTheme.typography.titleMedium)
            }
            LinearProgressIndicator(progress = { karma.progress }, modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Tile(T("TODAY"), "${karma.today} / ${stats.dailyGoal}", Modifier.weight(1f))
                Tile(T("STREAK"), TN("{n} day", "{n} days", karma.streak.toInt()), Modifier.weight(1f))
                Tile(T("LAST 7 DAYS"), "${stats.week} / ${stats.weeklyGoal}", Modifier.weight(1f))
            }
        }
        item {
            Text(T("Last seven days"), style = MaterialTheme.typography.titleSmall)
            Bars(stats.perDay, MaterialTheme.colorScheme.primary, Modifier.fillMaxWidth().height(120.dp).padding(top = 6.dp))
        }
        item { Text(T("Achievements  {done} / {all}", "done" to unlocked.toString(), "all" to achievements.size.toString()), style = MaterialTheme.typography.titleSmall) }
        items(achievements, key = { it.id }) { a ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(
                    if (a.unlocked) Icons.Outlined.EmojiEvents else Icons.Outlined.Lock, null,
                    Modifier.size(32.dp),
                    tint = if (a.unlocked) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(a.title, style = MaterialTheme.typography.titleSmall)
                    Text(a.description, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    if (!a.unlocked) {
                        LinearProgressIndicator(
                            progress = { minOf(a.value, a.target).toFloat() / maxOf(a.target, 1u).toFloat() },
                            modifier = Modifier.fillMaxWidth().padding(top = 4.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun Tile(title: String, value: String, modifier: Modifier = Modifier) {
    Column(modifier.background(MaterialTheme.colorScheme.onSurface.copy(alpha = 0.06f), RoundedCornerShape(10.dp)).padding(10.dp)) {
        Text(title, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1)
        Text(value, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, maxLines = 2)
    }
}

@Composable
fun Bars(values: List<DayCount>, colour: Color, modifier: Modifier) {
    val top = maxOf(1, values.maxOfOrNull { it.count.toInt() } ?: 1)
    BoxWithConstraints(modifier) {
        val h = maxHeight - 14.dp
        Row(Modifier.fillMaxSize(), verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(if (values.size > 40) 1.dp else 3.dp)) {
            for (v in values) {
                Column(Modifier.weight(1f).fillMaxHeight(), verticalArrangement = Arrangement.Bottom, horizontalAlignment = Alignment.CenterHorizontally) {
                    if (v.count > 0u && values.size <= 31) Text(v.count.toString(), fontSize = 9.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .height(maxOf(2.dp, h * (v.count.toFloat() / top)))
                            .background(if (v.count > 0u) colour else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.12f), RoundedCornerShape(2.dp)),
                    )
                }
            }
        }
    }
}

@Composable
fun StatsPage(state: AppState) {
    var days by remember { mutableIntStateOf(14) }
    val s = remember(state.rev, days) { state.core.stats(days.toUInt()) }
    LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        item {
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                listOf(14 to T("14 days"), 30 to T("30 days"), 90 to T("90 days")).forEachIndexed { i, (n, label) ->
                    SegmentedButton(selected = days == n, onClick = { days = n }, shape = SegmentedButtonDefaults.itemShape(i, 3)) { Text(label) }
                }
            }
        }
        item {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Tile(T("COMPLETED"), s.completed.toString(), Modifier.weight(1f))
                    Tile(T("PER DAY"), "%.1f".format(s.completed.toDouble() / days), Modifier.weight(1f))
                    Tile(T("ADDED"), s.created.toString(), Modifier.weight(1f))
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Tile(T("ON TIME"), if (s.withDue == 0u) "–" else "%.0f%%".format(100.0 * s.onTime.toDouble() / s.withDue.toDouble()), Modifier.weight(1f))
                    Tile(T("OPEN"), T("{open} ({late} late)", "open" to s.open.toString(), "late" to s.overdue.toString()), Modifier.weight(1f))
                    Tile(T("FOCUS"), hoursMinutes(s.focusMinutes.toInt()), Modifier.weight(1f))
                }
                if (s.cancelled > 0u) {
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Tile(T("WON'T DO"), s.cancelled.toString(), Modifier.weight(1f))
                    }
                }
            }
        }
        item {
            Text(T("Completed per day"), style = MaterialTheme.typography.titleSmall)
            Bars(s.perDay, MaterialTheme.colorScheme.primary, Modifier.fillMaxWidth().height(140.dp).padding(top = 6.dp))
        }
        if (s.focusMinutes > 0u) {
            item {
                Text(T("Focus minutes per day"), style = MaterialTheme.typography.titleSmall)
                Bars(s.focusPerDay, Color(0xFF6D4AE8), Modifier.fillMaxWidth().height(100.dp).padding(top = 6.dp))
            }
        }
        s.bestWeekday?.let { best ->
            item {
                val names = listOf(T("Sundays"), T("Mondays"), T("Tuesdays"), T("Wednesdays"), T("Thursdays"), T("Fridays"), T("Saturdays"))
                Text(T("You finish the most on {days}.", "days" to names[best.toInt() % 7]))
            }
        }
        if (s.perProject.isNotEmpty()) {
            item { Text(T("By project"), style = MaterialTheme.typography.titleSmall) }
            val top = maxOf(1, s.perProject.maxOf { it.count.toInt() })
            items(s.perProject.take(12), key = { "p:" + it.name }) { p ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(p.name, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.width(120.dp))
                    BoxWithConstraints(Modifier.weight(1f).height(18.dp), contentAlignment = Alignment.CenterStart) {
                        Box(Modifier.width(maxOf(2.dp, maxWidth * (p.count.toFloat() / top))).height(12.dp).background(MaterialTheme.colorScheme.primary.copy(alpha = 0.8f), RoundedCornerShape(3.dp)))
                    }
                    Text(" " + p.count, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
    }
}

// -- Sparkle ------------------------------------------------------------------------

/** A burst of sparks when a task is completed (game mode, sparkles and animations on). */
@Composable
fun Sparkle(state: AppState) {
    val burst = state.sparkle
    if (burst == 0) return
    val progress = remember(burst) { Animatable(0f) }
    LaunchedEffect(burst) { progress.animateTo(1f, tween(800)) }
    if (progress.value >= 1f) return
    val colours = listOf(Brand, Color(0xFFF59A2E), Color(0xFFFFD23F), Color(0xFFFF6FA8), Brand)
    Canvas(Modifier.fillMaxSize()) {
        val centre = Offset(size.width / 2, size.height * 0.45f)
        val p = progress.value
        for (i in 0 until 18) {
            val angle = i / 18.0 * 2 * Math.PI
            val r = 140.dp.toPx() * p
            drawCircle(
                colours[i % colours.size].copy(alpha = 1f - p),
                radius = 4.dp.toPx() * (1.2f - 0.8f * p),
                center = Offset(centre.x + (cos(angle) * r).toFloat(), centre.y + (sin(angle) * r).toFloat()),
            )
        }
    }
}

