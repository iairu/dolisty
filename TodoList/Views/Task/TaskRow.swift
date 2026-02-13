import SwiftUI

struct TaskRow: View {
    @ObservedObject var task: TodoItem
    @Environment(\.managedObjectContext) private var viewContext
    
    var body: some View {
        HStack {
            // Priority/Checkbox
            CheckboxView(isChecked: $task.isChecked, priority: task.priority) {
                try? viewContext.save()
            }
            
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
}
