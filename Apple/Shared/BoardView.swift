import SwiftUI
import UniformTypeIdentifiers

/// What a dragged task carries: its id, as plain text.
let taskDragType = UTType.plainText

/// Read a dragged task's id, then run `then` on the main thread.
func loadDraggedTask(_ providers: [NSItemProvider], then: @escaping (String) -> Void) -> Bool {
    guard let provider = providers.first(where: { $0.canLoadObject(ofClass: NSString.self) }) else { return false }
    _ = provider.loadObject(ofClass: NSString.self) { object, _ in
        guard let id = object as? String, !id.isEmpty else { return }
        DispatchQueue.main.async { then(id) }
    }
    return true
}

/// A task dropped on a heading or a column: it takes what the column
/// stands for (a day, project, section or priority) and, dropped on a
/// card, goes just before it.
func dropTasks(_ providers: [NSItemProvider], on target: String, before: String?) -> Bool {
    loadDraggedTask(providers) { id in
        let model = AppModel.shared
        var moved = false
        if !target.isEmpty { moved = model.core.dropOn(id: id, target: target) }
        if let before = before, before != id, model.core.reorder(id: id, beforeId: before) { moved = true }
        if moved { model.changed() }
    }
}

/// A task dropped on a list's heading: to the heading's date, priority or
/// section, and a subtask out of its parent as a task of its own.
func dropOut(_ providers: [NSItemProvider], on target: String) -> Bool {
    loadDraggedTask(providers) { id in
        let model = AppModel.shared
        var moved = false
        if !target.isEmpty { moved = model.core.dropOn(id: id, target: target) }
        if model.core.task(id: id)?.parentId != nil, model.core.setParent(id: id, parentId: nil) { moved = true }
        if moved { model.changed() }
    }
}

/// Columns side by side, one per section (or date, priority, project);
/// cards are dragged between them and added at the bottom of each.
struct BoardView: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    let columns: [Column]
    @Binding var organize: Organize?
    #if os(iOS)
    @State private var opened: String?
    #endif

    var body: some View {
        // The columns fill the height under the controls, from the top. In
        // a sideways scroll view alone they were centred, so on an iPhone
        // they started halfway down the screen with an empty gap above.
        GeometryReader { geo in
            ScrollView(.horizontal) {
                HStack(alignment: .top, spacing: 12) {
                    ForEach(columns, id: \.key) { column in
                        BoardColumn(listId: listId, column: column, organize: $organize, open: open)
                    }
                    if listId.hasPrefix("project:") {
                        Button {
                            organize = .newSection(project: String(listId.dropFirst("project:".count)))
                        } label: {
                            Label(T("Add section"), systemImage: "plus")
                                .frame(width: 200, height: 44)
                        }
                        .buttonStyle(.bordered)
                    }
                }
                .padding(12)
                .frame(minWidth: geo.size.width, minHeight: geo.size.height, maxHeight: geo.size.height, alignment: .topLeading)
            }
        }
        #if os(iOS)
        .background(
            NavigationLink(
                destination: Group { if let id = opened { TaskView(taskId: id) } },
                isActive: Binding(get: { opened != nil }, set: { if !$0 { opened = nil } })
            ) { EmptyView() }
            .hidden()
        )
        #endif
    }

    private func open(_ id: String) {
        #if os(iOS)
        opened = id
        #else
        model.selectedTask = id
        #endif
    }
}

private struct BoardColumn: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    let column: Column
    @Binding var organize: Organize?
    let open: (String) -> Void
    @State private var adding = false
    @State private var text = ""
    @State private var targeted = false
    @FocusState private var focused: Bool

    private var width: CGFloat {
        #if os(iOS)
        return 280
        #else
        return 264
        #endif
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            header
            ScrollView(.vertical) {
                LazyVStack(spacing: 8) {
                    ForEach(column.tasks, id: \.id) { row in
                        TaskCard(row: row, open: open)
                            .onDrop(of: [taskDragType], isTargeted: nil) { providers in
                                dropTasks(providers, on: column.target, before: row.id)
                            }
                    }
                    if adding {
                        TextField(L("quick_add_hint"), text: $text)
                            .textFieldStyle(.roundedBorder)
                            .focused($focused)
                            .onSubmit(add)
                            .onAppear { focused = true }
                    }
                }
                .padding(.bottom, 8)
            }
        }
        .padding(10)
        .frame(width: width)
        .frame(maxHeight: .infinity, alignment: .top)
        .background(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(targeted ? Color.brand.opacity(0.10) : Color.secondary.opacity(0.08))
        )
        .onDrop(of: [taskDragType], isTargeted: $targeted) { providers in
            dropTasks(providers, on: column.target, before: nil)
        }
    }

    private var header: some View {
        HStack(spacing: 6) {
            Text(column.title.isEmpty ? T("None") : column.title)
                .font(.headline)
                .foregroundColor(column.overdue ? .brand : .primary)
                .lineLimit(1)
            Text("\(column.tasks.count)")
                .font(.callout.monospacedDigit())
                .foregroundColor(.secondary)
            Spacer()
            if column.target.hasPrefix("section:"), column.target.count > "section:".count {
                let section = String(column.target.dropFirst("section:".count))
                Menu {
                    Button { organize = .renameSection(section) } label: { Label(T("Rename section"), systemImage: "pencil") }
                    Button(role: .destructive) { model.deleteSection(section) } label: { Label(T("Delete section"), systemImage: "trash") }
                } label: {
                    Image(systemName: "ellipsis")
                }
                .menuStyle(.borderlessButton)
                .fixedSize()
            }
            if listId != "logbook" {
                Button {
                    adding.toggle()
                } label: {
                    Image(systemName: adding ? "xmark" : "plus")
                }
                .buttonStyle(.borderless)
                .accessibilityLabel(T("Add task"))
            }
        }
    }

    private func add() {
        let trimmed = text.trimmingCharacters(in: .whitespaces)
        guard !trimmed.isEmpty else {
            adding = false
            return
        }
        if let id = model.core.add(text: trimmed, listId: listId, parentId: nil), !column.target.isEmpty {
            _ = model.core.dropOn(id: id, target: column.target)
        }
        text = ""
        model.changed()
        focused = true
    }
}

/// A task on a board.
struct TaskCard: View {
    @EnvironmentObject private var model: AppModel
    let row: TaskRow
    let open: (String) -> Void

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            TaskCheckbox(row: row)
            VStack(alignment: .leading, spacing: 4) {
                Text(row.title)
                    .strikethrough(row.checked)
                    .foregroundColor(row.checked ? .secondary : .primary)
                    .fixedSize(horizontal: false, vertical: true)
                TaskMeta(row: row)
            }
            Spacer(minLength: 0)
        }
        .padding(10)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(model.selectedTask == row.id ? Color.brand.opacity(0.14) : cardFill)
        )
        .overlay(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(Color.secondary.opacity(0.18))
        )
        .contentShape(Rectangle())
        .onTapGesture { open(row.id) }
        .onDrag { NSItemProvider(object: row.id as NSString) }
        .contextMenu { TaskMenu(row: row) }
    }

    private var cardFill: Color {
        #if os(iOS)
        return Color(UIColor.secondarySystemGroupedBackground)
        #else
        return Color(NSColor.controlBackgroundColor)
        #endif
    }
}
