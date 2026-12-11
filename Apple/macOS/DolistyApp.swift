import AppKit
import SwiftUI

@main
struct DolistyMacApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @Environment(\.scenePhase) private var phase
    @StateObject private var model = AppModel.shared

    var body: some Scene {
        WindowGroup {
            MainView()
                .environmentObject(model)
                .themed(model)
                .frame(minWidth: 820, minHeight: 520)
        }
        .commands {
            CommandGroup(replacing: .newItem) {
                Button(L("new_task")) { model.newTask() }
                .keyboardShortcut("n", modifiers: .command)
            }
            CommandGroup(replacing: .undoRedo) {
                // In a text field, its own undo; elsewhere, the last change to the tasks.
                Button(T("Undo")) {
                    if let text = NSApp.keyWindow?.firstResponder as? NSTextView, text.undoManager?.canUndo == true {
                        text.undoManager?.undo()
                    } else {
                        model.undo()
                    }
                }
                .keyboardShortcut("z", modifiers: .command)
                Button(T("Redo")) {
                    if let text = NSApp.keyWindow?.firstResponder as? NSTextView, text.undoManager?.canRedo == true {
                        text.undoManager?.redo()
                    } else {
                        model.redo()
                    }
                }
                .keyboardShortcut("z", modifiers: [.command, .shift])
            }
            CommandGroup(after: .toolbar) {
                ForEach(Array(["list", "board", "calendar", "matrix", "timeline"].enumerated()), id: \.offset) { i, mode in
                    Button([T("List"), T("Board"), T("Calendar"), T("Matrix"), T("Timeline")][i]) {
                        NotificationCenter.default.post(name: .dolistyViewMode, object: mode)
                    }
                    .keyboardShortcut(KeyEquivalent(Character(String(i + 1))), modifiers: [.command, .option])
                }
                Divider()
            }
            CommandGroup(replacing: .help) {
                Button(T("Keyboard shortcuts")) { model.shortcutsOpen = true }
                    .keyboardShortcut("/", modifiers: .command)
                Divider()
                Button(T("Get help on GitHub")) { NSWorkspace.shared.open(Support.getHelp) }
                Button(T("Submit feedback…")) {
                    let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
                    NSWorkspace.shared.open(Support.feedback(version: version))
                }
            }
            CommandMenu(L("lists")) {
                ForEach(Array(["inbox", "today", "upcoming", "someday", "logbook"].enumerated()), id: \.offset) { i, id in
                    Button(model.listName(id)) { model.selectedList = id }
                        .keyboardShortcut(KeyEquivalent(Character(String(i + 1))), modifiers: .command)
                }
                Divider()
                Button(L("sync_now")) {
                    model.core.syncNow()
                    model.core.cloudSyncNow()
                }
                .keyboardShortcut("r", modifiers: .command)
            }
        }

        Settings {
            SettingsView()
                .environmentObject(model)
                .themed(model)
                // Resizable, down to a size that fits small screens; each
                // page of Settings scrolls inside it.
                .frame(minWidth: 600, idealWidth: 780, maxWidth: .infinity,
                       minHeight: 360, idealHeight: 620, maxHeight: .infinity)
        }
    }
}

extension AppModel {
    /// File → New Task (⌘N): the cursor in quick add. A page or the
    /// Logbook has none, so the Inbox opens first.
    func newTask() {
        let id = selectedList ?? ""
        if id.isEmpty || id == "logbook" || id.hasPrefix("page:") {
            selectedList = "inbox"
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                NotificationCenter.default.post(name: .dolistyNewTask, object: nil)
            }
        } else {
            NotificationCenter.default.post(name: .dolistyNewTask, object: nil)
        }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NotificationDelegate.shared.start()
        MacExtras.shared.start()
        ThinScrollers.shared.start()
        // Sync runs while Dolisty is open on a Mac, in front or not.
        AppModel.shared.setActive(true)
        FlowCheck.runIfAsked()
        if Demo.settings {
            DispatchQueue.main.asyncAfter(deadline: .now() + 2) { MacExtras.openSettings() }
        }
    }

    func applicationWillTerminate(_ notification: Notification) {
        AppModel.shared.setActive(false)
    }

    /// With "Keep Dolisty running" on, it stays in the menu bar for quick
    /// add, reminders and sync when its window closes.
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        !(AppModel.shared.data.prefs.closeToTray ?? false)
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if !flag { MacExtras.shared.openMain() }
        return true
    }
}

/// The lists and a list's tasks. An open task shows in an "Edit details"
/// popup over them, as on the desktop and the other platforms.
struct MainView: View {
    @EnvironmentObject private var model: AppModel
    /// The window's size, so the popup fits inside it.
    @State private var size = CGSize(width: 1100, height: 720)

    var body: some View {
        Group {
            if #available(macOS 13.0, *) {
                NavigationSplitView {
                    ListsView().navigationSplitViewColumnWidth(min: 190, ideal: 220)
                } detail: {
                    tasks
                }
            } else {
                NavigationView {
                    ListsView().frame(minWidth: 190)
                    tasks
                }
            }
        }
        .background(GeometryReader { g in
            Color.clear
                .onAppear { size = g.size }
                .onChange(of: g.size) { size = $0 }
        })
        .toasts(model)
        .sparkles(model)
        .confirmations(model)
        .sheet(isPresented: Binding(get: { model.selectedTask != nil }, set: { if !$0 { model.selectedTask = nil } })) {
            TaskPopup(window: size).environmentObject(model).themed(model)
        }
        .sheet(isPresented: Binding(get: { model.shortcutsOpen }, set: { model.shortcutsOpen = $0 })) {
            ShortcutsSheet().environmentObject(model)
        }
        .sheet(isPresented: Binding(get: { model.planning }, set: { model.planning = $0 })) {
            PlanDaySheet().environmentObject(model).themed(model)
        }
        .onChange(of: model.selectedList) { _ in model.selectedTask = nil }
    }

    @ViewBuilder private var tasks: some View {
        if let id = model.selectedList {
            ListDestination(id: id).id(id)
                .frame(minWidth: 320, maxWidth: .infinity, maxHeight: .infinity)
        } else {
            EmptyState(text: L("lists"), systemImage: "sidebar.left")
        }
    }
}

/// "Edit details": the open task in a popup sized to the window, its
/// fields scrolling inside it (also on macOS 12).
private struct TaskPopup: View {
    @EnvironmentObject private var model: AppModel
    let window: CGSize

    var body: some View {
        Group {
            if let id = model.selectedTask {
                TaskView(taskId: id).id(id)
            } else {
                // Closing: nothing to show while the popup slides away.
                Color.clear
            }
        }
        .frame(
            width: min(760, max(480, window.width - 80)),
            height: min(720, max(360, window.height - 60))
        )
    }
}
