import Foundation
import WatchConnectivity
import WatchKit

// The Apple Watch app keeps no data of its own: the iPhone app
// (iOS/WatchLink.swift) hands it today's tasks after every change, and it
// sends back what was ticked off or dictated. The iPhone does the change,
// syncs it on, and answers with the tasks as they are now.

/// One task as the iPhone sends it (FeedTask in Widget/WidgetShared.swift).
struct WatchTask: Codable, Hashable, Identifiable {
    var id: String
    var title: String
    var isNote: Bool
    /// 1 (highest) to 4 (none).
    var priority: Int
    /// `YYYY-MM-DD`, or nil for a task on Today without a date.
    var day: String?
    var time: String?
    var dueLabel: String?
    var project: String
}

/// Today's and the next few days' open tasks (TodayFeed on the iPhone).
struct WatchFeed: Codable {
    var day: String
    var tasks: [WatchTask]
    var counts: [String]

    /// Due on `date` or earlier, overdue first: right after midnight too,
    /// before the iPhone has sent the new day.
    func tasks(on date: Date) -> [WatchTask] {
        let today = WatchFeed.dayString(date)
        let due = tasks.filter { ($0.day ?? day) <= today }
        return due.filter { ($0.day ?? day) < today } + due.filter { ($0.day ?? day) >= today }
    }

    func isOverdue(_ task: WatchTask, on date: Date) -> Bool {
        (task.day ?? day) < WatchFeed.dayString(date)
    }

    func detail(_ task: WatchTask, on date: Date) -> String {
        var label = task.dueLabel
        if WatchFeed.dayString(date) != day {
            label = isOverdue(task, on: date) ? task.day : task.time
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
}

final class WatchStore: NSObject, ObservableObject, WCSessionDelegate {
    static let shared = WatchStore()

    @Published private(set) var feed: WatchFeed?
    /// The few texts the watch shows, in the iPhone app's language.
    @Published private(set) var labels: [String: String] = [:]
    /// Ticked off here and sent: gone from the list until the iPhone's
    /// answer leaves them out for good.
    @Published private var ticked: [String: Date] = [:]
    @Published var note: String?

    private let defaults = UserDefaults.standard

    override init() {
        super.init()
        if let data = defaults.data(forKey: "feed") {
            feed = try? JSONDecoder().decode(WatchFeed.self, from: data)
        }
        labels = defaults.dictionary(forKey: "labels") as? [String: String] ?? [:]
    }

    func start() {
        guard WCSession.isSupported() else { return }
        WCSession.default.delegate = self
        WCSession.default.activate()
    }

    /// A text (by its name in Resources/Localizable.strings) in the
    /// iPhone app's language, or in the watch's own before the iPhone
    /// has sent any.
    func text(_ key: String) -> String {
        if let value = labels[key], !value.isEmpty { return value }
        return NSLocalizedString(key, comment: "")
    }

    var hasFeed: Bool { feed != nil }

    func tasks(on date: Date) -> [WatchTask] {
        let waiting = Set(ticked.keys).union(queued("done"))
        return (feed?.tasks(on: date) ?? []).filter { !waiting.contains($0.id) }
    }

    func complete(_ task: WatchTask) {
        guard !task.isNote else { return }
        ticked[task.id] = Date()
        WKInterfaceDevice.current().play(.success)
        send(["done": task.id])
    }

    func add(_ text: String) {
        let text = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty else { return }
        WKInterfaceDevice.current().play(.click)
        note = text
        send(["add": text])
        DispatchQueue.main.asyncAfter(deadline: .now() + 3) { [weak self] in
            if self?.note == text { self?.note = nil }
        }
    }

    /// Right away when the iPhone can be reached (which wakes its app);
    /// otherwise queued by watchOS and delivered once it can.
    private func send(_ message: [String: Any]) {
        let session = WCSession.default
        guard WCSession.isSupported() else { return }
        if session.activationState == .activated && session.isReachable {
            session.sendMessage(message, replyHandler: { _ in }, errorHandler: { _ in
                session.transferUserInfo(message)
            })
        } else {
            session.transferUserInfo(message)
        }
    }

    /// What is still queued for the iPhone under `key`.
    private func queued(_ key: String) -> Set<String> {
        guard WCSession.isSupported(), WCSession.default.activationState == .activated else { return [] }
        return Set(WCSession.default.outstandingUserInfoTransfers.compactMap { $0.userInfo[key] as? String })
    }

    private func apply(_ context: [String: Any]) {
        guard let data = context["feed"] as? Data,
              let next = try? JSONDecoder().decode(WatchFeed.self, from: data) else { return }
        defaults.set(data, forKey: "feed")
        feed = next
        if let texts = context["labels"] as? [String: String] {
            labels = texts
            defaults.set(texts, forKey: "labels")
        }
        // The iPhone has answered: what it still lists after a minute was
        // not completed there (reopened, or done and repeated).
        let ids = Set(next.tasks.map { $0.id })
        ticked = ticked.filter { !ids.contains($0.key) || Date().timeIntervalSince($0.value) < 60 }
    }

    // MARK: WCSessionDelegate

    func session(_ session: WCSession, activationDidCompleteWith activationState: WCSessionActivationState, error: Error?) {
        let context = session.receivedApplicationContext
        DispatchQueue.main.async {
            if !context.isEmpty { self.apply(context) }
        }
    }

    func session(_ session: WCSession, didReceiveApplicationContext applicationContext: [String: Any]) {
        DispatchQueue.main.async { self.apply(applicationContext) }
    }

    func session(_ session: WCSession, didFinish userInfoTransfer: WCSessionUserInfoTransfer, error: Error?) {
        DispatchQueue.main.async { self.objectWillChange.send() }
    }
}
