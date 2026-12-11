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

    /// The task's fields, comments and files.
    private func fields(_ task: TaskDetail) -> some View {
        Form {
            Section {
                HStack {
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

            Section(L("date")) {
                DatePicker(
                    task.dueLabel ?? L("no_date"),
                    selection: Binding(
                        get: { dayDate(task.dueDate) ?? Date() },
                        set: { day in edit { _ = model.core.setDue(id: taskId, date: dayString(day), time: task.dueTime) } }
                    ),
                    displayedComponents: .date
                )
                if task.dueDate != nil {
                    Toggle(L("add_time"), isOn: Binding(
                        get: { task.dueTime != nil },
                        set: { on in edit { _ = model.core.setDue(id: taskId, date: task.dueDate, time: on ? "09:00" : nil) } }
                    ))
                    if task.dueTime != nil {
                        DatePicker(
                            L("add_time"),
                            selection: Binding(
                                get: { timeDate(task.dueTime) },
                                set: { time in edit { _ = model.core.setDue(id: taskId, date: task.dueDate, time: timeString(time)) } }
                            ),
                            displayedComponents: .hourAndMinute
                        )
                    }
                    Button(L("clear"), role: .destructive) { edit { _ = model.core.setDue(id: taskId, date: nil, time: nil) } }
                }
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

            DeadlineSection(task: task)

            Section(L("repeat")) {
                Picker(L("repeat"), selection: Binding(
                    get: { repeatKey(task.repeat) },
                    set: { key in edit { _ = model.core.setRepeat(id: taskId, text: key.isEmpty ? nil : key) } }
                )) {
                    Text(L("repeat_none")).tag("")
                    Text(L("repeat_daily")).tag("daily")
                    Text(L("repeat_weekdays")).tag("weekdays")
                    Text(L("repeat_weekly")).tag("weekly")
                    Text(L("repeat_monthly")).tag("monthly")
                    Text(L("repeat_yearly")).tag("yearly")
                    if repeatKey(task.repeat) == "custom" { Text(task.repeat ?? "").tag("custom") }
                }
                CustomRepeatField(task: task)
            }

            Section(L("priority")) {
                Picker(L("priority"), selection: Binding(
                    get: { Int(task.priority) },
                    set: { p in edit { _ = model.core.setPriority(id: taskId, priority: UInt8(p)) } }
                )) {
                    Text("P1").tag(1)
                    Text("P2").tag(2)
                    Text("P3").tag(3)
                    Text(L("priority_none")).tag(4)
                }
                .pickerStyle(.segmented)
            }

            Section(L("project")) {
                let projects = model.core.projects()
                Picker(L("project"), selection: Binding(
                    get: { task.projectId ?? "" },
                    set: { p in
                        if p == "+" {
                            newProject = ""
                            newProjectOpen = true
                        } else {
                            edit { _ = model.core.setProject(id: taskId, projectId: p.isEmpty ? nil : p) }
                        }
                    }
                )) {
                    Text(L("list_inbox")).tag("")
                    ForEach(projects, id: \.id) { Text($0.name).tag($0.id) }
                    Text(L("new_project")).tag("+")
                }
                SectionPicker(task: task)
                Button { parentOpen = true } label: {
                    Label(parentLabel(task), systemImage: "arrow.turn.down.right")
                }
                TextField(L("tags_hint"), text: $tags, prompt: Text(L("tags_hint")))
                    .labelsHidden()
                    .plainInput()
                    .submitLabel(.done)
                    .onSubmit { saveTags(task) }
                    // Typed tags are kept when the task is left without Return.
                    .onDisappear { saveTags(task) }
            }

            AssigneeSection(task: task)

            Section(L("reminders")) {
                if task.dueDate == nil {
                    Text(L("reminders_need_date")).font(.footnote).foregroundColor(.secondary)
                } else {
                    ForEach(task.reminders, id: \.minutes) { r in
                        HStack {
                            Text(r.label)
                            Spacer()
                            Button { edit { _ = model.core.removeReminder(id: taskId, minutes: r.minutes) } } label: {
                                Image(systemName: "xmark.circle.fill").foregroundColor(.secondary)
                            }
                            .buttonStyle(.plain)
                            .accessibilityLabel(L("remove"))
                        }
                    }
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack {
                            ForEach(reminderChoices.filter { m in !task.reminders.contains(where: { $0.minutes == m.minutes }) }, id: \.minutes) { choice in
                                Button(choice.label) { edit { _ = model.core.addReminderMinutes(id: taskId, minutes: choice.minutes) } }
                                    .buttonStyle(.bordered)
                            }
                        }
                    }
                    if task.dueTime == nil {
                        Text(L("reminders_default_time")).font(.footnote).foregroundColor(.secondary)
                    }
                }
            }

            Section(L("location")) {
                Button { placeOpen = true } label: {
                    Label(task.locationLabel ?? L("add_place"), systemImage: "location")
                }
                if task.location != nil {
                    Button(L("remove"), role: .destructive) { edit { _ = model.core.setLocation(id: taskId, place: nil) } }
                }
            }

            Section {
                Toggle(L("list_someday"), isOn: Binding(
                    get: { task.someday },
                    set: { on in edit { _ = model.core.setSomeday(id: taskId, someday: on) } }
                ))
            } footer: {
                Text(L("someday_explain"))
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

/// Quick reminder buttons: minutes before the due time.
private let reminderChoices: [ReminderItem] = [
    ReminderItem(minutes: 0, label: "+0"),
    ReminderItem(minutes: 10, label: "+10m"),
    ReminderItem(minutes: 30, label: "+30m"),
    ReminderItem(minutes: 60, label: "+1h"),
    ReminderItem(minutes: 1440, label: "+1d"),
]
