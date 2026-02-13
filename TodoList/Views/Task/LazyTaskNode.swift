import SwiftUI

struct LazyTaskNode: View {
    @ObservedObject var task: TodoItem
    @State private var isExpanded: Bool = true // Default expanded?
    
    var body: some View {
        let content = Group {
             if !task.childrenSorted.isEmpty {
                 DisclosureGroup(isExpanded: $isExpanded) {
                     ForEach(task.childrenSorted) { child in
                         LazyTaskNode(task: child)
                             .padding(.leading, 16)
                     }
                 } label: {
                     NavigationLink(destination: TaskDetailView(task: task)) {
                         TaskRow(task: task)
                     }
                 }
             } else {
                 NavigationLink(destination: TaskDetailView(task: task)) {
                     TaskRow(task: task)
                 }
             }
        }
        
        return content
            .onDrag {
                NSItemProvider(object: (task.id?.uuidString ?? "") as NSString)
            }
            .onDrop(of: ["public.text"], isTargeted: nil) { providers in
                guard let provider = providers.first else { return false }
                
                provider.loadObject(ofClass: NSString.self) { string, error in
                    guard let uuidString = string as? String,
                          let uuid = UUID(uuidString: uuidString),
                          uuid != task.id else { return } // Prevent self-drop
                    
                    DispatchQueue.main.async {
                        // Find the dragged task
                        let context = task.managedObjectContext
                        let fetchRequest = TodoItem.fetchRequest()
                        fetchRequest.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
                        
                        if let draggedTask = try? context?.fetch(fetchRequest).first {
                            // Check for circular reference (if task is a descendant of draggedTask)
                            if !isDescendant(node: task, potentialAncestor: draggedTask) {
                                draggedTask.parent = task
                                try? context?.save()
                                HapticManager.shared.notification(type: .success)
                            } else {
                                HapticManager.shared.notification(type: .error)
                            }
                        }
                    }
                }
                return true
            }
    }
    
    private func isDescendant(node: TodoItem, potentialAncestor: TodoItem) -> Bool {
        var current: TodoItem? = node
        while let p = current {
            if p == potentialAncestor { return true }
            current = p.parent
        }
        return false
    }
}
