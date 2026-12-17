import AppIntents
import Foundation

// Dolisty in the Shortcuts app and Siri (iOS 16 and newer): add a task,
// show Today, get today's tasks, complete a task. They run in the app's
// process, on the same data as the screens; only "Show Today" opens the app.

@available(iOS 16.0, *)
struct AddTaskIntent: AppIntent {
    static var title: LocalizedStringResource = "Add Task"
    static var description = IntentDescription("Adds a task to Dolisty. Dates, times, #projects, @tags and p1 to p4 in the text are read as in quick add.")

    @Parameter(title: "Task", requestValueDialog: "What's the task?")
    var text: String

    static var parameterSummary: some ParameterSummary {
        Summary("Add \(\.$text) to Dolisty")
    }

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<TaskEntity> & ProvidesDialog {
        let model = AppModel.shared
        let typed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !typed.isEmpty, let id = model.core.add(text: typed, listId: "inbox", parentId: nil),
              let task = TaskEntity(id: id) else {
            throw DolistyIntentError.notAdded
        }
        model.changed()
        return .result(value: task, dialog: IntentDialog(stringLiteral: L("shortcut_added", task.title)))
    }
}

@available(iOS 16.0, *)
struct ShowTodayIntent: AppIntent {
    static var title: LocalizedStringResource = "Show Today"
    static var description = IntentDescription("Opens Dolisty on the Today list.")
    static var openAppWhenRun = true

    @MainActor
    func perform() async throws -> some IntentResult {
        DeepLink.open(DolistyLink.today)
        return .result()
    }
}

@available(iOS 16.0, *)
struct TodayTasksIntent: AppIntent {
    static var title: LocalizedStringResource = "Get Today's Tasks"
    static var description = IntentDescription("Today's and overdue open tasks, as the Today list shows them.")

    @MainActor
    func perform() async throws -> some IntentResult & ReturnsValue<[TaskEntity]> & ProvidesDialog {
        let tasks = TaskEntity.today()
        let said = tasks.isEmpty
            ? L("widget_empty")
            : TN("{n} task", "{n} tasks", tasks.count) + ": " + tasks.prefix(10).map(\.title).joined(separator: ", ")
        return .result(value: tasks, dialog: IntentDialog(stringLiteral: said))
    }
}

@available(iOS 16.0, *)
struct CompleteTaskIntent: AppIntent {
    static var title: LocalizedStringResource = "Complete Task"
    static var description = IntentDescription("Marks a Dolisty task done. A repeating task comes back on its next date.")

    @Parameter(title: "Task", requestValueDialog: "Which task?")
    var task: TaskEntity

    static var parameterSummary: some ParameterSummary {
        Summary("Complete \(\.$task)")
    }

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        let model = AppModel.shared
        guard let now = model.core.task(id: task.id) else { throw DolistyIntentError.notFound }
        if !now.checked {
            model.toggle(task.id)
        }
        return .result(dialog: IntentDialog(stringLiteral: L("toast_done")))
    }
}

@available(iOS 16.0, *)
struct DolistyShortcuts: AppShortcutsProvider {
    @AppShortcutsBuilder
    static var appShortcuts: [AppShortcut] {
        #if compiler(>=5.9)
        AppShortcut(intent: AddTaskIntent(), phrases: [
            "Add a task in \(.applicationName)",
            "Add a task to \(.applicationName)",
            "New \(.applicationName) task",
        ], shortTitle: "Add Task", systemImageName: "plus.circle")
        AppShortcut(intent: TodayTasksIntent(), phrases: [
            "What's due today in \(.applicationName)",
            "Get today's tasks from \(.applicationName)",
        ], shortTitle: "Today's Tasks", systemImageName: "checklist")
        AppShortcut(intent: ShowTodayIntent(), phrases: [
            "Show today in \(.applicationName)",
            "Open \(.applicationName) today",
        ], shortTitle: "Show Today", systemImageName: "sun.max")
        #else
        AppShortcut(intent: AddTaskIntent(), phrases: [
            "Add a task in \(.applicationName)",
            "Add a task to \(.applicationName)",
            "New \(.applicationName) task",
        ])
        AppShortcut(intent: TodayTasksIntent(), phrases: [
            "What's due today in \(.applicationName)",
            "Get today's tasks from \(.applicationName)",
        ])
        AppShortcut(intent: ShowTodayIntent(), phrases: [
            "Show today in \(.applicationName)",
            "Open \(.applicationName) today",
        ])
        #endif
    }
}

/// A Dolisty task in Shortcuts: what "Add Task" and "Get Today's Tasks"
/// give back and "Complete Task" takes.
@available(iOS 16.0, *)
struct TaskEntity: AppEntity {
    static var typeDisplayRepresentation: TypeDisplayRepresentation = "Task"
    static var defaultQuery = TaskQuery()

    var id: String
    var title: String
    var detail: String

    var displayRepresentation: DisplayRepresentation {
        detail.isEmpty
            ? DisplayRepresentation(title: "\(title)")
            : DisplayRepresentation(title: "\(title)", subtitle: "\(detail)")
    }

    init(id: String, title: String, detail: String) {
        self.id = id
        self.title = title
        self.detail = detail
    }

    /// The task as it is now, or nil when it is gone.
    @MainActor
    init?(id: String) {
        guard let task = AppModel.shared.core.task(id: id) else { return nil }
        let title = task.title.hasPrefix("!") ? String(task.title.dropFirst()) : task.title
        self.init(id: id, title: title, detail: task.dueDate ?? "")
    }

    init(row: TaskRow) {
        let detail = [row.dueLabel, row.projectName.isEmpty ? nil : row.projectName].compactMap { $0 }.joined(separator: " · ")
        self.init(id: row.id, title: row.title, detail: detail)
    }

    /// Open top-level tasks on the Today list, overdue first.
    @MainActor
    static func today() -> [TaskEntity] {
        AppModel.shared.core.tasks(listId: "today", showCompleted: false)
            .flatMap(\.tasks)
            .filter { !$0.checked && !$0.isNote && $0.depth == 0 }
            .map(TaskEntity.init(row:))
    }
}

@available(iOS 16.0, *)
struct TaskQuery: EntityStringQuery {
    @MainActor
    func entities(for identifiers: [String]) async throws -> [TaskEntity] {
        identifiers.compactMap { TaskEntity(id: $0) }
    }

    /// Open tasks whose title holds the text, Today's first.
    @MainActor
    func entities(matching string: String) async throws -> [TaskEntity] {
        let needle = string.trimmingCharacters(in: .whitespaces)
        guard !needle.isEmpty else { return TaskEntity.today() }
        let today = TaskEntity.today().filter { $0.title.localizedCaseInsensitiveContains(needle) }
        let seen = Set(today.map(\.id))
        let rest = (AppModel.shared.data.tasks ?? [])
            .filter { $0.isChecked != true && !seen.contains($0.id) }
            .compactMap { task -> TaskEntity? in
                var title = task.title ?? ""
                if title.hasPrefix("!") { return nil }
                title = title.trimmingCharacters(in: .whitespaces)
                guard title.localizedCaseInsensitiveContains(needle) else { return nil }
                return TaskEntity(id: task.id, title: title, detail: task.dueDate ?? "")
            }
        return Array((today + rest).prefix(50))
    }

    @MainActor
    func suggestedEntities() async throws -> [TaskEntity] {
        TaskEntity.today()
    }
}

@available(iOS 16.0, *)
enum DolistyIntentError: Error, CustomLocalizedStringResourceConvertible {
    case notAdded
    case notFound

    var localizedStringResource: LocalizedStringResource {
        switch self {
        case .notAdded: return "Dolisty could not add that task."
        case .notFound: return "That task is no longer in Dolisty."
        }
    }
}
