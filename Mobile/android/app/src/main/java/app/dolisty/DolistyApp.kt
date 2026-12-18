package app.dolisty

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import android.provider.Settings
import app.dolisty.core.Dolisty

/** Opens the Rust core once per process and keeps the system's reminders in step with it. */
class DolistyApp : Application() {
    lateinit var core: Dolisty
        private set

    /** Set by the open screens: the data changed outside them (from the watch). */
    var onOutsideChange: (() -> Unit)? = null

    override fun onCreate() {
        super.onCreate()
        core = Dolisty.open(filesDir.absolutePath, deviceName(), true)
        app.dolisty.ui.Texts.core = core
        createChannels()
        // The watch gets today's tasks from the start.
        WearLink.update(this)
    }

    /** After any change: hand the coming reminders and the watched places to the system, and redraw the widget. */
    fun refreshSystem() {
        Reminders.schedule(this, core)
        Places.register(this, core)
        runCatching { TodayWidget.refresh(this) }
        WearLink.update(this)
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
    }

    companion object {
        const val CHANNEL_REMINDERS = "reminders"
        const val CHANNEL_PLACES = "places"

        fun of(context: Context): DolistyApp = context.applicationContext as DolistyApp
    }
}
