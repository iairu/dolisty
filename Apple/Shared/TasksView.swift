import SwiftUI
import UniformTypeIdentifiers

/// One list's tasks, under their headings (or as a board). Above them,
/// as in the desktop app: the view switch, Group by and Sort by, then
/// quick add, or the bulk actions while tasks are picked. The rest of
/// the options (completed tasks, paste, the project) are in the toolbar.
struct TasksView: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    /// One line per task, so more of them fit (Settings → Compact mode).
    @AppStorage(compactListKey) private var compact = false
    @State private var search = ""
    @State private var quickText = ""
    @State private var look: ListLook?
    @State private var organize: Organize?
    /// Tasks picked for one change to all of them.
    @State private var selection = Set<String>()
    #if os(iOS)
    @State private var selecting = false
    #endif

    var body: some View {
        let _ = model.rev
        let current = look ?? ListLook.of(listId, model: model)
        let showCompleted = current.showCompleted
        let id = search.isEmpty ? listId : "search:" + search
        let mode = search.isEmpty && listId != "logbook" ? current.mode : "list"
        let board = mode == "board"
        let group = board ? (isProject ? "section" : current.boardGroup) : current.group
        let columns = mode == "list" || board
            ? model.core.columns(listId: id, group: group, sort: current.sort, showCompleted: showCompleted, withEmpty: board)
            : []
        Group {
            if board {
                BoardView(listId: listId, columns: columns, organize: $organize)
            } else if mode == "calendar" {
                CalendarView(listId: listId, showCompleted: showCompleted)
            } else if mode == "matrix" {
                MatrixView(listId: listId)
            } else if mode == "timeline" {
                TimelineView(listId: listId)
            } else if columns.isEmpty {
                EmptyState(
                    text: search.isEmpty ? L("empty_list") : L("empty_search"),
                    systemImage: search.isEmpty ? "checkmark.circle" : "magnifyingglass"
                )
            } else {
                list(columns, manual: current.sort == "default" && search.isEmpty)
            }
        }
        .navigationTitle(model.listName(listId))
        #if os(iOS)
        // A large title would hide behind the controls above the tasks.
        .navigationBarTitleDisplayMode(.inline)
        #endif
        .searchable(text: $search, prompt: L("search_hint"))
        .topBar {
            header(current, mode: mode)
        }
        .refreshable {
            model.core.syncNow()
            model.core.cloudSyncNow()
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                if listId == "today" {
                    Button { model.planning = true } label: { Image(systemName: "sun.max") }
                        .help(T("Plan my day"))
                        .accessibilityLabel(T("Plan my day"))
                }
            }
            ToolbarItem(placement: .primaryAction) { optionsMenu(current, showCompleted: showCompleted) }
        }
        .organizeSheet($organize)
        #if os(macOS)
        .onReceive(NotificationCenter.default.publisher(for: .dolistyViewMode)) { note in
            if let mode = note.object as? String, listId != "logbook" { setLook { $0.mode = mode } }
        }
        #endif
        .onChange(of: model.rev) { _ in
            // A project's list/board choice can come from another device.
            if isProject { look = nil }
            // Tasks deleted or moved away leave the selection.
            guard !selection.isEmpty else { return }
            let ids = Set(model.core.columns(listId: listId, group: "none", sort: "default", showCompleted: true, withEmpty: false).flatMap { $0.tasks.map { $0.id } })
            if !selection.isSubset(of: ids) { selection = selection.intersection(ids) }
        }
        #if os(macOS)
        .onChange(of: selection) { now in
            if now.count == 1 { model.selectedTask = now.first } else if now.isEmpty { model.selectedTask = nil }
        }
        .onChange(of: model.selectedTask) { id in
            if let id = id {
                if !selection.contains(id) { selection = [id] }
            } else if selection.count == 1 {
                // The task pane was closed: let the same row open it again.
                selection = []
            }
        }
        #endif
    }

    private var bulkActive: Bool {
        #if os(iOS)
        return selecting
        #else
        return selection.count > 1
        #endif
    }

    private func endSelecting() {
        selection = []
        #if os(iOS)
        selecting = false
        #endif
    }

    #if os(macOS)
    private func deletePicked() {
        let ids = Array(selection)
        if ids.count == 1 {
            model.delete(ids[0])
        } else if ids.count > 1 {
            model.confirm = Confirm(title: T("Delete {n} tasks?", ["n": String(ids.count)]), button: T("Delete")) {
                if model.core.bulk(ids: ids, action: "delete") > 0 { model.changed() }
                endSelecting()
            }
        }
    }
    #endif

    private var isProject: Bool { listId.hasPrefix("project:") }
    private var projectId: String? { isProject ? String(listId.dropFirst("project:".count)) : nil }

    private func setLook(_ change: (inout ListLook) -> Void) {
        var next = look ?? ListLook.of(listId, model: model)
        change(&next)
        next.save(listId, model: model)
        look = next
    }

    private func optionsMenu(_ current: ListLook, showCompleted: Bool) -> some View {
        Menu {
            Toggle(T("Show completed"), isOn: Binding(get: { showCompleted }, set: { on in
                setLook { $0.showCompleted = on }
            }))
            if listId != "logbook", !listId.hasPrefix("page:") {
                Divider()
                Button {
                    let text = Platform.pastedText ?? ""
                    let n = model.core.addPasted(text: text, listId: listId, parentId: nil)
                    if n > 0 {
                        model.changed()
                    } else {
                        model.toast(L("not_understood"))
                    }
                } label: { Label(T("Add pasted tasks"), systemImage: "doc.on.clipboard") }
            }
            if !listId.hasPrefix("page:") {
                Button { printList(model: model, listId: listId, showCompleted: showCompleted) } label: {
                    Label(T("Print or save as PDF…"), systemImage: "printer")
                }
            }
            #if os(iOS)
            Divider()
            Button { model.undo() } label: { Label(T("Undo"), systemImage: "arrow.uturn.backward") }
                .disabled(!model.core.undoInfo().canUndo)
            #endif
            if let pid = projectId {
                Divider()
                Button { organize = .newSection(project: pid) } label: { Label(T("Add section"), systemImage: "rectangle.split.1x2") }
                Button { organize = .editProject(pid) } label: { Label(T("Edit"), systemImage: "pencil") }
            }
            if listId.hasPrefix("filter:") {
                Divider()
                Button { organize = .editFilter(String(listId.dropFirst("filter:".count))) } label: { Label(T("Edit filter"), systemImage: "pencil") }
            }
            if listId.hasPrefix("query:") {
                Divider()
                Button { organize = .newFilter(query: String(listId.dropFirst("query:".count))) } label: { Label(T("Save filter"), systemImage: "line.3.horizontal.decrease.circle") }
            }
        } label: {
            Image(systemName: "ellipsis.circle")
                .accessibilityLabel(T("More"))
        }
    }

    // MARK: The header above the tasks

    private var modes: [(String, String, String)] {
        [
            ("list", T("List"), "list.bullet"),
            ("board", T("Board"), "rectangle.split.3x1"),
            ("calendar", T("Calendar"), "calendar"),
            ("matrix", T("Matrix"), "square.grid.2x2"),
            ("timeline", T("Timeline"), "chart.bar.xaxis"),
        ]
    }

    @ViewBuilder private func header(_ current: ListLook, mode: String) -> some View {
        VStack(spacing: 0) {
            if listId != "logbook" && search.isEmpty {
                controls(current, mode: mode)
            }
            if bulkActive {
                BulkBar(selection: $selection, done: endSelecting)
            } else if listId != "logbook" {
                QuickAddBar(listId: listId, parentId: nil, text: $quickText)
            }
            Divider()
        }
        .background(.bar)
    }

    /// List, Board, Calendar, Matrix, Timeline; Group by and Sort by;
    /// on iOS, Select for the bulk actions.
    @ViewBuilder private func controls(_ current: ListLook, mode: String) -> some View {
        #if os(iOS)
        // A phone is narrow: the widest row that fits, with no scroll view
        // (a scroll view here drew below its bounds on iOS 26, leaving an
        // empty gap): names on the menus, then icons only, then the view
        // switch as a menu too.
        if #available(iOS 16.0, *) {
            ViewThatFits(in: .horizontal) {
                controlRow(current, mode: mode, compact: true)
                controlRow(current, mode: mode, compact: true, iconsOnly: true)
                controlRow(current, mode: mode, compact: true, iconsOnly: true, modeMenu: true)
            }
        } else {
            ScrollView(.horizontal, showsIndicators: false) {
                controlRow(current, mode: mode, compact: true)
            }
        }
        #else
        ScrollView(.horizontal, showsIndicators: false) {
            controlRow(current, mode: mode, compact: false)
        }
        #endif
    }

    /// The view switch as a menu, showing the chosen view.
    private func modeMenu(_ current: ListLook) -> some View {
        let chosen = modes.first { $0.0 == current.mode } ?? modes[0]
        return Menu {
            Picker(T("View"), selection: Binding(get: { current.mode }, set: { m in setLook { $0.mode = m } })) {
                ForEach(modes, id: \.0) { m in Label(m.1, systemImage: m.2).tag(m.0) }
            }
            .pickerStyle(.inline)
        } label: {
            HStack(spacing: 4) {
                Image(systemName: chosen.2)
                Text(chosen.1).lineLimit(1)
                Image(systemName: "chevron.down").font(.caption2.weight(.semibold))
            }
            .font(.callout.weight(.semibold))
            .foregroundColor(.white)
            .padding(.horizontal, 10)
            .padding(.vertical, 5)
            .background(Color.brand, in: Capsule())
        }
        .menuStyle(.borderlessButton)
        .fixedSize()
        .accessibilityLabel(chosen.1)
    }

    private func controlRow(_ current: ListLook, mode: String, compact: Bool, iconsOnly: Bool = false, modeMenu useMenu: Bool = false) -> some View {
        let grouping = mode == "list" || (mode == "board" && !isProject)
        let sorting = mode == "list" || mode == "board"
        return HStack(spacing: 8) {
            if useMenu {
                modeMenu(current)
            } else {
                modeSwitch(current, compact: compact)
            }
            Spacer(minLength: 8)
            if grouping {
                dropdown(compact ? label(of: current.group, in: groupChoices) : T("Group: {group}", ["group": label(of: current.group, in: groupChoices)]), icon: "list.bullet.indent", help: T("Group by"), iconOnly: iconsOnly) {
                    Picker(T("Group by"), selection: Binding(get: { current.group }, set: { g in setLook { $0.group = g } })) {
                        ForEach(groupChoices, id: \.0) { choice in Text(choice.1).tag(choice.0) }
                    }
                    .pickerStyle(.inline)
                }
            }
            dropdown(compact ? colourLabel : T("Color: {color}", ["color": colourLabel]), icon: "paintpalette", help: T("Color by"), iconOnly: iconsOnly) {
                Picker(T("Color by"), selection: Binding(get: { model.colourByPriority }, set: { on in
                    setLook { $0.colour = on ? "priority" : "project" }
                    model.lookChanged()
                })) {
                    Text(T("Project")).tag(false)
                    Text(T("Priority")).tag(true)
                }
                .pickerStyle(.inline)
            }
            if sorting {
                dropdown(compact ? label(of: current.sort, in: sortChoices) : T("Sort: {sort}", ["sort": label(of: current.sort, in: sortChoices)]), icon: "arrow.up.arrow.down", help: T("Sort by"), iconOnly: iconsOnly) {
                    Picker(T("Sort by"), selection: Binding(get: { current.sort }, set: { s in setLook { $0.sort = s } })) {
                        ForEach(sortChoices, id: \.0) { choice in Text(choice.1).tag(choice.0) }
                    }
                    .pickerStyle(.inline)
                }
            }
            #if os(iOS)
            if mode == "list" {
                Button(selecting ? T("Done") : T("Select")) {
                    if selecting { endSelecting() } else { selecting = true }
                }
                .font(.callout.weight(.medium))
                .lineLimit(1)
                .fixedSize()
            }
            #endif
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 6)
    }

    /// List, Board, Calendar, Matrix, Timeline as a row of buttons.
    private func modeSwitch(_ current: ListLook, compact: Bool) -> some View {
        HStack(spacing: 2) {
            ForEach(modes, id: \.0) { m in
                let active = current.mode == m.0
                Button { setLook { $0.mode = m.0 } } label: {
                    HStack(spacing: 4) {
                        Image(systemName: m.2)
                        // The chosen view says its name; the others are icons
                        // (with the name on hover and for VoiceOver).
                        if active { Text(m.1).lineLimit(1) }
                    }
                    .font(.callout.weight(active ? .semibold : .regular))
                    .foregroundColor(active ? .white : .primary)
                    .padding(.horizontal, compact ? 9 : 10)
                    .padding(.vertical, 5)
                    .background(active ? Color.brand : Color.clear, in: Capsule())
                    .contentShape(Capsule())
                }
                .buttonStyle(.plain)
                .help(m.1)
                .accessibilityLabel(m.1)
                .accessibilityAddTraits(active ? .isSelected : [])
            }
        }
        .padding(2)
        .background(Color.secondary.opacity(0.12), in: Capsule())
        .fixedSize()
    }

    private var colourLabel: String { model.colourByPriority ? T("Priority") : T("Project") }

    private func dropdown<Content: View>(_ title: String, icon: String, help: String, iconOnly: Bool = false, @ViewBuilder content: () -> Content) -> some View {
        Menu(content: content) {
            HStack(spacing: 4) {
                Image(systemName: icon).font(iconOnly ? .callout : .caption)
                if !iconOnly { Text(title).lineLimit(1) }
                Image(systemName: "chevron.down").font(.caption2.weight(.semibold))
            }
            .font(.callout)
            .padding(.horizontal, 10)
            .padding(.vertical, 5)
            .background(Color.secondary.opacity(0.12), in: Capsule())
        }
        .menuStyle(.borderlessButton)
        .fixedSize()
        .help(help)
        .accessibilityLabel(help)
    }

    private func label(of key: String, in choices: [(String, String)]) -> String {
        choices.first { $0.0 == key }?.1 ?? key
    }

    private var sortChoices: [(String, String)] {
        [("default", T("Default"))] + sharedChoices
    }

    private var groupChoices: [(String, String)] {
        sharedChoices + [("none", T("None"))]
    }

    /// What Group by and Sort by both offer (None and Default aside).
    private var sharedChoices: [(String, String)] {
        var out = [("date", T("Date")), ("project", T("Project"))]
        if isProject { out.append(("section", T("Section"))) }
        out += [("priority", T("Priority")), ("name", T("Name"))]
        return out
    }

    @ViewBuilder private func list(_ columns: [Column], manual: Bool) -> some View {
        #if os(macOS)
        List(selection: $selection) {
            rows(columns, manual: manual)
        }
        .listStyle(.inset)
        .themedBackground()
        // Delete removes the picked tasks and Escape closes the open task
        // (or lets go of the picked ones), as in the desktop app.
        .onDeleteCommand(perform: deletePicked)
        .onExitCommand {
            if model.selectedTask != nil { model.selectedTask = nil } else { selection = [] }
        }
        #else
        List(selection: $selection) {
            rows(columns, manual: manual)
        }
        .listStyle(.plain)
        .themedBackground()
        .environment(\.editMode, .constant(selecting ? .active : .inactive))
        .environment(\.defaultMinListRowHeight, compact ? 30 : 44)
        #endif
    }

    @ViewBuilder private func rows(_ columns: [Column], manual: Bool) -> some View {
        ForEach(columns, id: \.key) { column in
            Section {
                ForEach(column.tasks, id: \.id) { row in
                    TaskRowView(row: row, compact: compact).tag(row.id).themedRow()
                        #if os(iOS)
                        .listRowInsets(compact ? EdgeInsets(top: 4, leading: 16, bottom: 4, trailing: 16) : nil)
                        #endif
                }
                .onMove(perform: mover(column, manual: manual))
            } header: {
                header(column)
            }
        }
    }

    @ViewBuilder private func header(_ column: Column) -> some View {
        if !column.title.isEmpty {
            HStack {
                Text(column.title).foregroundColor(column.overdue ? .brand : .primary)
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
            }
            .contentShape(Rectangle())
            .onDrop(of: [taskDragType], isTargeted: nil) { providers in
                dropOut(providers, on: column.target)
            }
        }
    }

    private func mover(_ column: Column, manual: Bool) -> ((IndexSet, Int) -> Void)? {
        guard manual else { return nil }
        return { from, to in move(column, from: from, to: to) }
    }

    private func move(_ column: Column, from: IndexSet, to: Int) {
        guard let first = from.first, first < column.tasks.count else { return }
        let id = column.tasks[first].id
        let before = to < column.tasks.count ? column.tasks[to].id : nil
        if model.core.reorder(id: id, beforeId: before) { model.changed() }
    }
}

/// A task in a list: the round checkbox in its priority's colour, the
/// title, and a line of what it has (date, repeat, subtasks, project).
struct TaskRowView: View {
    @EnvironmentObject private var model: AppModel
    let row: TaskRow
    /// In the task screen's subtasks, a tap opens the subtask.
    var opensOnTap = false
    /// One line: the title, then the date and the project's dot.
    var compact = false

    var body: some View {
        HStack(alignment: compact ? .center : .top, spacing: compact ? 10 : 12) {
            // The task screen's subtasks keep the priority, beside the task's own checkbox.
            TaskCheckbox(row: row, switched: !opensOnTap)
            #if os(iOS)
            NavigationLink(destination: TaskView(taskId: row.id)) { label }
            #else
            label
                .frame(maxWidth: .infinity, alignment: .leading)
                .contentShape(Rectangle())
                .onTapGesture { if opensOnTap { model.selectedTask = row.id } }
            #endif
            if row.subtasksTotal > 0 && !opensOnTap {
                collapser
            }
        }
        .padding(.leading, CGFloat(row.depth) * (compact ? 18 : 22))
        .padding(.vertical, compact ? 0 : 2)
        .onDrag { NSItemProvider(object: row.id as NSString) }
        .swipeActions(edge: .leading) {
            Button { model.toggle(row.id) } label: { Label(L("done"), systemImage: "checkmark") }.tint(.green)
        }
        .swipeActions(edge: .trailing) {
            Button(role: .destructive) { model.delete(row.id) } label: { Label(L("delete"), systemImage: "trash") }
        }
        .contextMenu { TaskMenu(row: row) }
    }

    /// Hide or show the subtasks under the row, as on the desktop.
    private var collapser: some View {
        let what = row.collapsed
            ? T("Show subtasks of {title}", ["title": row.title])
            : T("Hide subtasks of {title}", ["title": row.title])
        return Button {
            model.core.toggleCollapsed(id: row.id)
            model.changed()
        } label: {
            Image(systemName: row.collapsed ? "chevron.right" : "chevron.down")
                .font(.caption.weight(.semibold))
                .foregroundColor(.secondary)
                .frame(width: 24, height: 24)
                .contentShape(Rectangle())
        }
        .buttonStyle(.borderless)
        .help(what)
        .accessibilityLabel(what)
    }

    @ViewBuilder private var label: some View {
        if compact {
            HStack(spacing: 8) {
                title
                    .font(.subheadline)
                    .lineLimit(1)
                    .truncationMode(.tail)
                    .frame(maxWidth: .infinity, alignment: .leading)
                CompactMeta(row: row)
            }
        } else {
            VStack(alignment: .leading, spacing: 3) {
                title
                TaskMeta(row: row)
            }
        }
    }

    private var title: some View {
        Text(row.title)
            .fontWeight(row.isNote ? .semibold : .regular)
            .strikethrough(row.checked)
            .foregroundColor(row.checked || row.blockedLabel != nil ? .secondary : .primary)
    }
}

/// Where the compact switch is kept: on this device, as each list's look.
let compactListKey = "list.compact"

/// In a compact row, after the title: the date (or the deadline), a
/// repeat mark, subtasks done and the project's dot.
struct CompactMeta: View {
    let row: TaskRow

    var body: some View {
        HStack(spacing: 5) {
            if let due = row.dueLabel {
                Text(due).foregroundColor(row.overdue ? .brand : .brand.opacity(0.85))
            } else if let deadline = row.deadlineLabel {
                Label(deadline, systemImage: "flag").labelStyle(.titleAndIcon)
            }
            if row.cancelled { Image(systemName: "nosign").accessibilityLabel(T("Won't do")) }
            if let blocked = row.blockedLabel { Image(systemName: "lock").accessibilityLabel(blocked) }
            if let start = row.startLabel { Image(systemName: "hourglass").accessibilityLabel(start) }
            if row.recurring { Image(systemName: "repeat") }
            if row.subtasksTotal > 0 { Text("\(row.subtasksDone)/\(row.subtasksTotal)") }
            if !row.projectName.isEmpty {
                Circle().fill(Color(hex: row.projectColor)).frame(width: 7, height: 7)
                    .accessibilityLabel(row.projectName)
            }
        }
        .font(.caption2)
        .foregroundColor(.secondary)
        .lineLimit(1)
        .fixedSize()
    }
}

/// The round checkbox in the project's or the priority's color, as the
/// color switch says (notes have none).
struct TaskCheckbox: View {
    @EnvironmentObject private var model: AppModel
    let row: TaskRow
    /// false: always by priority.
    var switched = true

    var body: some View {
        if row.isNote {
            Color.clear.frame(width: 22, height: 22)
        } else {
            let ring = switched ? model.checkColour(row) : (row.priority < 4 ? Color.priority(row.priority) : nil)
            let color = ring ?? Color.priority(4)
            Button { model.toggle(row.id) } label: {
                ZStack {
                    Circle()
                        .fill(row.checked ? color : color.opacity(ring != nil ? 0.12 : 0))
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
}

/// What a task has, in one small line.
struct TaskMeta: View {
    let row: TaskRow

    var body: some View {
        let has = row.dueLabel != nil || !row.projectName.isEmpty || !row.tags.isEmpty || row.assignee != nil || row.recurring
            || row.hasLocation || row.hasNotes || row.subtasksTotal > 0 || row.deadlineLabel != nil
            || row.cancelled || row.blockedLabel != nil || row.startLabel != nil || row.spentLabel != nil
        if has {
            HStack(spacing: 8) {
                if let due = row.dueLabel {
                    Label(due, systemImage: row.hasReminder ? "alarm" : "calendar")
                        .foregroundColor(row.overdue ? .brand : .brand.opacity(0.85))
                }
                if row.cancelled { Label(T("Won't do"), systemImage: "nosign") }
                if let blocked = row.blockedLabel {
                    Label(T("Blocked"), systemImage: "lock").foregroundColor(.orange).accessibilityLabel(blocked)
                }
                if let start = row.startLabel { Label(start, systemImage: "hourglass") }
                if row.recurring { Image(systemName: "repeat") }
                if let deadline = row.deadlineLabel { Label(deadline, systemImage: "flag") }
                if row.subtasksTotal > 0 { Text("\(row.subtasksDone)/\(row.subtasksTotal)") }
                if let spent = row.spentLabel {
                    Label(spent, systemImage: row.timerRunning ? "stopwatch.fill" : "stopwatch")
                        .foregroundColor(row.timerRunning || row.overEstimate ? .brand : .secondary)
                }
                if row.hasLocation { Image(systemName: "location") }
                if row.hasNotes { Image(systemName: "note.text") }
                if let name = row.assignee { Text("+" + name).foregroundColor(.purple) }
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

/// A task's menu: done, priority, move to a project or section,
/// duplicate, delete.
struct TaskMenu: View {
    @EnvironmentObject private var model: AppModel
    let row: TaskRow

    var body: some View {
        Button { model.toggle(row.id) } label: { Label(L("done"), systemImage: "checkmark") }
        if !row.checked && !row.isNote {
            Button { model.cancel(row.id) } label: { Label(T("Won't do"), systemImage: "nosign") }
        }
        Menu {
            ForEach(1...4, id: \.self) { p in
                Button {
                    if model.core.setPriority(id: row.id, priority: UInt8(p)) { model.changed() }
                } label: {
                    Text(p == 4 ? T("No priority") : T("Priority {n}", ["n": String(p)]))
                }
            }
        } label: {
            Label(T("Priority"), systemImage: "flag")
        }
        Menu {
            Button(L("list_inbox")) { move(to: nil, section: nil) }
            let data = model.data
            ForEach(data.orderedGroups) { g in
                ForEach(data.projects(in: g.id)) { p in
                    let sections = data.sections(of: p.id)
                    if sections.isEmpty {
                        Button(p.name ?? "") { move(to: p.id, section: nil) }
                    } else {
                        Menu(p.name ?? "") {
                            Button(T("No section")) { move(to: p.id, section: nil) }
                            ForEach(sections) { s in
                                Button(s.name ?? "") { move(to: p.id, section: s.id) }
                            }
                        }
                    }
                }
            }
        } label: {
            Label(T("Move to"), systemImage: "folder")
        }
        Button { FocusClock.shared.focus(on: row.id) } label: { Label(T("Focus on this"), systemImage: "timer") }
        Button {
            if model.core.saveTemplate(kind: "task", id: row.id) != nil {
                model.toast(T("Saved \"{name}\" as a template. Find it under Templates.", ["name": row.title]))
                model.changed()
            }
        } label: { Label(T("Save as template"), systemImage: "square.on.square") }
        Button {
            if let copy = model.core.duplicate(id: row.id) {
                model.changed()
                model.open(task: copy)
            }
        } label: { Label(L("duplicate"), systemImage: "plus.square.on.square") }
        Divider()
        Button(role: .destructive) { model.delete(row.id) } label: { Label(L("delete"), systemImage: "trash") }
    }

    private func move(to project: String?, section: String?) {
        if model.core.moveTo(id: row.id, projectId: project, sectionId: section) { model.changed() }
    }
}
