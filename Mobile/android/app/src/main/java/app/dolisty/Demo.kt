package app.dolisty

import app.dolisty.core.Dolisty

/**
 * Sample tasks for screenshots, the same as the iPhone and Mac apps':
 * `adb shell am start -n app.dolisty/.MainActivity --ez dolisty.demo true
 * [--ez dolisty.openTask true]`. Only when there are no tasks yet, so real
 * data is never touched.
 */
object Demo {
    const val EXTRA = "dolisty.demo"
    const val EXTRA_OPEN = "dolisty.openTask"
    private const val REPORT = "Finish the quarterly report"

    /** Adds the sample tasks (once) and returns the one worth opening. */
    fun seed(core: Dolisty): String? {
        val lists = listOf("inbox", "today").flatMap { core.columns(it, "none", "default", true, false) }
        val rows = lists.flatMap { it.tasks }
        if (rows.isNotEmpty()) return (rows.firstOrNull { it.title == REPORT } ?: rows.first()).id
        val work = core.addProject("Work")?.let { "project:$it" } ?: "inbox"
        val home = core.addProject("Home")?.let { "project:$it" } ?: "inbox"
        fun add(text: String, list: String, priority: Int, parent: String? = null, due: String? = null): String? {
            val id = core.add(text, list, parent) ?: return null
            core.setPriority(id, priority.toUByte())
            due?.let { core.setDueText(id, it) }
            return id
        }
        val report = add(REPORT, work, 1, due = "today 10:00")
        report?.let {
            core.setNotes(it, "Numbers for **Q4**, then send it to the team.\n\n- Sales\n- Support\n- Hiring")
            add("Collect the sales numbers", work, 4, parent = it)?.let { s -> core.toggle(s) }
            add("Write the summary", work, 2, parent = it)
            add("Make the charts", work, 3, parent = it)
        }
        add("Pay the electricity bill", home, 1, due = "yesterday")
        add("Call the dentist", home, 2, due = "today 14:30")
        add("Review pull requests", work, 2, due = "today")
        add("Prepare the slides for the client", work, 3, due = "today")
        add("Water the plants", home, 4, due = "today")
        add("Buy a birthday present for Anna", home, 3, due = "today")
        add("Book flights for the trip", home, 2, due = "tomorrow")
        add("Plan the team offsite", work, 3, due = "next week")
        add("Read the book club novel", "inbox", 4)
        add("Clean out the garage", "someday", 4)
        return report
    }
}
