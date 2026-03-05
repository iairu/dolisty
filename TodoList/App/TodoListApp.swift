import SwiftUI

@main
struct TodoListApp: App {
    let persistenceController = PersistenceController.shared
    @StateObject private var themeManager = ThemeManager()
    @StateObject private var notificationManager = NotificationManager.shared
    @Environment(\.scenePhase) private var scenePhase
    
    init() {
        print("DEBUG: TodoListApp initialized")
    }

    @ViewBuilder
    private var mainContentView: some View {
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

    var body: some Scene {
        WindowGroup {
            mainContentView
                .onChange(of: scenePhase) { newPhase in
                    if newPhase == .background || newPhase == .inactive {
                        persistenceController.save()
                    }
                }
        }
        .commands {
            SidebarCommands()
            
            CommandMenu("Task") {
                Button("New Task") {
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
        WindowGroup("Quick Add") {
            QuickAddView(context: persistenceController.container.viewContext)
        }
        .handlesExternalEvents(matching: Set(arrayLiteral: "quick-add"))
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

