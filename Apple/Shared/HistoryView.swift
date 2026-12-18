import SwiftUI

/// The History Log: what happened to tasks, newest first, with undo and
/// redo for this session's changes.
struct HistoryView: View {
    @EnvironmentObject private var model: AppModel
    @State private var shown = 200

    var body: some View {
        let _ = model.rev
        let logs = Array((model.data.actionLogs ?? []).reversed())
        let undo = model.core.undoInfo()
        List {
            Section {
                HStack {
                    Button(T("Undo")) { model.undo() }.disabled(!undo.canUndo)
                    Button(T("Redo")) { model.redo() }.disabled(!undo.canRedo)
                    Spacer()
                }
                .buttonStyle(.bordered)
            }
            Section {
                if logs.isEmpty {
                    Text(T("Nothing has happened yet.")).foregroundColor(.secondary)
                }
                ForEach(logs.prefix(shown)) { log in
                    HStack(alignment: .firstTextBaseline, spacing: 10) {
                        Text(what(log.actionType ?? ""))
                            .font(.caption.monospaced())
                            .foregroundColor(.secondary)
                            .frame(width: 84, alignment: .leading)
                        VStack(alignment: .leading, spacing: 2) {
                            Text((log.taskName ?? "").isEmpty ? T("(no name)") : (log.taskName ?? ""))
                                .lineLimit(2)
                            if let field = log.fieldChanged, !field.isEmpty {
                                Text(field).font(.caption).foregroundColor(.secondary)
                            }
                        }
                        Spacer()
                        Text(shortDate(log.timestamp))
                            .font(.caption)
                            .foregroundColor(.secondary)
                    }
                    .contentShape(Rectangle())
                    .onTapGesture {
                        if let id = log.taskId, model.data.task(id) != nil { model.open(task: id) }
                    }
                }
                if logs.count > shown {
                    Button(T("Show more")) { shown += 200 }
                }
            }
        }
        .navigationTitle(T("History Log"))
    }

    private func what(_ type: String) -> String {
        switch type {
        case "created": return T("Created")
        case "completed": return T("Completed")
        case "uncompleted": return T("Reopened")
        case "deleted": return T("Deleted")
        case "restored": return T("Restored")
        case "updated": return T("Updated")
        case "renamed": return T("Renamed")
        case "moved": return T("Moved")
        case "undo": return T("Undid")
        case "redo": return T("Redid")
        default: return type
        }
    }
}
