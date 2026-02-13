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
            // Global search if project is nil? Or search within Inbox?
            // TodoList behavior: Search is usually global.
            // If we are in "Inbox" view, commonly users expect to search Inbox.
            // BUT, usually Search is a top level mode.
            // Let's implement: Search filters the CURRENT list. 
            predicates.append(NSPredicate(format: "title CONTAINS[cd] %@", searchText))
        }
        
        let compoundPredicate = NSCompoundPredicate(andPredicateWithSubpredicates: predicates)
        
        _items = FetchRequest(
            entity: TodoItem.entity(),
            sortDescriptors: [NSSortDescriptor(keyPath: \TodoItem.priority, ascending: false)],
            predicate: compoundPredicate
        )
    }
    
    var body: some View {
        Group {
            if items.isEmpty {
                EmptyStateView(title: "No tasks found", systemImage: "checkmark.circle")
            } else {
                List {
                    ForEach(items) { item in
                         // Only show top-level items (no parent) in the main list
                         if item.parent == nil {
                             #if os(macOS)
                             LazyTaskNode(task: item)
                             #else
                             NavigationLink(destination: TaskDetailView(task: item)) {
                                 TaskRow(task: item)
                             }
                             #endif
                         }
                    }
                }
            }
        }
        .navigationTitle(project?.name ?? "Inbox")
    }
}
