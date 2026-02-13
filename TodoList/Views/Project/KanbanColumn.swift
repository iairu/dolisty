import SwiftUI
import CoreData

struct KanbanColumn: View {
    let title: String
    let project: Project
    let section: Section?
    
    @FetchRequest var tasks: FetchedResults<TodoItem>
    
    init(title: String, project: Project, section: Section?) {
        self.title = title
        self.project = project
        self.section = section
        
        let predicate: NSPredicate
        if let section = section {
            predicate = NSPredicate(format: "project == %@ AND section == %@", project, section)
        } else {
            // No Section
            predicate = NSPredicate(format: "project == %@ AND section == nil", project)
        }
        
        _tasks = FetchRequest(
            entity: TodoItem.entity(),
            sortDescriptors: [NSSortDescriptor(keyPath: \TodoItem.kanbanOrder, ascending: true)],
            predicate: predicate
        )
    }
    
    var body: some View {
        VStack(alignment: .leading) {
            Text(title)
                .font(.headline)
                .padding(.bottom, 8)
            
            ScrollView {
                LazyVStack(spacing: 8) {
                    ForEach(tasks) { task in
                        KanbanCard(task: task)
                    }
                }
            }
        }
        .frame(width: 280)
        .padding()
        .background(Color.gray.opacity(0.1)) // Light background for column
        .cornerRadius(12)
    }
}

struct KanbanCard: View {
    @ObservedObject var task: TodoItem
    
    var body: some View {
        VStack(alignment: .leading) {
            Text(task.title ?? "Untitled")
                .font(.body)
                .strikethrough(task.isChecked)
            
            if let date = task.dueDate {
                Text(date, style: .date)
                    .font(.caption)
                    .foregroundColor(.secondary)
            }
        }
        .padding()
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Color.white) // Card background
        .cornerRadius(8)
        .shadow(radius: 2)
    }
}
