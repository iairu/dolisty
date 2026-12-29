package app.dolisty

import android.app.AlarmManager
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import app.dolisty.ui.Focus
import app.dolisty.ui.T
import app.dolisty.ui.TaskTimer
import app.dolisty.ui.mmss

/**
 * The running timers as ongoing notifications with buttons, on the lock
 * screen and in the shade. From Android 16 the system shows them as Live
 * Updates: on top, expanded, and with the time in the status bar. The system
 * draws the ticking clock itself, so nothing runs in between.
 */
object LiveTimer {
    const val START = "start"
    const val PAUSE = "pause"
    const val SKIP = "skip"
    const val STOP = "stop"
    const val DISMISSED = "dismissed"

    /** The alarm at a period's end, or the end of its notification's time. */
    const val CHECK = "check"

    const val EXTRA_PAGE = "dolisty.page"
    const val EXTRA_TIMER = "timer"
    private const val FOCUS = "focus"
    const val TASK = "task"

    const val ID_FOCUS = 7304
    const val ID_END = 7303
    const val ID_TASK = 7305

    /** An action for [TimerReceiver]; the intent's own action keeps the pending intents apart. */
    private fun send(context: Context, timer: String, action: String): PendingIntent = PendingIntent.getBroadcast(
        context, 7301,
        Intent(context, TimerReceiver::class.java).setAction(action).putExtra(EXTRA_TIMER, timer).addCategory("dolisty.timer.$timer"),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )

    private fun open(context: Context, request: Int, extra: String, value: String): PendingIntent = PendingIntent.getActivity(
        context, request,
        Intent(context, MainActivity::class.java)
            .putExtra(extra, value)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
    )

    private fun manager(context: Context) = context.getSystemService(NotificationManager::class.java)

    private fun ongoing(context: Context, channel: String, timer: String) = NotificationCompat.Builder(context, channel)
        .setSmallIcon(R.drawable.ic_notify)
        .setColor(0xFFE8321F.toInt())
        .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
        .setOngoing(true)
        .setOnlyAlertOnce(true)
        .setRequestPromotedOngoing(true)
        .setDeleteIntent(send(context, timer, DISMISSED))

    /**
     * Post it with the task's name, and a copy without the name for lock
     * screens that hide private content.
     */
    private fun post(context: Context, id: Int, task: String?, status: String?, build: () -> NotificationCompat.Builder) {
        if (!Reminders.canNotify(context)) return
        val public = build().setContentText(status).build()
        val n = build()
            .setContentText(listOfNotNull(status, task).joinToString(" · ").ifEmpty { null })
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(public)
            .build()
        manager(context).notify(id, n)
    }

    /** The focus timer: counting down, or paused with the time left. */
    fun showFocus(context: Context, work: Boolean, running: Boolean, left: Long, task: String?) {
        val name = if (work) T("Focus") else T("Break")
        post(context, ID_FOCUS, task, if (running) null else mmss(left)) {
            val b = ongoing(context, DolistyApp.CHANNEL_FOCUS, FOCUS)
                .setContentTitle(if (running) name else name + T(" (paused)"))
                .setContentIntent(open(context, 7302, EXTRA_PAGE, "page:focus"))
            if (running) {
                b.setWhen(System.currentTimeMillis() + left).setShowWhen(true)
                    .setUsesChronometer(true).setChronometerCountDown(true)
                    // The alarm may come late when exact alarms are off; the
                    // clock must not count below zero until then.
                    .setTimeoutAfter(left + 500)
                    .addAction(R.drawable.ic_notify, T("Pause"), send(context, FOCUS, PAUSE))
            } else {
                b.setShowWhen(false).setShortCriticalText(mmss(left))
                    .addAction(R.drawable.ic_notify, T("Carry on"), send(context, FOCUS, START))
            }
            b.addAction(R.drawable.ic_notify, if (work) T("Skip to break") else T("Skip break"), send(context, FOCUS, SKIP))
                .addAction(R.drawable.ic_notify, T("Stop"), send(context, FOCUS, STOP))
        }
    }

    fun clearFocus(context: Context) = manager(context).cancel(ID_FOCUS)

    /** The end of a focus period or break, while the app is away. */
    fun showEnd(context: Context, work: Boolean, minutes: Int) {
        if (!Reminders.canNotify(context)) return
        val b = NotificationCompat.Builder(context, DolistyApp.CHANNEL_REMINDERS)
            .setSmallIcon(R.drawable.ic_notify)
            .setColor(0xFFE8321F.toInt())
            .setContentTitle(if (work) T("Focus") else T("Break"))
            .setContentText(
                if (work) T("Focus done: {minutes} minutes. Time for a break.", "minutes" to minutes.toString())
                else T("Break over. Ready for the next focus period."),
            )
            .setAutoCancel(true)
            .setContentIntent(open(context, 7302, EXTRA_PAGE, "page:focus"))
            .addAction(R.drawable.ic_notify, T("Start"), send(context, FOCUS, START))
        if (work) b.addAction(R.drawable.ic_notify, T("Skip break"), send(context, FOCUS, SKIP))
        manager(context).notify(ID_END, b.build())
    }

    fun clearEnd(context: Context) = manager(context).cancel(ID_END)

    /** A task's own timer, counting up. */
    fun showTask(context: Context, id: String, title: String, startedAt: Long) {
        post(context, ID_TASK, title, null) {
            ongoing(context, DolistyApp.CHANNEL_TIMER, TASK)
                .setContentTitle(T("Time spent"))
                .setContentIntent(open(context, 7306, Reminders.EXTRA_TASK, id))
                .setWhen(startedAt).setShowWhen(true).setUsesChronometer(true)
                .addAction(R.drawable.ic_notify, T("Stop timer"), send(context, TASK, STOP))
        }
    }

    fun clearTask(context: Context) = manager(context).cancel(ID_TASK)

    /** Wake up at the end of the focus period; null: no longer. */
    fun schedule(context: Context, at: Long?) {
        val am = context.getSystemService(AlarmManager::class.java) ?: return
        val pi = send(context, FOCUS, CHECK)
        if (at == null) {
            am.cancel(pi)
        } else if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || am.canScheduleExactAlarms()) {
            am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        } else {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        }
    }
}

/** The timers' buttons, their removal, and the alarm at a focus period's end. */
class TimerReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val app = DolistyApp.of(context)
        val action = intent.action ?: return
        if (intent.getStringExtra(LiveTimer.EXTRA_TIMER) == LiveTimer.TASK) TaskTimer.act(app, action) else Focus.act(app, action)
    }
}
