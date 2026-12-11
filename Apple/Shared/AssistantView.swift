import SwiftUI

/// The assistant: a chat with a model in Ollama, on this computer or
/// another one on the network. Its suggested tasks ("+ ") and changes
/// ("/done t3") come with Add and Apply buttons; nothing changes until
/// pressed, unless Settings allow it. Nothing leaves your network.
final class Assistant: ObservableObject {
    static let shared = Assistant()

    struct Message: Identifiable {
        let id = UUID()
        let role: String
        var text: String
        var applied: Set<Int> = []
    }

    @Published var messages: [Message] = []
    @Published var models: [String] = []
    @Published var model = UserDefaults.standard.string(forKey: "assistant.model") ?? ""
    @Published var status: String?
    @Published var busy = false
    @Published var address = ""
    private var task: URLSessionDataTask?

    /// The addresses tried, in order: the one in Settings, then this device.
    func candidates() -> [String] {
        let typed = AppModel.shared.data.prefs.assistant?.url ?? ""
        var out: [String] = []
        if !typed.trimmingCharacters(in: .whitespaces).isEmpty {
            var u = typed.trimmingCharacters(in: .whitespaces)
            if !u.contains("://") { u = "http://" + u }
            if URL(string: u)?.port == nil, !u.hasSuffix(":11434") { u += ":11434" }
            out.append(u)
        }
        out.append("http://127.0.0.1:11434")
        out.append("http://localhost:11434")
        return out
    }

    func find() {
        status = T("Looking for Ollama…")
        models = []
        probe(candidates())
    }

    private func probe(_ left: [String]) {
        guard let url = left.first, let tags = URL(string: url + "/api/tags") else {
            DispatchQueue.main.async { self.status = T("Ollama is not running, or could not be reached.") }
            return
        }
        var request = URLRequest(url: tags)
        request.timeoutInterval = 3
        URLSession.shared.dataTask(with: request) { data, response, _ in
            struct Tags: Decodable {
                struct Model: Decodable { let name: String }
                let models: [Model]?
            }
            guard (response as? HTTPURLResponse)?.statusCode == 200, let data = data,
                  let decoded = try? JSONDecoder().decode(Tags.self, from: data) else {
                self.probe(Array(left.dropFirst()))
                return
            }
            let names = (decoded.models ?? []).map { $0.name }
            DispatchQueue.main.async {
                self.address = url
                self.models = names
                if !names.contains(self.model) { self.model = names.first ?? "" }
                self.status = names.isEmpty ? T("Download one in a terminal, for example: ollama pull llama3.2") : nil
            }
        }.resume()
    }

    func newChat() {
        stop()
        messages = []
        AppModel.shared.core.assistantReset()
    }

    func stop() {
        task?.cancel()
        task = nil
        busy = false
    }

    func send(_ text: String) {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, !model.isEmpty, let url = URL(string: address + "/api/chat") else { return }
        UserDefaults.standard.set(model, forKey: "assistant.model")
        let app = AppModel.shared
        let share = app.data.prefs.assistant?.shareTasks ?? true
        let brief = app.core.assistantBrief(shareTasks: share, openTask: app.selectedTask ?? app.sheetTask)
        messages.append(Message(role: "user", text: trimmed))
        var history: [[String: String]] = [["role": "system", "content": brief]]
        history += messages.map { ["role": $0.role, "content": $0.text] }
        messages.append(Message(role: "assistant", text: ""))
        let body: [String: Any] = ["model": model, "messages": history, "stream": false]
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = try? JSONSerialization.data(withJSONObject: body)
        request.timeoutInterval = 600
        busy = true
        task = URLSession.shared.dataTask(with: request) { data, response, error in
            struct Reply: Decodable {
                struct Msg: Decodable { let content: String }
                let message: Msg?
                let error: String?
            }
            let reply = data.flatMap { try? JSONDecoder().decode(Reply.self, from: $0) }
            DispatchQueue.main.async {
                self.busy = false
                guard let i = self.messages.indices.last else { return }
                if let text = reply?.message?.content {
                    self.messages[i].text = text
                    if app.data.prefs.assistant?.autoApply ?? false { self.applyAll(i) }
                } else if (error as? URLError)?.code == .cancelled {
                    self.messages[i].text = T("Stopped.")
                } else {
                    self.messages[i].text = reply?.error ?? T("Ollama is not running, or could not be reached.")
                }
            }
        }
        task?.resume()
    }

    func apply(_ message: Int, _ line: AssistantLine) {
        let app = AppModel.shared
        if app.core.assistantApply(line: line.text) {
            messages[message].applied.insert(Int(line.line))
            app.changed()
        }
    }

    func applyAll(_ message: Int) {
        for line in AppModel.shared.core.assistantLines(answer: messages[message].text) where line.ok && !messages[message].applied.contains(Int(line.line)) {
            apply(message, line)
        }
    }
}

struct AssistantView: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject private var assistant = Assistant.shared
    @State private var typed = ""

    var body: some View {
        VStack(spacing: 0) {
            header
            Divider()
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(alignment: .leading, spacing: 12) {
                        if assistant.messages.isEmpty {
                            starters
                        }
                        ForEach(Array(assistant.messages.enumerated()), id: \.element.id) { i, m in
                            bubble(i, m)
                        }
                        Color.clear.frame(height: 1).id("end")
                    }
                    .padding(12)
                }
                .onChange(of: assistant.messages.count) { _ in proxy.scrollTo("end") }
            }
            Divider()
            HStack(alignment: .bottom, spacing: 8) {
                TextField(assistant.models.isEmpty ? T("Waiting for Ollama…") : T("Ask anything. Enter sends, Shift+Enter adds a line."), text: $typed)
                    .textFieldStyle(.roundedBorder)
                    .onSubmit(send)
                    .disabled(assistant.models.isEmpty)
                if assistant.busy {
                    Button(T("Stop")) { assistant.stop() }
                } else {
                    Button(T("Send"), action: send)
                        .buttonStyle(.borderedProminent)
                        .disabled(typed.trimmingCharacters(in: .whitespaces).isEmpty || assistant.models.isEmpty)
                }
            }
            .padding(10)
        }
        .navigationTitle(T("Assistant"))
        .onAppear { if assistant.models.isEmpty { assistant.find() } }
    }

    private var header: some View {
        HStack {
            if !assistant.models.isEmpty {
                Picker(T("Model"), selection: $assistant.model) {
                    ForEach(assistant.models, id: \.self) { Text($0).tag($0) }
                }
                .frame(maxWidth: 260)
            }
            if let status = assistant.status {
                Text(status).font(.callout).foregroundColor(.secondary)
            }
            Spacer()
            Button { assistant.find() } label: { Image(systemName: "arrow.clockwise") }
                .help(T("Look for Ollama and its models again"))
                .accessibilityLabel(T("Refresh"))
            Button(T("New chat")) { assistant.newChat() }
                .help(T("Start the conversation over"))
        }
        .buttonStyle(.borderless)
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
    }

    private var starters: some View {
        VStack(alignment: .leading, spacing: 8) {
            ForEach([T("Plan my day"), T("What is overdue or due soon?"), T("Break the open task into subtasks"), T("Reschedule what is overdue")], id: \.self) { s in
                Button(s) {
                    typed = s
                    send()
                }
                .buttonStyle(.bordered)
                .disabled(assistant.models.isEmpty)
            }
        }
    }

    @ViewBuilder private func bubble(_ i: Int, _ m: Assistant.Message) -> some View {
        let mine = m.role == "user"
        VStack(alignment: mine ? .trailing : .leading, spacing: 6) {
            if m.text.isEmpty && assistant.busy {
                ProgressView().padding(8)
            } else {
                MarkdownText(text: m.text)
                    .padding(10)
                    .background(RoundedRectangle(cornerRadius: 12).fill(mine ? Color.brand.opacity(0.14) : Color.secondary.opacity(0.10)))
            }
            if !mine {
                let lines = model.core.assistantLines(answer: m.text)
                ForEach(lines, id: \.line) { line in
                    let done = m.applied.contains(Int(line.line))
                    let adds = line.text.trimmingCharacters(in: .whitespaces).hasPrefix("+") || line.text.contains("+ ")
                    HStack {
                        Text(line.describe)
                            .font(.callout)
                            .foregroundColor(line.ok ? .primary : .secondary)
                            .lineLimit(2)
                        Spacer()
                        Button(done ? (adds ? T("Added") : T("Applied")) : (adds ? T("Add") : T("Apply"))) {
                            assistant.apply(i, line)
                        }
                        .disabled(done || !line.ok)
                        .help(adds ? T("Add this task to the Inbox") : T("Make this change; Undo takes it back"))
                    }
                    .padding(.horizontal, 8)
                }
                if lines.filter({ $0.ok }).count > 1 {
                    Button(T("Apply all")) { assistant.applyAll(i) }
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: mine ? .trailing : .leading)
    }

    private func send() {
        let text = typed
        typed = ""
        assistant.send(text)
    }
}

/// Settings → Assistant.
struct AssistantSection: View {
    @EnvironmentObject private var model: AppModel
    @State private var url = ""
    @State private var loaded = false

    var body: some View {
        let a = model.data.prefs.assistant
        Section(T("Assistant")) {
            TextField(T("Ollama address"), text: $url, prompt: Text(T("Automatic")))
                .plainInput(url: true)
                .onSubmit {
                    patch(["url": url.trimmingCharacters(in: .whitespaces)])
                    Assistant.shared.find()
                }
            Toggle(T("Tell the model about my open tasks, so it can plan with them"), isOn: Binding(get: { a?.shareTasks ?? true }, set: { patch(["shareTasks": $0]) }))
            Toggle(T("Apply the assistant's changes without asking (Undo still takes them back)"), isOn: Binding(get: { a?.autoApply ?? false }, set: { patch(["autoApply": $0]) }))
        }
        .onAppear {
            if !loaded {
                url = a?.url ?? ""
                loaded = true
            }
        }
    }

    /// The assistant settings are one object; keep the other fields.
    private func patch(_ fields: [String: Any]) {
        let a = model.data.prefs.assistant
        var all: [String: Any] = ["url": a?.url ?? "", "model": a?.model ?? "", "shareTasks": a?.shareTasks ?? true, "autoApply": a?.autoApply ?? false, "open": a?.open ?? false]
        if let width = a?.width { all["width"] = width }
        for (k, v) in fields { all[k] = v }
        model.patchSettings(["assistant": all])
    }
}
