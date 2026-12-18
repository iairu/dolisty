import SwiftUI

/// Everything about one task, edited in place.
struct TaskView: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let taskId: String
    @State private var title = ""
    @State private var notes = ""
    @State private var tags = ""
    @State private var typedDate = ""
    @State private var subtaskText = ""
    @State private var loadedId: String?
    @State private var placeOpen = false
    @State private var newProjectOpen = false
    @State private var newProject = ""
    @State private var editingNotes = false
    @State private var parentOpen = false
    @State private var mapOpen = false
    /// Custom picked in Repeat: shows the field for a rule in words.
    @State private var customRepeatOpen = false
    /// Details or the mind map, the two tabs of the desktop's task.
    @State private var tab = Demo.mindMap ? "map" : "details"

    var body: some View {
        let _ = model.rev
        if let task = model.core.task(id: taskId) {
            form(task)
                .onAppear { load(task) }
                .onChange(of: taskId) { _ in
                    if let t = model.core.task(id: taskId) { load(t) }
                }
        } else {
            EmptyState(text: L("toast_deleted"), systemImage: "trash")
        }
    }

    private func load(_ task: TaskDetail) {
        guard loadedId != task.id else { return }
        title = task.title
        notes = task.notes
        tags = task.tags.joined(separator: ", ")
        loadedId = task.id
        customRepeatOpen = false
    }

    private func edit(_ change: () -> Void) {
        change()
        model.changed()
    }

    @ViewBuilder private func form(_ task: TaskDetail) -> some View {
        VStack(spacing: 0) {
            tabs
            if tab == "map" {
                MindMapView(taskId: taskId).id(taskId)
            } else {
                fields(task)
            }
        }
        .themedBackground()
        .navigationTitle(L("task"))
        .inlineTitle()
        #if os(iOS)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                duplicateButton
                deleteButton
            }
        }
        #endif
        #if os(macOS)
        .sheet(isPresented: $mapOpen) {
            SheetContainer {
                MindMapView(taskId: taskId)
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) { Button(T("Done")) { mapOpen = false } }
                    }
            }
            .environmentObject(model)
            .frame(minWidth: 860, minHeight: 600)
        }
        #endif
        .sheet(isPresented: $parentOpen) {
            ParentPicker(taskId: taskId).environmentObject(model)
        }
        .sheet(isPresented: $placeOpen) {
            PlaceView(task: task).environmentObject(model)
        }
        .sheet(isPresented: $newProjectOpen) {
            NewProjectSheet(name: $newProject) { name in
                if let id = model.core.addProject(name: name) {
                    edit { _ = model.core.setProject(id: taskId, projectId: id) }
                }
            }
        }
    }

    /// The task's fields, comments and files: what it is, when, and where
    /// it belongs, each a short stack of one-line rows, then its subtasks,
    /// comments and files.
    private func fields(_ task: TaskDetail) -> some View {
        Form {
            Section {
                HStack(spacing: 10) {
                    Button { model.toggle(taskId) } label: {
                        Image(systemName: task.checked ? "checkmark.circle.fill" : "circle")
                            .font(.title2)
                            .foregroundColor(.priority(task.priority))
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(L("done"))
                    TextField(L("task"), text: $title, prompt: Text(L("task")))
                        .labelsHidden()
                        .font(.headline)
                        .onChange(of: title) { now in
                            if loadedId == taskId, !now.trimmingCharacters(in: .whitespaces).isEmpty, now != task.title {
                                _ = model.core.setTitle(id: taskId, title: now)
                                // The row in the list follows the new title.
                                model.changedSoon()
                            }
                        }
                    priorityMenu(task)
                }
                WontDoRow(task: task)
                if task.archivedProject {
                    Label(T("This project is archived: its tasks stay out of the other lists and do not remind."), systemImage: "archivebox")
                        .font(.footnote)
                        .foregroundColor(.secondary)
                }
                // `task.notes` (what is saved), not the typed text, so the first
                // letter typed into empty notes neither swaps the editor out
                // nor goes unsaved.
                if editingNotes || task.notes.isEmpty {
                    ZStack(alignment: .topLeading) {
                        TextEditor(text: $notes)
                            .frame(minHeight: 70)
                        if notes.isEmpty {
                            Text(T("Add notes. Markdown works: # heading, - list, **bold**, `code`"))
                                .foregroundColor(.secondary)
                                .padding(.top, 8)
                                .padding(.leading, 5)
                                .allowsHitTesting(false)
                        }
                    }
                    LinkSuggestions(taskId: taskId, notes: $notes)
                    if editingNotes {
                        Button(T("Done")) { editingNotes = false }
                    }
                } else {
                    MarkdownText(text: notes)
                        .contentShape(Rectangle())
                        .onTapGesture { editingNotes = true }
                    Button(T("Edit notes")) { editingNotes = true }
                }
            }
            .onChange(of: notes) { now in
                if loadedId == taskId, now != task.notes {
                    // Typing keeps the editor open until Done.
                    editingNotes = true
                    _ = model.core.setNotes(id: taskId, notes: now)
                    model.changedSoon()
                }
            }

            TaskLinksSection(task: task)

            // When: the day and time, typed dates, repeat, reminders,
            // deadline, duration and Someday.
            Section {
                dateRow(task)
                RowWithIcon("text.cursor") {
                    TextField(L("date_hint"), text: $typedDate, prompt: Text(L("date_hint")))
                        .labelsHidden()
                        .submitLabel(.done)
                        .onSubmit {
                            if model.core.setDueText(id: taskId, text: typedDate) {
                                typedDate = ""
                                model.changed()
                            } else {
                                model.toast(L("not_understood"))
                            }
                        }
                }
                repeatRow(task)
                if repeatKey(task.repeat) == "custom" || customRepeatOpen {
                    RowWithIcon("") { CustomRepeatField(task: task) }
                }
                if task.repeat != nil {
                    RowWithIcon("") {
                        Toggle(T("Count from the due date, not from completion"), isOn: Binding(
                            get: { task.repeatFromDue },
                            set: { on in edit { _ = model.core.setRepeatFromDue(id: taskId, fromDue: on) } }
                        ))
                    }
                    if task.dueDate != nil {
                        RowWithIcon("forward.end") {
                            Button(T("Skip this one")) {
                                let next = model.core.skipOccurrence(id: taskId)
                                model.changed()
                                model.toast(next.map { T("Skipped. Next: {date}", ["date": $0]) } ?? T("This repeat has no next date."))
                            }
                        }
                    }
                }
                RemindersRow(task: task)
                DeadlineRows(task: task)
                StartRow(task: task)
                TimeSpentRows(task: task)
                RowWithIcon("moon.zzz", tint: task.someday ? .indigo : nil) {
                    Toggle(L("list_someday"), isOn: Binding(
                        get: { task.someday },
                        set: { on in edit { _ = model.core.setSomeday(id: taskId, someday: on) } }
                    ))
                }
            } footer: {
                Text(L("someday_explain"))
            }

            // What it waits on, and what waits on it.
            Section(T("Blocked by")) {
                BlockerRows(task: task)
            }

            // Where it belongs: project and section, parent task, tags,
            // who it is for and the place.
            Section {
                projectRow(task)
                RowWithIcon("arrow.turn.down.right") {
                    Button { parentOpen = true } label: {
                        HStack {
                            Text(parentLabel(task))
                                .foregroundColor(task.parentId == nil ? .secondary : .primary)
                                .lineLimit(1)
                            Spacer()
                            Image(systemName: "chevron.right").font(.caption).foregroundColor(.secondary)
                        }
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
                RowWithIcon("tag", tint: task.tags.isEmpty ? nil : .brand) {
                    TextField(L("tags_hint"), text: $tags, prompt: Text(L("tags_hint")))
                        .labelsHidden()
                        .plainInput()
                        .submitLabel(.done)
                        .onSubmit { saveTags(task) }
                        // Typed tags are kept when the task is left without Return.
                        .onDisappear { saveTags(task) }
                }
                AssigneeRow(task: task)
                RowWithIcon("location", tint: task.location == nil ? nil : .brand) {
                    HStack {
                        Button { placeOpen = true } label: {
                            Text(task.locationLabel ?? L("add_place"))
                                .foregroundColor(task.location == nil ? .secondary : .primary)
                                .lineLimit(1)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        if task.location != nil {
                            ClearButton(label: L("remove")) { edit { _ = model.core.setLocation(id: taskId, place: nil) } }
                        }
                    }
                }
            }

            Section(L("subtasks")) {
                ForEach(task.subtasks, id: \.id) { TaskRowView(row: $0, opensOnTap: true) }
                    .onMove { from, to in
                        let rows = task.subtasks
                        guard let i = from.first, i < rows.count else { return }
                        let before = to < rows.count && rows[to].depth == rows[i].depth ? rows[to].id : nil
                        if model.core.reorder(id: rows[i].id, beforeId: before) { model.changed() }
                    }
                QuickAddBar(listId: "inbox", parentId: taskId, text: $subtaskText)
                    .listRowInsets(EdgeInsets())
            }

            CommentsSection(taskId: taskId)
            AttachmentsSection(taskId: taskId)
        }
        .groupedForm()
    }

    /// The flag beside the title: P1, P2, P3 or none, in one menu.
    private func priorityMenu(_ task: TaskDetail) -> some View {
        let names: [(UInt8, String)] = [(1, "P1"), (2, "P2"), (3, "P3"), (4, L("priority_none"))]
        return Menu {
            Picker(L("priority"), selection: Binding(
                get: { task.priority },
                set: { p in edit { _ = model.core.setPriority(id: taskId, priority: p) } }
            )) {
                ForEach(names, id: \.0) { item in Text(item.1).tag(item.0) }
            }
            .pickerStyle(.inline)
        } label: {
            HStack(spacing: 3) {
                Image(systemName: task.priority < 4 ? "flag.fill" : "flag")
                if task.priority < 4 { Text("P\(task.priority)").font(.subheadline.weight(.semibold)) }
            }
            .foregroundColor(task.priority < 4 ? .priority(task.priority) : .secondary)
        }
        .menuStyle(.borderlessButton)
        .fixedSize()
        .accessibilityLabel(L("priority"))
        .help(L("priority"))
    }

    /// The day and time in one row: the date and time pickers, with quick
    /// days, the time switch and Clear in the menu on the label.
    private func dateRow(_ task: TaskDetail) -> some View {
        RowWithIcon("calendar", tint: task.dueDate == nil ? nil : .brand) {
            HStack(spacing: 6) {
                Menu {
                    Button(T("Today")) { setDay(task, offset: 0) }
                    Button(T("Tomorrow")) { setDay(task, offset: 1) }
                    Button(T("Next week")) { setDay(task, offset: 7) }
                    if task.dueDate != nil {
                        Divider()
                        Toggle(L("add_time"), isOn: Binding(
                            get: { task.dueTime != nil },
                            set: { on in edit { _ = model.core.setDue(id: taskId, date: task.dueDate, time: on ? "09:00" : nil) } }
                        ))
                        Button(role: .destructive) { edit { _ = model.core.setDue(id: taskId, date: nil, time: nil) } } label: {
                            Label(L("clear"), systemImage: "xmark")
                        }
                    }
                } label: {
                    HStack(spacing: 3) {
                        Text(task.dueLabel ?? L("no_date"))
                            .foregroundColor(task.dueDate == nil ? .secondary : .primary)
                            .lineLimit(1)
                        Image(systemName: "chevron.up.chevron.down").font(.caption2).foregroundColor(.secondary)
                    }
                }
                .menuStyle(.borderlessButton)
                .accessibilityLabel(L("date"))
                Spacer(minLength: 4)
                DatePicker(
                    L("date"),
                    selection: Binding(
                        get: { dayDate(task.dueDate) ?? Date() },
                        set: { day in edit { _ = model.core.setDue(id: taskId, date: dayString(day), time: task.dueTime) } }
                    ),
                    displayedComponents: .date
                )
                .labelsHidden()
                .compactPicker()
                .layoutPriority(1)
                if task.dueTime != nil {
                    DatePicker(
                        L("add_time"),
                        selection: Binding(
                            get: { timeDate(task.dueTime) },
                            set: { time in edit { _ = model.core.setDue(id: taskId, date: task.dueDate, time: timeString(time)) } }
                        ),
                        displayedComponents: .hourAndMinute
                    )
                    .labelsHidden()
                    .compactPicker()
                    .layoutPriority(1)
                }
            }
        }
    }

    private func setDay(_ task: TaskDetail, offset: Int) {
        let day = Calendar.current.date(byAdding: .day, value: offset, to: Date()) ?? Date()
        edit { _ = model.core.setDue(id: taskId, date: dayString(day), time: task.dueTime) }
    }

    /// The presets, or Custom, which opens the field for a rule in words.
    private func repeatRow(_ task: TaskDetail) -> some View {
        RowWithIcon("repeat", tint: task.repeat == nil ? nil : .brand) {
            HStack {
                Text(L("repeat")).foregroundColor(task.repeat == nil ? .secondary : .primary)
                Spacer(minLength: 4)
                repeatPicker(task)
            }
        }
    }

    private func repeatPicker(_ task: TaskDetail) -> some View {
        Picker(L("repeat"), selection: Binding(
            get: { repeatKey(task.repeat) },
            set: { key in
                if key == "custom" {
                    // Only opens the field: the rule is typed there.
                    customRepeatOpen = true
                } else {
                    customRepeatOpen = false
                    edit { _ = model.core.setRepeat(id: taskId, text: key.isEmpty ? nil : key) }
                }
            }
        )) {
            Text(L("repeat_none")).tag("")
            Text(L("repeat_daily")).tag("daily")
            Text(L("repeat_weekdays")).tag("weekdays")
            Text(L("repeat_weekly")).tag("weekly")
            Text(L("repeat_monthly")).tag("monthly")
            Text(L("repeat_yearly")).tag("yearly")
            Text(repeatKey(task.repeat) == "custom" ? (task.repeat ?? T("Custom")) : T("Custom") + "…").tag("custom")
        }
        .labelsHidden()
        .pickerStyle(.menu)
    }

    /// Project and section in one menu, with New project at its end.
    private func projectRow(_ task: TaskDetail) -> some View {
        let projects = model.core.projects()
        let data = model.data
        let sections = data.sections(of: task.projectId)
        let sectionId = data.task(task.id)?.sectionId
        let sectionName = sections.first { $0.id == sectionId }?.name
        return RowWithIcon("folder", tint: task.projectId == nil ? nil : .brand) {
            Menu {
                Picker(L("project"), selection: Binding(
                    get: { task.projectId ?? "" },
                    set: { p in edit { _ = model.core.setProject(id: taskId, projectId: p.isEmpty ? nil : p) } }
                )) {
                    Text(L("list_inbox")).tag("")
                    ForEach(projects, id: \.id) { Text($0.name).tag($0.id) }
                }
                .pickerStyle(.inline)
                if !sections.isEmpty {
                    Divider()
                    Menu {
                        Picker(T("Section"), selection: Binding(
                            get: { sectionId ?? "" },
                            set: { s in
                                if model.core.moveTo(id: taskId, projectId: task.projectId, sectionId: s.isEmpty ? nil : s) { model.changed() }
                            }
                        )) {
                            Text(T("No section")).tag("")
                            ForEach(sections) { Text($0.name ?? "").tag($0.id) }
                        }
                        .pickerStyle(.inline)
                    } label: {
                        Label(T("Section"), systemImage: "rectangle.split.3x1")
                    }
                }
                Divider()
                Button {
                    newProject = ""
                    newProjectOpen = true
                } label: {
                    Label(L("new_project"), systemImage: "plus")
                }
            } label: {
                HStack(spacing: 4) {
                    Text(task.projectId == nil ? L("list_inbox") : task.projectName)
                        .foregroundColor(.primary)
                        .lineLimit(1)
                    if let name = sectionName {
                        Text("· " + name).foregroundColor(.secondary).lineLimit(1)
                    } else if !sections.isEmpty {
                        Text("· " + T("No section")).foregroundColor(.secondary).lineLimit(1)
                    }
                    Spacer(minLength: 4)
                    Image(systemName: "chevron.up.chevron.down").font(.caption2).foregroundColor(.secondary)
                }
                .contentShape(Rectangle())
            }
            .menuStyle(.borderlessButton)
            .accessibilityLabel(L("project"))
        }
    }

    private var duplicateButton: some View {
        Button {
            if let copy = model.core.duplicate(id: taskId) {
                model.changed()
                model.open(task: copy)
            }
        } label: { Image(systemName: "plus.square.on.square") }
        .help(L("duplicate"))
        .accessibilityLabel(L("duplicate"))
    }

    private var deleteButton: some View {
        Button(role: .destructive) {
            #if os(macOS)
            // The question shows in the main window, so the popup closes first.
            let id = taskId
            model.selectedTask = nil
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { model.delete(id) }
            #else
            model.delete(taskId)
            dismiss()
            #endif
        } label: { Image(systemName: "trash") }
        .help(L("delete"))
        .accessibilityLabel(L("delete"))
    }

    /// Details or the mind map; on a Mac, also the popup's buttons and Close.
    private var tabs: some View {
        HStack(spacing: 8) {
            Picker(T("Details"), selection: $tab) {
                Text(T("Details")).tag("details")
                Text(T("Mind map")).tag("map")
            }
            .pickerStyle(.segmented)
            .labelsHidden()
            .fixedSize()
            #if os(macOS)
            if tab == "map" {
                Button { mapOpen = true } label: { Image(systemName: "arrow.up.left.and.arrow.down.right") }
                    .help(T("Mind map"))
                    .accessibilityLabel(T("Mind map"))
            }
            Spacer()
            duplicateButton
            deleteButton
            Button(T("Close")) { model.selectedTask = nil }
                // Escape closes it, as in the desktop app.
                .keyboardShortcut(.cancelAction)
                .help("Esc")
            #endif
        }
        .buttonStyle(.borderless)
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
    }

    private func saveTags(_ task: TaskDetail) {
        guard loadedId == taskId else { return }
        let list = tags.split(whereSeparator: { $0 == "," || $0 == " " }).map(String.init)
        guard list != task.tags, model.core.task(id: taskId) != nil else { return }
        edit { _ = model.core.setTags(id: taskId, tags: list) }
    }

    private func parentLabel(_ task: TaskDetail) -> String {
        if let parent = model.data.task(task.parentId) {
            return "↳ " + (parent.title ?? "")
        }
        return T("Put under another task…")
    }

    private func repeatKey(_ described: String?) -> String {
        guard let described = described else { return "" }
        let preset = ["daily", "weekdays", "weekly", "monthly", "yearly"]
        let lower = described.lowercased()
        return preset.first { lower.hasPrefix($0) } ?? "custom"
    }
}

/// A name for a new project (text fields in alerts need iOS 16).
private struct NewProjectSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Binding var name: String
    let create: (String) -> Void

    var body: some View {
        SheetContainer {
            Form {
                TextField(L("project"), text: $name)
                    .onSubmit(save)
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(L("new_project"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(L("cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(L("ok"), action: save).disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        #if os(macOS)
        .frame(width: 360, height: 140)
        #endif
    }

    private func save() {
        let trimmed = name.trimmingCharacters(in: .whitespaces)
        guard !trimmed.isEmpty else { return }
        create(trimmed)
        dismiss()
    }
}

extension View {
    /// Grouped sections on the Mac too (macOS 13 and newer).
    @ViewBuilder func groupedForm() -> some View {
        #if os(macOS)
        if #available(macOS 13.0, *) {
            self.formStyle(.grouped)
        } else {
            // A form does not scroll on macOS 12: it gets a scroll view of
            // its own, so long ones (a task's fields) can be scrolled.
            ScrollView {
                self.padding()
                    .frame(maxWidth: .infinity, alignment: .topLeading)
            }
        }
        #else
        self
        #endif
    }
}
