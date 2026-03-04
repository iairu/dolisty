import SwiftUI

@main
struct TodoListApp: App {
    let persistenceController = PersistenceController.shared
    @StateObject private var themeManager = ThemeManager()
    @StateObject private var notificationManager = NotificationManager.shared
    
    init() {
        print("DEBUG: TodoListApp initialized")
    }

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environment(\.managedObjectContext, persistenceController.container.viewContext)
                .environment(\.appTheme, themeManager.currentTheme)
                .environmentObject(themeManager)
                .environmentObject(notificationManager)
                .onAppear {
                    notificationManager.requestAuthorization()
                    notificationManager.startObserving(context: persistenceController.container.viewContext)
                }
                .frame(minWidth: 600, minHeight: 400)
        }
        .windowResizability(.contentMinSize)
        .commands {
            SidebarCommands()
            
            CommandMenu("Task") {
                Button("New Task") {
                    // This would ideally open QuickAdd or focus input.
                    // For now, we rely on the UI button, or we can use a URL scheme/notification to trigger it.
                    // Let's post a notification that ContentView listens to.
                    NotificationCenter.default.post(name: NSNotification.Name("OpenQuickAdd"), object: nil)
                }
                .keyboardShortcut("n", modifiers: .command)
                
                Button("Sync") {
                    PersistenceController.shared.container.viewContext.refreshAllObjects()
                }
                .keyboardShortcut("r", modifiers: .command)
            }
        }
        
        #if os(macOS)
        MenuBarExtra("Quick Add", systemImage: "plus.circle.fill") {
            Button("Quick Add...") {
                // Post notification to open the dedicated Quick Add window or the in-app modal
                NotificationCenter.default.post(name: NSNotification.Name("OpenQuickAdd"), object: nil)
            }
            .keyboardShortcut("q", modifiers: [.command, .shift])
            
            Divider()
            
            Button("Quit TodoList") {
                NSApplication.shared.terminate(nil)
            }
        }
        
        Window("Quick Add", id: "quick-add") {
            QuickAddView(context: persistenceController.container.viewContext)
        }
        .windowStyle(.hiddenTitleBar)
        .windowResizability(.contentSize)
        .commands {
            CommandGroup(replacing: .newItem) { } // Remove default new item if needed
        }
        
        Settings {
            SettingsView()
                .environmentObject(themeManager)
        }
        #endif
    }
}

extension TodoListApp {
    private func sync() {
        // Trigger sync manually if needed, mostly automatic with CloudKit
        PersistenceController.shared.container.viewContext.refreshAllObjects()
    }
}

