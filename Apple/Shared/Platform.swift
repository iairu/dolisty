import SwiftUI
#if os(iOS)
import UIKit
#else
import AppKit
#endif

/// Looks up a text from Localizable.strings (written by Mobile/strings/generate.py).
func L(_ key: String) -> String {
    NSLocalizedString(key, comment: "")
}

/// A text with `{slots}`, filled in order: L("radius", "150").
func L(_ key: String, _ args: String...) -> String {
    String(format: NSLocalizedString(key, comment: ""), arguments: args.map { $0 as CVarArg })
}

/// The same text on a phone and on a Mac, where the phone's wording does
/// not fit ("This phone's name" / "This Mac's name").
func LP(_ phone: String, mac: String) -> String {
    #if os(macOS)
    return L(mac)
    #else
    return L(phone)
    #endif
}

enum Platform {
    /// How other devices see this one in Wi-Fi sync.
    static var deviceName: String {
        #if os(iOS)
        return UIDevice.current.name
        #else
        return Host.current().localizedName ?? "Mac"
        #endif
    }

    static func open(_ url: URL) {
        #if os(iOS)
        UIApplication.shared.open(url)
        #else
        NSWorkspace.shared.open(url)
        #endif
    }

    /// The system settings page for Dolisty (notifications, location).
    static func openSettings() {
        #if os(iOS)
        if let url = URL(string: UIApplication.openSettingsURLString) { open(url) }
        #else
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.notifications") { open(url) }
        #endif
    }

    static func copy(_ text: String) {
        #if os(iOS)
        UIPasteboard.general.string = text
        #else
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(text, forType: .string)
        #endif
    }

    static var pastedText: String? {
        #if os(iOS)
        return UIPasteboard.general.string
        #else
        return NSPasteboard.general.string(forType: .string)
        #endif
    }
}

extension View {
    /// Text that is not prose: codes, addresses, passwords.
    @ViewBuilder func plainInput(numbers: Bool = false, url: Bool = false) -> some View {
        #if os(iOS)
        self.textInputAutocapitalization(.never)
            .autocorrectionDisabled()
            .keyboardType(numbers ? .numbersAndPunctuation : (url ? .URL : .default))
        #else
        self.disableAutocorrection(true)
        #endif
    }

    @ViewBuilder func inlineTitle() -> some View {
        #if os(iOS)
        self.navigationBarTitleDisplayMode(.inline)
        #else
        self
        #endif
    }

    /// A capsule of glass on iOS and macOS 26 and newer (when built with
    /// Xcode 26), a blurred material before.
    @ViewBuilder func glassCapsule() -> some View {
        #if compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) {
            self.glassEffect(.regular, in: Capsule())
        } else {
            self.background(.regularMaterial, in: Capsule())
        }
        #else
        self.background(.regularMaterial, in: Capsule())
        #endif
    }

    /// The quick-add bar's background: Liquid Glass where there is some.
    @ViewBuilder func glassBar() -> some View {
        #if compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) {
            self.glassEffect(.regular, in: RoundedRectangle(cornerRadius: 22, style: .continuous))
                .padding(.horizontal, 10)
                .padding(.bottom, 6)
        } else {
            self.background(.bar)
        }
        #else
        self.background(.bar)
        #endif
    }

    /// A chip such as "Tomorrow 9:00" under the quick-add field.
    @ViewBuilder func chipBackground() -> some View {
        #if compiler(>=6.2)
        if #available(iOS 26.0, macOS 26.0, *) {
            self.glassEffect(.regular.tint(Color.brand.opacity(0.25)), in: Capsule())
        } else {
            self.background(Color.brand.opacity(0.12), in: Capsule())
        }
        #else
        self.background(Color.brand.opacity(0.12), in: Capsule())
        #endif
    }
}

extension Color {
    /// Dolisty red, from the brand book (#E8321F).
    static let brand = Color(red: 232 / 255, green: 50 / 255, blue: 31 / 255)
    /// Ink (#1C1718).
    static let ink = Color(red: 28 / 255, green: 23 / 255, blue: 24 / 255)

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
            self.init(white: 0.6)
        }
    }
}

/// An empty list's message (ContentUnavailableView needs iOS 17).
struct EmptyState: View {
    let text: String
    let systemImage: String

    var body: some View {
        VStack(spacing: 12) {
            Image(systemName: systemImage)
                .font(.system(size: 44, weight: .light))
                .foregroundColor(.secondary)
            Text(text)
                .font(.headline)
                .foregroundColor(.secondary)
                .multilineTextAlignment(.center)
        }
        .padding(32)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

// Dates as the core takes them: `YYYY-MM-DD` and `HH:MM`.
private let dayFormat: DateFormatter = {
    let f = DateFormatter()
    f.calendar = Calendar(identifier: .gregorian)
    f.locale = Locale(identifier: "en_US_POSIX")
    f.dateFormat = "yyyy-MM-dd"
    return f
}()

func dayDate(_ s: String?) -> Date? { s.flatMap { dayFormat.date(from: $0) } }
func dayString(_ d: Date) -> String { dayFormat.string(from: d) }

func timeDate(_ s: String?) -> Date {
    let parts = (s ?? "09:00").split(separator: ":").compactMap { Int($0) }
    return Calendar.current.date(bySettingHour: parts.first ?? 9, minute: parts.count > 1 ? parts[1] : 0, second: 0, of: Date()) ?? Date()
}

func timeString(_ d: Date) -> String {
    let c = Calendar.current.dateComponents([.hour, .minute], from: d)
    return String(format: "%02d:%02d", c.hour ?? 9, c.minute ?? 0)
}

/// A sheet with a title and Cancel / Save: in a navigation bar on iOS, as
/// the sheet's own buttons on the Mac.
struct SheetContainer<Content: View>: View {
    @ViewBuilder let content: () -> Content

    var body: some View {
        #if os(iOS)
        NavigationView { content() }
            .navigationViewStyle(.stack)
        #else
        content()
        #endif
    }
}
