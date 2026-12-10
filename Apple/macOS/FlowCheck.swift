import AppKit
import SwiftUI

/// A walk through the Mac app's everyday flows for CI, in the built app:
/// `-DolistyFlowCheck <folder> -DolistyDataDir <empty folder> -DolistyDemo`.
/// It presses the menu shortcuts, types into quick add, the task's title,
/// notes and subtasks, completes, undoes and deletes, makes and deletes a
/// project, switches views and themes, opens every page of Settings and
/// shrinks the window, checking each step. Screenshots of each step go to
/// `<folder>`, the results to `<folder>/flow-check.txt` (one line a step,
/// "ok" or "FAILED …"), then it quits.
enum FlowCheck {
    private static var out = URL(fileURLWithPath: "/tmp")
    private static var lines: [String] = []
    private static var steps: [(String, Double, () -> String?)] = []
    private static var main: NSWindow?
    private static var taskId = ""
    private static var projectId = ""

    private static var model: AppModel { AppModel.shared }

    static func runIfAsked() {
        let args = ProcessInfo.processInfo.arguments
        guard let i = args.firstIndex(of: "-DolistyFlowCheck"), i + 1 < args.count else { return }
        out = URL(fileURLWithPath: args[i + 1], isDirectory: true)
        try? FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
        // Whatever happens, the results are written and the app quits.
        DispatchQueue.main.asyncAfter(deadline: .now() + 240) {
            lines.append("timeout: FAILED the check did not finish")
            finish()
        }
        plan()
        DispatchQueue.main.asyncAfter(deadline: .now() + 4) { next() }
    }

    // MARK: The steps

    private static func step(_ name: String, wait: Double = 1.2, _ check: @escaping () -> String?) {
        steps.append((name, wait, check))
    }

    private static func plan() {
        step("main-window") {
            main = NSApp.windows.first { $0.isVisible && $0.canBecomeMain && !($0 is NSPanel) }
            guard let w = main else { return "no main window" }
            w.setFrame(NSRect(x: 40, y: 40, width: 1180, height: 760), display: true)
            w.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            return model.selectedList == "today" ? nil : "starts on \(model.selectedList ?? "nothing")"
        }
        step("shot-today") { shot("01-today") }

        // The Lists menu: ⌘1 Inbox … ⌘5 Logbook.
        step("cmd-1-inbox") { press("1") ?? expect(model.selectedList == "inbox", "list is \(model.selectedList ?? "-")") }
        step("cmd-5-logbook") { press("5") ?? expect(model.selectedList == "logbook", "list is \(model.selectedList ?? "-")") }
        // ⌘N from the Logbook (no quick add there) goes to the Inbox's.
        step("cmd-n-from-logbook", wait: 1.5) { press("n") }
        step("cmd-n-focuses-quick-add") {
            expect(model.selectedList == "inbox", "list is \(model.selectedList ?? "-")")
                ?? expect(focusedPlaceholder() == L("quick_add_hint"), "focus is on \(focusedPlaceholder() ?? "nothing")")
        }
        step("type-and-return-adds", wait: 1.5) {
            guard let editor = fieldEditor() else { return "no text field has the cursor" }
            editor.insertText("Buy milk tomorrow p1", replacementRange: NSRange(location: NSNotFound, length: 0))
            editor.insertNewline(nil)
            return nil
        }
        step("task-added") {
            guard let row = find("Buy milk") else { return "no task \"Buy milk\" after Return" }
            taskId = row.id
            return expect(row.priority == 1, "priority \(row.priority), not 1")
                ?? expect(row.dueLabel != nil, "no date read from \"tomorrow\"")
        }
        step("shot-quick-add") { shot("02-added") }

        // The task pane: open, rename in place, notes, a subtask.
        step("open-task", wait: 2) {
            model.selectedTask = taskId
            return nil
        }
        step("task-popup-shown") {
            expect(main?.attachedSheet != nil, "no Edit details popup")
                ?? expect(field(value: "Buy milk") != nil, "the popup has no title field with the task's title")
        }
        step("shot-task-popup") { shot("03-task-popup") }
        step("rename-title", wait: 1.5) {
            guard let title = field(value: "Buy milk") else { return "no title field" }
            title.window?.makeFirstResponder(title)
            guard let editor = fieldEditor() else { return "the title field takes no cursor" }
            editor.selectAll(nil)
            editor.insertText("Buy oat milk", replacementRange: NSRange(location: NSNotFound, length: 0))
            return nil
        }
        step("title-saved-and-listed") {
            expect(model.core.task(id: taskId)?.title == "Buy oat milk", "title is \(model.core.task(id: taskId)?.title ?? "-")")
                ?? expect(find("Buy oat milk") != nil, "the list does not show the new title")
        }
        step("type-notes", wait: 1) {
            guard let notes = textViews().first(where: { $0.string.isEmpty }) else { return "no empty notes editor" }
            notes.window?.makeFirstResponder(notes)
            notes.insertText("O", replacementRange: NSRange(location: NSNotFound, length: 0))
            return nil
        }
        step("notes-stay-in-editor", wait: 1) {
            // The first letter must not swap the editor for the formatted notes.
            guard let notes = NSApp.keyWindow?.firstResponder as? NSTextView, notes.string == "O" else {
                return "the notes editor lost the cursor after the first letter"
            }
            notes.insertText("at or almond", replacementRange: NSRange(location: NSNotFound, length: 0))
            return nil
        }
        step("notes-saved") {
            expect(model.core.task(id: taskId)?.notes == "Oat or almond", "notes are \(model.core.task(id: taskId)?.notes ?? "-")")
        }
        step("add-subtask", wait: 1.5) {
            ui?.makeFirstResponder(nil)
            guard let sub = reveal(placeholder: L("add_subtask_hint")) else { return "no subtask field" }
            sub.window?.makeFirstResponder(sub)
            guard let editor = fieldEditor() else { return "the subtask field takes no cursor" }
            editor.insertText("Check the date", replacementRange: NSRange(location: NSNotFound, length: 0))
            editor.insertNewline(nil)
            return nil
        }
        step("subtask-added") {
            let subs = model.core.task(id: taskId)?.subtasks ?? []
            return expect(subs.map { $0.title } == ["Check the date"], "subtasks are \(subs.map { $0.title })")
        }
        step("shot-task-edited") { shot("04-task-edited") }

        // Complete, then ⌘Z brings it back.
        step("complete", wait: 1) {
            ui?.makeFirstResponder(nil)
            model.toggle(taskId)
            return expect(model.core.task(id: taskId)?.checked == true, "not completed")
        }
        step("cmd-z-undoes") {
            press("z") ?? expect(model.core.task(id: taskId)?.checked == false, "still completed after ⌘Z")
        }

        // Escape closes the popup; deleting asks first.
        step("escape-closes-task", wait: 1.5) {
            guard let popup = main?.attachedSheet else { return "no popup" }
            popup.makeFirstResponder(nil)
            return key(53, "\u{1b}", in: popup)
        }
        step("task-closed") {
            expect(model.selectedTask == nil, "the task is still open")
                ?? expect(main?.attachedSheet == nil, "the popup is still up")
        }
        step("delete-asks", wait: 1.5) {
            model.delete(taskId)
            return nil
        }
        step("delete-confirm-shown") { expect(model.confirm != nil, "deleting asked nothing") }
        step("shot-delete-confirm") { shot("05-delete-confirm") }
        step("delete-confirmed", wait: 1.5) {
            guard let confirm = model.confirm else { return "no question" }
            model.confirm = nil
            confirm.action()
            return nil
        }
        step("task-deleted") {
            expect(model.core.task(id: taskId) == nil, "the task is still there")
                ?? expect(model.selectedTask == nil, "the deleted task is still open")
        }

        // Projects: make one, file a task in it by dropping it on the
        // sidebar, show it as a board, delete it.
        step("new-project", wait: 1.5) {
            guard let id = model.core.addProject(name: "Flow check") else { return "no project made" }
            projectId = id
            model.changed()
            model.selectedList = "project:" + id
            return nil
        }
        step("drop-on-project") {
            guard let id = model.core.add(text: "Filed by dropping", listId: "inbox", parentId: nil) else { return "no task" }
            guard ListsView.drop(id, on: "project:" + projectId) else { return "the drop did nothing" }
            return expect(model.core.task(id: id)?.projectId == projectId, "the task is not in the project")
        }
        step("drop-on-today") {
            guard let id = model.core.add(text: "Moved by a drop", listId: "inbox", parentId: nil) else { return "no task" }
            guard ListsView.drop(id, on: "today") else { return "the drop did nothing" }
            return expect(find("Moved by a drop", in: "today") != nil, "the task is not in Today")
        }
        step("opt-cmd-2-board", wait: 2) {
            press("2", [.command, .option])
        }
        step("shot-project-board") { shot("06-project-board") }
        step("opt-cmd-1-list", wait: 1.5) { press("1", [.command, .option]) }
        step("delete-project", wait: 1.5) {
            model.deleteProject(projectId)
            guard let confirm = model.confirm else { return "deleting a project asked nothing" }
            model.confirm = nil
            confirm.action()
            return nil
        }
        step("project-deleted") {
            expect(model.data.project(projectId) == nil, "the project is still there")
                ?? expect(model.selectedList == "inbox", "the sidebar still shows \(model.selectedList ?? "-")")
        }

        // Themes: a dark one, a light one, then back to the system's look.
        step("theme-nord", wait: 2) {
            model.selectedList = "today"
            model.patchSettings(["theme": "nord"])
            return nil
        }
        step("nord-is-dark") { expect(isDark(), "the window is not dark with Nord") }
        step("shot-theme-nord") { shot("07-theme-nord") }
        step("theme-sakura", wait: 2) {
            model.patchSettings(["theme": "sakura"])
            return nil
        }
        step("sakura-is-light") { expect(!isDark(), "the window is not light with Sakura") }
        step("shot-theme-sakura") { shot("08-theme-sakura") }
        step("theme-system", wait: 2) {
            model.patchSettings(["theme": "system"])
            return nil
        }
        step("system-follows-the-mac") {
            expect(NSApp.appearance == nil, "the app keeps a look of its own after Match the system")
        }

        // The smallest window, with a task open.
        step("small-window", wait: 2) {
            if let id = find("Finish the quarterly report", in: "today")?.id { model.selectedTask = id }
            main?.setFrame(NSRect(x: 40, y: 40, width: 820, height: 520), display: true)
            return nil
        }
        step("small-window-fits") {
            guard let w = main else { return "no window" }
            return expect(w.frame.width <= 900, "the window does not get down to its smallest size (\(Int(w.frame.width)) wide)")
        }
        step("small-window-popup-fits") {
            guard let w = main, let popup = w.attachedSheet else { return "no popup" }
            return expect(popup.frame.height <= w.frame.height, "the popup is taller (\(Int(popup.frame.height))) than the window (\(Int(w.frame.height)))")
        }
        step("shot-small-window") { shot("09-small-window") }

        // Help → Keyboard shortcuts (⌘/).
        step("cmd-slash-shortcuts", wait: 1.5) {
            model.selectedTask = nil
            main?.setFrame(NSRect(x: 40, y: 40, width: 1180, height: 760), display: true)
            return press("/")
        }
        step("shortcuts-shown") { expect(model.shortcutsOpen, "no shortcuts sheet") }
        step("shot-shortcuts") { shot("10-shortcuts") }
        step("close-shortcuts", wait: 1) {
            model.shortcutsOpen = false
            return nil
        }

        // Every page of Settings.
        for (n, pane) in SettingsPane.shown.enumerated() {
            step("settings-\(pane.rawValue)", wait: 2) {
                UserDefaults.standard.set(pane.rawValue, forKey: "settings.pane")
                // ⌘, the first time, as a person would open it.
                return settingsWindow() == nil ? press(",") : nil
            }
            step("shot-settings-\(pane.rawValue)") {
                guard let w = settingsWindow() else { return "no Settings window" }
                return shot(String(format: "%02d-settings-%@", 11 + n, pane.rawValue), window: w)
            }
        }
        step("settings-small", wait: 1.5) {
            guard let w = settingsWindow() else { return "no Settings window" }
            w.setFrame(NSRect(x: w.frame.minX, y: w.frame.minY, width: 600, height: 360), display: true)
            return expect(w.styleMask.contains(.resizable), "Settings cannot be resized")
        }
        step("shot-settings-small") {
            guard let w = settingsWindow() else { return "no Settings window" }
            return shot("20-settings-small", window: w)
        }
    }

    private static func next() {
        guard !steps.isEmpty else { return finish() }
        let (name, wait, check) = steps.removeFirst()
        let problem = check()
        lines.append(name + ": " + (problem.map { "FAILED " + $0 } ?? "ok"))
        DispatchQueue.main.asyncAfter(deadline: .now() + wait) { next() }
    }

    private static func finish() {
        try? (lines.joined(separator: "\n") + "\ndone\n").write(to: out.appendingPathComponent("flow-check.txt"), atomically: true, encoding: .utf8)
        exit(0)
    }

    // MARK: Helpers

    private static func expect(_ ok: Bool, _ problem: @autoclosure () -> String) -> String? {
        ok ? nil : problem()
    }

    /// A menu shortcut, as if pressed.
    private static func press(_ key: String, _ mods: NSEvent.ModifierFlags = .command) -> String? {
        guard let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: mods, timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: main?.windowNumber ?? 0, context: nil, characters: key,
            charactersIgnoringModifiers: key, isARepeat: false, keyCode: 0
        ) else { return "no key event" }
        return NSApp.mainMenu?.performKeyEquivalent(with: event) == true ? nil : "no menu item for the shortcut"
    }

    /// The window being worked in: the popup when one is up.
    private static var ui: NSWindow? { main?.attachedSheet ?? main }

    /// A key pressed in a window, the way the system delivers it.
    private static func key(_ code: UInt16, _ chars: String, in window: NSWindow? = nil) -> String? {
        guard let w = window ?? main, let event = NSEvent.keyEvent(
            with: .keyDown, location: .zero, modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime,
            windowNumber: w.windowNumber, context: nil, characters: chars,
            charactersIgnoringModifiers: chars, isARepeat: false, keyCode: code
        ) else { return "no key event" }
        w.makeKeyAndOrderFront(nil)
        NSApp.sendEvent(event)
        return nil
    }

    private static func find(_ title: String, in list: String = "search:") -> TaskRow? {
        let id = list == "search:" ? "search:" + title : list
        return model.core.columns(listId: id, group: "none", sort: "default", showCompleted: true, withEmpty: false)
            .flatMap { $0.tasks }
            .first { $0.title == title }
    }

    private static func fieldEditor() -> NSTextView? {
        guard let editor = NSApp.keyWindow?.firstResponder as? NSTextView, editor.isFieldEditor else { return nil }
        return editor
    }

    /// The placeholder of the text field being typed in.
    private static func focusedPlaceholder() -> String? {
        guard let field = fieldEditor()?.delegate as? NSTextField else { return nil }
        return field.placeholderString ?? field.placeholderAttributedString?.string
    }

    private static func views<V: NSView>(_ type: V.Type, in view: NSView?) -> [V] {
        guard let view = view else { return [] }
        var found: [V] = []
        if let hit = view as? V { found.append(hit) }
        for sub in view.subviews { found += views(type, in: sub) }
        return found
    }

    private static func field(value: String) -> NSTextField? {
        views(NSTextField.self, in: ui?.contentView).first { $0.isEditable && $0.stringValue == value }
    }

    private static func field(placeholder: String) -> NSTextField? {
        views(NSTextField.self, in: ui?.contentView).first { field in
            guard field.isEditable else { return false }
            let cell = field.cell as? NSTextFieldCell
            let hints = [
                field.placeholderString, field.placeholderAttributedString?.string,
                cell?.placeholderString, cell?.placeholderAttributedString?.string,
                field.accessibilityPlaceholderValue(), field.accessibilityLabel(),
            ]
            return hints.contains { $0 == placeholder }
        }
    }

    private static func textViews() -> [NSTextView] {
        views(NSTextView.self, in: ui?.contentView).filter { $0.isEditable && !$0.isFieldEditor }
    }

    /// A field of the popup further down than it shows: the popup is
    /// scrolled until the field is drawn.
    private static func reveal(placeholder: String) -> NSTextField? {
        if let hit = field(placeholder: placeholder) { return hit }
        // The popup's form: its tallest scroll view.
        guard let scroll = views(NSScrollView.self, in: ui?.contentView)
            .filter({ $0.frame.height > 200 && $0.documentView != nil })
            .max(by: { $0.frame.height < $1.frame.height }),
            let doc = scroll.documentView else { return nil }
        var y: CGFloat = 0
        while y < doc.bounds.height {
            y += scroll.contentView.bounds.height * 0.6
            doc.scroll(NSPoint(x: 0, y: doc.isFlipped ? y : max(0, doc.bounds.height - y)))
            RunLoop.current.run(mode: .default, before: Date().addingTimeInterval(0.15))
            if let hit = field(placeholder: placeholder) { return hit }
        }
        return nil
    }

    private static func settingsWindow() -> NSWindow? {
        NSApp.windows.first { $0.isVisible && $0 !== main && !($0 is NSPanel) && $0.contentView != nil && $0.frame.width >= 500 }
    }

    private static func isDark() -> Bool {
        main?.effectiveAppearance.bestMatch(from: [.darkAqua, .aqua]) == .darkAqua
    }

    /// A picture of one window, by `screencapture`; with no permission for
    /// that, the window draws itself into a picture instead.
    @discardableResult
    private static func shot(_ name: String, window: NSWindow? = nil) -> String? {
        guard let w = window ?? main else { return "no window" }
        let file = out.appendingPathComponent(name + ".png")
        let capture = Process()
        capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
        if w.attachedSheet != nil, let screen = NSScreen.screens.first {
            // The window with its popup: the part of the screen it covers.
            let f = w.frame
            let rect = "\(Int(f.minX)),\(Int(screen.frame.height - f.maxY)),\(Int(f.width)),\(Int(f.height))"
            capture.arguments = ["-x", "-R", rect, file.path]
        } else {
            capture.arguments = ["-x", "-o", "-l", String(w.windowNumber), file.path]
        }
        try? capture.run()
        capture.waitUntilExit()
        if capture.terminationStatus == 0, FileManager.default.fileExists(atPath: file.path) { return nil }
        guard let view = w.contentView?.superview ?? w.contentView,
              let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds) else { return "no picture" }
        view.cacheDisplay(in: view.bounds, to: rep)
        guard let png = rep.representation(using: .png, properties: [:]) else { return "no picture" }
        try? png.write(to: file)
        return nil
    }
}
