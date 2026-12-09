import SwiftUI

/// Settings → Appearance: the 20 themes (or the system's light and dark
/// with a favourite theme for each), text size and motion.
struct AppearanceSection: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let prefs = model.data.prefs
        let theme = prefs.theme ?? "system"
        Section(T("Appearance")) {
            Picker(T("Theme"), selection: Binding(get: { theme }, set: { pick($0) })) {
                Text(T("Match the system")).tag("system")
                ForEach(themes, id: \.id) { t in
                    Label {
                        Text(T(t.name))
                    } icon: {
                        Image(systemName: "circle.fill").foregroundColor(dynamic(light: t.pal.accent, dark: t.pal.accent))
                    }
                    .tag(t.id)
                }
            }
            if theme == "system" {
                Picker(T("Light theme"), selection: Binding(get: { prefs.lastLightTheme ?? "light" }, set: { model.patchSettings(["lastLightTheme": $0]) })) {
                    ForEach(themes.filter { !$0.pal.dark }, id: \.id) { Text(T($0.name)).tag($0.id) }
                }
                Picker(T("Dark theme"), selection: Binding(get: { prefs.lastDarkTheme ?? "dark" }, set: { model.patchSettings(["lastDarkTheme": $0]) })) {
                    ForEach(themes.filter { $0.pal.dark }, id: \.id) { Text(T($0.name)).tag($0.id) }
                }
            }
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 10) {
                    ForEach(themes, id: \.id) { t in
                        Button { pick(t.id) } label: { swatch(t, on: t.id == theme) }
                            .buttonStyle(.plain)
                            .accessibilityLabel(T(t.name))
                    }
                }
                .padding(.vertical, 4)
            }
            Picker(T("Text size"), selection: Binding(get: { prefs.fontSize ?? "medium" }, set: { model.patchSettings(["fontSize": $0]) })) {
                Text(T("Small")).tag("small")
                Text(T("Medium")).tag("medium")
                Text(T("Large")).tag("large")
            }
            Toggle(T("Animations"), isOn: Binding(get: { prefs.animations ?? true }, set: { model.patchSettings(["animations": $0]) }))
        }
    }

    private func pick(_ id: String) {
        var fields: [String: Any] = ["theme": id]
        if let t = ThemeState.find(id) {
            fields[t.pal.dark ? "lastDarkTheme" : "lastLightTheme"] = id
        }
        model.patchSettings(fields)
    }

    private func swatch(_ t: ThemeInfo, on: Bool) -> some View {
        let bg = dynamic(light: t.pal.bg, dark: t.pal.bg)
        let card = dynamic(light: t.pal.sidebar, dark: t.pal.sidebar)
        let accent = dynamic(light: t.pal.accent, dark: t.pal.accent)
        return VStack(spacing: 4) {
            ZStack(alignment: .bottomTrailing) {
                RoundedRectangle(cornerRadius: 8).fill(bg)
                RoundedRectangle(cornerRadius: 4).fill(card).frame(width: 22, height: 34).padding(4)
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                Circle().fill(accent).frame(width: 12, height: 12).padding(6)
            }
            .frame(width: 58, height: 44)
            .overlay(RoundedRectangle(cornerRadius: 8).strokeBorder(on ? accent : Color.secondary.opacity(0.3), lineWidth: on ? 2.5 : 1))
            Text(T(t.name)).font(.caption2).lineLimit(1).frame(width: 62)
        }
    }
}

/// Settings → Preferences: game mode, sounds, deleting, defaults for
/// lists, the week, focus lengths and "Plan my day".
struct PreferencesSection: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let prefs = model.data.prefs
        Section(T("Game mode")) {
            Toggle(T("Earn karma, levels and achievements for completed tasks"), isOn: Binding(get: { prefs.gameMode ?? true }, set: { model.patchSettings(["gameMode": $0]) }))
            if prefs.gameMode ?? true {
                Toggle(T("Sparkle when a task is completed"), isOn: Binding(get: { prefs.sparkles ?? true }, set: { model.patchSettings(["sparkles": $0]) }))
            }
        }
        Section(T("Sounds")) {
            Toggle(T("Play a sound when a task is completed"), isOn: Binding(get: { prefs.completionSound ?? false }, set: { on in
                model.patchSettings(["completionSound": on])
                if on { Sound.play(.done) }
            }))
            Toggle(T("Play a sound with each reminder"), isOn: Binding(get: { prefs.notificationSound ?? true }, set: { model.patchSettings(["notificationSound": $0]) }))
        }
        Section(T("Preferences")) {
            Toggle(T("Ask before deleting tasks"), isOn: Binding(get: { prefs.confirmDelete ?? true }, set: { model.patchSettings(["confirmDelete": $0]) }))
            Picker(T("Default view"), selection: Binding(get: { prefs.defaultView ?? "list" }, set: { model.patchSettings(["defaultView": $0]) })) {
                Text(T("List")).tag("list")
                Text(T("Board")).tag("board")
                Text(T("Calendar")).tag("calendar")
                Text(T("Matrix")).tag("matrix")
                Text(T("Timeline")).tag("timeline")
            }
            Picker(T("Default grouping"), selection: Binding(get: { prefs.defaultGroupBy ?? "date" }, set: { model.patchSettings(["defaultGroupBy": $0]) })) {
                Text(T("Date")).tag("date")
                Text(T("Project")).tag("project")
                Text(T("Priority")).tag("priority")
                Text(T("None")).tag("none")
            }
            Picker(T("Default sort"), selection: Binding(get: { prefs.defaultSort ?? "default" }, set: { model.patchSettings(["defaultSort": $0]) })) {
                Text(T("Default")).tag("default")
                Text(T("Date")).tag("date")
                Text(T("Priority")).tag("priority")
                Text(T("Name")).tag("name")
            }
            Picker(T("Week starts on"), selection: Binding(get: { prefs.firstDayOfWeek ?? 1 }, set: { model.patchSettings(["firstDayOfWeek": $0]) })) {
                Text(T("Monday")).tag(1)
                Text(T("Sunday")).tag(0)
            }
            Stepper(T("Focus") + ": " + T("{minutes} min", ["minutes": String(prefs.focusLength)]),
                    value: Binding(get: { prefs.focusLength }, set: { model.patchSettings(["focusMinutes": $0]) }), in: 5...120, step: 5)
            Stepper(T("Break") + ": " + T("{minutes} min", ["minutes": String(prefs.breakLength)]),
                    value: Binding(get: { prefs.breakLength }, set: { model.patchSettings(["breakMinutes": $0]) }), in: 1...60)
            Toggle(T("Offer \"Plan my day\" on the first start of each day"), isOn: Binding(get: { prefs.planDayPrompt ?? false }, set: { model.patchSettings(["planDayPrompt": $0]) }))
        }
    }
}
