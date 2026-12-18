import SwiftUI

/// The lists: smart lists, project groups with their projects, filters,
/// tags and the other pages. The iPhone's first screen, and the Mac's
/// sidebar.
struct ListsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var organize: Organize?
    @State private var sharing: ShareTarget?

    var body: some View {
        let _ = model.rev
        let lists = model.core.lists()
        Group {
            #if os(macOS)
            List(selection: $model.selectedList) {
                content(lists)
            }
            .listStyle(.sidebar)
            .themedBackground()
            .safeAreaInset(edge: .top, spacing: 0) {
                BrandHeader(size: 22)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.horizontal, 18)
                    .padding(.top, 4)
                    .padding(.bottom, 8)
            }
            .toolbar {
                ToolbarItem { addMenu }
            }
            #else
            List {
                content(lists)
            }
            .listStyle(.insetGrouped)
            .themedBackground()
            .navigationTitle(L("app_name"))
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .principal) { BrandHeader(size: 26) }
                ToolbarItemGroup(placement: .primaryAction) {
                    addMenu
                    NavigationLink(destination: SettingsView()) {
                        Image(systemName: "gearshape").accessibilityLabel(L("settings"))
                    }
                }
            }
            #endif
        }
        .organizeSheet($organize)
        .shareSheet($sharing)
    }

    private var addMenu: some View {
        Menu {
            Button { organize = .newProject(group: "default") } label: { Label(T("New project"), systemImage: "folder.badge.plus") }
            Button { organize = .newGroup } label: { Label(T("New project group"), systemImage: "rectangle.stack.badge.plus") }
            Button { organize = .newFilter(query: "") } label: { Label(T("New filter"), systemImage: "line.3.horizontal.decrease.circle") }
            #if os(iOS)
            Divider()
            Button { model.undo() } label: { Label(T("Undo"), systemImage: "arrow.uturn.backward") }
                .disabled(!model.core.undoInfo().canUndo)
            Button { model.redo() } label: { Label(T("Redo"), systemImage: "arrow.uturn.forward") }
                .disabled(!model.core.undoInfo().canRedo)
            #endif
        } label: {
            Image(systemName: "plus").accessibilityLabel(T("Add project"))
        }
    }

    @ViewBuilder private func content(_ lists: [ListItem]) -> some View {
        let data = model.data
        let counts = Dictionary(lists.map { ($0.id, $0) }, uniquingKeysWith: { a, _ in a })
        #if os(iOS)
        // The level and XP bar sits on top of the iPhone list. On the Mac it
        // stays on the Karma page only, as in the desktop app.
        if model.core.preferences().gameMode {
            let karma = model.core.karma()
            Section {
                VStack(alignment: .leading, spacing: 6) {
                    Text(L("karma_line", String(karma.level), String(karma.points), String(karma.streak)))
                        .font(.footnote)
                    ProgressView(value: Double(karma.progress))
                        .tint(.brand)
                }
                .padding(.vertical, 2)
            }
        }
        #endif
        Section {
            ForEach(lists.filter { $0.kind == "smart" }, id: \.id) { row($0) }
        }
        let groups = data.orderedGroups
        ForEach(groups) { group in
            let projects = data.projects(in: group.id)
            if group.id != "default" || !projects.isEmpty || groups.count == 1 {
                Section {
                    ForEach(projects) { p in
                        let id = "project:" + p.id
                        let item = counts[id] ?? ListItem(id: id, name: p.name ?? "", kind: "project", color: p.color ?? "#6B6163", count: 0)
                        row(item)
                            .contextMenu { projectMenu(p, groups: groups) }
                    }
                } header: {
                    groupHeader(group, single: groups.count == 1)
                }
            }
        }
        let archived = lists.filter { $0.kind == "archived" }
        if !archived.isEmpty {
            Section {
                DisclosureGroup(T("Archived projects") + " (\(archived.count))") {
                    ForEach(archived, id: \.id) { item in
                        row(item)
                            .opacity(0.6)
                            .contextMenu {
                                let pid = String(item.id.dropFirst("project:".count))
                                Button { model.archiveProject(pid, false) } label: { Label(T("Unarchive project"), systemImage: "archivebox") }
                                Divider()
                                Button(role: .destructive) { model.deleteProject(pid) } label: { Label(T("Delete project"), systemImage: "trash") }
                            }
                    }
                }
            }
        }
        Section {
            ForEach(data.orderedFilters) { f in
                let id = "filter:" + f.id
                row(counts[id] ?? ListItem(id: id, name: f.name ?? "", kind: "filter", color: f.color ?? "#2468D8", count: 0))
                    .contextMenu {
                        Button { organize = .editFilter(f.id) } label: { Label(T("Edit filter"), systemImage: "pencil") }
                        Divider()
                        Button(role: .destructive) { model.deleteFilter(f.id) } label: { Label(T("Delete filter"), systemImage: "trash") }
                    }
            }
        } header: {
            HStack {
                Text(T("Filters"))
                Spacer()
                Button { organize = .newFilter(query: "") } label: { Image(systemName: "plus") }
                    .buttonStyle(.borderless)
                    .accessibilityLabel(T("New filter"))
            }
        }
        let tags = lists.filter { $0.kind == "tag" }
        Section(T("Tags")) {
            ForEach(tags, id: \.id) { item in
                row(item)
                    .contextMenu {
                        Button { organize = .renameTag(item.name) } label: { Label(T("Rename tag"), systemImage: "pencil") }
                        Button(role: .destructive) { model.deleteTag(item.name) } label: { Label(T("Remove this tag from all tasks"), systemImage: "trash") }
                    }
            }
            row(ListItem(id: "page:tags", name: T("Tags"), kind: "page", color: "", count: 0))
        }
        Section {
            ForEach(pages, id: \.0) { page in
                row(ListItem(id: page.0, name: page.1, kind: "page", color: "", count: 0))
            }
        }
    }

    /// The pages under the lists, as in the desktop's sidebar.
    private var pages: [(String, String)] {
        var out = [("page:focus", FocusClock.shared.active ? T("Focus") + " " + mmss(FocusClock.shared.left) : T("Focus")),
                   ("page:review", model.core.reviewDue() ? T("Weekly review") + " •" : T("Weekly review")),
                   ("page:habits", T("Habits"))]
        if model.data.prefs.gameMode ?? true { out.append(("page:karma", T("Karma & Activity"))) }
        out.append(("page:stats", T("Statistics")))
        out.append(("page:templates", T("Templates")))
        out.append(("page:assistant", T("Assistant")))
        out.append(("page:history", T("History Log")))
        out.append(("page:trash", T("Trash")))
        return out
    }

    private func groupHeader(_ group: DGroup, single: Bool) -> some View {
        HStack {
            Text(single ? T("Projects") : (group.name ?? ""))
            Spacer()
            Menu {
                Button { organize = .newProject(group: group.id) } label: { Label(T("New project here"), systemImage: "plus") }
                Button { organize = .renameGroup(group.id) } label: { Label(T("Rename group"), systemImage: "pencil") }
                if group.id != "default" {
                    Divider()
                    Button(role: .destructive) { model.deleteGroup(group.id) } label: { Label(T("Delete group"), systemImage: "trash") }
                }
            } label: {
                Image(systemName: "ellipsis.circle")
            }
            .menuStyle(.borderlessButton)
            .fixedSize()
            .accessibilityLabel(group.name ?? "")
        }
    }

    @ViewBuilder private func projectMenu(_ p: DProject, groups: [DGroup]) -> some View {
        Button { organize = .editProject(p.id) } label: { Label(T("Edit"), systemImage: "pencil") }
        Button { organize = .newSection(project: p.id) } label: { Label(T("Add section"), systemImage: "rectangle.split.1x2") }
        if groups.count > 1 {
            Menu {
                ForEach(groups) { g in
                    Button(g.name ?? "") { model.moveProject(p.id, toGroup: g.id) }
                }
            } label: {
                Label(T("Move to group"), systemImage: "folder")
            }
        }
        Button {
            if model.core.saveTemplate(kind: "project", id: p.id) != nil {
                model.toast(T("Saved \"{name}\" as a template. Find it under Templates.", ["name": p.name ?? ""]))
                model.changed()
            }
        } label: { Label(T("Save as template"), systemImage: "square.on.square") }
        Button { sharing = ShareTarget(id: p.id) } label: { Label(T("Share project…"), systemImage: "person.2") }
        Button { model.archiveProject(p.id, true) } label: { Label(T("Archive project"), systemImage: "archivebox") }
        Divider()
        Button(role: .destructive) { model.deleteProject(p.id) } label: { Label(T("Delete project"), systemImage: "trash") }
    }

    @ViewBuilder private func row(_ item: ListItem) -> some View {
        #if os(macOS)
        if let target = Self.dropTarget(item.id) {
            ListRow(item: item).tag(item.id).themedRow()
                // A task dragged onto a project or the Inbox, Today or
                // Someday moves there, as in the desktop's sidebar.
                .onDrop(of: [taskDragType], isTargeted: nil) { providers in
                    loadDraggedTask(providers) { id in _ = Self.drop(id, on: target) }
                }
        } else {
            ListRow(item: item).tag(item.id).themedRow()
        }
        #else
        NavigationLink(tag: item.id, selection: $model.selectedList, destination: { ListDestination(id: item.id) }) {
            ListRow(item: item)
        }
        .themedRow()
        #endif
    }
}

extension ListsView {
    /// What dropping a task on a list in the sidebar does, if anything.
    static func dropTarget(_ listId: String) -> String? {
        switch listId {
        case "inbox": return "project:"
        case "today": return "today"
        case "someday": return "someday"
        default: return listId.hasPrefix("project:") ? listId : nil
        }
    }

    /// Move a task to a sidebar list (see `dropTarget`).
    @discardableResult
    static func drop(_ id: String, on target: String) -> Bool {
        let model = AppModel.shared
        let ok: Bool
        switch target {
        case "today": ok = model.core.dropOn(id: id, target: "date:" + dayString(Date()))
        case "someday": ok = model.core.setSomeday(id: id, someday: true)
        default: ok = model.core.dropOn(id: id, target: target)
        }
        if ok { model.changed() }
        return ok
    }
}

/// What a list or page id shows: a list's tasks, or one of the pages.
struct ListDestination: View {
    let id: String

    var body: some View {
        switch id {
        case "page:tags": TagsView()
        case "page:history": HistoryView()
        case "page:trash": TrashView()
        case "page:focus": FocusView()
        case "page:habits": HabitsView()
        case "page:review": ReviewView()
        case "page:karma": KarmaView()
        case "page:stats": StatsView()
        case "page:templates": TemplatesView()
        case "page:assistant": AssistantView()
        default: TasksView(listId: id)
        }
    }
}

private struct ListRow: View {
    @EnvironmentObject private var model: AppModel
    let item: ListItem

    var body: some View {
        HStack {
            icon.frame(width: 24)
            Text(item.kind == "smart" ? model.listName(item.id) : (item.kind == "tag" ? "@" + item.name : item.name))
                .lineLimit(1)
            Spacer()
            if item.count > 0 {
                Text("\(item.count)")
                    .font(.callout.monospacedDigit())
                    .foregroundColor(.secondary)
            }
        }
    }

    @ViewBuilder private var icon: some View {
        switch item.id {
        case "inbox": Image(systemName: "tray").foregroundColor(.blue)
        case "today": Image(systemName: "star").foregroundColor(.yellow)
        case "upcoming": Image(systemName: "calendar").foregroundColor(.brand)
        case "someday": Image(systemName: "moon.zzz").foregroundColor(.indigo)
        case "logbook": Image(systemName: "checkmark.circle").foregroundColor(.green)
        case "page:tags": Image(systemName: "tag.circle").foregroundColor(.secondary)
        case "page:history": Image(systemName: "clock.arrow.circlepath").foregroundColor(.secondary)
        case "page:trash": Image(systemName: "trash").foregroundColor(.secondary)
        case "page:focus": Image(systemName: "timer").foregroundColor(.brand)
        case "page:habits": Image(systemName: "repeat.circle").foregroundColor(.green)
        case "page:review": Image(systemName: "checklist").foregroundColor(.brand)
        case "page:karma": Image(systemName: "rosette").foregroundColor(.orange)
        case "page:stats": Image(systemName: "chart.bar").foregroundColor(.blue)
        case "page:templates": Image(systemName: "square.on.square").foregroundColor(.secondary)
        case "page:assistant": Image(systemName: "sparkles").foregroundColor(.purple)
        default:
            switch item.kind {
            case "filter": Image(systemName: "line.3.horizontal.decrease").foregroundColor(Color(hex: item.color))
            case "tag": Image(systemName: "tag").foregroundColor(.secondary)
            default: Circle().fill(Color(hex: item.color)).frame(width: 11, height: 11)
            }
        }
    }
}
