import SwiftUI
#if os(iOS)
import UIKit
#else
import AppKit
#endif

/// The desktop app's themes (Native/src/ui/theme.rs): each one's
/// background, card, line, muted text and accent colours. "system"
/// follows the device between the light and dark theme picked last.
struct Palette {
    let dark: Bool
    let bg: UInt32
    let sidebar: UInt32
    let line: UInt32
    let muted: UInt32
    let accent: UInt32
    let karma: UInt32
    let p2: UInt32
    let p3: UInt32
}

struct ThemeInfo {
    let id: String
    let name: String
    let pal: Palette
}

private func tinted(_ dark: Bool, _ bg: UInt32, _ sidebar: UInt32, _ line: UInt32, _ muted: UInt32, _ accent: UInt32, _ karma: UInt32, p3: UInt32? = nil) -> Palette {
    Palette(dark: dark, bg: bg, sidebar: sidebar, line: line, muted: muted, accent: accent, karma: karma,
            p2: dark ? 0xF59A2E : 0xE07B00, p3: p3 ?? (dark ? 0x6BA2F5 : 0x2468D8))
}

let themes: [ThemeInfo] = [
    ThemeInfo(id: "light", name: "Dolisty Light", pal: Palette(dark: false, bg: 0xFFFFFF, sidebar: 0xF6F3F3, line: 0xE6E0E0, muted: 0x6B6163, accent: 0xE8321F, karma: 0x6D4AE8, p2: 0xE07B00, p3: 0x2468D8)),
    ThemeInfo(id: "dark", name: "Dolisty Dark", pal: Palette(dark: true, bg: 0x171313, sidebar: 0x211C1C, line: 0x352D2D, muted: 0xA99E9F, accent: 0xFF5B47, karma: 0x9B86FF, p2: 0xF59A2E, p3: 0x6BA2F5)),
    ThemeInfo(id: "nord", name: "Nord", pal: tinted(true, 0x2E3440, 0x3B4252, 0x4C566A, 0xB5BECD, 0x88C0D0, 0xB48EAD)),
    ThemeInfo(id: "dracula", name: "Dracula", pal: tinted(true, 0x282A36, 0x21222C, 0x44475A, 0xA7ABC4, 0xFF79C6, 0xBD93F9)),
    ThemeInfo(id: "solarized", name: "Solarized", pal: tinted(false, 0xFDF6E3, 0xEEE8D5, 0xD9D2BD, 0x586E75, 0xB5490F, 0x5B60B8)),
    ThemeInfo(id: "sepia", name: "Sepia", pal: tinted(false, 0xF8F1E3, 0xEFE5D0, 0xD8CBB0, 0x6F5F4F, 0x9A4A1F, 0x6D4AE8)),
    ThemeInfo(id: "ocean", name: "Ocean", pal: tinted(true, 0x0F1C2E, 0x14253B, 0x25405F, 0x9DB2CC, 0x4FC3F7, 0x9B86FF)),
    ThemeInfo(id: "forest", name: "Forest", pal: tinted(true, 0x141F17, 0x1A2A1F, 0x2D4635, 0xA3B8A8, 0x7BD88F, 0xC5A3FF)),
    ThemeInfo(id: "sakura", name: "Sakura", pal: tinted(false, 0xFFF7FA, 0xFFE9F0, 0xF7CAD8, 0x7A5967, 0xC2376E, 0x7A4AE8)),
    ThemeInfo(id: "midnight", name: "Midnight", pal: tinted(true, 0x0B0B14, 0x12121F, 0x26263D, 0xA0A0BC, 0x8C7BFF, 0x4FD1C5)),
    ThemeInfo(id: "matrix", name: "Matrix", pal: tinted(true, 0x030A04, 0x061208, 0x123317, 0x6FBF78, 0x00FF41, 0x00FF41)),
    ThemeInfo(id: "arctic", name: "Arctic", pal: tinted(false, 0xF7FAFC, 0xEAF1F6, 0xCFDCE7, 0x54687A, 0x1767B0, 0x6D4AE8)),
    ThemeInfo(id: "cyberpunk", name: "Cyberpunk", pal: tinted(true, 0x0D0D12, 0x15151E, 0x2B2B3B, 0xA8A8B8, 0xFCEE0A, 0x00F0FF)),
    ThemeInfo(id: "pastel", name: "Pastel", pal: tinted(false, 0xFBF8FF, 0xF1EAFB, 0xDCCFF0, 0x62577A, 0x7E44CF, 0xC4458A)),
    ThemeInfo(id: "sunset", name: "Sunset", pal: tinted(true, 0x1E1214, 0x281719, 0x44262A, 0xC2A39B, 0xFF8A4C, 0xFF5C8A)),
    ThemeInfo(id: "space", name: "Deep Space", pal: tinted(true, 0x0A0E1A, 0x10162A, 0x222C48, 0x9CA6C8, 0x7AA2FF, 0xC38BFF)),
    ThemeInfo(id: "retro98", name: "Retro 98", pal: tinted(false, 0xC0C0C0, 0xC0C0C0, 0x808080, 0x303030, 0x000080, 0x800080, p3: 0x006060)),
    ThemeInfo(id: "retroXP", name: "Retro XP", pal: tinted(false, 0xFFFFFF, 0xD6DFF7, 0x7F9DB9, 0x3D4F6E, 0x1C4FC4, 0x6D4AE8, p3: 0x2E7D32)),
    ThemeInfo(id: "classic2012", name: "Classic 2012", pal: tinted(false, 0xE9EBEE, 0xDFE3EE, 0xBDC7D8, 0x4B4F56, 0x3B5998, 0x6D4AE8, p3: 0x2E7D32)),
    ThemeInfo(id: "ponyhoof", name: "Ponyhoof", pal: tinted(false, 0xFFF6FB, 0xFDE6F3, 0xF0BCDD, 0x74496A, 0xB0368A, 0x6D4AE8, p3: 0x2468D8)),
]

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
        if id == "system" {
            let l = find(light).map { $0.pal }.flatMap { $0.dark ? nil : $0 } ?? themes[0].pal
            let d = find(dark).map { $0.pal }.flatMap { $0.dark ? $0 : nil } ?? themes[1].pal
            return (l, d)
        }
        let p = find(id)?.pal ?? themes[0].pal
        return (p, p)
    }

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
