import Foundation
import WatchConnectivity

/// The iPhone's side of the Apple Watch app (Watch/): the watch has no data
/// of its own. After every change the app hands it today's tasks (the same
/// feed the widget reads) with the few texts it shows, in the app's
/// language; the watch sends back the tasks ticked off and the tasks
/// dictated on it, which are done here like any other change and so sync
/// on from the iPhone.
///
/// Messages from the watch, as dictionaries:
/// - `["done": "<task id>"]`: complete that task
/// - `["add": "Call Anna 5pm"]`: add a task to Today, read like quick add
final class WatchLink: NSObject, WCSessionDelegate {
    static let shared = WatchLink()

    /// The last feed handed over, sent again once the session is up.
    private var pending: [String: Any]?
    private var lastSent: Data?

    /// At launch (also when iOS starts the app in the background for a
    /// message from the watch).
    func start() {
        guard WCSession.isSupported() else { return }
        WCSession.default.delegate = self
        WCSession.default.activate()
    }

    func update(_ feed: TodayFeed) {
        guard WCSession.isSupported(), let data = try? JSONEncoder().encode(feed) else { return }
        // By their names in Localizable.strings, which the watch falls
        // back on.
        let labels = [
            "list_today": T("Today"),
            "widget_empty": T("Nothing left for today."),
            "widget_add": T("Add a task"),
            "voice": T("Speak a task"),
        ]
        pending = ["feed": data, "labels": labels]
        send()
    }

    private func send() {
        let session = WCSession.default
        guard let context = pending, session.activationState == .activated,
              session.isPaired, session.isWatchAppInstalled else { return }
        // The same tasks and texts as last time: nothing to hand over.
        let key = (context["feed"] as? Data ?? Data()) + Data(String(describing: context["labels"] ?? "").utf8)
        if key == lastSent { return }
        do {
            try session.updateApplicationContext(context)
            lastSent = key
        } catch {
            // Sent again with the next change, or when the session is back.
        }
    }

    /// What the watch asked for, done on the main thread where the app
    /// changes its data. Answers with the tasks as they are now.
    private func handle(_ message: [String: Any]) {
        let model = AppModel.shared
        if let id = message["done"] as? String {
            if model.core.task(id: id)?.checked == false {
                model.toggle(id)
            }
        }
        if let text = (message["add"] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines), !text.isEmpty,
           let id = model.core.add(text: text, listId: "today", parentId: nil) {
            model.changed()
            model.toast(L("shortcut_added", model.core.task(id: id)?.title ?? text))
        }
        // A tick that changed nothing (done elsewhere already) still gets
        // the watch up to date.
        lastSent = nil
        WidgetFeedWriter.update(model.core)
    }

    // MARK: WCSessionDelegate

    func session(_ session: WCSession, activationDidCompleteWith activationState: WCSessionActivationState, error: Error?) {
        DispatchQueue.main.async {
            if self.pending == nil {
                WidgetFeedWriter.update(AppModel.shared.core)
            } else {
                self.send()
            }
        }
    }

    func sessionWatchStateDidChange(_ session: WCSession) {
        DispatchQueue.main.async {
            self.lastSent = nil
            self.send()
        }
    }

    func sessionDidBecomeInactive(_ session: WCSession) {}

    func sessionDidDeactivate(_ session: WCSession) {
        // Another watch was paired: talk to that one.
        WCSession.default.activate()
    }

    func session(_ session: WCSession, didReceiveMessage message: [String: Any]) {
        DispatchQueue.main.async { self.handle(message) }
    }

    func session(_ session: WCSession, didReceiveMessage message: [String: Any], replyHandler: @escaping ([String: Any]) -> Void) {
        DispatchQueue.main.async {
            self.handle(message)
            replyHandler(["ok": true])
        }
    }

    /// Sent by the watch while the iPhone could not be reached: delivered
    /// once it can.
    func session(_ session: WCSession, didReceiveUserInfo userInfo: [String: Any] = [:]) {
        DispatchQueue.main.async { self.handle(userInfo) }
    }
}
