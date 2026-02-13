import SwiftUI
import CoreData
import UniformTypeIdentifiers

struct KanbanColumn: View {
    let title: String
    let project: Project
    let section: Section?
    @Environment(\.managedObjectContext) private var viewContext
    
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
                            .onDrag {
                                if let id = task.id?.uuidString {
                                    return NSItemProvider(object: id as NSString)
                                }
                                return NSItemProvider()
                            }
                    }
                }
                .frame(minHeight: 100) // Drop target area
            }
        }
        .frame(width: 280)
        .padding()
        .background(Color.gray.opacity(0.1)) // Light background for column
        .cornerRadius(12)
        .onDrop(of: [UTType.text], delegate: KanbanDropDelegate(targetSection: section, project: project, context: viewContext))
    }
}

struct KanbanCard: View {
    @ObservedObject var task: TodoItem
    
    var body: some View {
        VStack(alignment: .leading) {
            Text(task.title ?? "Untitled")
                .font(.body)
                .strikethrough(task.isChecked)
                .foregroundColor(task.isChecked ? .gray : .primary)
            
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

struct KanbanDropDelegate: DropDelegate {
    let targetSection: Section?
    let project: Project
    let context: NSManagedObjectContext
    
    func performDrop(info: DropInfo) -> Bool {
        guard let itemProvider = info.itemProviders(for: [UTType.text]).first else { return false }
        
        itemProvider.loadItem(forTypeIdentifier: UTType.text.identifier, options: nil) { (item, error) in
            DispatchQueue.main.async {
                guard let data = item as? Data,
                      let uuidString = String(data: data, encoding: .utf8),
                      let uuid = UUID(uuidString: uuidString) else { return }
                
                // Fetch the task by ID? 
                // Since we store UUID string, we need to find the task.
                // Better approach: Pass persistent ID uri if possible, but UUID is fine for now.
                
                let request = TodoItem.fetchRequest()
                request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
                
                do {
                    let results = try context.fetch(request)
                    if let task = results.first {
                        // Update section
                        task.section = targetSection
                        task.kanbanOrder = Date().timeIntervalSince1970 // Move to end
                        try context.save()
                        HapticManager.shared.impact(style: .medium)
                    }
                } catch {
                    print("Error dropping task: \(error)")
                }
            }
        }
        return true
    }
}
