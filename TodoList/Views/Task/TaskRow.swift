import SwiftUI

struct TaskRow: View {
    @ObservedObject var task: TodoItem
    @Environment(\.managedObjectContext) private var viewContext
    
    var body: some View {
        HStack {
            // Priority/Checkbox
            Button(action: toggleCompletion) {
                Image(systemName: task.isChecked ? "checkmark.circle.fill" : "circle")
                    .foregroundColor(priorityColor(task.priority))
            }
            .buttonStyle(PlainButtonStyle())
            
            VStack(alignment: .leading) {
                Text(task.title ?? "Untitled")
                    .strikethrough(task.isChecked)
                    .foregroundColor(task.isChecked ? .gray : .primary)
                
                if let date = task.dueDate {
                    Text(date, style: .date)
                        .font(.caption)
                        .foregroundColor(date < Date() ? .red : .gray)
                }
            }
            
            Spacer()
            
            if let project = task.project {
                Text(project.name ?? "")
                    .font(.caption2)
                    .foregroundColor(.gray)
            }
        }
        .padding(.vertical, 4)
    }
    
    private func toggleCompletion() {
        task.isChecked.toggle()
        try? viewContext.save()
    }
    
    private func priorityColor(_ p: Int16) -> Color {
        switch p {
        case 4: return .red
        case 3: return .orange
        case 2: return .blue
        default: return .gray
        }
    }
}
