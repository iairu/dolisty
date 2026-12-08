import SwiftUI

struct RootView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        NavigationStack(path: $model.path) {
            ListsView()
                .navigationDestination(for: Route.self) { route in
                    switch route {
                    case .list(let id): TasksView(listId: id)
                    case .task(let id): TaskView(taskId: id)
                    case .settings: SettingsView()
                    }
                }
        }
        .overlay(alignment: .bottom) {
            if let text = model.message {
                Text(text)
                    .font(.callout)
                    .padding(.horizontal, 16)
                    .padding(.vertical, 10)
                    .background(.regularMaterial, in: Capsule())
                    .padding(.bottom, 90)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
                    .task(id: text) {
                        try? await Task.sleep(for: .seconds(3))
                        withAnimation { model.message = nil }
                    }
            }
        }
        .animation(.default, value: model.message)
    }
}

/// The lists: smart lists, projects, filters and tags.
struct ListsView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        let _ = model.rev
        let lists = model.core.lists()
        let karma = model.core.karma()
        List {
            if model.core.preferences().gameMode {
                Section {
                    VStack(alignment: .leading, spacing: 6) {
                        Text(L("karma_line", String(karma.level), String(karma.points), String(karma.streak)))
                            .font(.footnote)
                        ProgressView(value: Double(karma.progress))
                    }
                }
            }
            Section {
                ForEach(lists.filter { $0.kind == "smart" }, id: \.id) { ListRow(item: $0) }
            }
            ForEach(["project", "filter", "tag"], id: \.self) { kind in
                let items = lists.filter { $0.kind == kind }
                if !items.isEmpty {
                    Section(L(kind == "project" ? "projects" : kind == "filter" ? "filters" : "tags")) {
                        ForEach(items, id: \.id) { ListRow(item: $0) }
                    }
                }
            }
        }
        .navigationTitle(L("app_name"))
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                NavigationLink(value: Route.settings) {
                    Image(systemName: "gearshape").accessibilityLabel(L("settings"))
                }
            }
        }
    }
}

func listName(_ item: ListItem) -> String {
    switch item.id {
    case "inbox": return L("list_inbox")
    case "today": return L("list_today")
    case "upcoming": return L("list_upcoming")
    case "someday": return L("list_someday")
    case "logbook": return L("list_logbook")
    default: return item.name
    }
}

private struct ListRow: View {
    let item: ListItem

    var body: some View {
        NavigationLink(value: Route.list(item.id)) {
            HStack {
                icon.frame(width: 26)
                Text(listName(item))
                Spacer()
                if item.count > 0 {
                    Text("\(item.count)").foregroundStyle(.secondary)
                }
            }
        }
    }

    @ViewBuilder private var icon: some View {
        switch item.id {
        case "inbox": Image(systemName: "tray").foregroundStyle(.blue)
        case "today": Image(systemName: "star").foregroundStyle(.yellow)
        case "upcoming": Image(systemName: "calendar").foregroundStyle(.red)
        case "someday": Image(systemName: "moon.zzz").foregroundStyle(.indigo)
        case "logbook": Image(systemName: "checkmark.circle").foregroundStyle(.green)
        default:
            switch item.kind {
            case "filter": Image(systemName: "line.3.horizontal.decrease").foregroundStyle(Color(hex: item.color))
            case "tag": Image(systemName: "tag").foregroundStyle(.secondary)
            default: Circle().fill(Color(hex: item.color)).frame(width: 12, height: 12)
            }
        }
    }
}
