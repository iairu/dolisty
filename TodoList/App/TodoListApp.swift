import SwiftUI

@main
struct TodoListApp: App {
    let persistenceController = PersistenceController.shared
    @StateObject private var themeManager = ThemeManager()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environment(\.managedObjectContext, persistenceController.container.viewContext)
                .environment(\.appTheme, themeManager.currentTheme)
                .environmentObject(themeManager)
        }
        
        #if os(macOS)
        Settings {
            SettingsView()
                .environmentObject(themeManager)
        }
        #endif
    }
}
