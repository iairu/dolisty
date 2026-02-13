import SwiftUI

struct CheckboxView: View {
    @Binding var isChecked: Bool
    let priority: Int16
    let action: () -> Void
    
    var body: some View {
        Button(action: {
            withAnimation(.spring()) {
                isChecked.toggle()
                if isChecked {
                    HapticManager.shared.notification(type: .success)
                } else {
                    HapticManager.shared.impact(style: .light)
                }
            }
            // Delay action slightly to allow animation to play
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) {
                action()
            }
        }) {
            ZStack {
                Circle()
                    .stroke(priorityColor, lineWidth: 2)
                    .frame(width: 24, height: 24)
                
                if isChecked {
                    Circle()
                        .fill(priorityColor)
                        .frame(width: 16, height: 16)
                    
                    Image(systemName: "checkmark")
                        .font(.system(size: 10, weight: .bold))
                        .foregroundColor(.white)
                }
            }
        }
        .buttonStyle(PlainButtonStyle())
    }
    
    private var priorityColor: Color {
        switch priority {
        case 4: return .todolistRed
        case 3: return .todolistOrange
        case 2: return .todolistBlue
        default: return .gray
        }
    }
}
