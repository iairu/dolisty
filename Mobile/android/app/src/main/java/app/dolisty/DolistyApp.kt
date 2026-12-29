package app.dolisty

import android.app.Application
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import android.provider.Settings
import app.dolisty.core.Dolisty
import app.dolisty.core.dataLocked
import app.dolisty.core.openLocked
import app.dolisty.ui.Focus
import app.dolisty.ui.T
import app.dolisty.ui.TaskTimer
import java.io.File

/** Opens the Rust core once per process and keeps the system's reminders in step with it. */
class DolistyApp : Application() {
    lateinit var core: Dolisty
        private set

    /** Set by the open screens: the data changed outside them (from the watch). */
    var onOutsideChange: (() -> Unit)? = null

    /**
     * The data file is locked and its passcode is not on this phone (a
     * restored backup): [core] is an empty stand-in until [unlock].
     */
    var needsPasscode = false
        private set

    override fun onCreate() {
        super.onCreate()
        val dir = filesDir.absolutePath
        core = if (dataLocked(dir)) {
            AppLock.passcode(this)?.let { openLocked(dir, deviceName(), true, it) } ?: run {
                needsPasscode = true
                Dolisty.open(File(cacheDir, "locked").absolutePath, deviceName(), false)
            }
        } else {
            Dolisty.open(dir, deviceName(), true)
        }
        app.dolisty.ui.Texts.core = core
        AppLock.locked = needsPasscode || core.lockEnabled()
        createChannels()
        Focus.restore(this)
        // The watch gets today's tasks from the start.
        if (!needsPasscode) WearLink.update(this)
    }

    /** Open the locked data with its passcode. Returns whether it was right. */
    fun unlock(passcode: String): Boolean {
        val opened = openLocked(filesDir.absolutePath, deviceName(), true, passcode) ?: return false
        core = opened
        app.dolisty.ui.Texts.core = opened
        AppLock.savePasscode(this, passcode)
        needsPasscode = false
        refreshSystem()
        return true
    }

    /** After any change: hand the coming reminders and the watched places to the system, and redraw the widget. */
    fun refreshSystem() {
        // The stand-in for locked data must not clear the real reminders.
        if (needsPasscode) return
        Reminders.schedule(this, core)
        Places.register(this, core)
        runCatching { TodayWidget.refresh(this) }
        WearLink.update(this)
        Focus.refresh(this)
        TaskTimer.refresh(this)
    }

    private fun deviceName(): String {
        val named = try {
            Settings.Global.getString(contentResolver, Settings.Global.DEVICE_NAME)
        } catch (_: Exception) {
            null
        }
        return named?.takeIf { it.isNotBlank() } ?: "${Build.MANUFACTURER} ${Build.MODEL}".trim()
    }

    private fun createChannels() {
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(
            NotificationChannel(CHANNEL_REMINDERS, getString(R.string.channel_reminders), NotificationManager.IMPORTANCE_HIGH),
        )
        nm.createNotificationChannel(
            NotificationChannel(CHANNEL_PLACES, getString(R.string.channel_places), NotificationManager.IMPORTANCE_HIGH),
        )
        // The live timers: silent, but listed with the notifications that
        // are not, so they stay on the lock screen.
        for ((id, name) in listOf(CHANNEL_FOCUS to T("Focus timer"), CHANNEL_TIMER to T("Time spent"))) {
            nm.createNotificationChannel(
                NotificationChannel(id, name, NotificationManager.IMPORTANCE_DEFAULT).apply {
                    setSound(null, null)
                    enableVibration(false)
                    setShowBadge(false)
                    lockscreenVisibility = Notification.VISIBILITY_PUBLIC
                },
            )
        }
    }

    companion object {
        const val CHANNEL_REMINDERS = "reminders"
        const val CHANNEL_PLACES = "places"
        const val CHANNEL_FOCUS = "focus"
        const val CHANNEL_TIMER = "task-timer"

        fun of(context: Context): DolistyApp = context.applicationContext as DolistyApp
    }
}
