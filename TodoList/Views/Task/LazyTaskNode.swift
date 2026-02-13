import SwiftUI

struct LazyTaskNode: View {
    @ObservedObject var task: TodoItem
    @State private var isExpanded: Bool = true // Default expanded?
    
    var body: some View {
        // If task has children, use DisclosureGroup
        if !task.childrenSorted.isEmpty {
            DisclosureGroup(isExpanded: $isExpanded) {
                ForEach(task.childrenSorted) { child in
                    LazyTaskNode(task: child)
                        .padding(.leading, 16) // Indent children
                }
            } label: {
                NavigationLink(destination: TaskDetailView(task: task)) {
                    TaskRow(task: task)
                }
            }
        } else {
            // Leaf node
            NavigationLink(destination: TaskDetailView(task: task)) {
                TaskRow(task: task)
            }
        }
    }
}
