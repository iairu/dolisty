import SwiftUI
import CoreData

struct ProjectListView: View {
    let project: Project?
    
    @FetchRequest(
        sortDescriptors: [NSSortDescriptor(keyPath: \TodoItem.priority, ascending: false)],
        animation: .default)
    private var items: FetchedResults<TodoItem>
    
    init(project: Project?, searchText: String = "") {
        self.project = project
        
        var predicates: [NSPredicate] = []
        
        if let project = project {
            predicates.append(NSPredicate(format: "project == %@", project))
        } else if searchText.isEmpty {
            // Only apply "Inbox" filter if NOT searching globally. 
            // If searching globally (and project is nil), we want all tasks.
            // But here "project == nil" means "Inbox View". 
            // If we want global search, we might need a different view or logic.
            // Let's assume if project is nil AND text is empty -> Inbox.
            // If project is nil AND text is NOT empty -> Global Search.
            predicates.append(NSPredicate(format: "project == nil"))
        }
        
        if !searchText.isEmpty {
            let tokens = searchText.components(separatedBy: .whitespacesAndNewlines).filter { !$0.isEmpty }
            var tokenPredicates: [NSPredicate] = []
            
            for token in tokens {
                let titleMatch = NSPredicate(format: "title CONTAINS[cd] %@", token)
                // Assuming 'notes' attribute exists on TodoItem as per usage in TaskDetailView
                let notesMatch = NSPredicate(format: "notes CONTAINS[cd] %@", token)
                let orPredicate = NSCompoundPredicate(orPredicateWithSubpredicates: [titleMatch, notesMatch])
                tokenPredicates.append(orPredicate)
            }
            
            if !tokenPredicates.isEmpty {
                 let searchPredicate = NSCompoundPredicate(andPredicateWithSubpredicates: tokenPredicates)
                 predicates.append(searchPredicate)
            }
        }
        
        let compoundPredicate = NSCompoundPredicate(andPredicateWithSubpredicates: predicates)
        
        _items = FetchRequest(
            entity: TodoItem.entity(),
            sortDescriptors: [NSSortDescriptor(keyPath: \TodoItem.priority, ascending: false)],
            predicate: compoundPredicate
        )
    }
    
    var body: some View {
        ZStack {
            if items.isEmpty {
                EmptyStateView(title: "No tasks found", systemImage: "checkmark.circle")
            } else {
                List {
                    ForEach(items) { item in
                         // Only show top-level items (no parent) in the main list
                         if item.parent == nil {
                             #if os(iOS)
                             NavigationLink(destination: TaskDetailView(task: item)) {
                                 TaskRow(task: item)
                                     .swipeActions(edge: .leading) {
                                         Button {
                                             item.isChecked.toggle()
                                             try? item.managedObjectContext?.save()
                                             // Haptics will be added next
                                         } label: {
                                             SwiftUI.Label("Complete", systemImage: "checkmark")
                                         }
                                         .tint(.green)
                                     }
                                     .swipeActions(edge: .trailing) {
                                         Button(role: .destructive) {
                                             item.managedObjectContext?.delete(item)
                                             try? item.managedObjectContext?.save()
                                         } label: {
                                             SwiftUI.Label("Delete", systemImage: "trash")
                                         }
                                         
                                         Button {
                                             // Reschedule logic (simplified for now: +1 day)
                                             if let date = item.dueDate {
                                                 item.dueDate = Calendar.current.date(byAdding: .day, value: 1, to: date)
                                             } else {
                                                  item.dueDate = Date().addingTimeInterval(86400)
                                             }
                                             try? item.managedObjectContext?.save()
                                         } label: {
                                             SwiftUI.Label("Reschedule", systemImage: "calendar")
                                         }
                                         .tint(.orange)
                                     }
                             }
                             #else
                             LazyTaskNode(task: item)
                             #endif
                         }
                    }
                }
                .onDrop(of: ["public.text"], isTargeted: nil) { providers in
                    guard let provider = providers.first else { return false }
                    
                    provider.loadObject(ofClass: NSString.self) { string, error in
                        guard let uuidString = string as? String,
                              let uuid = UUID(uuidString: uuidString) else { return }
                        
                        DispatchQueue.main.async {
                            let context = PersistenceController.shared.container.viewContext
                            let fetchRequest = TodoItem.fetchRequest()
                            fetchRequest.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
                            
                            if let draggedTask = try? context.fetch(fetchRequest).first {
                                if draggedTask.parent != nil {
                                    draggedTask.parent = nil
                                    try? context.save()
                                    HapticManager.shared.notification(type: .success)
                                }
                            }
                        }
                    }
                    return true
                }
            }
            }

        .navigationTitle(project?.name ?? "Inbox")
    }
}
