import SwiftUI

/// The lists: smart lists, projects, filters and tags. The iPhone's first
/// screen, and the Mac's sidebar.
struct ListsView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let _ = model.rev
        let lists = model.core.lists()
        #if os(macOS)
        List(selection: $model.selectedList) {
            content(lists)
        }
        .listStyle(.sidebar)
        #else
        List {
            content(lists)
        }
        .listStyle(.insetGrouped)
        .navigationTitle(L("app_name"))
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                NavigationLink(destination: SettingsView()) {
                    Image(systemName: "gearshape").accessibilityLabel(L("settings"))
                }
            }
        }
        #endif
    }

    @ViewBuilder private func content(_ lists: [ListItem]) -> some View {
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
        Section {
            ForEach(lists.filter { $0.kind == "smart" }, id: \.id) { row($0) }
        }
        ForEach(["project", "filter", "tag"], id: \.self) { kind in
            let items = lists.filter { $0.kind == kind }
            if !items.isEmpty {
                Section(L(kind == "project" ? "projects" : kind == "filter" ? "filters" : "tags")) {
                    ForEach(items, id: \.id) { row($0) }
                }
            }
        }
    }

    @ViewBuilder private func row(_ item: ListItem) -> some View {
        #if os(macOS)
        ListRow(item: item).tag(item.id)
        #else
        NavigationLink(tag: item.id, selection: $model.selectedList, destination: { TasksView(listId: item.id) }) {
            ListRow(item: item)
        }
        #endif
    }
}

private struct ListRow: View {
    @EnvironmentObject private var model: AppModel
    let item: ListItem

    var body: some View {
        HStack {
            icon.frame(width: 24)
            Text(item.kind == "smart" ? model.listName(item.id) : item.name)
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
        default:
            switch item.kind {
            case "filter": Image(systemName: "line.3.horizontal.decrease").foregroundColor(Color(hex: item.color))
            case "tag": Image(systemName: "tag").foregroundColor(.secondary)
            default: Circle().fill(Color(hex: item.color)).frame(width: 11, height: 11)
            }
        }
    }
}
