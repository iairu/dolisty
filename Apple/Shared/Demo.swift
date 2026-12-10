import Foundation

/// Sample tasks for screenshots and a first look: started with
/// `-DolistyDemo` (`-DolistyOpenTask` opens one of them, `-DolistyMindMap`
/// shows its mind map, `-DolistyLists` starts on the lists), and only
/// when there are no tasks yet, so real data is never touched.
enum Demo {
    private static let arguments = ProcessInfo.processInfo.arguments
    static var requested: Bool { arguments.contains("-DolistyDemo") }
    static var openTask: Bool { arguments.contains("-DolistyOpenTask") }
    /// The opened task shows its mind map.
    static var mindMap: Bool { arguments.contains("-DolistyMindMap") }
    /// Start on the lists (the iPhone's first screen) instead of Today.
    static var lists: Bool { arguments.contains("-DolistyLists") }
    /// Open the Settings window on a Mac (`-DolistySettings`), for its screenshot.
    static var settings: Bool { arguments.contains("-DolistySettings") }
    /// Show Today as a list, board, calendar, matrix or timeline
    /// (`-DolistyMode board`), for screenshots and the click check.
    static var mode: String? {
        guard let i = arguments.firstIndex(of: "-DolistyMode"), i + 1 < arguments.count else { return nil }
        return arguments[i + 1]
    }
    /// Start on this list or page (`-DolistyList page:history`), for the
    /// click check of the Mac's other pages.
    static var list: String? {
        guard let i = arguments.firstIndex(of: "-DolistyList"), i + 1 < arguments.count else { return nil }
        return arguments[i + 1]
    }

    /// Adds the sample tasks and returns the one worth opening.
    static func seed(_ core: Dolisty) -> String? {
        let existing = core.columns(listId: "inbox", group: "none", sort: "default", showCompleted: true, withEmpty: false)
        let today = core.columns(listId: "today", group: "none", sort: "default", showCompleted: true, withEmpty: false)
        if existing.contains(where: { !$0.tasks.isEmpty }) || today.contains(where: { !$0.tasks.isEmpty }) {
            let rows = today.flatMap { $0.tasks }
            return (rows.first { $0.title == "Finish the quarterly report" } ?? rows.first)?.id
        }
        let work = core.addProject(name: "Work").map { "project:" + $0 } ?? "inbox"
        let home = core.addProject(name: "Home").map { "project:" + $0 } ?? "inbox"

        func add(_ text: String, _ list: String, priority: UInt8, parent: String? = nil, due: String? = nil) -> String? {
            guard let id = core.add(text: text, listId: list, parentId: parent) else { return nil }
            _ = core.setPriority(id: id, priority: priority)
            if let due = due { _ = core.setDueText(id: id, text: due) }
            return id
        }

        let report = add("Finish the quarterly report", work, priority: 1, due: "today 10:00")
        if let report = report {
            _ = core.setNotes(id: report, notes: "Numbers for **Q4**, then send it to the team.\n\n- Sales\n- Support\n- Hiring")
            _ = add("Collect the sales numbers", work, priority: 4, parent: report).map { core.toggle(id: $0) }
            _ = add("Write the summary", work, priority: 2, parent: report)
            _ = add("Make the charts", work, priority: 3, parent: report)
        }
        _ = add("Pay the electricity bill", home, priority: 1, due: "yesterday")
        let dentist = add("Call the dentist", home, priority: 2, due: "today 14:30")
        _ = add("Review pull requests", work, priority: 2, due: "today")
        _ = add("Prepare the slides for the client", work, priority: 3, due: "today")
        _ = add("Water the plants", home, priority: 4, due: "today")
        _ = add("Buy a birthday present for Anna", home, priority: 3, due: "today")
        _ = add("Book flights for the trip", home, priority: 2, due: "tomorrow")
        _ = add("Plan the team offsite", work, priority: 3, due: "next week")
        _ = add("Read the book club novel", "inbox", priority: 4)
        _ = add("Clean out the garage", "someday", priority: 4)
        // A tag and a habit, so Tags and Habits have something to click.
        if let dentist = dentist { _ = core.setTags(id: dentist, tags: ["health"]) }
        _ = core.createRecord(kind: "habit", json: ##"{"name":"Stretch","color":"#1E9E6A","daysOfWeek":[],"sortOrder":1}"##, label: "Add habit")
        return report
    }
}
