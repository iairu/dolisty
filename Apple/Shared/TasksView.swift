import SwiftUI

/// One list's tasks, under their headings, with quick add at the bottom.
struct TasksView: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    @State private var search = ""
    @State private var quickText = ""

    var body: some View {
        let _ = model.rev
        let showCompleted = model.core.preferences().showCompleted
        let id = search.isEmpty ? listId : "search:" + search
        let sections = model.core.tasks(listId: id, showCompleted: showCompleted)
        Group {
            if sections.isEmpty {
                EmptyState(
                    text: search.isEmpty ? L("empty_list") : L("empty_search"),
                    systemImage: search.isEmpty ? "checkmark.circle" : "magnifyingglass"
                )
            } else {
                list(sections)
            }
        }
        .navigationTitle(model.listName(listId))
        .searchable(text: $search, prompt: L("search_hint"))
        .safeAreaInset(edge: .bottom) {
            if listId != "logbook" {
                QuickAddBar(listId: listId, parentId: nil, text: $quickText)
            }
        }
        .refreshable {
            model.core.syncNow()
            model.core.cloudSyncNow()
        }
    }

    @ViewBuilder private func list(_ sections: [TaskSection]) -> some View {
        #if os(macOS)
        List(selection: $model.selectedTask) {
            rows(sections)
        }
        .listStyle(.inset)
        #else
        List {
            rows(sections)
        }
        .listStyle(.plain)
        #endif
    }

    @ViewBuilder private func rows(_ sections: [TaskSection]) -> some View {
        ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
            Section {
                ForEach(section.tasks, id: \.id) { row in
                    TaskRowView(row: row).tag(row.id)
                }
            } header: {
                if !section.title.isEmpty {
                    Text(section.title).foregroundColor(section.overdue ? .brand : .primary)
                }
            }
        }
    }
}

/// A task in a list: the round checkbox in its priority's colour, the
/// title, and a line of what it has (date, repeat, subtasks, project).
struct TaskRowView: View {
    @EnvironmentObject private var model: AppModel
    let row: TaskRow
    /// In the task screen's subtasks, a tap opens the subtask.
    var opensOnTap = false

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            checkbox
            #if os(iOS)
            NavigationLink(destination: TaskView(taskId: row.id)) { label }
            #else
            label
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(Rectangle())
                .onTapGesture { if opensOnTap { model.selectedTask = row.id } }
            #endif
        }
        .padding(.leading, CGFloat(row.depth) * 22)
        .padding(.vertical, 2)
        .swipeActions(edge: .leading) {
            Button { model.toggle(row.id) } label: { Label(L("done"), systemImage: "checkmark") }.tint(.green)
        }
        .swipeActions(edge: .trailing) {
            Button(role: .destructive) { model.delete(row.id) } label: { Label(L("delete"), systemImage: "trash") }
        }
        .contextMenu {
            Button { model.toggle(row.id) } label: { Label(L("done"), systemImage: "checkmark") }
            Button {
                if let copy = model.core.duplicate(id: row.id) {
                    model.changed()
                    model.open(task: copy)
                }
            } label: { Label(L("duplicate"), systemImage: "plus.square.on.square") }
            Divider()
            Button(role: .destructive) { model.delete(row.id) } label: { Label(L("delete"), systemImage: "trash") }
        }
    }

    @ViewBuilder private var checkbox: some View {
        if row.isNote {
            Color.clear.frame(width: 22, height: 22)
        } else {
            let color = Color.priority(row.priority)
            Button { model.toggle(row.id) } label: {
                ZStack {
                    Circle()
                        .fill(row.checked ? color : color.opacity(row.priority < 4 ? 0.12 : 0))
                    Circle()
                        .strokeBorder(color, lineWidth: 2)
                    if row.checked {
                        Image(systemName: "checkmark")
                            .font(.system(size: 11, weight: .bold))
                            .foregroundColor(.white)
                    }
                }
                .frame(width: 22, height: 22)
                .contentShape(Circle())
            }
            .buttonStyle(.plain)
            .accessibilityLabel(L("done"))
        }
    }

    private var label: some View {
        VStack(alignment: .leading, spacing: 3) {
            Text(row.title)
                .fontWeight(row.isNote ? .semibold : .regular)
                .strikethrough(row.checked)
                .foregroundColor(row.checked ? .secondary : .primary)
            meta
        }
    }

    @ViewBuilder private var meta: some View {
        let has = row.dueLabel != nil || !row.projectName.isEmpty || !row.tags.isEmpty || row.recurring
            || row.hasLocation || row.hasNotes || row.subtasksTotal > 0 || row.deadlineLabel != nil
        if has {
            HStack(spacing: 8) {
                if let due = row.dueLabel {
                    Label(due, systemImage: row.hasReminder ? "alarm" : "calendar")
                        .foregroundColor(row.overdue ? .brand : .brand.opacity(0.85))
                }
                if row.recurring { Image(systemName: "repeat") }
                if let deadline = row.deadlineLabel { Label(deadline, systemImage: "flag") }
                if row.subtasksTotal > 0 { Text("\(row.subtasksDone)/\(row.subtasksTotal)") }
                if row.hasLocation { Image(systemName: "location") }
                if row.hasNotes { Image(systemName: "note.text") }
                ForEach(row.tags.prefix(3), id: \.self) { Text("@" + $0).foregroundColor(.blue) }
                if !row.projectName.isEmpty {
                    Spacer(minLength: 4)
                    Text(row.projectName)
                    Circle().fill(Color(hex: row.projectColor)).frame(width: 7, height: 7)
                }
            }
            .font(.caption)
            .foregroundColor(.secondary)
            .lineLimit(1)
            .labelStyle(.titleAndIcon)
        }
    }
}
