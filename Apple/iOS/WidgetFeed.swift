import Foundation
import WidgetKit

/// Keeps the home screen widget (Widget/TodayWidget.swift) in step with the
/// data: after every change the app writes today's tasks for it to the
/// shared App Group and asks WidgetKit to redraw, when they changed.
enum WidgetFeedWriter {
    /// How many days ahead the widget gets, so that its midnight entries
    /// show the next days' tasks without the app.
    private static let daysAhead = 3
    private static let limit = 60

    static func update(_ core: Dolisty) {
        let feed = feed(core)
        // The Apple Watch app gets the same tasks (iOS/WatchLink.swift).
        WatchLink.shared.update(feed)
        guard SharedBox.folder != nil else { return }
        if SharedBox.writeFeed(feed) {
            WidgetCenter.shared.reloadAllTimelines()
        }
    }

    /// Today's and the next few days' open tasks, as the widget and the
    /// watch show them.
    static func feed(_ core: Dolisty) -> TodayFeed {
        let now = Date()
        let today = TodayFeed.dayString(now)
        let last = TodayFeed.dayString(Calendar.current.date(byAdding: .day, value: daysAhead, to: now) ?? now)
        var seen = Set<String>()
        var out: [FeedTask] = []
        func take(_ rows: [TaskRow]) {
            for row in rows where !row.checked && row.depth == 0 && out.count < limit && seen.insert(row.id).inserted {
                out.append(FeedTask(id: row.id, title: row.title, isNote: row.isNote, priority: Int(row.priority),
                                    day: row.dueDate, time: row.dueTime, dueLabel: row.dueLabel, project: row.projectName))
            }
        }
        // With app lock on, the Home and Lock Screen show no tasks.
        if !core.lockEnabled() {
            take(core.tasks(listId: "today", showCompleted: false).flatMap { $0.tasks })
            take(core.tasks(listId: "upcoming", showCompleted: false).flatMap { $0.tasks }
                .filter { ($0.dueDate ?? "") > today && ($0.dueDate ?? "") <= last })
        }
        let counts = (1...limit).map { TN("{n} task", "{n} tasks", $0) }
        return TodayFeed(day: today, tasks: out, counts: counts, keepDoneReminders: !core.preferences().skipDoneReminders)
    }

    /// The circle tapped in the widget (CompleteFromWidgetIntent, run in
    /// the app's process).
    static func complete(_ id: String) {
        let model = AppModel.shared
        applyQueued()
        if model.core.task(id: id)?.checked == false {
            model.toggle(id)
        } else {
            update(model.core)
        }
    }

    /// Completes what the widget queued while the app could not be reached,
    /// and brings the widget up to date (a new day, sync from elsewhere).
    static func applyQueued() {
        let model = AppModel.shared
        let queued = SharedBox.takeQueuedDone().filter { model.core.task(id: $0)?.checked == false }
        for id in queued {
            _ = model.core.toggle(id: id)
        }
        if queued.isEmpty {
            update(model.core)
        } else {
            model.changed()
        }
    }
}

/// `dolisty://` addresses: the widget's taps, and links from Shortcuts or
/// other apps.
/// - `dolisty://today`: the Today list
/// - `dolisty://task/<id>`: a task
/// - `dolisty://add`: the Today list with quick add ready to type;
///   `dolisty://add?title=Call%20Anna%20tomorrow` adds the task right away,
///   reading it like quick add (the desktop app's `dolisty:add` links).
enum DeepLink {
    static func open(_ url: URL) {
        guard url.scheme?.lowercased() == "dolisty" else { return }
        let model = AppModel.shared
        var rest = Substring(url.absoluteString.dropFirst("dolisty:".count))
        while rest.hasPrefix("/") { rest = rest.dropFirst() }
        let path = rest.prefix { $0 != "?" && $0 != "#" }
        let parts = path.split(separator: "/").map { String($0).removingPercentEncoding ?? String($0) }
        switch parts.first?.lowercased() {
        case "join":
            // An invitation to a shared project: dolisty://join#<code>, from
            // the dolisty.app/join page.
            let code = url.fragment ?? ""
            if model.core.isInvitation(text: code) {
                model.joining = ShareTarget(id: "", invitation: "https://dolisty.app/join#" + code)
            }
        case "task":
            if parts.count > 1, model.core.task(id: parts[1]) != nil {
                model.open(task: parts[1])
            } else {
                showToday(model)
            }
        case "add":
            let items = URLComponents(string: url.absoluteString)?.queryItems ?? []
            let title = (items.first { $0.name == "title" || $0.name == "text" }?.value ?? "")
                .trimmingCharacters(in: .whitespacesAndNewlines)
            if !title.isEmpty, let id = model.core.add(text: title, listId: "inbox", parentId: nil) {
                model.changed()
                model.toast(L("shortcut_added", model.core.task(id: id)?.title ?? title))
            } else {
                showToday(model)
                // Once the Today list is on screen.
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.8) {
                    NotificationCenter.default.post(name: .dolistyNewTask, object: nil)
                }
            }
        default:
            showToday(model)
        }
    }

    private static func showToday(_ model: AppModel) {
        model.sheetTask = nil
        model.selectedList = "today"
    }
}
