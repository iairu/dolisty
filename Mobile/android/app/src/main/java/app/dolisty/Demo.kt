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
    /** Show this list first ("today", "page:stats", …). */
    const val EXTRA_LIST = "dolisty.list"
    /** Show the list as list, board, calendar, matrix or timeline. */
    const val EXTRA_MODE = "dolisty.mode"
    /** Open the task on its mind map. */
    const val EXTRA_MAP = "dolisty.mindMap"
    /** Use this theme ("nord", "system", …). */
    const val EXTRA_THEME = "dolisty.theme"
    /** Start with the lists drawer open. */
    const val EXTRA_DRAWER = "dolisty.drawer"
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
        // Deadlines and lengths, so the timeline and the week have bars.
        val day = java.time.LocalDate.now()
        report?.let {
            core.setDeadline(it, day.plusDays(3).toString())
            core.setDuration(it, 90u)
        }
        val workId = work.removePrefix("project:")
        core.columns(work, "none", "default", false, false).flatMap { it.tasks }.forEach { t ->
            when (t.title) {
                "Prepare the slides for the client" -> core.setDeadline(t.id, day.plusDays(6).toString())
                "Plan the team offsite" -> core.setDeadline(t.id, day.plusDays(12).toString())
                "Review pull requests" -> core.setDuration(t.id, 45u)
            }
        }
        // A habit with a streak, and a section on the Work board.
        val done = (1..4).map { "\"" + day.minusDays(it.toLong()) + "\"" }.joinToString(",")
        core.createRecord("habit", "{\"name\":\"Read 20 pages\",\"color\":\"#1E9E6A\",\"daysOfWeek\":[],\"done\":[$done],\"sortOrder\":1}", "Add habit")
        core.createRecord("section", "{\"name\":\"Next up\",\"projectId\":\"$workId\",\"sortOrder\":1}", "Add section")
        core.addFocus(report, 25u)
        return report
    }
}
