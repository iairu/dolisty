import AppKit
import Carbon.HIToolbox
import Combine
import SwiftUI

/// Quick add from any app with a global shortcut (Ctrl+Alt+Space unless
/// Settings say otherwise), and a menu bar item with today's tasks.
final class MacExtras: NSObject {
    static let shared = MacExtras()

    private var hotKey: EventHotKeyRef?
    private var handler: EventHandlerRef?
    private var spec = ""
    private var panel: NSPanel?
    private var status: NSStatusItem?
    private var watch: AnyCancellable?

    func start() {
        status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        if let button = status?.button {
            let image = NSImage(systemSymbolName: "checkmark.circle", accessibilityDescription: "Dolisty")
            image?.isTemplate = true
            button.image = image
        }
        let menu = NSMenu()
        menu.delegate = self
        status?.menu = menu
        apply()
        // Follow the shortcut in Settings, also when it changes on another device.
        watch = AppModel.shared.$rev.sink { [weak self] _ in
            DispatchQueue.main.async { self?.apply() }
        }
    }

    private func apply() {
        let wanted = AppModel.shared.data.prefs.globalHotkey ?? "Ctrl+Alt+Space"
        guard wanted != spec else { return }
        spec = wanted
        register(wanted)
    }

    // MARK: Global shortcut

    @discardableResult
    func register(_ spec: String) -> Bool {
        if let ref = hotKey {
            UnregisterEventHotKey(ref)
            hotKey = nil
        }
        guard let (code, mods) = Self.parse(spec) else { return false }
        if handler == nil {
            var type = EventTypeSpec(eventClass: OSType(kEventClassKeyboard), eventKind: UInt32(kEventHotKeyPressed))
            InstallEventHandler(GetApplicationEventTarget(), { _, _, _ in
                DispatchQueue.main.async { MacExtras.shared.showQuickAdd() }
                return noErr
            }, 1, &type, nil, &handler)
        }
        let id = EventHotKeyID(signature: OSType(0x444C_5354), id: 1)
        return RegisterEventHotKey(code, mods, id, GetApplicationEventTarget(), 0, &hotKey) == noErr
    }

    /// "Ctrl+Alt+Space", "Cmd+Shift+A" (the desktop's notation).
    static func parse(_ spec: String) -> (UInt32, UInt32)? {
        var mods: UInt32 = 0
        var key: UInt32?
        for part in spec.split(separator: "+").map({ $0.trimmingCharacters(in: .whitespaces).lowercased() }) {
            switch part {
            case "ctrl", "control": mods |= UInt32(controlKey)
            case "alt", "option", "opt": mods |= UInt32(optionKey)
            case "shift": mods |= UInt32(shiftKey)
            case "cmd", "command", "super", "win", "meta": mods |= UInt32(cmdKey)
            default: key = keyCodes[part]
            }
        }
        guard let k = key, mods != 0 else { return nil }
        return (k, mods)
    }

    private static let keyCodes: [String: UInt32] = {
        var map: [String: UInt32] = [
            "space": UInt32(kVK_Space), "enter": UInt32(kVK_Return), "return": UInt32(kVK_Return),
            "tab": UInt32(kVK_Tab), "escape": UInt32(kVK_Escape), "esc": UInt32(kVK_Escape),
        ]
        let letters: [(String, Int)] = [
            ("a", kVK_ANSI_A), ("b", kVK_ANSI_B), ("c", kVK_ANSI_C), ("d", kVK_ANSI_D), ("e", kVK_ANSI_E),
            ("f", kVK_ANSI_F), ("g", kVK_ANSI_G), ("h", kVK_ANSI_H), ("i", kVK_ANSI_I), ("j", kVK_ANSI_J),
            ("k", kVK_ANSI_K), ("l", kVK_ANSI_L), ("m", kVK_ANSI_M), ("n", kVK_ANSI_N), ("o", kVK_ANSI_O),
            ("p", kVK_ANSI_P), ("q", kVK_ANSI_Q), ("r", kVK_ANSI_R), ("s", kVK_ANSI_S), ("t", kVK_ANSI_T),
            ("u", kVK_ANSI_U), ("v", kVK_ANSI_V), ("w", kVK_ANSI_W), ("x", kVK_ANSI_X), ("y", kVK_ANSI_Y),
            ("z", kVK_ANSI_Z), ("0", kVK_ANSI_0), ("1", kVK_ANSI_1), ("2", kVK_ANSI_2), ("3", kVK_ANSI_3),
            ("4", kVK_ANSI_4), ("5", kVK_ANSI_5), ("6", kVK_ANSI_6), ("7", kVK_ANSI_7), ("8", kVK_ANSI_8),
            ("9", kVK_ANSI_9),
        ]
        for (name, code) in letters { map[name] = UInt32(code) }
        return map
    }()

    // MARK: Quick add panel

    @objc func showQuickAdd() {
        if panel == nil {
            let p = NSPanel(
                contentRect: NSRect(x: 0, y: 0, width: 560, height: 120),
                styleMask: [.titled, .closable, .fullSizeContentView, .nonactivatingPanel],
                backing: .buffered,
                defer: false
            )
            p.titlebarAppearsTransparent = true
            p.titleVisibility = .hidden
            p.isFloatingPanel = true
            p.level = .floating
            p.hidesOnDeactivate = false
            p.isReleasedWhenClosed = false
            p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
            p.contentView = NSHostingView(rootView: QuickAddPanel(close: { [weak p] in p?.orderOut(nil) })
                .environmentObject(AppModel.shared)
                .themed(AppModel.shared))
            panel = p
        }
        panel?.center()
        NSApp.activate(ignoringOtherApps: true)
        panel?.makeKeyAndOrderFront(nil)
        NotificationCenter.default.post(name: .dolistyQuickAddPanel, object: nil)
    }

    @objc func openMain() {
        NSApp.activate(ignoringOtherApps: true)
        for window in NSApp.windows where window.canBecomeMain {
            window.makeKeyAndOrderFront(nil)
            return
        }
        // The window was closed: ask the window group for a new one.
        NSApp.sendAction(Selector(("newWindowForTab:")), to: nil, from: nil)
    }

    /// Dolisty → Settings…, as if chosen from the menu: newer macOS
    /// versions ignore `showSettingsWindow:` sent from code.
    static func openSettings() {
        NSApp.activate(ignoringOtherApps: true)
        if let menu = NSApp.mainMenu?.items.first?.submenu,
           let i = menu.items.firstIndex(where: { $0.keyEquivalent == "," && $0.keyEquivalentModifierMask == .command }) {
            menu.performActionForItem(at: i)
            return
        }
        let action = ProcessInfo.processInfo.isOperatingSystemAtLeast(OperatingSystemVersion(majorVersion: 13, minorVersion: 0, patchVersion: 0))
            ? "showSettingsWindow:" : "showPreferencesWindow:"
        NSApp.sendAction(Selector((action)), to: nil, from: nil)
    }

    @objc func openTask(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String else { return }
        openMain()
        let model = AppModel.shared
        if model.selectedList == "today" {
            model.selectedTask = id
        } else {
            // Switching lists closes the open task, so open it once Today is on screen.
            model.selectedList = "today"
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { model.selectedTask = id }
        }
    }

    @objc func completeTask(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String else { return }
        AppModel.shared.toggle(id)
    }
}

extension MacExtras: NSMenuDelegate {
    /// The menu bar menu, built when it opens: quick add, today's tasks
    /// (Option-click completes one), open, quit.
    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        let add = NSMenuItem(title: T("Quick add"), action: #selector(showQuickAdd), keyEquivalent: "")
        add.target = self
        menu.addItem(add)
        menu.addItem(.separator())
        let today = AppModel.shared.core.columns(listId: "today", group: "none", sort: "default", showCompleted: false, withEmpty: false)
            .flatMap { $0.tasks }
            .filter { $0.depth == 0 && !$0.isNote }
        let header = NSMenuItem(title: T("Today") + (today.isEmpty ? "" : " (\(today.count))"), action: nil, keyEquivalent: "")
        header.isEnabled = false
        menu.addItem(header)
        for t in today.prefix(12) {
            let item = NSMenuItem(title: (t.dueTime.map { $0 + "  " } ?? "") + t.title, action: #selector(openTask(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = t.id
            item.image = NSImage(systemSymbolName: "circle", accessibilityDescription: nil)
            menu.addItem(item)
            let done = NSMenuItem(title: T("Complete") + ": " + t.title, action: #selector(completeTask(_:)), keyEquivalent: "")
            done.target = self
            done.representedObject = t.id
            done.isAlternate = true
            done.keyEquivalentModifierMask = [.option]
            done.image = NSImage(systemSymbolName: "checkmark.circle.fill", accessibilityDescription: nil)
            menu.addItem(done)
        }
        menu.addItem(.separator())
        let open = NSMenuItem(title: T("Open Dolisty"), action: #selector(openMain), keyEquivalent: "")
        open.target = self
        menu.addItem(open)
        menu.addItem(NSMenuItem(title: T("Quit"), action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q"))
    }
}

extension Notification.Name {
    static let dolistyQuickAddPanel = Notification.Name("dolisty.quickAddPanel")
}

/// The floating quick add: type a task the way quick add reads it, Enter
/// adds it to the Inbox, Escape closes.
private struct QuickAddPanel: View {
    @EnvironmentObject private var model: AppModel
    let close: () -> Void
    @State private var text = ""
    @FocusState private var focused: Bool

    var body: some View {
        let chips = text.trimmingCharacters(in: .whitespaces).isEmpty ? [] : model.core.preview(text: text)
        VStack(alignment: .leading, spacing: 8) {
            TextField(T("Add a task, e.g. \"Buy milk tmrw p1 #Personal\""), text: $text)
                .textFieldStyle(.plain)
                .font(.title3)
                .focused($focused)
                .onSubmit(add)
                .onExitCommand(perform: close)
            HStack(spacing: 6) {
                ForEach(chips, id: \.self) { chip in
                    Text(chip)
                        .font(.caption)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .chipBackground()
                }
                Spacer()
            }
            .frame(height: 22)
        }
        .padding(16)
        .frame(width: 560)
        .onAppear { focused = true }
        .onReceive(NotificationCenter.default.publisher(for: .dolistyQuickAddPanel)) { _ in focused = true }
    }

    private func add() {
        let trimmed = text.trimmingCharacters(in: .whitespaces)
        guard !trimmed.isEmpty else { return close() }
        if model.core.add(text: trimmed, listId: "inbox", parentId: nil) != nil {
            model.changed()
            model.toast(T("Added"))
        }
        text = ""
        close()
    }
}

/// Settings → the global shortcut.
struct HotkeySection: View {
    @EnvironmentObject private var model: AppModel
    @State private var typed = ""
    @State private var problem: String?

    var body: some View {
        Section(T("Quick add from anywhere")) {
            TextField("Ctrl+Alt+Space", text: $typed)
                .onSubmit(save)
                .onDisappear {
                    if typed.trimmingCharacters(in: .whitespaces) != (model.data.prefs.globalHotkey ?? "Ctrl+Alt+Space") { save() }
                }
            if let problem = problem {
                Text(problem).font(.footnote).foregroundColor(.brand)
            }
            Toggle(T("Keep Dolisty running in the tray, for reminders, sync and the shortcut"), isOn: Binding(
                get: { model.data.prefs.closeToTray ?? false },
                set: { model.patchSettings(["closeToTray": $0]) }
            ))
        }
        .onAppear { typed = model.data.prefs.globalHotkey ?? "Ctrl+Alt+Space" }
    }

    private func save() {
        let spec = typed.trimmingCharacters(in: .whitespaces)
        if MacExtras.parse(spec) == nil {
            problem = T("{shortcut} is not a shortcut Dolisty knows", ["shortcut": spec])
        } else {
            problem = nil
            model.patchSettings(["globalHotkey": spec])
        }
    }
}

extension AppModel {
    /// Settings → Open data folder: ~/Library/Application Support/Dolisty,
    /// shared with the desktop app.
    static func openDataFolder() {
        let dir = Demo.dataDir.map { URL(fileURLWithPath: $0, isDirectory: true) }
            ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
                .appendingPathComponent("Dolisty", isDirectory: true)
        NSWorkspace.shared.open(dir)
    }
}

/// Thin scroll bars, like the desktop app's: the overlay style (thin,
/// shown while scrolling) in every scroll view of Dolisty's windows, also
/// when a mouse is connected, which would otherwise bring the wide ones.
final class ThinScrollers {
    static let shared = ThinScrollers()
    private var observers: [NSObjectProtocol] = []
    private var last = Date.distantPast

    func start() {
        let centre = NotificationCenter.default
        observers.append(centre.addObserver(forName: NSWindow.didUpdateNotification, object: nil, queue: .main) { [weak self] note in
            guard let self = self, let window = note.object as? NSWindow else { return }
            // New lists and panes appear as the window changes; a walk
            // twice a second catches them without costing anything.
            guard Date().timeIntervalSince(self.last) > 0.5 else { return }
            self.last = Date()
            self.thin(window.contentView)
        })
        observers.append(centre.addObserver(forName: NSScroller.preferredScrollerStyleDidChangeNotification, object: nil, queue: .main) { [weak self] _ in
            self?.last = .distantPast
            for window in NSApp.windows { self?.thin(window.contentView) }
        })
    }

    private func thin(_ view: NSView?) {
        guard let view = view else { return }
        if let scroll = view as? NSScrollView, scroll.scrollerStyle != .overlay {
            scroll.scrollerStyle = .overlay
            scroll.verticalScroller?.controlSize = .small
            scroll.horizontalScroller?.controlSize = .small
        }
        for sub in view.subviews { thin(sub) }
    }
}

extension Notification.Name {
    /// View → List, Board, Calendar, Matrix, Timeline (⌥⌘1 to ⌥⌘5); the
    /// object is the mode.
    static let dolistyViewMode = Notification.Name("dolisty.viewMode")
}

/// Help → Keyboard shortcuts.
struct ShortcutsSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        let lists = ["inbox", "today", "upcoming", "someday", "logbook"]
        let modes = [T("List"), T("Board"), T("Calendar"), T("Matrix"), T("Timeline")]
        var rows: [(String, String)] = [
            ("⌘N", L("new_task")),
            (model.data.prefs.globalHotkey ?? "Ctrl+Alt+Space", T("Quick add from anywhere")),
        ]
        for (i, id) in lists.enumerated() { rows.append(("⌘\(i + 1)", model.listName(id))) }
        for (i, name) in modes.enumerated() { rows.append(("⌥⌘\(i + 1)", name)) }
        rows += [
            ("⌫", T("Delete the selected tasks")),
            ("Esc", T("Close, or clear the selection")),
            ("⌘Z", T("Undo")),
            ("⇧⌘Z", T("Redo")),
            ("⌘R", L("sync_now")),
            ("⌘,", L("settings")),
            ("⌘/", T("Keyboard shortcuts")),
        ]
        return VStack(alignment: .leading, spacing: 14) {
            Text(T("Keyboard shortcuts")).font(.title2.weight(.semibold))
            VStack(alignment: .leading, spacing: 6) {
                ForEach(rows, id: \.0) { row in
                    HStack {
                        Text(row.0)
                            .font(.system(.body, design: .monospaced))
                            .frame(width: 150, alignment: .leading)
                            .foregroundColor(.brand)
                        Text(row.1)
                    }
                }
            }
            HStack {
                Spacer()
                Button(T("Done")) { dismiss() }.keyboardShortcut(.defaultAction)
            }
        }
        .padding(24)
        .frame(width: 440)
    }
}

/// Lets the Settings window be resized (macOS keeps it fixed otherwise),
/// so it can be made small enough for any screen. SwiftUI sets the
/// window's style again as the window appears and changes size, so the
/// view puts `.resizable` back each time it is laid out.
struct ResizableWindow: NSViewRepresentable {
    final class Marker: NSView {
        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            apply()
        }

        override func layout() {
            super.layout()
            apply()
        }

        func apply() {
            guard let window = window else { return }
            if !window.styleMask.contains(.resizable) { window.styleMask.insert(.resizable) }
            let min = NSSize(width: 600, height: 360)
            if window.minSize != min { window.minSize = min }
            if window.maxSize.width < 10_000 { window.maxSize = NSSize(width: 10_000, height: 10_000) }
        }
    }

    func makeNSView(context: Context) -> NSView { Marker() }

    func updateNSView(_ nsView: NSView, context: Context) {
        DispatchQueue.main.async { (nsView as? Marker)?.apply() }
    }
}

extension View {
    /// A page of Settings: grouped and scrolling on macOS 13 and later, and
    /// in a scroll view of its own on macOS 12, whose forms do not scroll.
    @ViewBuilder func settingsPage() -> some View {
        if #available(macOS 13.0, *) {
            self.formStyle(.grouped)
        } else {
            ScrollView {
                self.padding(20)
                    .frame(maxWidth: .infinity, alignment: .topLeading)
            }
        }
    }
}
