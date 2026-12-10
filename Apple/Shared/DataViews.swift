import SwiftUI
import UniformTypeIdentifiers

/// Any text file to save: a backup, CSV, a text list or a calendar.
struct TextFile: FileDocument {
    static var readableContentTypes: [UTType] { [.plainText, .json, .commaSeparatedText] }
    var text: String

    init(text: String) { self.text = text }

    init(configuration: ReadConfiguration) throws {
        text = configuration.file.regularFileContents.flatMap { String(data: $0, encoding: .utf8) } ?? ""
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: Data(text.utf8))
    }
}

private let calendarType = UTType(filenameExtension: "ics") ?? .plainText
private let markdownType = UTType(filenameExtension: "md") ?? .plainText

/// Settings → Data: import from Todoist, TickTick, CSV, .ics, text lists
/// and backups; export a backup, CSV, a text list or a calendar file.
struct DataSection: View {
    @EnvironmentObject private var model: AppModel
    @State private var importing = false
    @State private var exporting = false
    @State private var file = TextFile(text: "")
    @State private var fileType = UTType.json
    @State private var fileName = "dolisty-backup.json"
    @State private var deleteAll: Confirm?

    var body: some View {
        Section {
            Button(T("Import…")) { importing = true }
            Button(T("Export JSON backup…")) { export("json", .json, "dolisty-backup.json") }
            Button(T("Export CSV…")) { export("csv", .commaSeparatedText, "dolisty.csv") }
            Button(T("Export text list…")) { export("outline", .plainText, "dolisty.txt") }
            Button(T("Export dated tasks as .ics…")) { export("ics", calendarType, "dolisty.ics") }
            #if os(macOS)
            Button(T("Open data folder")) { AppModel.openDataFolder() }
            #endif
            Button(T("Delete all data…"), role: .destructive) { askDeleteAll() }
        } header: {
            Text(T("Data"))
        } footer: {
            Text(T("Dolisty and 2DoListy backups, Todoist and TickTick exports, CSV files from Microsoft To Do, Outlook and others, .ics to-do lists, and dashed or indented text lists (.txt, .md)"))
        }
        .alert(item: $deleteAll) { c in
            Alert(
                title: Text(c.title),
                message: c.message.map { Text($0) },
                primaryButton: .destructive(Text(c.button), action: c.action),
                secondaryButton: .cancel(Text(T("Cancel")))
            )
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json, .commaSeparatedText, .plainText, calendarType, markdownType, .text], allowsMultipleSelection: true) { result in
            guard case .success(let urls) = result else { return }
            var said: [String] = []
            for url in urls {
                let scoped = url.startAccessingSecurityScopedResource()
                defer { if scoped { url.stopAccessingSecurityScopedResource() } }
                if let text = try? String(contentsOf: url, encoding: .utf8) {
                    said.append(model.core.importFile(name: url.lastPathComponent, text: text))
                }
            }
            model.changed()
            if !said.isEmpty { model.toast(said.joined(separator: "\n")) }
        }
        .fileExporter(isPresented: $exporting, document: file, contentType: fileType, defaultFilename: fileName) { result in
            if case .success = result { model.toast(L("exported")) }
        }
    }

    /// Everything goes, as on the desktop; the settings stay and sync
    /// stops. Asked here, not in the main window, since on the Mac this
    /// is the Settings window.
    private func askDeleteAll() {
        let data = model.data
        deleteAll = Confirm(
            title: T("Delete all data?"),
            message: T("This removes {tasks} tasks, {projects} projects and all karma. Export a backup first if you might want them back. This cannot be undone.", [
                "tasks": String(data.tasks?.count ?? 0),
                "projects": String(data.projects?.count ?? 0),
            ]),
            button: T("Delete everything")
        ) {
            model.core.clearAll()
            model.selectedTask = nil
            model.changed()
        }
    }

    private func export(_ format: String, _ type: UTType, _ name: String) {
        file = TextFile(text: model.core.exportAs(format: format))
        fileType = type
        fileName = name
        exporting = true
    }
}

/// Templates: saved projects and tasks (with subtasks), used again with
/// their dates moved to the day they are used.
struct TemplatesView: View {
    @EnvironmentObject private var model: AppModel
    @State private var start = Date()

    var body: some View {
        let _ = model.rev
        let templates = model.data.templates ?? []
        List {
            Section {
                DatePicker(T("Start"), selection: $start, displayedComponents: .date)
            } footer: {
                Text(T("Save a task with its subtasks, or a whole project, from its right-click menu. Dates are kept relative to the day you use the template."))
            }
            Section(T("Templates")) {
                if templates.isEmpty {
                    Text(T("No templates yet.")).foregroundColor(.secondary)
                }
                ForEach(templates) { tpl in
                    HStack {
                        Image(systemName: tpl.kind == "project" ? "folder" : "checklist")
                            .foregroundColor(.secondary)
                        Text(tpl.name ?? "")
                        Spacer()
                        Menu(T("Use template")) {
                            if tpl.kind == "project" {
                                Button(T("Use template")) { use(tpl, project: nil) }
                            } else {
                                Button(L("list_inbox")) { use(tpl, project: nil) }
                                ForEach(model.data.projects ?? []) { p in
                                    Button(p.name ?? "") { use(tpl, project: p.id) }
                                }
                            }
                        }
                        .menuStyle(.borderlessButton)
                        .fixedSize()
                    }
                    .contextMenu {
                        Button(role: .destructive) { remove(tpl) } label: { Label(T("Delete template"), systemImage: "trash") }
                    }
                    .swipeActions {
                        Button(role: .destructive) { remove(tpl) } label: { Label(T("Delete"), systemImage: "trash") }
                    }
                }
            }
        }
        .themedBackground()
        .navigationTitle(T("Templates"))
    }

    private func use(_ tpl: DTemplate, project: String?) {
        guard let made = model.core.useTemplate(id: tpl.id, start: dayString(start), projectId: project) else { return }
        model.changed()
        if made.hasPrefix("project:") {
            model.selectedList = made
        } else {
            model.open(task: made)
        }
    }

    private func remove(_ tpl: DTemplate) {
        model.remove("template", tpl.id, label: T("Delete template"))
    }
}
