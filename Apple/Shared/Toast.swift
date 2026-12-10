import SwiftUI

/// Short messages ("Done. Back Monday.") at the bottom of the window.
struct ToastOverlay: ViewModifier {
    @ObservedObject var model: AppModel

    func body(content: Content) -> some View {
        content
            .overlay(alignment: .bottom) {
                if let text = model.message {
                    Text(text)
                        .font(.callout)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 16)
                        .padding(.vertical, 10)
                        .glassCapsule()
                        .padding(.horizontal, 24)
                        .padding(.bottom, 96)
                        .transition(.move(edge: .bottom).combined(with: .opacity))
                        .onTapGesture { model.message = nil }
                        .task(id: text) {
                            try? await Task.sleep(nanoseconds: 3_000_000_000)
                            withAnimation { model.message = nil }
                        }
                }
            }
            .animation(.default, value: model.message)
    }
}

extension View {
    func toasts(_ model: AppModel) -> some View { modifier(ToastOverlay(model: model)) }
}
