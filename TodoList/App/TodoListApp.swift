import SwiftUI

@main
struct TodoListApp: App {
    @StateObject private var themeManager = ThemeManager()
    @StateObject private var notificationManager = NotificationManager.shared
    @Environment(\.scenePhase) private var scenePhase

    init() {
        print("DEBUG: TodoListApp initialized")
    }

    @ViewBuilder
    private var mainContentView: some View {
        ContentView()
            .environment(\.appTheme, themeManager.currentTheme)
            .environmentObject(themeManager)
            .environmentObject(notificationManager)
            .onAppear {
                notificationManager.requestAuthorization()
            }
            .frame(minWidth: 600, minHeight: 400)
    }

    var body: some Scene {
        WindowGroup {
            mainContentView
        }
        .commands {
            SidebarCommands()

            CommandMenu("Task") {
                Button("New Task") {
                    NotificationCenter.default.post(name: NSNotification.Name("OpenQuickAdd"), object: nil)
                }
                .keyboardShortcut("n", modifiers: .command)
            }
        }

        #if os(macOS)
        WindowGroup("Quick Add") {
            QuickAddView()
        }
        .handlesExternalEvents(matching: Set(arrayLiteral: "quick-add"))
        .commands {
            CommandGroup(replacing: .newItem) { }
        }

        Settings {
            SettingsView()
                .environmentObject(themeManager)
        }
        #endif
    }
}
