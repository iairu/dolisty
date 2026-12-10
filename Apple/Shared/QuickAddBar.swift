import SwiftUI

/// Quick add: type (or, on iPhone, speak) "Call Anna tomorrow 9am p1
/// #Work"; the chips show what Dolisty reads before it is added.
struct QuickAddBar: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    let parentId: String?
    @Binding var text: String
    @FocusState private var focused: Bool
    #if os(iOS)
    @StateObject private var voice = Voice()
    #endif

    var body: some View {
        let chips = text.trimmingCharacters(in: .whitespaces).isEmpty ? [] : model.core.preview(text: text)
        VStack(alignment: .leading, spacing: 6) {
            if !chips.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(chips, id: \.self) { chip in
                            Text(chip)
                                .font(.caption)
                                .padding(.horizontal, 8)
                                .padding(.vertical, 4)
                                .chipBackground()
                        }
                    }
                    .padding(.vertical, 2)
                }
            }
            HStack(spacing: 8) {
                TextField(placeholder, text: $text, prompt: Text(placeholder))
                    // In a form (a task's subtasks) the hint shows inside the
                    // field, not as a label beside it.
                    .labelsHidden()
                    .textFieldStyle(.roundedBorder)
                    .focused($focused)
                    .submitLabel(.done)
                    .onSubmit(submit)
                #if os(iOS)
                Button(action: toggleVoice) {
                    Image(systemName: voice.listening ? "stop.circle.fill" : "mic")
                        .font(.title3)
                        .foregroundColor(voice.listening ? .brand : .secondary)
                }
                .accessibilityLabel(L("voice"))
                #endif
                Button(action: submit) {
                    Image(systemName: "arrow.up.circle.fill")
                        .font(.title2)
                        .foregroundColor(.brand)
                }
                .buttonStyle(.plain)
                // ⌘↩ for the list's quick add only: the task pane's subtask
                // field is on screen at the same time.
                .submitShortcut(parentId == nil)
                .disabled(text.trimmingCharacters(in: .whitespaces).isEmpty)
                .accessibilityLabel(L("add"))
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .glassBar()
        .onReceive(NotificationCenter.default.publisher(for: .dolistyNewTask)) { _ in
            if parentId == nil { focused = true }
        }
        #if os(iOS)
        .onDisappear { voice.stop() }
        #endif
    }

    private var placeholder: String {
        #if os(iOS)
        if voice.listening { return L("listening") }
        #endif
        return L(parentId == nil ? "quick_add_hint" : "add_subtask_hint")
    }

    private func submit() {
        guard !text.trimmingCharacters(in: .whitespaces).isEmpty else { return }
        _ = model.core.add(text: text, listId: listId, parentId: parentId)
        text = ""
        model.changed()
    }

    #if os(iOS)
    private func toggleVoice() {
        if voice.listening {
            voice.finish()
            return
        }
        let before = text.trimmingCharacters(in: .whitespaces)
        let join = { (heard: String) in [before, heard].filter { !$0.isEmpty }.joined(separator: " ") }
        voice.start(
            partial: { text = join($0) },
            done: { heard in
                if let heard = heard { text = join(normaliseSpoken(text: heard)) }
            },
            failed: { failure in
                switch failure {
                case .denied: model.toast(L("mic_denied"))
                case .unavailable: model.toast(L("voice_unavailable"))
                case .notOnDevice: model.toast(L("voice_not_on_device"))
                case .failed: model.toast(L("voice_failed"))
                }
            }
        )
    }
    #endif
}

private extension View {
    @ViewBuilder func submitShortcut(_ on: Bool) -> some View {
        if on { self.keyboardShortcut(.return, modifiers: .command) } else { self }
    }
}

extension Notification.Name {
    /// File → New Task (⌘N) on the Mac: focus quick add.
    static let dolistyNewTask = Notification.Name("dolisty.newTask")
}
