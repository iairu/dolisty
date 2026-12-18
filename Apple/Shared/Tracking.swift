import SwiftUI
#if os(iOS)
import UIKit
#else
import AppKit
#endif

// Links between tasks, the trash, printing a list and time tracking. The
// rules live in the Rust core; these are the screens for them.

/// Titles to finish a `[[` typed at the end of the notes with.
struct LinkSuggestions: View {
    @EnvironmentObject private var model: AppModel
    let taskId: String
    @Binding var notes: String

    var body: some View {
        let found = model.core.linkSuggestions(text: notes, exceptId: taskId)
        if !found.isEmpty {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    Text(T("Link to")).font(.caption).foregroundColor(.secondary)
                    ForEach(found, id: \.self) { title in
                        Button(title) {
                            if let range = notes.range(of: "[[", options: .backwards) {
                                notes = String(notes[..<range.upperBound]) + title + "]]"
                            }
                        }
                        .buttonStyle(.bordered)
                        .font(.caption)
                    }
                }
            }
        }
    }
}

/// The tasks this one links to with `[[Title]]`, and those linking to it.
struct TaskLinksSection: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail

    var body: some View {
        if !task.links.isEmpty {
            Section(T("Links")) {
                ForEach(Array(task.links.enumerated()), id: \.offset) { _, link in row(link, create: true) }
            }
        }
        if !task.backlinks.isEmpty {
            Section(T("Linked from")) {
                ForEach(Array(task.backlinks.enumerated()), id: \.offset) { _, link in row(link, create: false) }
            }
        }
    }

    @ViewBuilder private func row(_ link: NoteLink, create: Bool) -> some View {
        HStack {
            if let id = link.id {
                Button { model.open(task: id) } label: {
                    Text(link.title)
                        .strikethrough(link.checked)
                        .foregroundColor(.brand)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
            } else {
                Text(link.title).foregroundColor(.secondary)
                Spacer()
                if create {
                    Button(T("Create")) {
                        if let id = model.core.createLinked(fromId: task.id, title: link.title) {
                            model.changed()
                            model.open(task: id)
                        }
                    }
                }
            }
        }
    }
}

/// `12:05` or `1:02:05`.
func clockText(_ seconds: Int64) -> String {
    let h = seconds / 3600, m = seconds / 60 % 60, s = seconds % 60
    return h > 0 ? String(format: "%d:%02d:%02d", h, m, s) : String(format: "%d:%02d", m, s)
}

/// "1h 5m" for a count of minutes.
func minutesText(_ minutes: Int) -> String {
    if minutes >= 60 { return minutes % 60 == 0 ? "\(minutes / 60)h" : "\(minutes / 60)h \(minutes % 60)m" }
    return "\(minutes)m"
}

/// Time spent next to the estimate, a start/stop timer and logging by hand.
struct TimeSpentRows: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail
    @State private var typed = ""

    var body: some View {
        RowWithIcon(task.timerStarted == nil ? "stopwatch" : "stopwatch.fill", tint: task.timerStarted == nil ? nil : .brand) {
            HStack {
                Text(task.spentLabel ?? T("None yet"))
                    .foregroundColor(task.overEstimate ? .brand : (task.spentLabel == nil ? .secondary : .primary))
                if let started = task.timerStarted {
                    SwiftUI.TimelineView(.periodic(from: .now, by: 1)) { context in
                        Text(clockText(max(0, Int64(context.date.timeIntervalSince1970) - started)))
                            .monospacedDigit()
                            .foregroundColor(.brand)
                    }
                }
                Spacer()
                if task.timerStarted != nil {
                    Button(T("Stop timer")) {
                        if let added = model.core.stopTimer(id: task.id) {
                            model.toast(T("Logged {time}", ["time": minutesText(Int(added))]))
                        }
                        model.changed()
                    }
                    .buttonStyle(.bordered)
                } else if !task.checked {
                    Button(T("Start timer")) {
                        if model.core.startTimer(id: task.id) { model.changed() }
                    }
                    .buttonStyle(.bordered)
                }
            }
        }
        RowWithIcon("plus.circle") {
            HStack {
                TextField(T("Log time: 15m, 1h 30m"), text: $typed, prompt: Text(T("Log time: 15m, 1h 30m")))
                    .labelsHidden()
                    .submitLabel(.done)
                    .onSubmit {
                        let clean = typed.trimmingCharacters(in: CharacterSet(charactersIn: "+ "))
                        if let minutes = model.core.parseDuration(text: clean), model.core.logTime(id: task.id, minutes: minutes) {
                            typed = ""
                            model.changed()
                        } else {
                            model.toast(T("\"{text}\" is not a length. Try 45m or 1h 30m.", ["text": clean]))
                        }
                    }
                if task.loggedMinutes > 0 {
                    Button(T("Clear logged time")) {
                        if model.core.clearLoggedTime(id: task.id) { model.changed() }
                    }
                    .font(.caption)
                }
            }
        }
    }
}

/// Deleted tasks, kept for 30 days.
struct TrashView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let _ = model.rev
        let items = model.core.trash()
        List {
            Section {
                Text(T("Deleted tasks stay here for {days} days, then go for good.", ["days": "30"]))
                    .foregroundColor(.secondary)
                if !items.isEmpty {
                    Button(T("Empty trash"), role: .destructive) {
                        model.confirm = Confirm(title: T("Empty the trash?"), message: T("The tasks in it will be gone for good."), button: T("Empty trash")) {
                            _ = model.core.emptyTrash()
                            model.changed()
                        }
                    }
                }
            }
            Section {
                if items.isEmpty {
                    Text(T("The trash is empty.")).foregroundColor(.secondary)
                }
                ForEach(items, id: \.id) { item in
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(item.title).lineLimit(2)
                            Text(meta(item)).font(.caption).foregroundColor(.secondary)
                        }
                        Spacer()
                        Button(T("Restore")) {
                            if model.core.restore(id: item.id) > 0 {
                                model.toast(T("Restored from the trash"))
                                model.changed()
                            }
                        }
                        .buttonStyle(.bordered)
                    }
                    .swipeActions {
                        Button(role: .destructive) {
                            if model.core.deleteForever(id: item.id) { model.changed() }
                        } label: { Label(T("Delete for good"), systemImage: "trash") }
                    }
                    .contextMenu {
                        Button(role: .destructive) {
                            if model.core.deleteForever(id: item.id) { model.changed() }
                        } label: { Label(T("Delete for good"), systemImage: "trash") }
                    }
                }
            }
        }
        .navigationTitle(T("Trash"))
    }

    private func meta(_ item: TrashItem) -> String {
        var parts = [item.deletedLabel]
        if item.subtasks > 0 { parts.append(TN("{n} subtask", "{n} subtasks", Int(item.subtasks))) }
        parts.append(TN("{n} day left", "{n} days left", Int(item.daysLeft)))
        return parts.joined(separator: " · ")
    }
}

/// Print a list with the system's print dialog, which can also save a PDF.
func printList(model: AppModel, listId: String, showCompleted: Bool) {
    let title = model.listName(listId)
    let html = model.core.printHtml(listId: listId, showCompleted: showCompleted, title: title)
    #if os(iOS)
    let info = UIPrintInfo(dictionary: nil)
    info.outputType = .general
    info.jobName = "Dolisty - " + title
    let controller = UIPrintInteractionController.shared
    controller.printInfo = info
    controller.printFormatter = UIMarkupTextPrintFormatter(markupText: html)
    controller.present(animated: true)
    #else
    // The Mac opens the page in the browser, which prints it or saves a PDF.
    let url = FileManager.default.temporaryDirectory.appendingPathComponent("dolisty-print.html")
    do {
        try (html.replacingOccurrences(of: "</head>", with: "<script>addEventListener('load',function(){print()})</script></head>")).write(to: url, atomically: true, encoding: .utf8)
        NSWorkspace.shared.open(url)
    } catch {
        model.toast(T("Could not open the browser to print."))
    }
    #endif
}
