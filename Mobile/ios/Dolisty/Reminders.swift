import CoreLocation
import Foundation
import UserNotifications

/// Reminders, handed to iOS ahead of time so they come with Dolisty closed:
/// a calendar notification for each coming reminder, and a location
/// notification for each task with a place. iOS keeps at most 64 pending
/// notifications per app (and watches at most 20 places), so the soonest
/// ones are scheduled and the rest follow the next time Dolisty opens.
enum Reminders {
    static let category = "task"
    static let doneAction = "done"
    private static let prefix = "dolisty."

    static func registerCategories() {
        let done = UNNotificationAction(identifier: doneAction, title: L("action_done"), options: [])
        let cat = UNNotificationCategory(identifier: category, actions: [done], intentIdentifiers: [], options: [])
        UNUserNotificationCenter.current().setNotificationCategories([cat])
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
        let fences = Array(core.geofences().prefix(LocationAccess.canWatch ? 20 : 0))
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

        let center = UNUserNotificationCenter.current()
        center.getPendingNotificationRequests { pending in
            let wanted = Set(requests.map(\.identifier))
            let stale = pending.map(\.identifier).filter { $0.hasPrefix(prefix) && !wanted.contains($0) }
            center.removePendingNotificationRequests(withIdentifiers: stale)
            for r in requests {
                center.add(r)
            }
        }
    }
}
