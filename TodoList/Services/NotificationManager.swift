import UserNotifications
import CoreData
#if os(macOS)
import AppKit
#elseif os(iOS)
import UIKit
#endif

class NotificationManager: NSObject, ObservableObject {
    static let shared = NotificationManager()
    
    @Published var isAuthorized = false
    
    override init() {
        super.init()
        UNUserNotificationCenter.current().delegate = self
        checkAuthorization()
    }
    
    func requestAuthorization() {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .badge, .sound]) { granted, error in
            DispatchQueue.main.async {
                self.isAuthorized = granted
                if granted {
                    #if os(iOS)
                    UIApplication.shared.registerForRemoteNotifications()
                    #elseif os(macOS)
                    NSApplication.shared.registerForRemoteNotifications()
                    #endif
                }
            }
        }
    }
    
    func checkAuthorization() {
        UNUserNotificationCenter.current().getNotificationSettings { settings in
            DispatchQueue.main.async {
                self.isAuthorized = (settings.authorizationStatus == .authorized)
            }
        }
    }
    
    func startObserving(context: NSManagedObjectContext) {
        NotificationCenter.default.addObserver(self, selector: #selector(contextDidChange), name: .NSManagedObjectContextObjectsDidChange, object: context)
    }
    
    @objc private func contextDidChange(_ notification: Notification) {
        // Handle Inserts
        if let inserted = notification.userInfo?[NSInsertedObjectsKey] as? Set<NSManagedObject> {
            for case let task as TodoItem in inserted {
                scheduleNotification(for: task)
            }
        }
        
        // Handle Updates
        if let updated = notification.userInfo?[NSUpdatedObjectsKey] as? Set<NSManagedObject> {
            for case let task as TodoItem in updated {
                if task.isChecked {
                    removeNotification(for: task)
                } else {
                    scheduleNotification(for: task)
                }
            }
        }
        
        // Handle Deletes
        if let deleted = notification.userInfo?[NSDeletedObjectsKey] as? Set<NSManagedObject> {
            for case let task as TodoItem in deleted {
                removeNotification(for: task)
            }
        }
    }

    func scheduleNotification(for task: TodoItem) {
        guard let date = task.dueDate, let id = task.id?.uuidString else { return }
        
        // Remove existing notification for this task
        removeNotification(for: task)
        
        if task.isChecked { return } // Don't schedule if completed
        if date < Date() { return } // Don't schedule if in the past
        
        let content = UNMutableNotificationContent()
        content.title = task.title ?? "Todo Item"
        content.body = task.notes ?? "You have a task due now."
        content.sound = .default
        
        let components = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute], from: date)
        let trigger = UNCalendarNotificationTrigger(dateMatching: components, repeats: false)
        
        let request = UNNotificationRequest(identifier: id, content: content, trigger: trigger)
        
        UNUserNotificationCenter.current().add(request) { error in
            if let error = error {
                print("Error scheduling notification: \(error)")
            }
        }
    }
    
    func removeNotification(for task: TodoItem) {
        if let id = task.id?.uuidString {
            UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: [id])
        }
    }
}

extension NotificationManager: UNUserNotificationCenterDelegate {
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification, withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        // Show notification even if app is in foreground
        completionHandler([.banner, .sound])
    }
    
    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse, withCompletionHandler completionHandler: @escaping () -> Void) {
        // Handle tapping notification (could navigate to task)
        completionHandler()
    }
}
