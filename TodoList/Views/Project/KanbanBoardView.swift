import SwiftUI
import CoreData

struct KanbanBoardView: View {
    @ObservedObject var project: Project
    
    @FetchRequest(
        sortDescriptors: [NSSortDescriptor(keyPath: \Section.sortOrder, ascending: true)],
        animation: .default)
    private var sections: FetchedResults<Section>
    
    init(project: Project) {
        self.project = project
        _sections = FetchRequest(
            entity: Section.entity(),
            sortDescriptors: [NSSortDescriptor(keyPath: \Section.sortOrder, ascending: true)],
            predicate: NSPredicate(format: "project == %@", project)
        )
    }
    
    var body: some View {
        ScrollView(.horizontal, showsIndicators: true) {
            HStack(alignment: .top, spacing: 16) {
                // "No Section" Column (Implicit)
                KanbanColumn(title: "No Section", project: project, section: nil)
                
                // Explicit Sections
                ForEach(sections) { section in
                    KanbanColumn(title: section.name ?? "Untitled", project: project, section: section)
                }
                
                // Add Section Button
                Button(action: addSection) {
                    SwiftUI.Label("Add Section", systemImage: "plus")
                        .frame(width: 200, height: 50)
                        .background(Color.gray.opacity(0.1))
                        .cornerRadius(8)
                }
            }
            .padding()
        }
        .navigationTitle(project.name ?? "Board")
    }
    
    private func addSection() {
        let newSection = Section(context: project.managedObjectContext!)
        newSection.id = UUID()
        newSection.name = "New Section"
        newSection.project = project
        newSection.sortOrder = Int16(sections.count)
    }
}
