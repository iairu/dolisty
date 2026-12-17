import CoreLocation
import Foundation
import UserNotifications

/// Reminders, handed to the system ahead of time so they come with Dolisty
/// closed: a calendar notification for each coming reminder and, on iOS, a
/// location notification for each task with a place. iOS keeps at most 64
/// pending notifications per app (and watches at most 20 places), so the
/// soonest ones are scheduled and the rest follow the next time Dolisty
/// opens. A Mac cannot deliver place reminders; it keeps and shows them.
enum Reminders {
    static let category = "task"
    static let doneAction = "done"
    private static let prefix = "dolisty."

    static let snoozePrefix = "snooze."

    static func registerCategories() {
        let done = UNNotificationAction(identifier: doneAction, title: L("action_done"), options: [])
        // Snooze: the same reminder again in 10, 30 or 60 minutes.
        let snoozes = [10, 30, 60].map { m in
            UNNotificationAction(identifier: snoozePrefix + String(m), title: T("Remind me again in {time}", ["time": m == 60 ? "1h" : "\(m)m"]), options: [])
        }
        let cat = UNNotificationCategory(identifier: category, actions: [done] + snoozes, intentIdentifiers: [], options: [])
        UNUserNotificationCenter.current().setNotificationCategories([cat])
    }

    static func snooze(_ request: UNNotificationRequest, minutes: Int) {
        guard let content = request.content.mutableCopy() as? UNMutableNotificationContent else { return }
        let trigger = UNTimeIntervalNotificationTrigger(timeInterval: TimeInterval(minutes * 60), repeats: false)
        let id = "snoozed." + request.identifier + "." + String(Int(Date().timeIntervalSince1970))
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: id, content: content, trigger: trigger))
        let until = Date().addingTimeInterval(TimeInterval(minutes * 60))
        let f = DateFormatter()
        f.timeStyle = .short
        DispatchQueue.main.async { AppModel.shared.toast(T("Snoozed until {time}.", ["time": f.string(from: until)])) }
    }

    /// Ask once, the first time there is something to remind of.
    static func askIfNeeded() {
        let center = UNUserNotificationCenter.current()
        center.getNotificationSettings { settings in
            if settings.authorizationStatus == .notDetermined {
                center.requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
            }
        }
    }

    static func schedule(_ core: Dolisty) {
        #if os(iOS)
        let fences = Array(core.geofences().prefix(LocationAccess.canWatch ? 20 : 0))
        #else
        let fences: [Geofence] = []
        #endif
        let alarms = core.alarms(hours: 24 * 14, limit: UInt32(64 - fences.count))
        if !alarms.isEmpty || !fences.isEmpty { askIfNeeded() }

        var requests: [UNNotificationRequest] = []
        for a in alarms {
            let content = UNMutableNotificationContent()
            content.title = a.title
            content.body = a.body
            content.sound = .default
            content.categoryIdentifier = category
            content.userInfo = ["task": a.taskId]
            let date = Date(timeIntervalSince1970: TimeInterval(a.atEpoch))
            let parts = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute], from: date)
            let trigger = UNCalendarNotificationTrigger(dateMatching: parts, repeats: false)
            requests.append(UNNotificationRequest(identifier: prefix + a.key, content: content, trigger: trigger))
        }
        #if os(iOS)
        for f in fences {
            let content = UNMutableNotificationContent()
            content.title = f.title
            content.body = f.body
            content.sound = .default
            content.categoryIdentifier = category
            content.userInfo = ["task": f.taskId]
            let region = CLCircularRegion(
                center: CLLocationCoordinate2D(latitude: f.place.latitude, longitude: f.place.longitude),
                radius: min(f.place.radius, 1000),
                identifier: prefix + "place." + f.taskId
            )
            region.notifyOnEntry = !f.place.onLeave
            region.notifyOnExit = f.place.onLeave
            // Repeats: it reminds each time, until the task is done.
            let trigger = UNLocationNotificationTrigger(region: region, repeats: true)
            requests.append(UNNotificationRequest(identifier: region.identifier, content: content, trigger: trigger))
        }
        #endif

        let center = UNUserNotificationCenter.current()
        let prefs = core.preferences()
        // A task whose reminders still come: one still waiting to be done,
        // or any task when Settings want reminders of done tasks too
        // (snoozes and shown reminders of others go away).
        let isOpen: (Any?) -> Bool = { task in
            guard prefs.notifications, let id = task as? String, let detail = core.task(id: id) else { return false }
            return !detail.checked || !prefs.skipDoneReminders
        }
        center.getPendingNotificationRequests { pending in
            let wanted = Set(requests.map { $0.identifier })
            let stale = pending.filter { r in
                let id = r.identifier
                if id.hasPrefix(prefix) { return !wanted.contains(id) }
                // Snoozed reminders of tasks done since.
                if id.hasPrefix("snoozed.") { return !isOpen(r.content.userInfo["task"]) }
                return false
            }
            center.removePendingNotificationRequests(withIdentifiers: stale.map { $0.identifier })
            for r in requests {
                center.add(r)
            }
        }
        // Reminders in Notification Center of tasks done since, here or on
        // another device.
        center.getDeliveredNotifications { delivered in
            let done = delivered.filter { n in
                let id = n.request.identifier
                guard id.hasPrefix(prefix) || id.hasPrefix("snoozed.") else { return false }
                return !isOpen(n.request.content.userInfo["task"])
            }
            if !done.isEmpty {
                center.removeDeliveredNotifications(withIdentifiers: done.map { $0.request.identifier })
            }
        }
    }

    /// What a tap on a reminder (or its Done button) does.
    static func handle(_ response: UNNotificationResponse) {
        guard let taskId = response.notification.request.content.userInfo["task"] as? String else { return }
        if response.actionIdentifier.hasPrefix(snoozePrefix), let minutes = Int(response.actionIdentifier.dropFirst(snoozePrefix.count)) {
            snooze(response.notification.request, minutes: minutes)
            return
        }
        DispatchQueue.main.async {
            let model = AppModel.shared
            if response.actionIdentifier == doneAction {
                if model.core.task(id: taskId)?.checked == false {
                    _ = model.core.toggle(id: taskId)
                }
                model.changed()
            } else {
                model.open(task: taskId)
            }
        }
    }
}

/// Shows reminders while Dolisty is open too, and handles taps on them.
final class NotificationDelegate: NSObject, UNUserNotificationCenterDelegate {
    static let shared = NotificationDelegate()

    func start() {
        UNUserNotificationCenter.current().delegate = self
        Reminders.registerCategories()
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification, withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        // A task completed before its time (with Dolisty open, so this can
        // still be asked): stay quiet, as Settings say.
        if let id = notification.request.content.userInfo["task"] as? String {
            let core = AppModel.shared.core
            if let detail = core.task(id: id), detail.checked, core.preferences().skipDoneReminders {
                completionHandler([])
                return
            }
        }
        completionHandler([.banner, .sound, .list])
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse, withCompletionHandler completionHandler: @escaping () -> Void) {
        Reminders.handle(response)
        completionHandler()
    }
}
