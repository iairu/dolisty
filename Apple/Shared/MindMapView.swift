import SwiftUI

/// A task's mind map as stored with the task (`_nodeLayout`): the main
/// node is the task, each subtask has a node, and free nodes and links
/// can be added. The same layout the desktop and web apps draw.
struct MMLayout: Codable, Equatable {
    var nodes: [MMNode] = []
    var connections: [MMLink] = []
}

struct MMNode: Codable, Equatable, Identifiable {
    var id: String
    var title: String = ""
    var content: String = ""
    var x: Double = 0
    var y: Double = 0
    var width: Double = 190
    var height: Double = 56
    var isMain: Bool = false
    var color: String = ""
    var subTaskId: String?

    init(id: String, title: String, x: Double, y: Double) {
        self.id = id
        self.title = title
        self.x = x
        self.y = y
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = (try? c.decode(String.self, forKey: .id)) ?? UUID().uuidString
        title = (try? c.decode(String.self, forKey: .title)) ?? ""
        content = (try? c.decode(String.self, forKey: .content)) ?? ""
        x = (try? c.decode(Double.self, forKey: .x)) ?? 0
        y = (try? c.decode(Double.self, forKey: .y)) ?? 0
        width = (try? c.decode(Double.self, forKey: .width)) ?? 190
        height = (try? c.decode(Double.self, forKey: .height)) ?? 56
        isMain = (try? c.decode(Bool.self, forKey: .isMain)) ?? false
        color = (try? c.decode(String.self, forKey: .color)) ?? ""
        subTaskId = try? c.decode(String.self, forKey: .subTaskId)
    }
}

struct MMLink: Codable, Equatable, Identifiable {
    var id: String
    var fromId: String
    var toId: String
}

struct MindMapView: View {
    @EnvironmentObject private var model: AppModel
    let taskId: String
    @State private var layout = MMLayout()
    @State private var loaded = false
    @State private var offset = CGSize.zero
    @State private var panStart = CGSize.zero
    @State private var zoom: CGFloat = 1
    @State private var zoomStart: CGFloat = 1
    @State private var dragging: String?
    @State private var dragDelta = CGSize.zero
    @State private var linkFrom: String?
    @State private var renaming: MMNode?
    @State private var newSubtask = ""
    /// The map was fitted to the view once, so nothing starts off screen.
    @State private var fitted = false

    var body: some View {
        GeometryReader { geo in
            let centre = CGPoint(x: geo.size.width / 2 + offset.width, y: geo.size.height / 2 + offset.height)
            ZStack {
                Color.secondary.opacity(0.04)
                    .contentShape(Rectangle())
                    .gesture(
                        DragGesture()
                            .onChanged { v in offset = CGSize(width: panStart.width + v.translation.width, height: panStart.height + v.translation.height) }
                            .onEnded { _ in panStart = offset }
                    )
                    .onTapGesture { linkFrom = nil }
                links(centre)
                ForEach(layout.nodes) { node in
                    nodeView(node)
                        .position(position(node, centre))
                }
                Color.clear
                    .frame(width: 0, height: 0)
                    .onAppear { DispatchQueue.main.async { fit(geo.size) } }
                    .onChange(of: layout) { _ in fit(geo.size) }
            }
            .clipped()
            .gesture(
                MagnificationGesture()
                    .onChanged { v in zoom = min(2.5, max(0.3, zoomStart * v)) }
                    .onEnded { _ in zoomStart = zoom }
            )
        }
        // The map is a picture: it keeps its sides in right-to-left languages too.
        .environment(\.layoutDirection, .leftToRight)
        .navigationTitle(T("Edit mind map"))
        .inlineTitle()
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button { addFree() } label: { Image(systemName: "plus.rectangle") }
                    .help(T("Add"))
                    .accessibilityLabel(T("Add"))
                Button { setZoom(zoom / 1.25) } label: { Image(systemName: "minus.magnifyingglass") }
                    .accessibilityLabel("-")
                Button { setZoom(zoom * 1.25) } label: { Image(systemName: "plus.magnifyingglass") }
                    .accessibilityLabel("+")
                Button {
                    offset = .zero
                    panStart = .zero
                    setZoom(1)
                } label: { Image(systemName: "scope") }
            }
        }
        .safeAreaInset(edge: .bottom) {
            HStack {
                if let from = linkFrom, let node = layout.nodes.first(where: { $0.id == from }) {
                    Text("→ " + node.title).lineLimit(1)
                    Spacer()
                    Button(T("Cancel")) { linkFrom = nil }
                } else {
                    TextField(T("Add a subtask"), text: $newSubtask)
                        .textFieldStyle(.roundedBorder)
                        .onSubmit(addSubtask)
                }
            }
            .padding(10)
            .glassBar()
        }
        .sheet(item: $renaming) { node in
            RenameNode(title: node.title) { title in
                update(node.id) { $0.title = title }
                save()
            }
        }
        .onAppear(perform: load)
        .onChange(of: model.rev) { _ in reloadIfChanged() }
    }

    /// Zoom and pan so every node shows, centred, at most at full size.
    private func fit(_ size: CGSize) {
        guard !fitted, !layout.nodes.isEmpty, size.width > 40, size.height > 40 else { return }
        fitted = true
        let minX = layout.nodes.map { $0.x }.min() ?? 0
        let maxX = layout.nodes.map { $0.x + $0.width }.max() ?? 0
        let minY = layout.nodes.map { $0.y }.min() ?? 0
        let maxY = layout.nodes.map { $0.y + $0.height }.max() ?? 0
        let w = CGFloat(max(maxX - minX, 1)), h = CGFloat(max(maxY - minY, 1))
        setZoom(min(1, (size.width - 48) / w, (size.height - 48) / h))
        offset = CGSize(width: -CGFloat(minX + maxX) / 2 * zoom, height: -CGFloat(minY + maxY) / 2 * zoom)
        panStart = offset
    }

    private func setZoom(_ z: CGFloat) {
        zoom = min(2.5, max(0.3, z))
        zoomStart = zoom
    }

    private func position(_ node: MMNode, _ centre: CGPoint) -> CGPoint {
        var x = CGFloat(node.x + node.width / 2) * zoom + centre.x
        var y = CGFloat(node.y + node.height / 2) * zoom + centre.y
        if dragging == node.id {
            x += dragDelta.width
            y += dragDelta.height
        }
        return CGPoint(x: x, y: y)
    }

    private func links(_ centre: CGPoint) -> some View {
        Path { path in
            for link in layout.connections {
                guard let a = layout.nodes.first(where: { $0.id == link.fromId }),
                      let b = layout.nodes.first(where: { $0.id == link.toId }) else { continue }
                let p1 = position(a, centre)
                let p2 = position(b, centre)
                path.move(to: p1)
                let mid = (p1.x + p2.x) / 2
                path.addCurve(to: p2, control1: CGPoint(x: mid, y: p1.y), control2: CGPoint(x: mid, y: p2.y))
            }
        }
        .stroke(Color.secondary.opacity(0.5), lineWidth: 1.5)
        .allowsHitTesting(false)
    }

    private func nodeView(_ node: MMNode) -> some View {
        let tint = node.color.isEmpty ? (node.isMain ? Color.brand : Color.secondary) : Color(hex: node.color)
        return Text(node.title.isEmpty ? " " : node.title)
            .font(node.isMain ? .headline : .callout)
            .multilineTextAlignment(.center)
            .lineLimit(3)
            .padding(8)
            .frame(width: CGFloat(node.width) * zoom, height: CGFloat(node.height) * zoom)
            .minimumScaleFactor(0.5)
            .background(
                // The tint over the theme's background, so links stay behind.
                ZStack {
                    RoundedRectangle(cornerRadius: 12 * zoom).fill(ThemeState.color { $0.bg })
                    RoundedRectangle(cornerRadius: 12 * zoom)
                        .fill(node.isMain ? tint.opacity(0.9) : tint.opacity(0.14))
                }
            )
            .foregroundColor(node.isMain ? .white : .primary)
            .overlay(
                RoundedRectangle(cornerRadius: 12 * zoom)
                    .strokeBorder(linkFrom == node.id ? Color.brand : tint.opacity(0.5), lineWidth: linkFrom == node.id ? 3 : 1)
            )
            .onTapGesture(count: 2) { renaming = node }
            .onTapGesture {
                if let from = linkFrom, from != node.id {
                    connect(from, node.id)
                    linkFrom = nil
                } else if let sub = node.subTaskId {
                    model.open(task: sub)
                }
            }
            .gesture(
                DragGesture(minimumDistance: 3)
                    .onChanged { v in
                        dragging = node.id
                        dragDelta = v.translation
                    }
                    .onEnded { v in
                        update(node.id) {
                            $0.x += Double(v.translation.width / zoom)
                            $0.y += Double(v.translation.height / zoom)
                        }
                        dragging = nil
                        dragDelta = .zero
                        save()
                    }
            )
            .contextMenu {
                Button { renaming = node } label: { Label(T("Rename"), systemImage: "pencil") }
                Button { linkFrom = node.id } label: { Label(T("Link"), systemImage: "arrow.right") }
                Menu {
                    ForEach(model.core.palette(), id: \.self) { hex in
                        Button(hex) {
                            update(node.id) { $0.color = hex }
                            save()
                        }
                    }
                    Button(T("Default")) {
                        update(node.id) { $0.color = "" }
                        save()
                    }
                } label: { Label(T("Color"), systemImage: "paintpalette") }
                Button {
                    layout.connections.removeAll { $0.fromId == node.id || $0.toId == node.id }
                    save()
                } label: { Label(T("Remove this node's links"), systemImage: "scissors") }
                if !node.isMain && node.subTaskId == nil {
                    Button(role: .destructive) {
                        layout.nodes.removeAll { $0.id == node.id }
                        layout.connections.removeAll { $0.fromId == node.id || $0.toId == node.id }
                        save()
                    } label: { Label(T("Delete node"), systemImage: "trash") }
                }
            }
    }

    private func update(_ id: String, _ change: (inout MMNode) -> Void) {
        if let i = layout.nodes.firstIndex(where: { $0.id == id }) {
            change(&layout.nodes[i])
        }
    }

    private func connect(_ from: String, _ to: String) {
        guard !layout.connections.contains(where: { ($0.fromId == from && $0.toId == to) || ($0.fromId == to && $0.toId == from) }) else { return }
        layout.connections.append(MMLink(id: newId(), fromId: from, toId: to))
        save()
    }

    private func addFree() {
        var node = MMNode(id: newId(), title: T("New node"), x: Double(-offset.width / zoom) - 95, y: Double(-offset.height / zoom) + 90)
        node.width = 190
        layout.nodes.append(node)
        if let main = layout.nodes.first(where: { $0.isMain }) {
            layout.connections.append(MMLink(id: newId(), fromId: main.id, toId: node.id))
        }
        save()
        renaming = node
    }

    private func addSubtask() {
        let text = newSubtask.trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else { return }
        _ = model.core.add(text: text, listId: "inbox", parentId: taskId)
        newSubtask = ""
        model.changed()
    }

    private func newId() -> String {
        UUID().uuidString.lowercased()
    }

    private func load() {
        guard let json = model.core.mindMap(id: taskId),
              let decoded = try? JSONDecoder().decode(MMLayout.self, from: Data(json.utf8)) else { return }
        layout = decoded
        loaded = true
    }

    /// A subtask added or renamed elsewhere shows on the map.
    private func reloadIfChanged() {
        guard dragging == nil, let json = model.core.mindMap(id: taskId),
              let decoded = try? JSONDecoder().decode(MMLayout.self, from: Data(json.utf8)) else { return }
        if decoded != layout { layout = decoded }
    }

    private func save() {
        guard loaded, let data = try? JSONEncoder().encode(layout) else { return }
        if model.core.setMindMap(id: taskId, json: String(decoding: data, as: UTF8.self)) {
            model.changed()
        }
    }
}

private struct RenameNode: View {
    @Environment(\.dismiss) private var dismiss
    @State var title: String
    let save: (String) -> Void

    var body: some View {
        SheetContainer {
            Form {
                TextField(T("Name"), text: $title).onSubmit(done)
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(T("Rename"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) { Button(T("Save"), action: done) }
            }
        }
        #if os(macOS)
        .frame(width: 360, height: 140)
        #endif
    }

    private func done() {
        save(title.trimmingCharacters(in: .whitespaces))
        dismiss()
    }
}
