import SwiftUI

/// What an organising sheet is about: projects, groups, sections, filters
/// and tags, made and changed the way the desktop app does.
enum Organize: Identifiable {
    case newProject(group: String)
    case editProject(String)
    case newGroup
    case renameGroup(String)
    case newSection(project: String)
    case renameSection(String)
    case newFilter(query: String)
    case editFilter(String)
    case renameTag(String)

    var id: String {
        switch self {
        case .newProject(let g): return "np" + g
        case .editProject(let id): return "ep" + id
        case .newGroup: return "ng"
        case .renameGroup(let id): return "rg" + id
        case .newSection(let p): return "ns" + p
        case .renameSection(let id): return "rs" + id
        case .newFilter(let q): return "nf" + q
        case .editFilter(let id): return "ef" + id
        case .renameTag(let t): return "rt" + t
        }
    }
}

/// A question before something is deleted.
struct Confirm: Identifiable {
    let id = UUID()
    let title: String
    var message: String? = nil
    let button: String
    let action: () -> Void
}

extension View {
    /// The organising sheets, shown when `item` is set.
    func organizeSheet(_ item: Binding<Organize?>) -> some View {
        sheet(item: item) { what in
            OrganizeSheet(what: what)
                .environmentObject(AppModel.shared)
                .themed(AppModel.shared)
        }
    }

    /// The model's delete questions, as an alert.
    func confirmations(_ model: AppModel) -> some View {
        alert(item: Binding(get: { model.confirm }, set: { model.confirm = $0 })) { c in
            Alert(
                title: Text(c.title),
                message: c.message.map { Text($0) },
                primaryButton: .destructive(Text(c.button), action: c.action),
                secondaryButton: .cancel(Text(T("Cancel")))
            )
        }
    }
}

extension AppModel {
    func deleteProject(_ id: String) {
        let name = data.project(id)?.name ?? ""
        confirm = Confirm(title: T("Delete project \"{name}\"?", ["name": name]), button: T("Delete")) {
            self.remove("project", id, label: T("Delete project"))
        }
    }

    func deleteGroup(_ id: String) {
        remove("group", id, label: T("Delete group"))
    }

    func deleteSection(_ id: String) {
        remove("section", id, label: T("Delete section"))
    }

    func deleteFilter(_ id: String) {
        remove("filter", id, label: T("Delete filter"))
    }

    func deleteTag(_ tag: String) {
        if core.deleteTag(tag: tag) {
            if selectedList == "tag:" + tag { selectedList = "today" }
            changed()
        }
    }

    func moveProject(_ id: String, toGroup group: String) {
        patch("project", id, ["parentId": group], label: T("Move project"))
    }
}

/// The sheet for one `Organize`.
struct OrganizeSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let what: Organize
    @State private var name = ""
    @State private var colour = "#E8321F"
    @State private var group = "default"
    @State private var query = ""
    @State private var loaded = false

    var body: some View {
        SheetContainer {
            Form {
                Section {
                    TextField(T("Name"), text: $name)
                        .onSubmit(save)
                }
                if isProject {
                    Section(T("Colour")) {
                        ColourGrid(selected: $colour)
                    }
                    if model.data.orderedGroups.count > 1 {
                        Section {
                            Picker(T("Move to group"), selection: $group) {
                                ForEach(model.data.orderedGroups) { g in
                                    Text(g.name ?? "").tag(g.id)
                                }
                            }
                        }
                    }
                }
                if isFilter {
                    Section {
                        TextField("(today | overdue) & p1", text: $query)
                            .plainInput()
                            .font(.body.monospaced())
                        if let problem = queryProblem {
                            Text(problem).font(.footnote).foregroundColor(.brand)
                        } else if !query.isEmpty {
                            Text(T("{count} open", ["count": String(matches)]))
                                .font(.footnote).foregroundColor(.secondary)
                        }
                    } header: {
                        Text(T("Filter"))
                    } footer: {
                        Text(T("Join with & (and), | (or), ! (not), brackets. Conditions: today, tomorrow, overdue, no date, next 7 days, this week, date before: friday, deadline, p1 to p4, #Project, /Section, @tag, recurring, someday, subtask, has notes, duration, completed, or words to search for."))
                    }
                    Section(T("Colour")) {
                        ColourGrid(selected: $colour)
                    }
                }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(title)
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(T("Save"), action: save).disabled(!canSave)
                }
            }
        }
        .onAppear(perform: load)
        #if os(macOS)
        .frame(width: 440, height: isProject || isFilter ? 520 : 150)
        #endif
    }

    private var isProject: Bool {
        switch what {
        case .newProject, .editProject: return true
        default: return false
        }
    }

    private var isFilter: Bool {
        switch what {
        case .newFilter, .editFilter: return true
        default: return false
        }
    }

    private var title: String {
        switch what {
        case .newProject: return T("New project")
        case .editProject: return T("Edit")
        case .newGroup: return T("New project group")
        case .renameGroup: return T("Rename group")
        case .newSection: return T("New section")
        case .renameSection: return T("Rename section")
        case .newFilter: return T("New filter")
        case .editFilter: return T("Edit filter")
        case .renameTag: return T("Rename tag")
        }
    }

    private var trimmed: String { name.trimmingCharacters(in: .whitespaces) }

    private var queryProblem: String? {
        query.isEmpty ? nil : model.core.checkQuery(query: query)
    }

    private var matches: Int {
        model.core.columns(listId: "query:" + query, group: "none", sort: "default", showCompleted: false, withEmpty: false)
            .reduce(0) { $0 + $1.tasks.count }
    }

    private var canSave: Bool {
        !trimmed.isEmpty && (!isFilter || (!query.isEmpty && queryProblem == nil))
    }

    private func load() {
        guard !loaded else { return }
        loaded = true
        let d = model.data
        switch what {
        case .newProject(let g):
            group = g
            let used = Set((d.projects ?? []).compactMap { $0.color?.uppercased() })
            colour = model.core.palette().first { !used.contains($0.uppercased()) } ?? "#E8321F"
        case .editProject(let id):
            let p = d.project(id)
            name = p?.name ?? ""
            colour = p?.color ?? "#E8321F"
            group = p?.parentId ?? "default"
        case .renameGroup(let id):
            name = d.projectGroups?.first { $0.id == id }?.name ?? ""
        case .renameSection(let id):
            name = d.sections?.first { $0.id == id }?.name ?? ""
        case .newFilter(let q):
            query = q
            colour = "#2468D8"
        case .editFilter(let id):
            let f = d.filters?.first { $0.id == id }
            name = f?.name ?? ""
            query = f?.query ?? ""
            colour = f?.color ?? "#2468D8"
        case .renameTag(let tag):
            name = tag
        default:
            break
        }
    }

    private func save() {
        guard canSave else { return }
        let d = model.data
        switch what {
        case .newProject:
            let order = DData.nextOrder((d.projects ?? []).map { $0.sortOrder })
            if let id = model.create("project", ["name": trimmed, "color": colour, "parentId": group, "sortOrder": order, "viewStyle": "list"], label: T("Add project")) {
                model.selectedList = "project:" + id
            }
        case .editProject(let id):
            model.patch("project", id, ["name": trimmed, "color": colour, "parentId": group], label: T("Edit"))
        case .newGroup:
            let order = DData.nextOrder((d.projectGroups ?? []).map { $0.sortOrder })
            model.create("group", ["name": trimmed, "sortOrder": order], label: T("Add group"))
        case .renameGroup(let id):
            model.patch("group", id, ["name": trimmed], label: T("Rename group"))
        case .newSection(let project):
            let order = DData.nextOrder(d.sections(of: project).map { $0.sortOrder })
            model.create("section", ["name": trimmed, "projectId": project, "sortOrder": order], label: T("Add section"))
        case .renameSection(let id):
            model.patch("section", id, ["name": trimmed], label: T("Rename section"))
        case .newFilter:
            let order = DData.nextOrder((d.filters ?? []).map { $0.sortOrder })
            if let id = model.create("filter", ["name": trimmed, "query": query, "color": colour, "sortOrder": order], label: T("Save filter")) {
                model.selectedList = "filter:" + id
            }
        case .editFilter(let id):
            model.patch("filter", id, ["name": trimmed, "query": query, "color": colour], label: T("Edit filter"))
        case .renameTag(let old):
            if model.core.renameTag(old: old, new: trimmed) {
                if model.selectedList == "tag:" + old {
                    model.selectedList = "tag:" + trimmed.replacingOccurrences(of: "@", with: "").replacingOccurrences(of: " ", with: "-")
                }
                model.changed()
            }
        }
        dismiss()
    }
}

/// The 20 project colours, as a grid of dots.
struct ColourGrid: View {
    @EnvironmentObject private var model: AppModel
    @Binding var selected: String

    var body: some View {
        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 8), count: 10), spacing: 10) {
            ForEach(model.core.palette(), id: \.self) { hex in
                Button { selected = hex } label: {
                    ZStack {
                        Circle().fill(Color(hex: hex))
                        if hex.caseInsensitiveCompare(selected) == .orderedSame {
                            Image(systemName: "checkmark")
                                .font(.system(size: 11, weight: .bold))
                                .foregroundColor(.white)
                        }
                    }
                    .frame(width: 26, height: 26)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(hex)
            }
        }
        .padding(.vertical, 4)
    }
}

/// Every tag: open one, rename or remove it, or pick several and see the
/// tasks that carry all of them (and save that as a filter).
struct TagsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var picked: Set<String> = []
    @State private var organize: Organize?

    var body: some View {
        let _ = model.rev
        let tags = model.core.tagCounts()
        Group {
            if tags.isEmpty {
                EmptyState(text: T("No tags yet."), systemImage: "tag")
            } else {
                List {
                    Section {
                        ForEach(tags, id: \.name) { tag in
                            row(tag)
                        }
                    } footer: {
                        Text(T("Type @name in a task to tag it. Click a tag to see its tasks."))
                    }
                    if !picked.isEmpty {
                        Section {
                            showButton
                            Button {
                                organize = .newFilter(query: query)
                            } label: {
                                Label(T("Save filter"), systemImage: "line.3.horizontal.decrease.circle")
                            }
                        }
                    }
                }
            }
        }
        .navigationTitle(T("Tags"))
        .organizeSheet($organize)
    }

    private var query: String {
        picked.sorted().map { "@" + $0 }.joined(separator: " & ")
    }

    @ViewBuilder private var showButton: some View {
        #if os(iOS)
        NavigationLink(destination: TasksView(listId: "query:" + query)) {
            Label(T("Show") + " " + query, systemImage: "checklist")
        }
        #else
        Button {
            model.selectedList = "query:" + query
        } label: {
            Label(T("Show") + " " + query, systemImage: "checklist")
        }
        #endif
    }

    private func row(_ tag: NameCount) -> some View {
        HStack {
            Button {
                if picked.contains(tag.name) { picked.remove(tag.name) } else { picked.insert(tag.name) }
            } label: {
                Image(systemName: picked.contains(tag.name) ? "checkmark.circle.fill" : "circle")
                    .foregroundColor(picked.contains(tag.name) ? .brand : .secondary)
                    .font(.title3)
            }
            .buttonStyle(.plain)
            Text("@" + tag.name)
            Spacer()
            Text(T("{count} open", ["count": String(tag.count)]))
                .font(.callout)
                .foregroundColor(.secondary)
        }
        .contentShape(Rectangle())
        #if os(macOS)
        // As the footer says: a click on the tag shows its tasks (the
        // circle on the left still picks it for a filter).
        .onTapGesture { model.selectedList = "query:@" + tag.name }
        #endif
        .contextMenu { tagMenu(tag.name) }
        .swipeActions {
            Button(role: .destructive) { model.deleteTag(tag.name) } label: { Label(T("Remove"), systemImage: "trash") }
            Button { organize = .renameTag(tag.name) } label: { Label(T("Rename"), systemImage: "pencil") }
        }
    }

    @ViewBuilder private func tagMenu(_ tag: String) -> some View {
        Button { organize = .renameTag(tag) } label: { Label(T("Rename tag"), systemImage: "pencil") }
        Button(role: .destructive) { model.deleteTag(tag) } label: { Label(T("Remove this tag from all tasks"), systemImage: "trash") }
    }
}
