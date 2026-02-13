import SwiftUI

struct AppTheme {
    let primary: Color
    let secondary: Color
    let accent: Color
    let navigationBarBackground: Color
    let background: Color
    
    static let todoistRed = AppTheme(
        primary: Color(red: 0.82, green: 0.27, blue: 0.23), // #D1453B
        secondary: .gray,
        accent: Color(red: 0.82, green: 0.27, blue: 0.23),
        navigationBarBackground: Color(red: 0.82, green: 0.27, blue: 0.23),
        background: .white
    )
    
    static let dark = AppTheme(
        primary: .white,
        secondary: .gray,
        accent: .orange,
        navigationBarBackground: .black,
        background: .black
    )
}

class ThemeManager: ObservableObject {
    @Published var currentTheme: AppTheme = .todoistRed
    
    func setTheme(_ theme: AppTheme) {
        currentTheme = theme
    }
}

private struct AppThemeKey: EnvironmentKey {
    static let defaultValue: AppTheme = .todoistRed
}

extension EnvironmentValues {
    var appTheme: AppTheme {
        get { self[AppThemeKey.self] }
        set { self[AppThemeKey.self] = newValue }
    }
}
