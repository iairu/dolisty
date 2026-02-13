import SwiftUI

struct AppTheme: Hashable, Identifiable {
    let id: String
    let name: String
    let primary: Color
    let secondary: Color
    let accent: Color
    let navigationBarBackground: Color
    let background: Color
    
    // Hashable conformance
    func hash(into hasher: inout Hasher) {
        hasher.combine(id)
    }
    
    static func == (lhs: AppTheme, rhs: AppTheme) -> Bool {
        return lhs.id == rhs.id
    }
    
    static let todolistRed = AppTheme(
        id: "todolist_red",
        name: "TodoList Red",
        primary: Color.todolistRed,
        secondary: .gray,
        accent: Color.todolistRed,
        navigationBarBackground: Color.todolistRed,
        background: .white
    )
    
    static let dark = AppTheme(
        id: "dark",
        name: "Dark",
        primary: .white,
        secondary: .gray,
        accent: .orange,
        navigationBarBackground: .black,
        background: .black
    )
    
    static let tangerine = AppTheme(
        id: "tangerine",
        name: "Tangerine",
        primary: Color.todolistOrange,
        secondary: .gray,
        accent: Color.todolistOrange,
        navigationBarBackground: Color.todolistOrange,
        background: .white
    )
    
    static let blue = AppTheme(
        id: "blue",
        name: "Blue",
        primary: Color.todolistBlue,
        secondary: .gray,
        accent: Color.todolistBlue,
        navigationBarBackground: Color.todolistBlue,
        background: .white
    )
    
    static let allThemes: [AppTheme] = [.todolistRed, .tangerine, .blue, .dark]
}

class ThemeManager: ObservableObject {
    @Published var currentTheme: AppTheme = .todolistRed
    @AppStorage("selectedThemeId") private var selectedThemeId: String = "todolist_red"
    
    init() {
        // Load saved theme
        if let savedTheme = AppTheme.allThemes.first(where: { $0.id == selectedThemeId }) {
            currentTheme = savedTheme
        }
    }
    
    func setTheme(_ theme: AppTheme) {
        currentTheme = theme
        selectedThemeId = theme.id
    }
}

private struct AppThemeKey: EnvironmentKey {
    static let defaultValue: AppTheme = .todolistRed
}

extension EnvironmentValues {
    var appTheme: AppTheme {
        get { self[AppThemeKey.self] }
        set { self[AppThemeKey.self] = newValue }
    }
}
