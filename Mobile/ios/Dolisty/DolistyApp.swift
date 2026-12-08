import SwiftUI
import UserNotifications

/// Looks up a text from Localizable.xcstrings (written by Mobile/strings/generate.py).
func L(_ key: String) -> String {
    NSLocalizedString(key, comment: "")
}

/// A text with `{slots}`, filled in order: L("radius", "150").
func L(_ key: String, _ args: String...) -> String {
    String(format: NSLocalizedString(key, comment: ""), arguments: args.map { $0 as CVarArg })
}

@main
struct DolistyApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @Environment(\.scenePhase) private var phase
    @State private var model = AppModel.shared

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(model)
                .tint(.brand)
        }
        .onChange(of: phase) { _, now in
            model.setActive(now == .active)
        }
    }
}

final class AppDelegate: NSObject, UIApplicationDelegate, UNUserNotificationCenterDelegate {
    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        let center = UNUserNotificationCenter.current()
        center.delegate = self
        Reminders.registerCategories()
        return true
    }

    // Show reminders while Dolisty is open too.
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
        [.banner, .sound, .list]
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
        guard let taskId = response.notification.request.content.userInfo["task"] as? String else { return }
        await MainActor.run {
            let model = AppModel.shared
            if response.actionIdentifier == Reminders.doneAction {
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

extension Color {
    static let brand = Color(red: 232 / 255, green: 50 / 255, blue: 31 / 255)

    static func priority(_ p: UInt8) -> Color {
        switch p {
        case 1: return .brand
        case 2: return Color(red: 224 / 255, green: 123 / 255, blue: 0)
        case 3: return Color(red: 36 / 255, green: 104 / 255, blue: 216 / 255)
        default: return .secondary
        }
    }

    init(hex: String) {
        var value: UInt64 = 0
        let digits = hex.trimmingCharacters(in: CharacterSet(charactersIn: "#"))
        if digits.count == 6, Scanner(string: digits).scanHexInt64(&value) {
            self.init(red: Double((value >> 16) & 0xFF) / 255, green: Double((value >> 8) & 0xFF) / 255, blue: Double(value & 0xFF) / 255)
        } else {
            self.init(.gray)
        }
    }
}
