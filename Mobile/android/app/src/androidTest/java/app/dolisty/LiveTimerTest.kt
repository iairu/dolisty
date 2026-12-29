package app.dolisty

import android.app.Notification
import android.app.NotificationManager
import android.os.Build
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.rule.GrantPermissionRule
import app.dolisty.ui.Focus
import app.dolisty.ui.TaskTimer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** The timers' ongoing notifications and their buttons, with no screen open. */
@RunWith(AndroidJUnit4::class)
class LiveTimerTest {
    @get:Rule
    val notifications: GrantPermissionRule = GrantPermissionRule.grant(android.Manifest.permission.POST_NOTIFICATIONS)

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val app = instrumentation.targetContext.applicationContext as DolistyApp
    private val manager = app.getSystemService(NotificationManager::class.java)

    private fun main(work: () -> Unit) = instrumentation.runOnMainSync(work)

    private fun shown(id: Int): Notification? = manager.activeNotifications.firstOrNull { it.id == id }?.notification

    private fun waitFor(what: String, met: () -> Boolean) {
        val end = System.currentTimeMillis() + 180_000 // Slow emulators take their time.
        while (!met()) {
            assertTrue("Timed out: $what", System.currentTimeMillis() < end)
            Thread.sleep(100)
        }
    }

    private fun tap(id: Int, button: String) = shown(id)!!.actions.first { it.title == button }.actionIntent.send()

    private fun textOf(id: Int) = shown(id)?.extras?.getCharSequence(Notification.EXTRA_TEXT)?.toString()

    private fun titleOf(id: Int) = shown(id)?.extras?.getCharSequence(Notification.EXTRA_TITLE)?.toString()

    @Before
    @After
    fun stopped() {
        main {
            Focus.reset(app)
            if (!Focus.work) Focus.skip(app)
            Focus.pick(app, null)
            app.core.runningTimer()?.let { app.core.stopTimer(it) }
            app.refreshSystem()
            LiveTimer.clearEnd(app)
        }
        waitFor("nothing shows") { listOf(LiveTimer.ID_FOCUS, LiveTimer.ID_END, LiveTimer.ID_TASK).all { shown(it) == null } }
    }

    @Test
    fun focusTimerCountsDownAndItsButtonsWork() {
        val id = app.core.add("Write the report", "inbox", null)!!
        main {
            Focus.pick(app, id)
            Focus.start(app)
        }
        waitFor("the timer shows") { textOf(LiveTimer.ID_FOCUS) == "Write the report" }
        assertEquals("Focus", titleOf(LiveTimer.ID_FOCUS))
        val n = shown(LiveTimer.ID_FOCUS)!!
        assertTrue(n.flags and Notification.FLAG_ONGOING_EVENT != 0)
        assertTrue(n.extras.getBoolean(Notification.EXTRA_SHOW_CHRONOMETER))
        assertTrue(n.extras.getBoolean(Notification.EXTRA_CHRONOMETER_COUNT_DOWN))
        assertEquals(listOf("Pause", "Skip to break", "Stop"), n.actions.map { it.title.toString() })
        // The task's name stays off lock screens that hide private content.
        assertNull(n.publicVersion.extras.getCharSequence(Notification.EXTRA_TEXT))
        if (Build.VERSION.SDK_INT >= 36) assertTrue(n.hasPromotableCharacteristics())

        tap(LiveTimer.ID_FOCUS, "Pause")
        waitFor("paused") { titleOf(LiveTimer.ID_FOCUS) == "Focus (paused)" }
        assertFalse(Focus.running)
        tap(LiveTimer.ID_FOCUS, "Carry on")
        waitFor("carried on") { titleOf(LiveTimer.ID_FOCUS) == "Focus" }
        tap(LiveTimer.ID_FOCUS, "Skip to break")
        waitFor("the break runs") { titleOf(LiveTimer.ID_FOCUS) == "Break" }
        assertTrue(Focus.running)
        tap(LiveTimer.ID_FOCUS, "Stop")
        waitFor("stopped") { shown(LiveTimer.ID_FOCUS) == null }
        assertFalse(Focus.active)
    }

    @Test
    fun aPeriodThatEndsWithTheAppAwayIsKeptAndOffersTheBreak() {
        val before = app.core.stats(14u).focusMinutes
        main {
            Focus.start(app)
            // As if it had started a full period ago, read back by a new process.
            app.getSharedPreferences("focus", 0).edit().putLong("startedAt", System.currentTimeMillis() - 25 * 60_000L).commit()
            Focus.restore(app)
            Focus.refresh(app)
        }
        waitFor("the end shows") { shown(LiveTimer.ID_END) != null }
        assertEquals(before + 25u, app.core.stats(14u).focusMinutes)
        waitFor("the timer is gone") { shown(LiveTimer.ID_FOCUS) == null }
        tap(LiveTimer.ID_END, "Start")
        waitFor("the break runs") { titleOf(LiveTimer.ID_FOCUS) == "Break" }
        waitFor("the end is gone") { shown(LiveTimer.ID_END) == null }
    }

    @Test
    fun aTaskTimerCountsUpUntilStopped() {
        val id = app.core.add("Paint the fence", "inbox", null)!!
        main {
            assertTrue(TaskTimer.start(app, id))
            app.refreshSystem()
        }
        waitFor("the timer shows") { shown(LiveTimer.ID_TASK) != null }
        assertNotNull(app.core.task(id)!!.timerStarted)
        tap(LiveTimer.ID_TASK, "Stop timer")
        waitFor("the timer is gone") { shown(LiveTimer.ID_TASK) == null }
        assertNull(app.core.task(id)!!.timerStarted)
    }
}
