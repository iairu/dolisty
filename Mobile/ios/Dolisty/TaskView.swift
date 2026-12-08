import SwiftUI

/// Everything about one task, edited in place.
struct TaskView: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss
    let taskId: String
    @State private var title = ""
    @State private var notes = ""
    @State private var tags = ""
    @State private var typedDate = ""
    @State private var subtaskText = ""
    @State private var loaded = false
    @State private var placeOpen = false
    @State private var newProject: String?

    var body: some View {
        let _ = model.rev
        if let task = model.core.task(id: taskId) {
            form(task)
                .onAppear {
                    if !loaded {
                        title = task.title
                        notes = task.notes
                        tags = task.tags.joined(separator: ", ")
                        loaded = true
                    }
                }
        } else {
            ContentUnavailableView(L("toast_deleted"), systemImage: "trash")
        }
    }

    private func edit(_ change: () -> Void) {
        change()
        model.changed()
    }

    @ViewBuilder private func form(_ task: TaskDetail) -> some View {
        Form {
            Section {
                HStack {
                    Button { toggle(model, taskId) } label: {
                        Image(systemName: task.checked ? "checkmark.circle.fill" : "circle")
                            .font(.title2)
                            .foregroundStyle(Color.priority(task.priority))
                    }
                    .buttonStyle(.plain)
                    TextField(L("task"), text: $title, axis: .vertical)
                        .font(.headline)
                        .onChange(of: title) { _, now in
                            if !now.trimmingCharacters(in: .whitespaces).isEmpty {
                                _ = model.core.setTitle(id: taskId, title: now)
                            }
                        }
                }
                TextField(L("notes_hint"), text: $notes, axis: .vertical)
                    .lineLimit(2...10)
                    .onChange(of: notes) { _, now in _ = model.core.setNotes(id: taskId, notes: now) }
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
                TextField(L("date_hint"), text: $typedDate)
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

            Section(L("repeat")) {
                Picker(task.repeat ?? L("repeat_none"), selection: Binding(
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
                        if p == "+" { newProject = "" } else { edit { _ = model.core.setProject(id: taskId, projectId: p.isEmpty ? nil : p) } }
                    }
                )) {
                    Text(L("list_inbox")).tag("")
                    ForEach(projects, id: \.id) { Text($0.name).tag($0.id) }
                    Text(L("new_project")).tag("+")
                }
                TextField(L("tags_hint"), text: $tags)
                    .submitLabel(.done)
                    .onSubmit {
                        let list = tags.split(whereSeparator: { $0 == "," || $0 == " " }).map(String.init)
                        edit { _ = model.core.setTags(id: taskId, tags: list) }
                    }
            }

            Section(L("reminders")) {
                if task.dueDate == nil {
                    Text(L("reminders_need_date")).font(.footnote).foregroundStyle(.secondary)
                } else {
                    ForEach(task.reminders, id: \.minutes) { r in
                        HStack {
                            Text(r.label)
                            Spacer()
                            Button { edit { _ = model.core.removeReminder(id: taskId, minutes: r.minutes) } } label: {
                                Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary)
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
                        Text(L("reminders_default_time")).font(.footnote).foregroundStyle(.secondary)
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

            if !task.subtasks.isEmpty {
                Section(L("subtasks")) {
                    ForEach(task.subtasks, id: \.id) { TaskRowView(row: $0) }
                }
            }
        }
        .navigationTitle(L("task"))
        .navigationBarTitleDisplayMode(.inline)
        .onDisappear { model.changed() }
        .toolbar {
            ToolbarItemGroup(placement: .topBarTrailing) {
                Button {
                    if let copy = model.core.duplicate(id: taskId) {
                        model.changed()
                        model.open(task: copy)
                    }
                } label: { Image(systemName: "plus.square.on.square") }
                .accessibilityLabel(L("duplicate"))
                Button(role: .destructive) {
                    _ = model.core.delete(id: taskId)
                    model.toast(L("toast_deleted"))
                    model.changed()
                    dismiss()
                } label: { Image(systemName: "trash") }
                .accessibilityLabel(L("delete"))
            }
        }
        .safeAreaInset(edge: .bottom) {
            QuickAddBar(listId: "inbox", parentId: taskId, text: $subtaskText)
        }
        .sheet(isPresented: $placeOpen) {
            PlaceView(task: task)
        }
        .alert(L("new_project"), isPresented: Binding(get: { newProject != nil }, set: { if !$0 { newProject = nil } })) {
            TextField(L("project"), text: Binding(get: { newProject ?? "" }, set: { newProject = $0 }))
            Button(L("ok")) {
                if let name = newProject, let id = model.core.addProject(name: name) {
                    edit { _ = model.core.setProject(id: taskId, projectId: id) }
                }
                newProject = nil
            }
            Button(L("cancel"), role: .cancel) { newProject = nil }
        }
    }

    private func repeatKey(_ described: String?) -> String {
        guard let described else { return "" }
        let preset = ["daily", "weekdays", "weekly", "monthly", "yearly"]
        let lower = described.lowercased()
        return preset.first { lower.hasPrefix($0) } ?? "custom"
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

private let dayFormat: DateFormatter = {
    let f = DateFormatter()
    f.calendar = Calendar(identifier: .gregorian)
    f.locale = Locale(identifier: "en_US_POSIX")
    f.dateFormat = "yyyy-MM-dd"
    return f
}()

private func dayDate(_ s: String?) -> Date? { s.flatMap { dayFormat.date(from: $0) } }
private func dayString(_ d: Date) -> String { dayFormat.string(from: d) }

private func timeDate(_ s: String?) -> Date {
    let parts = (s ?? "09:00").split(separator: ":").compactMap { Int($0) }
    return Calendar.current.date(bySettingHour: parts.first ?? 9, minute: parts.count > 1 ? parts[1] : 0, second: 0, of: Date()) ?? Date()
}

private func timeString(_ d: Date) -> String {
    let c = Calendar.current.dateComponents([.hour, .minute], from: d)
    return String(format: "%02d:%02d", c.hour ?? 9, c.minute ?? 0)
}
