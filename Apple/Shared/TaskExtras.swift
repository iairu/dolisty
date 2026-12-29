import QuickLook
import SwiftUI
import UniformTypeIdentifiers
#if os(iOS)
import PhotosUI
import UIKit
#else
import AppKit
#endif

/// A row of the task's fields: a symbol in a fixed column, then the
/// control. The symbol takes `tint` when the field is set.
struct RowWithIcon<Content: View>: View {
    let icon: String
    let tint: Color?
    let content: Content

    init(_ icon: String, tint: Color? = nil, @ViewBuilder content: () -> Content) {
        self.icon = icon
        self.tint = tint
        self.content = content()
    }

    var body: some View {
        HStack(spacing: 10) {
            Group {
                if icon.isEmpty {
                    Color.clear
                } else {
                    Image(systemName: icon).foregroundColor(tint ?? .secondary)
                }
            }
            .frame(width: 22)
            .accessibilityHidden(true)
            content.frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

/// A small grey ⓧ that clears a field.
struct ClearButton: View {
    let label: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: "xmark.circle.fill").foregroundColor(.secondary)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(label)
        .help(label)
    }
}

extension View {
    /// A date or time that opens a calendar or wheel when tapped, so that
    /// several fit in one row.
    func compactPicker() -> some View {
        datePickerStyle(.compact)
    }
}

/// Quick reminders: minutes before the due time.
let reminderChoices: [ReminderItem] = [
    ReminderItem(minutes: 0, label: "+0"),
    ReminderItem(minutes: 10, label: "+10m"),
    ReminderItem(minutes: 30, label: "+30m"),
    ReminderItem(minutes: 60, label: "+1h"),
    ReminderItem(minutes: 1440, label: "+1d"),
]

/// The task's reminders in one row: each a chip that removes it when
/// tapped, and a + menu with the quick choices.
struct RemindersRow: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail

    var body: some View {
        let free = reminderChoices.filter { m in !task.reminders.contains(where: { $0.minutes == m.minutes }) }
        RowWithIcon(task.reminders.isEmpty ? "bell" : "bell.fill", tint: task.reminders.isEmpty ? nil : .brand) {
            if task.dueDate == nil {
                Text(L("reminders_need_date")).font(.footnote).foregroundColor(.secondary)
            } else {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 6) {
                        if task.reminders.isEmpty {
                            Text(L("reminders")).foregroundColor(.secondary)
                            Spacer(minLength: 0)
                        } else {
                            ScrollView(.horizontal, showsIndicators: false) {
                                HStack(spacing: 6) {
                                    ForEach(task.reminders, id: \.minutes) { r in
                                        Button { remove(r.minutes) } label: {
                                            HStack(spacing: 3) {
                                                Text(r.label)
                                                Image(systemName: "xmark").font(.caption2.weight(.semibold))
                                            }
                                            .font(.subheadline)
                                        }
                                        .buttonStyle(.bordered)
                                        .accessibilityLabel(L("remove") + " " + r.label)
                                    }
                                }
                            }
                        }
                        if !free.isEmpty {
                            Menu {
                                ForEach(free, id: \.minutes) { choice in
                                    Button(choice.label) { add(choice.minutes) }
                                }
                            } label: {
                                Image(systemName: "plus.circle.fill").font(.title3).foregroundColor(.brand)
                            }
                            .menuStyle(.borderlessButton)
                            .fixedSize()
                            .accessibilityLabel(L("reminders"))
                            .help(L("reminders"))
                        }
                    }
                    if task.dueTime == nil && !task.reminders.isEmpty {
                        Text(L("reminders_default_time")).font(.footnote).foregroundColor(.secondary)
                    }
                }
            }
        }
    }

    private func add(_ minutes: Int32) {
        if model.core.addReminderMinutes(id: task.id, minutes: minutes) { model.changed() }
    }

    private func remove(_ minutes: Int32) {
        if model.core.removeReminder(id: task.id, minutes: minutes) { model.changed() }
    }
}

/// Deadline and duration: the day it must be done by, and how long it
/// takes, a row each.
struct DeadlineRows: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail
    @State private var durationText = ""

    var body: some View {
        RowWithIcon("calendar.badge.exclamationmark", tint: task.deadline == nil ? nil : .brand) {
            HStack {
                Text(T("Deadline")).foregroundColor(task.deadline == nil ? .secondary : .primary)
                Spacer()
                if task.deadline != nil {
                    DatePicker(
                        T("Deadline"),
                        selection: Binding(
                            get: { dayDate(task.deadline) ?? Date() },
                            set: { day in if model.core.setDeadline(id: task.id, date: dayString(day)) { model.changed() } }
                        ),
                        displayedComponents: .date
                    )
                    .labelsHidden()
                    .compactPicker()
                    ClearButton(label: L("clear")) {
                        if model.core.setDeadline(id: task.id, date: nil) { model.changed() }
                    }
                } else {
                    Button(T("Add")) {
                        if model.core.setDeadline(id: task.id, date: task.dueDate ?? dayString(Date())) { model.changed() }
                    }
                    .buttonStyle(.borderless)
                }
            }
        }
        RowWithIcon("hourglass", tint: task.durationLabel == nil ? nil : .brand) {
            HStack {
                Text(T("Duration")).foregroundColor(task.durationLabel == nil ? .secondary : .primary)
                Spacer()
                TextField(task.durationLabel ?? "30m, 1h 30m", text: $durationText, prompt: Text(task.durationLabel ?? "30m, 1h 30m"))
                    .labelsHidden()
                    .plainInput()
                    .multilineTextAlignment(.trailing)
                    .submitLabel(.done)
                    .onSubmit(setDuration)
                if task.durationLabel != nil {
                    ClearButton(label: L("clear")) {
                        if model.core.setDuration(id: task.id, minutes: nil) { model.changed() }
                    }
                }
            }
        }
    }

    private func setDuration() {
        let typed = durationText.trimmingCharacters(in: .whitespaces)
        guard !typed.isEmpty else { return }
        if let minutes = model.core.parseDuration(text: typed), model.core.setDuration(id: task.id, minutes: minutes) {
            durationText = ""
            model.changed()
        } else {
            model.toast(L("not_understood"))
        }
    }
}

/// A repeat in words, for what the presets do not cover: "every 2 weeks
/// on mon, fri until 1.3.".
struct CustomRepeatField: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail
    @State private var typed = ""

    var body: some View {
        TextField(task.repeat ?? T("Every {n} weeks", ["n": "2"]), text: $typed, prompt: Text(task.repeat ?? T("Every {n} weeks", ["n": "2"])))
            .labelsHidden()
            .submitLabel(.done)
            .onSubmit {
                let text = typed.trimmingCharacters(in: .whitespaces)
                guard !text.isEmpty else { return }
                if model.core.setRepeat(id: task.id, text: text) {
                    typed = ""
                    model.changed()
                } else {
                    model.toast(T("\"{text}\" is not a repeat rule. Try \"every 3 days\".", ["text": text]))
                }
            }
    }
}

/// Notes in Markdown: written in an editor, read with headings, lists,
/// bold and code shown.
struct MarkdownText: View {
    let text: String

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            ForEach(Array(text.components(separatedBy: "\n").enumerated()), id: \.offset) { _, line in
                lineView(line)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .textSelection(.enabled)
    }

    @ViewBuilder private func lineView(_ line: String) -> some View {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        if trimmed.hasPrefix("### ") {
            inline(String(trimmed.dropFirst(4))).font(.subheadline.weight(.semibold))
        } else if trimmed.hasPrefix("## ") {
            inline(String(trimmed.dropFirst(3))).font(.headline)
        } else if trimmed.hasPrefix("# ") {
            inline(String(trimmed.dropFirst(2))).font(.title3.weight(.semibold))
        } else if trimmed.hasPrefix("- [ ] ") || trimmed.hasPrefix("- [x] ") {
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                Image(systemName: trimmed.hasPrefix("- [x] ") ? "checkmark.square" : "square")
                inline(String(trimmed.dropFirst(6)))
            }
        } else if trimmed.hasPrefix("- ") || trimmed.hasPrefix("* ") {
            HStack(alignment: .firstTextBaseline, spacing: 6) {
                Text("•")
                inline(String(trimmed.dropFirst(2)))
            }
            .padding(.leading, CGFloat(line.prefix { $0 == " " || $0 == "\t" }.count) * 6)
        } else if trimmed.isEmpty {
            Spacer().frame(height: 4)
        } else {
            inline(line)
        }
    }

    private func inline(_ s: String) -> Text {
        let options = AttributedString.MarkdownParsingOptions(interpretedSyntax: .inlineOnlyPreservingWhitespace)
        if var attributed = try? AttributedString(markdown: s, options: options) {
            MarkdownText.linkAddresses(in: &attributed)
            return Text(attributed)
        }
        return Text(s)
    }

    /// Endings that make a bare `name.ending` an address, as on the desktop
    /// (Native/src/core/weblinks.rs); file names such as `main.rs` stay text.
    private static let webEndings: Set<String> = [
        "com", "org", "net", "app", "io", "dev", "ai", "co", "me", "info", "edu", "gov", "eu", "uk",
        "de", "sk", "cz", "fr", "nl", "at", "ch", "ca", "us", "tv", "fm", "gg", "xyz", "page",
        "site", "cloud", "tech", "blog", "news",
    ]

    /// Web addresses written without Markdown (`ollama.com`, `https://…`)
    /// become links too, which open in the browser when tapped.
    static func linkAddresses(in attributed: inout AttributedString) {
        let plain = String(attributed.characters)
        guard let detector = try? NSDataDetector(types: NSTextCheckingResult.CheckingType.link.rawValue) else { return }
        let whole = NSRange(plain.startIndex..., in: plain)
        for match in detector.matches(in: plain, options: [], range: whole) {
            guard let url = match.url,
                  let scheme = url.scheme?.lowercased(), scheme == "http" || scheme == "https",
                  let written = Range<String.Index>(match.range, in: plain),
                  let range = Range<AttributedString.Index>(match.range, in: attributed)
            else { continue }
            let text = plain[written].lowercased()
            let host = url.host?.lowercased() ?? ""
            let ending = host.split(separator: ".").last.map(String.init) ?? ""
            let addressed = text.hasPrefix("http://") || text.hasPrefix("https://") || text.hasPrefix("www.")
            guard addressed || webEndings.contains(ending),
                  !host.contains("example."), !host.hasSuffix(".local"),
                  attributed[range].link == nil
            else { continue }
            attributed[range].link = url
        }
    }
}

/// Comments under a task, newest last.
struct CommentsSection: View {
    @EnvironmentObject private var model: AppModel
    let taskId: String
    @State private var typed = ""

    var body: some View {
        let comments = model.data.task(taskId)?.comments ?? []
        Section(T("Comments")) {
            ForEach(comments) { c in
                VStack(alignment: .leading, spacing: 3) {
                    MarkdownText(text: c.text ?? "")
                    Text([c.author ?? "", shortDate(c.createdAt)].filter { !$0.isEmpty }.joined(separator: " · "))
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .contextMenu {
                    Button { Platform.copy(c.text ?? "") } label: { Label(T("Copy"), systemImage: "doc.on.doc") }
                    Button(role: .destructive) { remove(c.id) } label: { Label(T("Delete"), systemImage: "trash") }
                }
                .swipeActions {
                    Button(role: .destructive) { remove(c.id) } label: { Label(T("Delete"), systemImage: "trash") }
                }
            }
            HStack {
                TextField(T("Write a comment"), text: $typed, prompt: Text(T("Write a comment")))
                    .labelsHidden()
                    .submitLabel(.send)
                    .onSubmit(add)
                Button(action: add) {
                    Image(systemName: "arrow.up.circle.fill").foregroundColor(.brand)
                }
                .buttonStyle(.plain)
                .disabled(typed.trimmingCharacters(in: .whitespaces).isEmpty)
                .accessibilityLabel(T("Comment"))
            }
        }
    }

    private func add() {
        if model.core.addComment(id: taskId, text: typed, author: Platform.deviceName) {
            typed = ""
            model.changed()
        }
    }

    private func remove(_ id: String) {
        if model.core.deleteComment(id: taskId, commentId: id) { model.changed() }
    }
}

/// "2026-12-09T10:30:00Z" as the phone shows dates and times.
func shortDate(_ stamp: String?) -> String {
    guard let stamp = stamp else { return "" }
    let parser = ISO8601DateFormatter()
    parser.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    let date = parser.date(from: stamp) ?? ISO8601DateFormatter().date(from: stamp)
    guard let d = date else { return "" }
    let f = DateFormatter()
    f.dateStyle = .medium
    f.timeStyle = .short
    return f.string(from: d)
}

/// Files and photos on a task, kept in Dolisty's attachments folder (the
/// desktop app's on a Mac).
struct AttachmentsSection: View {
    @EnvironmentObject private var model: AppModel
    let taskId: String
    @State private var importing = false
    @State private var preview: URL?
    /// Goes up while a file is on its way, to draw its progress.
    @State private var beat = 0
    private let clock = Timer.publish(every: 1, on: .main, in: .common).autoconnect()
    #if os(iOS)
    @State private var photos = false
    @State private var saving: SavedCopy?
    #endif

    var body: some View {
        let files = model.data.task(taskId)?.attachments ?? []
        Section(T("Files")) {
            ForEach(files, id: \.self) { stored in
                let url = URL(fileURLWithPath: model.core.attachmentPath(stored: stored))
                let _ = beat
                let state = model.core.attachmentState(stored: stored)
                Button { ifHere(stored) { preview = url } } label: {
                    HStack(spacing: 10) {
                        Thumbnail(url: url)
                        VStack(alignment: .leading, spacing: 3) {
                            Text(displayName(stored))
                                .lineLimit(1)
                                .foregroundColor(.primary)
                            if let progress = state.progress {
                                ProgressView(value: Double(progress))
                            }
                            if let label = state.label {
                                Text(label).font(.caption).foregroundColor(.secondary)
                            }
                        }
                        Spacer()
                    }
                }
                .buttonStyle(.plain)
                .contextMenu {
                    Button { ifHere(stored) { preview = url } } label: { Label(T("Preview {name}", ["name": displayName(stored)]), systemImage: "eye") }
                    #if os(macOS)
                    Button { ifHere(stored) { NSWorkspace.shared.open(url) } } label: { Label(T("Open in its app"), systemImage: "arrow.up.forward.app") }
                    #endif
                    Button { ifHere(stored) { save(stored, url) } } label: { Label(T("Save as…"), systemImage: "square.and.arrow.down") }
                    Button(role: .destructive) { detach(stored) } label: { Label(T("Remove"), systemImage: "trash") }
                }
                .swipeActions {
                    Button(role: .destructive) { detach(stored) } label: { Label(T("Remove"), systemImage: "trash") }
                }
            }
            HStack {
                Button { importing = true } label: { Label(T("Attach a file…"), systemImage: "paperclip") }
                #if os(iOS)
                Spacer()
                Button { photos = true } label: { Label(T("Photo"), systemImage: "photo") }
                #endif
            }
            .buttonStyle(.borderless)
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.item], allowsMultipleSelection: true) { result in
            guard case .success(let urls) = result else { return }
            var added = 0
            for url in urls {
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                if model.core.attach(id: taskId, path: url.path) != nil { added += 1 }
            }
            if added > 0 { model.changed() }
        }
        .quickLookPreview($preview)
        .onReceive(clock) { _ in
            if files.contains(where: { model.core.attachmentState(stored: $0).label != nil }) { beat += 1 }
        }
        #if os(iOS)
        .sheet(item: $saving) { copy in SaveFile(copy: copy) }
        .sheet(isPresented: $photos) {
            PhotoPicker { name, data in
                if model.core.attachBytes(id: taskId, name: name, bytes: data) != nil { model.changed() }
            }
        }
        #endif
    }

    /// Do something with a file, or say that it is not here yet.
    private func ifHere(_ stored: String, _ action: () -> Void) {
        if model.core.attachmentState(stored: stored).here {
            action()
        } else {
            model.toast(model.core.fetchAttachment(stored: stored))
            beat += 1
        }
    }

    /// Save a copy, under its own name, where the person picks.
    private func save(_ stored: String, _ url: URL) {
        #if os(macOS)
        let panel = NSSavePanel()
        panel.nameFieldStringValue = displayName(stored)
        guard panel.runModal() == .OK, let target = panel.url else { return }
        do {
            // The panel has asked before replacing a file.
            if FileManager.default.fileExists(atPath: target.path) { try FileManager.default.removeItem(at: target) }
            try FileManager.default.copyItem(at: url, to: target)
        } catch {
            model.toast(error.localizedDescription)
        }
        #else
        do {
            let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            let copy = folder.appendingPathComponent(displayName(stored))
            try FileManager.default.copyItem(at: url, to: copy)
            saving = SavedCopy(url: copy)
        } catch {
            model.toast(error.localizedDescription)
        }
        #endif
    }

    private func detach(_ stored: String) {
        if model.core.detach(id: taskId, stored: stored) { model.changed() }
    }

    /// Stored names start with a short id so that two files can share a name.
    private func displayName(_ stored: String) -> String {
        let name = (stored as NSString).lastPathComponent
        if let dash = name.firstIndex(of: "-"), name.distance(from: name.startIndex, to: dash) <= 12 {
            return String(name[name.index(after: dash)...])
        }
        return name
    }
}

#if os(iOS)
/// A copy with the file's own name, handed to the system's save sheet.
private struct SavedCopy: Identifiable {
    let url: URL
    var id: String { url.path }
}

/// The Files app's "save to" sheet.
private struct SaveFile: UIViewControllerRepresentable {
    let copy: SavedCopy

    func makeUIViewController(context: Context) -> UIDocumentPickerViewController {
        UIDocumentPickerViewController(forExporting: [copy.url], asCopy: false)
    }

    func updateUIViewController(_ controller: UIDocumentPickerViewController, context: Context) {}
}
#endif

/// A small picture of an image file, or its kind's symbol.
private struct Thumbnail: View {
    let url: URL

    var body: some View {
        Group {
            if let image = loadImage() {
                image.resizable().scaledToFill()
            } else {
                Image(systemName: "doc").font(.title3).foregroundColor(.secondary)
            }
        }
        .frame(width: 36, height: 36)
        .clipShape(RoundedRectangle(cornerRadius: 6))
    }

    private func loadImage() -> Image? {
        let ext = url.pathExtension.lowercased()
        guard ["png", "jpg", "jpeg", "gif", "heic", "webp", "tiff", "bmp"].contains(ext) else { return nil }
        #if os(iOS)
        guard let ui = UIImage(contentsOfFile: url.path) else { return nil }
        return Image(uiImage: ui)
        #else
        guard let ns = NSImage(contentsOf: url) else { return nil }
        return Image(nsImage: ns)
        #endif
    }
}

#if os(iOS)
/// The system photo picker (PhotosPicker needs iOS 16).
struct PhotoPicker: UIViewControllerRepresentable {
    let picked: (String, Data) -> Void
    @Environment(\.dismiss) private var dismiss

    func makeUIViewController(context: Context) -> PHPickerViewController {
        var config = PHPickerConfiguration()
        config.filter = .images
        config.selectionLimit = 0
        let picker = PHPickerViewController(configuration: config)
        picker.delegate = context.coordinator
        return picker
    }

    func updateUIViewController(_ controller: PHPickerViewController, context: Context) {}

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    final class Coordinator: NSObject, PHPickerViewControllerDelegate {
        let parent: PhotoPicker
        init(_ parent: PhotoPicker) { self.parent = parent }

        func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
            parent.dismiss()
            for (i, result) in results.enumerated() {
                let provider = result.itemProvider
                let type = provider.registeredTypeIdentifiers.first ?? UTType.jpeg.identifier
                provider.loadDataRepresentation(forTypeIdentifier: type) { data, _ in
                    guard let data = data else { return }
                    let ext = UTType(type)?.preferredFilenameExtension ?? "jpg"
                    let name = "Photo \(i + 1).\(ext)"
                    DispatchQueue.main.async { self.parent.picked(name, data) }
                }
            }
        }
    }
}
#endif

/// Pick the task a task goes under (or none, for the top level).
struct ParentPicker: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let taskId: String
    @State private var search = ""

    var body: some View {
        let data = model.data
        let me = data.task(taskId)
        let below = descendants(of: taskId, in: data)
        let candidates = (data.tasks ?? []).filter { t in
            t.id != taskId && !(t.isChecked ?? false) && !below.contains(t.id)
                && (search.isEmpty || (t.title ?? "").localizedCaseInsensitiveContains(search))
        }
        .sorted { a, b in
            // The same project first.
            let sa = a.projectId == me?.projectId ? 0 : 1
            let sb = b.projectId == me?.projectId ? 0 : 1
            return sa != sb ? sa < sb : (a.title ?? "") < (b.title ?? "")
        }
        SheetContainer {
            List {
                if me?.parentId != nil {
                    Button(T("Make a top-level task")) { setParent(nil) }
                }
                ForEach(candidates.prefix(200)) { t in
                    Button { setParent(t.id) } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(t.title ?? "").foregroundColor(.primary)
                            if let p = data.project(t.projectId) {
                                Text(p.name ?? "").font(.caption).foregroundColor(.secondary)
                            }
                        }
                    }
                }
            }
            .searchable(text: $search)
            .navigationTitle(T("Move to"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
            }
        }
        #if os(macOS)
        .frame(width: 420, height: 480)
        #endif
    }

    private func descendants(of id: String, in data: DData) -> Set<String> {
        var out: Set<String> = []
        var frontier = [id]
        while let next = frontier.popLast() {
            for t in data.tasks ?? [] where t.parentId == next && !out.contains(t.id) {
                out.insert(t.id)
                frontier.append(t.id)
            }
        }
        return out
    }

    private func setParent(_ parent: String?) {
        if model.core.setParent(id: taskId, parentId: parent) {
            model.changed()
        } else {
            model.toast(T("A task cannot go under one of its own subtasks."))
        }
        dismiss()
    }
}

/// The day a task starts: until then the lists leave it out (Upcoming
/// shows it).
struct StartRow: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail

    var body: some View {
        RowWithIcon("hourglass.bottomhalf.filled", tint: task.startDate == nil ? nil : .brand) {
            HStack {
                Text(T("Starts")).foregroundColor(task.startDate == nil ? .secondary : .primary)
                Spacer()
                if task.startDate != nil {
                    DatePicker(
                        T("Starts"),
                        selection: Binding(
                            get: { dayDate(task.startDate) ?? Date() },
                            set: { day in if model.core.setStart(id: task.id, date: dayString(day)) { model.changed() } }
                        ),
                        displayedComponents: .date
                    )
                    .labelsHidden()
                    .compactPicker()
                    ClearButton(label: L("clear")) {
                        if model.core.setStart(id: task.id, date: nil) { model.changed() }
                    }
                } else {
                    Button(T("Add")) {
                        let tomorrow = Calendar.current.date(byAdding: .day, value: 1, to: Date()) ?? Date()
                        if model.core.setStart(id: task.id, date: dayString(tomorrow)) { model.changed() }
                    }
                    .buttonStyle(.borderless)
                    .help(T("Hidden from the lists until then"))
                }
            }
        }
    }
}

/// The tasks this one waits on, a search to add one, and the tasks that
/// wait on it.
struct BlockerRows: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail
    @State private var query = ""

    var body: some View {
        ForEach(task.blockedBy, id: \.id) { b in
            HStack {
                Image(systemName: b.done ? "checkmark.circle" : "lock")
                    .foregroundColor(b.done ? .secondary : .orange)
                Button { model.open(task: b.id) } label: {
                    Text(b.title).strikethrough(b.done).foregroundColor(.primary)
                }
                .buttonStyle(.borderless)
                Spacer()
                ClearButton(label: T("It no longer waits on this task")) {
                    if model.core.removeBlocker(id: task.id, blocker: b.id) { model.changed() }
                }
            }
        }
        RowWithIcon("magnifyingglass") {
            TextField(T("Search a task it waits on"), text: $query, prompt: Text(T("Search a task it waits on")))
                .labelsHidden()
        }
        if !query.trimmingCharacters(in: .whitespaces).isEmpty {
            let found = Array(model.core.blockerCandidates(id: task.id, query: query).prefix(6))
            if found.isEmpty {
                Text(T("No open task matches.")).font(.footnote).foregroundColor(.secondary)
            }
            ForEach(found, id: \.id) { c in
                Button {
                    if model.core.addBlocker(id: task.id, blocker: c.id) { model.changed() }
                    query = ""
                } label: { Label(c.title, systemImage: "plus") }
            }
        }
        if !task.blocking.isEmpty {
            Text(T("Blocks")).font(.footnote).foregroundColor(.secondary)
            ForEach(task.blocking, id: \.id) { b in
                Button { model.open(task: b.id) } label: {
                    Label(b.title, systemImage: "arrow.turn.down.right")
                }
                .buttonStyle(.borderless)
            }
        }
    }
}

/// "Won't do": close the task without doing it, or say it was and reopen it.
struct WontDoRow: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail

    var body: some View {
        if task.title.hasPrefix("!") {
            EmptyView()
        } else if task.cancelled {
            HStack {
                Label(T("Won't do"), systemImage: "nosign").foregroundColor(.secondary)
                Spacer()
                Button(T("Reopen")) { model.toggle(task.id) }.buttonStyle(.borderless)
            }
        } else if !task.checked {
            Button { model.cancel(task.id) } label: { Label(T("Won't do"), systemImage: "nosign") }
                .buttonStyle(.borderless)
        }
    }
}
