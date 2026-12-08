import SwiftUI

/// Quick add: type or speak "Call Anna tomorrow 9am p1 #Work"; the chips
/// show what Dolisty reads before it is added.
struct QuickAddBar: View {
    @Environment(AppModel.self) private var model
    let listId: String
    let parentId: String?
    @Binding var text: String
    @StateObject private var voice = Voice()
    @FocusState private var focused: Bool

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
                                .background(Color.brand.opacity(0.12), in: Capsule())
                        }
                    }
                }
            }
            HStack(spacing: 8) {
                TextField(
                    voice.listening ? L("listening") : L(parentId == nil ? "quick_add_hint" : "add_subtask_hint"),
                    text: $text
                )
                .textFieldStyle(.roundedBorder)
                .focused($focused)
                .submitLabel(.done)
                .onSubmit(submit)
                Button(action: toggleVoice) {
                    Image(systemName: voice.listening ? "stop.circle.fill" : "mic")
                        .font(.title3)
                        .foregroundStyle(voice.listening ? Color.brand : Color.secondary)
                }
                .accessibilityLabel(L("voice"))
                Button(action: submit) {
                    Image(systemName: "arrow.up.circle.fill").font(.title2)
                }
                .disabled(text.trimmingCharacters(in: .whitespaces).isEmpty)
                .accessibilityLabel(L("add"))
            }
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(.bar)
        .onDisappear { voice.stop() }
    }

    private func submit() {
        guard !text.trimmingCharacters(in: .whitespaces).isEmpty else { return }
        _ = model.core.add(text: text, listId: listId, parentId: parentId)
        text = ""
        model.changed()
    }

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
                if let heard { text = join(normaliseSpoken(text: heard)) }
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
}
