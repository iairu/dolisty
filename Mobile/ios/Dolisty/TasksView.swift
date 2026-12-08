import SwiftUI

/// One list's tasks, under their headings, with quick add at the bottom.
struct TasksView: View {
    @Environment(AppModel.self) private var model
    let listId: String
    @State private var search = ""
    @State private var quickText = ""

    var body: some View {
        let _ = model.rev
        let showCompleted = model.core.preferences().showCompleted
        let id = search.isEmpty ? listId : "search:" + search
        let sections = model.core.tasks(listId: id, showCompleted: showCompleted)
        let title = model.core.lists().first { $0.id == listId }.map(listName) ?? L("list_today")
        Group {
            if sections.isEmpty {
                ContentUnavailableView(
                    search.isEmpty ? L("empty_list") : L("empty_search"),
                    systemImage: search.isEmpty ? "checkmark.circle" : "magnifyingglass"
                )
            } else {
                List {
                    ForEach(Array(sections.enumerated()), id: \.offset) { _, section in
                        Section {
                            ForEach(section.tasks, id: \.id) { row in
                                TaskRowView(row: row)
                            }
                        } header: {
                            if !section.title.isEmpty {
                                Text(section.title).foregroundStyle(section.overdue ? Color.red : Color.primary)
                            }
                        }
                    }
                }
                .listStyle(.plain)
            }
        }
        .navigationTitle(title)
        .searchable(text: $search, prompt: L("search_hint"))
        .safeAreaInset(edge: .bottom) {
            if listId != "logbook" {
                QuickAddBar(listId: listId, parentId: nil, text: $quickText)
            }
        }
    }
}

struct TaskRowView: View {
    @Environment(AppModel.self) private var model
    let row: TaskRow

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            if row.isNote {
                Color.clear.frame(width: 22, height: 22)
            } else {
                Button { toggle(model, row.id) } label: {
                    ZStack {
                        Circle()
                            .strokeBorder(Color.priority(row.priority), lineWidth: 2)
                            .background(Circle().fill(row.checked ? Color.priority(row.priority) : Color.priority(row.priority).opacity(row.priority < 4 ? 0.12 : 0)))
                        if row.checked {
                            Image(systemName: "checkmark").font(.system(size: 11, weight: .bold)).foregroundStyle(.white)
                        }
                    }
                    .frame(width: 22, height: 22)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(L("done"))
            }
            NavigationLink(value: Route.task(row.id)) {
                VStack(alignment: .leading, spacing: 3) {
                    Text(row.title)
                        .fontWeight(row.isNote ? .semibold : .regular)
                        .strikethrough(row.checked)
                        .foregroundStyle(row.checked ? .secondary : .primary)
                    meta
                }
            }
        }
        .padding(.leading, CGFloat(row.depth) * 22)
        .swipeActions(edge: .leading) {
            Button { toggle(model, row.id) } label: { Label(L("done"), systemImage: "checkmark") }.tint(.green)
        }
        .swipeActions(edge: .trailing) {
            Button(role: .destructive) {
                _ = model.core.delete(id: row.id)
                model.toast(L("toast_deleted"))
                model.changed()
            } label: { Label(L("delete"), systemImage: "trash") }
        }
    }

    @ViewBuilder private var meta: some View {
        let has = row.dueLabel != nil || !row.projectName.isEmpty || !row.tags.isEmpty || row.recurring
            || row.hasLocation || row.hasNotes || row.subtasksTotal > 0 || row.deadlineLabel != nil
        if has {
            HStack(spacing: 8) {
                if let due = row.dueLabel {
                    Label(due, systemImage: row.hasReminder ? "alarm" : "calendar")
                        .foregroundStyle(row.overdue ? Color.red : Color.brand)
                }
                if row.recurring { Image(systemName: "repeat") }
                if let deadline = row.deadlineLabel { Label(deadline, systemImage: "flag") }
                if row.subtasksTotal > 0 { Text("\(row.subtasksDone)/\(row.subtasksTotal)") }
                if row.hasLocation { Image(systemName: "location") }
                if row.hasNotes { Image(systemName: "note.text") }
                ForEach(row.tags.prefix(3), id: \.self) { Text("@" + $0).foregroundStyle(.blue) }
                if !row.projectName.isEmpty {
                    Spacer(minLength: 4)
                    Text(row.projectName)
                    Circle().fill(Color(hex: row.projectColor)).frame(width: 7, height: 7)
                }
            }
            .font(.caption)
            .foregroundStyle(.secondary)
            .lineLimit(1)
            .labelStyle(.titleAndIcon)
        }
    }
}

@MainActor
func toggle(_ model: AppModel, _ id: String) {
    let got = model.core.toggle(id: id)
    if got.completed {
        model.toast(got.nextDue.map { L("toast_repeat", $0) } ?? L("toast_done"))
    }
    model.changed()
}
