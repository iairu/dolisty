import SwiftUI
import UIKit

@main
struct DolistyApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @Environment(\.scenePhase) private var phase
    @StateObject private var model = AppModel.shared

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(model)
                .themed(model)
                .overlay {
                    // App lock: the passcode screen, and a blank cover in the
                    // app switcher.
                    if model.locked {
                        LockView().environmentObject(model).themed(model)
                    } else if phase != .active && (model.core.lockEnabled() || model.needsPasscode) {
                        ThemeState.color { $0.bg }.ignoresSafeArea()
                    }
                }
        }
        .onChange(of: phase) { now in
            model.setActive(now == .active)
        }
    }
}

final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication, didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        NotificationDelegate.shared.start()
        // The Apple Watch app's link to the data (iOS/WatchLink.swift).
        WatchLink.shared.start()
        return true
    }
}

/// The lists, and a list's tasks pushed over them (Today when Dolisty
/// opens). A task opened from a reminder comes up as a sheet.
struct RootView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        NavigationView {
            ListsView()
        }
        .navigationViewStyle(.stack)
        .toasts(model)
        .sparkles(model)
        .confirmations(model)
        // The widget's taps and dolisty:// links (iOS/WidgetFeed.swift).
        .onOpenURL { DeepLink.open($0) }
        .shareSheet(Binding(get: { model.joining }, set: { model.joining = $0 }))
        .sheet(isPresented: Binding(get: { model.planning }, set: { model.planning = $0 })) {
            PlanDaySheet().environmentObject(model).themed(model)
        }
        .sheet(isPresented: Binding(get: { model.sheetTask != nil }, set: { if !$0 { model.sheetTask = nil } })) {
            if let id = model.sheetTask {
                NavigationView {
                    TaskView(taskId: id)
                        .toolbar {
                            ToolbarItem(placement: .cancellationAction) {
                                Button(L("close")) { model.sheetTask = nil }
                            }
                        }
                }
                .navigationViewStyle(.stack)
                .environmentObject(model)
                .themed(model)
            }
        }
    }
}
