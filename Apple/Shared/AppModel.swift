import Combine
import Foundation
import SwiftUI

/// What the screens share. The data lives in the Rust core; `rev` goes up
/// after every change and the screens read the core again when it does.
/// Used on the main thread only (background work hops back to it).
final class AppModel: ObservableObject {
    static let shared = AppModel()

    let core: Dolisty
    @Published private(set) var rev = 0
    @Published var message: String?
    /// The list on screen: Today when Dolisty opens.
    @Published var selectedList: String? = "today"
    /// The task on screen (the Mac's detail pane, or a reminder tapped on iOS).
    @Published var selectedTask: String?
    /// A task opened from a reminder, shown over everything on iOS.
    @Published var sheetTask: String?
    /// An invitation link opened (dolisty://join#…), for the Join sheet.
    @Published var joining: ShareTarget?
    /// A question before deleting (projects, many tasks).
    @Published var confirm: Confirm?
    /// "Plan my day" on screen.
    @Published var planning = false
    /// Help → Keyboard shortcuts (Mac).
    @Published var shortcutsOpen = false
    /// A burst of sparks after a task is completed (game mode).
    @Published var sparkle: UUID?
    private var timer: Timer?
    /// The decoded data and the revision it is of (see `data`).
    var dataCache: (rev: Int, data: DData)?

    private init() {
        CloudCheck.runIfAsked()
        // The same folder the desktop app uses on a Mac
        // (~/Library/Application Support/Dolisty); in the iPhone's own
        // sandbox on iOS.
        let dir = Demo.dataDir.map { URL(fileURLWithPath: $0, isDirectory: true) }
            ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
                .appendingPathComponent("Dolisty", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        #if os(iOS)
        // iOS lets apps broadcast only with an entitlement Apple grants on
        // request, so the iPhone reaches computers by their address.
        let discovery = false
        #else
        let discovery = true
        #endif
        core = Dolisty.open(dir: dir.path, deviceName: Platform.deviceName, discovery: discovery)
        message = core.takeNote()
        if Demo.requested, let id = Demo.seed(core) {
            rev += 1
            if Demo.lists { selectedList = nil }
            if Demo.openTask {
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { self.open(task: id) }
            }
        }
        ThemeState.update(data.prefs)
    }

    /// Redraw after a view choice kept on this device (a list's colours).
    func lookChanged() { rev += 1 }

    /// Call after changing the data.
    func changed() {
        rev += 1
        ThemeState.update(data.prefs)
        Reminders.schedule(core)
        #if os(iOS)
        WidgetFeedWriter.update(core)
        #endif
    }

    private var pendingChange: DispatchWorkItem?

    /// Call after a change made while typing (a title, notes): the lists
    /// catch up once the typing pauses, not on every key.
    func changedSoon() {
        pendingChange?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.changed() }
        pendingChange = work
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: work)
    }

    func toast(_ text: String) {
        message = text
    }

    func open(task id: String) {
        #if os(iOS)
        sheetTask = id
        #else
        selectedTask = id
        #endif
    }

    /// Run blocking core work (network sign-ins) off the main thread.
    func background<T>(_ work: @escaping () -> T, then: @escaping (T) -> Void) {
        DispatchQueue.global(qos: .userInitiated).async {
            let result = work()
            DispatchQueue.main.async {
                then(result)
            }
        }
    }

    /// On screen, sync runs and is polled; off screen, it stops.
    func setActive(_ active: Bool) {
        timer?.invalidate()
        timer = nil
        let core = core
        DispatchQueue.global(qos: .utility).async { core.setActive(active: active) }
        if active {
            // Offered once a day when Settings ask for it.
            if core.planDayDue() { planning = true }
            #if os(iOS)
            // Tasks completed in the widget, and a widget up to date.
            WidgetFeedWriter.applyQueued()
            #endif
            FocusClock.shared.catchUp()
            timer = Timer.scheduledTimer(withTimeInterval: 1.5, repeats: true) { _ in
                DispatchQueue.global(qos: .utility).async {
                    if core.tick() {
                        DispatchQueue.main.async {
                            AppModel.shared.changed()
                            CalendarFeeds.shared.refreshSynced()
                        }
                    }
                }
            }
        } else {
            Reminders.schedule(core)
        }
    }

    /// Close a task without doing it ("won't do"): no karma, not counted as done.
    func cancel(_ id: String) {
        let got = core.cancel(id: id)
        toast(got.nextDue.map { T("Won't do") + " · " + L("toast_repeat", $0) } ?? T("Won't do"))
        changed()
    }

    /// Mark a task done (or not), with the toast that says what happened.
    func toggle(_ id: String) {
        let got = core.toggle(id: id)
        if got.completed {
            toast(got.nextDue.map { L("toast_repeat", $0) } ?? L("toast_done"))
            let prefs = data.prefs
            if (prefs.gameMode ?? true) && (prefs.sparkles ?? true) && (prefs.animations ?? true) {
                let burst = UUID()
                sparkle = burst
                DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
                    if self.sparkle == burst { self.sparkle = nil }
                }
            }
            if prefs.completionSound ?? false { Sound.play(.done) }
        }
        changed()
    }

    /// Delete a task, asking first when Settings say so.
    func delete(_ id: String) {
        if data.prefs.confirmDelete ?? true {
            let title = core.task(id: id)?.title ?? ""
            confirm = Confirm(title: T("Delete \"{title}\"?", ["title": title]), button: T("Delete")) {
                self.deleteNow(id)
            }
        } else {
            deleteNow(id)
        }
    }

    func deleteNow(_ id: String) {
        _ = core.delete(id: id)
        if selectedTask == id { selectedTask = nil }
        toast(L("toast_deleted"))
        changed()
    }

    /// The name a list shows, in the phone's language.
    func listName(_ id: String) -> String {
        switch id {
        case "inbox": return L("list_inbox")
        case "today": return L("list_today")
        case "upcoming": return L("list_upcoming")
        case "someday": return L("list_someday")
        case "logbook": return L("list_logbook")
        case "page:tags": return T("Tags")
        case "page:history": return T("History Log")
        case "page:focus": return T("Focus")
        case "page:habits": return T("Habits")
        case "page:karma": return T("Karma & Activity")
        case "page:stats": return T("Statistics")
        case "page:templates": return T("Templates")
        case "page:assistant": return T("Assistant")
        default:
            if id.hasPrefix("query:") { return String(id.dropFirst("query:".count)) }
            return core.lists().first { $0.id == id }?.name ?? L("list_today")
        }
    }
}

