package app.dolisty

import android.content.Intent
import android.net.wifi.WifiManager
import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.dolisty.ui.AppState
import app.dolisty.ui.DolistyRoot
import app.dolisty.ui.DolistyTheme
import app.dolisty.ui.LockScreen
import app.dolisty.ui.Screen

class MainActivity : ComponentActivity() {
    private lateinit var state: AppState
    private var multicast: WifiManager.MulticastLock? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val app = DolistyApp.of(this)
        state = AppState(app)
        app.core.takeNote()?.let { state.toast(it) }
        handle(intent)
        setContent {
            DolistyTheme(state) {
                if (AppLock.locked) LockScreen(state, this) else DolistyRoot(state)
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handle(intent)
    }

    /** A tapped reminder opens its task; text shared from another app becomes quick-add text. */
    private fun handle(intent: Intent?) {
        intent ?: return
        intent.getStringExtra(Reminders.EXTRA_TASK)?.let { state.openTask(it) }
        intent.getStringExtra(LiveTimer.EXTRA_PAGE)?.let { state.show(it) }
        if (intent.getBooleanExtra(Demo.EXTRA, false)) {
            val id = Demo.seed(state.core)
            state.changed()
            intent.getStringExtra(Demo.EXTRA_THEME)?.let { state.patchSettings(mapOf("theme" to it)) }
            intent.getStringExtra(Demo.EXTRA_LIST)?.let { list ->
                // A project by its name: "project:Work".
                val named = if (list.startsWith("project:")) {
                    state.data.projects.firstOrNull { it.name == list.removePrefix("project:") }?.let { "project:" + it.id }
                } else {
                    null
                }
                if (list == "settings") state.open(Screen.Settings) else state.show(named ?: list)
            }
            intent.getStringExtra(Demo.EXTRA_MODE)?.let { mode -> state.saveLook(state.listId, state.look(state.listId).copy(mode = mode)) }
            state.mindMapFirst = intent.getBooleanExtra(Demo.EXTRA_MAP, false)
            state.drawerFirst = intent.getBooleanExtra(Demo.EXTRA_DRAWER, false)
            if (intent.getBooleanExtra(Demo.EXTRA_OPEN, false)) id?.let { state.openTask(it) }
        }
        // An invitation link, opened or shared into Dolisty: the Join dialog.
        val link = when (intent.action) {
            Intent.ACTION_VIEW -> intent.dataString
            Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)
            else -> null
        }
        if (link != null && state.core.isInvitation(link)) {
            state.invitation = link
            state.sharing = ""
        } else if (intent.action == Intent.ACTION_SEND) {
            val text = intent.getStringExtra(Intent.EXTRA_TEXT)
            val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT)
            if (!subject.isNullOrBlank()) {
                // A page from a browser or an email: its title as the task, the
                // link and the message in the notes, saved right away.
                val id = state.core.capture(subject, text, null)
                if (id != null) {
                    state.changed()
                    state.openTask(id)
                    state.toast(getString(R.string.saved_to_inbox))
                }
            } else {
                text?.let { state.quickText = it.trim() }
            }
        }
        // The widget's add button: Today, ready to type.
        if (intent.getBooleanExtra(TodayWidget.EXTRA_QUICK_ADD, false)) {
            state.show("today")
            state.quickFocus++
        }
    }

    override fun onResume() {
        super.onResume()
        val core = state.app.core
        val locking = core.lockEnabled() || state.app.needsPasscode
        AppLock.resumed(core.lockAfterMinutes().toInt(), locking)
        // With app lock on, the app's screens stay out of the recent apps
        // list and screenshots.
        if (locking) {
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
        // Phones drop broadcasts unless an app holds a multicast lock; sync
        // discovery needs them.
        if (multicast == null) {
            multicast = getSystemService(WifiManager::class.java)
                ?.createMulticastLock("dolisty-sync")
                ?.apply { setReferenceCounted(false) }
        }
        if (state.app.core.syncInfo().enabled) runCatching { multicast?.acquire() }
        state.setActive(true)
    }

    override fun onPause() {
        AppLock.paused()
        state.setActive(false)
        runCatching { multicast?.release() }
        DolistyApp.of(this).refreshSystem()
        super.onPause()
    }
}
