package app.dolisty

import android.content.Intent
import android.net.wifi.WifiManager
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import app.dolisty.ui.AppState
import app.dolisty.ui.DolistyRoot
import app.dolisty.ui.DolistyTheme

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
            DolistyTheme {
                DolistyRoot(state)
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
        if (intent.getBooleanExtra(Demo.EXTRA, false)) {
            val id = Demo.seed(state.core)
            state.changed()
            if (intent.getBooleanExtra(Demo.EXTRA_OPEN, false)) id?.let { state.openTask(it) }
        }
        if (intent.action == Intent.ACTION_SEND) {
            intent.getStringExtra(Intent.EXTRA_TEXT)?.let { state.quickText = it.trim() }
        }
    }

    override fun onResume() {
        super.onResume()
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
        state.setActive(false)
        runCatching { multicast?.release() }
        DolistyApp.of(this).refreshSystem()
        super.onPause()
    }
}
