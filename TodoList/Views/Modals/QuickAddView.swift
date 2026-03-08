import SwiftUI

struct QuickAddView: View {
    @Environment(\.dismiss) private var dismiss
    
    var body: some View {
        VStack(spacing: 16) {
            Text("Quick Add")
                .font(.headline)
            
            Text("Use the main window to add tasks")
                .foregroundColor(.secondary)
            
            Button("Close") {
                dismiss()
            }
            .keyboardShortcut(.defaultAction)
        }
        .padding()
        .frame(width: 300, height: 150)
    }
}
