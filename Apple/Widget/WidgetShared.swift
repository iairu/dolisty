import Foundation
import UserNotifications
#if canImport(AppIntents)
import AppIntents
#endif

// What the iPhone app and its home screen widget share. Built into both:
// the app (iOS/WidgetFeed.swift writes the feed) and the widget extension
// (Widget/TodayWidget.swift reads it). The widget does not open the data
// itself: the app writes today's tasks to a small file in the App Group
// both can reach, after every change, and tells WidgetKit to redraw.

/// One task as the widget shows it.
struct FeedTask: Codable, Hashable, Identifiable {
    var id: String
    var title: String
    var isNote: Bool
    /// 1 (highest) to 4 (none).
    var priority: Int
    /// `YYYY-MM-DD`, or nil for a task on Today without a date.
    var day: String?
    /// `HH:MM`.
    var time: String?
    /// "Today 9:00 AM", "Yesterday": right on the day the feed was written.
    var dueLabel: String?
    var project: String
}

/// Today's and the next few days' open tasks, in the order the Today list
/// shows them, with the texts the widget needs in the app's language.
struct TodayFeed: Codable {
    /// The day it was written, `YYYY-MM-DD`.
    var day: String
    var tasks: [FeedTask]
    /// "1 task", "2 tasks", …: `counts[n - 1]`, in the app's language.
    var counts: [String]
    /// Settings want reminders of tasks completed before their time too.
    var keepDoneReminders: Bool? = nil

    /// The tasks to show on `date`: due that day or earlier, overdue first.
    func tasks(on date: Date) -> [FeedTask] {
        let today = TodayFeed.dayString(date)
        let due = tasks.filter { ($0.day ?? day) <= today }
        return due.filter { ($0.day ?? day) < today } + due.filter { ($0.day ?? day) >= today }
    }

    func isOverdue(_ task: FeedTask, on date: Date) -> Bool {
        (task.day ?? day) < TodayFeed.dayString(date)
    }

    /// What the line under a title says on `date`: the app's own label on
    /// the day it was written, the date or time on later days.
    func detail(_ task: FeedTask, on date: Date) -> String {
        var label = task.dueLabel
        if TodayFeed.dayString(date) != day {
            label = isOverdue(task, on: date) ? task.day.flatMap(TodayFeed.shortDate) : task.time
        }
        return [label, task.project.isEmpty ? nil : task.project].compactMap { $0 }.joined(separator: " · ")
    }

    func count(_ n: Int) -> String {
        guard n > 0 else { return "" }
        return n <= counts.count ? counts[n - 1] : String(n)
    }

    static func dayString(_ date: Date) -> String {
        let c = Calendar.current.dateComponents([.year, .month, .day], from: date)
        return String(format: "%04d-%02d-%02d", c.year ?? 0, c.month ?? 0, c.day ?? 0)
    }

    static func shortDate(_ day: String) -> String? {
        let parts = day.split(separator: "-").compactMap { Int($0) }
        guard parts.count == 3,
              let date = Calendar.current.date(from: DateComponents(year: parts[0], month: parts[1], day: parts[2])) else { return nil }
        let format = DateFormatter()
        format.setLocalizedDateFormatFromTemplate("MMMd")
        return format.string(from: date)
    }
}

/// The App Group folder the app and the widget share.
enum SharedBox {
    /// The group in the project's entitlements. A sideloading tool that
    /// signs the app with another Apple ID renames it; the name it gave is
    /// in the app's provisioning profile, so that one is used when there is
    /// one (both the app and the widget carry the same).
    static let groupId: String = provisionedGroup() ?? "group.app.dolisty.ios"

    static var folder: URL? {
        FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: groupId)
    }

    private static var feedURL: URL? { folder?.appendingPathComponent("widget-today.json") }
    private static var doneURL: URL? { folder?.appendingPathComponent("widget-done.json") }

    static func readFeed() -> TodayFeed? {
        guard let url = feedURL, let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(TodayFeed.self, from: data)
    }

    /// Writes the feed; false when nothing changed (or there is no group).
    @discardableResult
    static func writeFeed(_ feed: TodayFeed) -> Bool {
        guard let url = feedURL, let data = try? JSONEncoder().encode(feed) else { return false }
        if let old = try? Data(contentsOf: url), old == data { return false }
        return (try? data.write(to: url, options: .atomic)) != nil
    }

    /// A task completed in the widget while the app could not be reached:
    /// the app completes it the next time it runs.
    static func queueDone(_ id: String) {
        guard let url = doneURL else { return }
        var ids = (try? JSONDecoder().decode([String].self, from: Data(contentsOf: url))) ?? []
        if !ids.contains(id) { ids.append(id) }
        if let data = try? JSONEncoder().encode(ids) { try? data.write(to: url, options: .atomic) }
        // Gone from the widget at once.
        let feed = readFeed()
        if var feed {
            feed.tasks.removeAll { $0.id == id }
            writeFeed(feed)
        }
        // Its coming reminders too, unless Settings want them for done
        // tasks (the app would take them back only the next time it runs).
        if feed?.keepDoneReminders != true { cancelReminders(of: id) }
    }

    /// Take a task's coming reminders out of what iOS will show (the ids
    /// `Reminders.schedule` gives them: `dolisty.<task>@<time>` and their
    /// snoozes).
    static func cancelReminders(of id: String) {
        let center = UNUserNotificationCenter.current()
        center.getPendingNotificationRequests { pending in
            let ids = pending.filter { ($0.content.userInfo["task"] as? String) == id }.map { $0.identifier }
            if !ids.isEmpty { center.removePendingNotificationRequests(withIdentifiers: ids) }
        }
    }

    /// The tasks completed in the widget since the app last looked.
    static func takeQueuedDone() -> [String] {
        guard let url = doneURL, let data = try? Data(contentsOf: url) else { return [] }
        try? FileManager.default.removeItem(at: url)
        return (try? JSONDecoder().decode([String].self, from: data)) ?? []
    }

    private static func provisionedGroup() -> String? {
        guard let url = Bundle.main.url(forResource: "embedded", withExtension: "mobileprovision"),
              let raw = try? Data(contentsOf: url),
              let start = raw.range(of: Data("<?xml".utf8)),
              let end = raw.range(of: Data("</plist>".utf8), in: start.lowerBound..<raw.endIndex),
              let plist = try? PropertyListSerialization.propertyList(from: raw[start.lowerBound..<end.upperBound], format: nil) as? [String: Any],
              let entitlements = plist["Entitlements"] as? [String: Any],
              let groups = entitlements["com.apple.security.application-groups"] as? [String] else { return nil }
        return groups.first { !$0.contains("*") }
    }
}

/// Addresses the widget opens in the app (`dolisty://…`).
enum DolistyLink {
    static let today = URL(string: "dolisty://today")!
    static let add = URL(string: "dolisty://add")!

    static func task(_ id: String) -> URL {
        var parts = URLComponents()
        parts.scheme = "dolisty"
        parts.host = "task"
        parts.path = "/" + id
        return parts.url ?? today
    }
}

#if canImport(AppIntents) && compiler(>=5.9)
/// The circle in front of a task in the widget (iOS 17 and newer). As a
/// Live Activity intent it runs in the app's own process, which completes
/// the task in the data, syncs it and redraws the widget. Should iOS run it
/// in the widget instead, the task is queued and the app completes it the
/// next time it runs.
@available(iOS 17.0, *)
struct CompleteFromWidgetIntent: LiveActivityIntent {
    static var title: LocalizedStringResource = "Complete Task"
    static var isDiscoverable = false

    @Parameter(title: "Task ID")
    var taskId: String

    init() {}

    init(taskId: String) {
        self.taskId = taskId
    }

    func perform() async throws -> some IntentResult {
        #if DOLISTY_WIDGET
        SharedBox.queueDone(taskId)
        #else
        await MainActor.run { WidgetFeedWriter.complete(taskId) }
        #endif
        return .result()
    }
}
#endif
