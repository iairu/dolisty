package app.dolisty

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import androidx.test.rule.GrantPermissionRule
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

/** Runs on an emulator in CI: the Rust core loads, quick add parses, and the task shows. */
@RunWith(AndroidJUnit4::class)
class QuickAddTest {
    @get:Rule(order = 0)
    val notifications: GrantPermissionRule = GrantPermissionRule.grant(android.Manifest.permission.POST_NOTIFICATIONS)

    @get:Rule(order = 1)
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun addsATaskFromQuickAddAndOpensIt() {
        val title = "Water the plants " + System.nanoTime()
        // A task due tomorrow is listed under Upcoming, not Today.
        compose.onNodeWithContentDescription("Lists").performClick()
        compose.waitUntil(5000) { compose.onAllNodesWithText("Upcoming").fetchSemanticsNodes().isNotEmpty() }
        compose.onAllNodesWithText("Upcoming").onFirst().performClick()
        compose.waitForIdle()
        compose.onAllNodes(hasSetTextAction()).onFirst().performTextInput("$title tomorrow 9pm p1 #Home")
        compose.waitForIdle()
        compose.onNodeWithText("P1").assertIsDisplayed()
        compose.onNodeWithContentDescription("Add").performClick()
        compose.waitUntil(5000) { compose.onAllNodesWithText(title).fetchSemanticsNodes().isNotEmpty() }
        compose.onNodeWithText(title).performClick()
        compose.waitUntil(5000) { compose.onAllNodesWithText("Priority").fetchSemanticsNodes().isNotEmpty() }
        compose.onNodeWithText("Home").performScrollTo().assertIsDisplayed()
        val app = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as DolistyApp
        assert(app.core.alarms(48u, 100u).any { it.title == title })
    }
}
