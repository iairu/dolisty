import SwiftUI

/// One change to every picked task: complete, date, priority, move,
/// delete. Undo takes it back as one.
struct BulkBar: View {
    @EnvironmentObject private var model: AppModel
    @Binding var selection: Set<String>
    let done: () -> Void

    var body: some View {
        HStack(spacing: 14) {
            Text(T("{n} selected", ["n": String(selection.count)]))
                .font(.callout.weight(.semibold))
                .lineLimit(1)
            Spacer(minLength: 4)
            Button { apply("complete") } label: { Image(systemName: "checkmark.circle") }
                .help(T("Complete"))
                .accessibilityLabel(T("Complete"))
            Menu {
                Button(T("Today")) { apply("date:" + dayString(Date())) }
                Button(T("Tomorrow")) { apply("date:" + dayString(Date().addingTimeInterval(86_400))) }
                Button(T("Next week")) { apply("date:" + dayString(Date().addingTimeInterval(7 * 86_400))) }
                Button(L("list_someday")) { apply("someday") }
                Button(T("No date")) { apply("date:") }
            } label: { Image(systemName: "calendar") }
                .accessibilityLabel(T("Date"))
            Menu {
                ForEach(1...4, id: \.self) { p in
                    Button(p == 4 ? T("No priority") : T("Priority {n}", ["n": String(p)])) { apply("priority:\(p)") }
                }
            } label: { Image(systemName: "flag") }
                .accessibilityLabel(T("Priority"))
            Menu {
                Button(L("list_inbox")) { apply("move:/") }
                let data = model.data
                ForEach(data.orderedGroups) { g in
                    ForEach(data.projects(in: g.id)) { p in
                        let sections = data.sections(of: p.id)
                        if sections.isEmpty {
                            Button(p.name ?? "") { apply("move:\(p.id)/") }
                        } else {
                            Menu(p.name ?? "") {
                                Button(T("No section")) { apply("move:\(p.id)/") }
                                ForEach(sections) { s in
                                    Button(s.name ?? "") { apply("move:\(p.id)/\(s.id)") }
                                }
                            }
                        }
                    }
                }
            } label: { Image(systemName: "folder") }
                .accessibilityLabel(T("Move to"))
            Button(role: .destructive) {
                let ids = Array(selection)
                model.confirm = Confirm(title: T("Delete {n} tasks?", ["n": String(ids.count)]), button: T("Delete")) {
                    if model.core.bulk(ids: ids, action: "delete") > 0 { model.changed() }
                    done()
                }
            } label: { Image(systemName: "trash") }
                .help(T("Delete the selected tasks"))
                .accessibilityLabel(T("Delete the selected tasks"))
            Button(action: done) { Image(systemName: "xmark") }
                .help(T("Deselect"))
                .accessibilityLabel(T("Deselect"))
        }
        .font(.title3)
        .menuStyle(.borderlessButton)
        .buttonStyle(.borderless)
        .disabled(selection.isEmpty)
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .glassBar()
    }

    private func apply(_ action: String) {
        let n = model.core.bulk(ids: Array(selection), action: action)
        if n > 0 {
            model.changed()
            if action == "complete" { done() }
        }
    }
}
