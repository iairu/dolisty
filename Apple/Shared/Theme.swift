import SwiftUI
#if os(iOS)
import UIKit
#else
import AppKit
#endif

/// The desktop app's themes, from the Rust core (Native/src/core/theme.rs,
/// the one table for every Dolisty): each one's colours as 0xRRGGBB.
/// "system" follows the device between the light and dark theme picked last.
struct Palette {
    let dark: Bool
    let bg: UInt32
    let sidebar: UInt32
    let line: UInt32
    let text: UInt32
    let muted: UInt32
    let accent: UInt32
    let onAccent: UInt32
    let karma: UInt32
    let p2: UInt32
    let p3: UInt32

    init(_ c: ThemeColours) {
        dark = c.dark
        bg = c.bg
        sidebar = c.sidebar
        line = c.line
        text = c.text
        muted = c.muted
        accent = c.accent
        onAccent = c.onAccent
        karma = c.karma
        p2 = c.p2
        p3 = c.p3
    }
}

struct ThemeInfo {
    let id: String
    let name: String
    let pal: Palette
}

/// Every theme, in the order of the settings.
let themes: [ThemeInfo] = themeList().map { ThemeInfo(id: $0.id, name: $0.name, pal: Palette($0)) }

/// Which theme is on, from the settings (kept here so colours can be read
/// anywhere without passing the data around).
enum ThemeState {
    static var id = "system"
    static var light = "light"
    static var dark = "dark"

    static func update(_ prefs: DSettings) {
        id = prefs.theme ?? "system"
        light = prefs.lastLightTheme ?? "light"
        dark = prefs.lastDarkTheme ?? "dark"
        #if os(macOS)
        // On a Mac, `preferredColorScheme(nil)` does not take a window back
        // to the system's look once a light or dark theme was on, so the
        // whole app (windows, Settings, menus, quick add) is set here.
        let wanted: NSAppearance? = scheme.map { NSAppearance(named: $0 == .dark ? .darkAqua : .aqua)! }
        if NSApp != nil, NSApp.appearance?.name != wanted?.name { NSApp.appearance = wanted }
        #endif
    }

    static func find(_ id: String) -> ThemeInfo? { themes.first { $0.id == id } }

    /// The palettes for a light and a dark system appearance.
    static var pair: (Palette, Palette) {
        // The core's rule, as on the desktop: "system" picks the light or
        // dark favourite, and a fixed theme is the same for both.
        let key = "\(id)|\(light)|\(dark)"
        if let hit = cached, hit.key == key { return hit.pair }
        let fresh = (Palette(themeFor(id: id, systemDark: false, light: light, dark: dark)),
                     Palette(themeFor(id: id, systemDark: true, light: light, dark: dark)))
        cached = (key, fresh)
        return fresh
    }
    private static var cached: (key: String, pair: (Palette, Palette))?

    /// Light or dark, or nil to follow the device.
    static var scheme: ColorScheme? {
        if id == "system" { return nil }
        return (find(id)?.pal.dark ?? false) ? .dark : .light
    }

    /// Whether the theme is one of the tinted ones (not plain light, dark or system).
    static var tintedBackground: Bool {
        !["system", "light", "dark"].contains(id)
    }

    static func color(_ pick: @escaping (Palette) -> UInt32) -> Color {
        let (l, d) = pair
        return dynamic(light: pick(l), dark: pick(d))
    }
}

private func rgb(_ v: UInt32) -> (CGFloat, CGFloat, CGFloat) {
    (CGFloat((v >> 16) & 0xFF) / 255, CGFloat((v >> 8) & 0xFF) / 255, CGFloat(v & 0xFF) / 255)
}

/// A colour that follows the device's light or dark appearance.
func dynamic(light: UInt32, dark: UInt32) -> Color {
    if light == dark {
        let c = rgb(light)
        return Color(red: Double(c.0), green: Double(c.1), blue: Double(c.2))
    }
    #if os(iOS)
    return Color(UIColor { trait in
        let c = rgb(trait.userInterfaceStyle == .dark ? dark : light)
        return UIColor(red: c.0, green: c.1, blue: c.2, alpha: 1)
    })
    #else
    return Color(NSColor(name: nil) { appearance in
        let isDark = appearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
        let c = rgb(isDark ? dark : light)
        return NSColor(red: c.0, green: c.1, blue: c.2, alpha: 1)
    })
    #endif
}

extension View {
    /// The theme on everything under: light or dark, accent and text size.
    func themed(_ model: AppModel) -> some View {
        modifier(ThemeModifier(model: model))
    }

    /// A list or form on the theme's background (tinted themes only).
    @ViewBuilder func themedBackground() -> some View {
        if ThemeState.tintedBackground {
            if #available(iOS 16.0, macOS 13.0, *) {
                self.scrollContentBackground(.hidden)
                    .background(ThemeState.color { $0.bg }.ignoresSafeArea())
            } else {
                self.background(ThemeState.color { $0.bg }.ignoresSafeArea())
            }
        } else {
            self
        }
    }

    /// A row on the theme's card colour (tinted themes only).
    @ViewBuilder func themedRow() -> some View {
        if ThemeState.tintedBackground {
            self.listRowBackground(ThemeState.color { $0.sidebar })
        } else {
            self
        }
    }
}

private struct ThemeModifier: ViewModifier {
    @ObservedObject var model: AppModel

    func body(content: Content) -> some View {
        let _ = model.rev
        let prefs = model.data.prefs
        let scale = textScale(prefs.fontSize)
        #if os(iOS)
        content
            .preferredColorScheme(ThemeState.scheme)
            .tint(Color.brand)
            .accentColor(Color.brand)
            .dynamicTypeSize(scale < 0.95 ? .small : (scale > 1.05 ? .xLarge : .large))
            .transaction { t in if !(prefs.animations ?? true) { t.animation = nil } }
        #else
        content
            .preferredColorScheme(ThemeState.scheme)
            .tint(Color.brand)
            .accentColor(Color.brand)
            .font(.system(size: 13 * scale))
            .transaction { t in if !(prefs.animations ?? true) { t.animation = nil } }
        #endif
    }

    private func textScale(_ size: String?) -> CGFloat {
        switch size {
        case "small": return 0.9
        case "large": return 1.15
        default: return 1
        }
    }
}
