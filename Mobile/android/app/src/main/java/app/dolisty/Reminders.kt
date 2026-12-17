package app.dolisty

import android.Manifest
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import app.dolisty.core.Dolisty

/**
 * Time reminders. The core lists the reminders of the next two weeks; each
 * becomes an alarm that shows a notification, even with the app closed.
 * Alarms that are no longer wanted are cancelled by their key.
 */
object Reminders {
    private const val PREFS = "reminders"
    private const val KEYS = "scheduled"

    fun schedule(context: Context, core: Dolisty) {
        val am = context.getSystemService(AlarmManager::class.java)
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val before = prefs.getStringSet(KEYS, emptySet()) ?: emptySet()
        val alarms = core.alarms(24u * 14u, 200u)
        val now = System.currentTimeMillis()
        val wanted = HashSet<String>()
        for (a in alarms) {
            val at = a.atEpoch * 1000
            if (at < now - 60_000) continue
            wanted.add(a.key)
            val intent = Intent(context, ReminderReceiver::class.java)
                .putExtra(EXTRA_KEY, a.key)
                .putExtra(EXTRA_TASK, a.taskId)
                .putExtra(EXTRA_TITLE, a.title)
                .putExtra(EXTRA_BODY, a.body)
            val pi = PendingIntent.getBroadcast(
                context, a.key.hashCode(), intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            val exact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || am.canScheduleExactAlarms()
            if (exact) {
                am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
            } else {
                am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
            }
        }
        for (key in before - wanted) {
            val pi = PendingIntent.getBroadcast(
                context, key.hashCode(), Intent(context, ReminderReceiver::class.java),
                PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
            )
            if (pi != null) am.cancel(pi)
        }
        prefs.edit().putStringSet(KEYS, wanted).apply()
        clearDone(context, core)
    }

    /**
     * Take reminders of tasks that were ticked off or deleted since (here,
     * on another device, or with the switch off) out of the notification
     * shade. Each reminder carries its task's id as its tag.
     */
    private fun clearDone(context: Context, core: Dolisty) {
        val nm = context.getSystemService(NotificationManager::class.java) ?: return
        val prefs = core.preferences()
        val off = !prefs.notifications
        for (n in nm.activeNotifications) {
            val task = n.tag ?: continue
            val detail = core.task(task)
            if (off || detail == null || (detail.checked && prefs.skipDoneReminders)) nm.cancel(task, n.id)
        }
    }

    fun canNotify(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    /** Show a reminder with a "Done" button that ticks the task off. */
    fun show(context: Context, channel: String, id: Int, taskId: String, title: String, body: String) {
        if (!canNotify(context)) return
        val open = PendingIntent.getActivity(
            context, id,
            Intent(context, MainActivity::class.java)
                .putExtra(EXTRA_TASK, taskId)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val done = PendingIntent.getBroadcast(
            context, id,
            Intent(context, DoneReceiver::class.java).putExtra(EXTRA_TASK, taskId).putExtra(EXTRA_NOTIFICATION, id),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        // Snooze: the same reminder again in 10 minutes or an hour.
        fun snooze(minutes: Int) = PendingIntent.getBroadcast(
            context, id * 31 + minutes,
            Intent(context, SnoozeReceiver::class.java)
                .putExtra(EXTRA_TASK, taskId).putExtra(EXTRA_NOTIFICATION, id)
                .putExtra(EXTRA_TITLE, title).putExtra(EXTRA_BODY, body).putExtra(EXTRA_MINUTES, minutes),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val n = NotificationCompat.Builder(context, channel)
            .setSmallIcon(R.drawable.ic_notify)
            .setColor(0xFFE8321F.toInt())
            .setContentTitle(title)
            .setContentText(body)
            .setCategory(Notification.CATEGORY_REMINDER)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setAutoCancel(true)
            .setContentIntent(open)
            .addAction(R.drawable.ic_notify, context.getString(R.string.action_done), done)
            .addAction(R.drawable.ic_notify, app.dolisty.ui.T("Remind me again in {time}", "time" to "10m"), snooze(10))
            .addAction(R.drawable.ic_notify, app.dolisty.ui.T("Remind me again in {time}", "time" to "1h"), snooze(60))
            .build()
        // Tagged with the task, so it can be taken away once the task is done.
        context.getSystemService(NotificationManager::class.java).notify(taskId, id, n)
    }

    const val EXTRA_KEY = "key"
    const val EXTRA_TASK = "task"
    const val EXTRA_TITLE = "title"
    const val EXTRA_BODY = "body"
    const val EXTRA_NOTIFICATION = "notification"
    const val EXTRA_MINUTES = "minutes"
}

class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val key = intent.getStringExtra(Reminders.EXTRA_KEY) ?: return
        val task = intent.getStringExtra(Reminders.EXTRA_TASK) ?: return
        val app = DolistyApp.of(context)
        // Deleted since it was scheduled, or ticked off before its time
        // (unless Settings want those reminders too): stay quiet.
        val detail = app.core.task(task) ?: return
        if (detail.checked && app.core.preferences().skipDoneReminders) return
        Reminders.show(
            context, DolistyApp.CHANNEL_REMINDERS, key.hashCode(), task,
            intent.getStringExtra(Reminders.EXTRA_TITLE) ?: detail.title,
            intent.getStringExtra(Reminders.EXTRA_BODY) ?: "",
        )
    }
}

/** The "Done" button on a reminder. */
class DoneReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val task = intent.getStringExtra(Reminders.EXTRA_TASK) ?: return
        val app = DolistyApp.of(context)
        if (app.core.task(task)?.checked == false) app.core.toggle(task)
        context.getSystemService(NotificationManager::class.java)
            .cancel(task, intent.getIntExtra(Reminders.EXTRA_NOTIFICATION, 0))
        app.refreshSystem()
    }
}

/** "Remind me again in …" on a reminder: the same notification again, later. */
class SnoozeReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val task = intent.getStringExtra(Reminders.EXTRA_TASK) ?: return
        val minutes = intent.getIntExtra(Reminders.EXTRA_MINUTES, 10)
        val notification = intent.getIntExtra(Reminders.EXTRA_NOTIFICATION, 0)
        context.getSystemService(NotificationManager::class.java).cancel(task, notification)
        val at = System.currentTimeMillis() + minutes * 60_000L
        val key = "snooze.$task.$at"
        val pi = PendingIntent.getBroadcast(
            context, key.hashCode(),
            Intent(context, ReminderReceiver::class.java)
                .putExtra(Reminders.EXTRA_KEY, key)
                .putExtra(Reminders.EXTRA_TASK, task)
                .putExtra(Reminders.EXTRA_TITLE, intent.getStringExtra(Reminders.EXTRA_TITLE))
                .putExtra(Reminders.EXTRA_BODY, intent.getStringExtra(Reminders.EXTRA_BODY)),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val am = context.getSystemService(AlarmManager::class.java)
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || am.canScheduleExactAlarms()) {
            am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        } else {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, pi)
        }
    }
}

/** Alarms and proximity alerts do not survive a restart; set them again. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        DolistyApp.of(context).refreshSystem()
    }
}
