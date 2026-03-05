import SwiftUI
import CoreData

struct KanbanBoardView: View {
    @ObservedObject var project: Project
    @Environment(\.managedObjectContext) private var viewContext
    
    @FetchRequest(
        sortDescriptors: [NSSortDescriptor(keyPath: \Section.sortOrder, ascending: true)],
        animation: .default)
    private var sections: FetchedResults<Section>
    
    @State private var isAddingSection = false
    @State private var newSectionName = ""
    @FocusState private var isFieldFocused: Bool
    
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
                
                // Add Section Button or Input
                if isAddingSection {
                    VStack(spacing: 8) {
                        TextField("Section Name", text: $newSectionName)
                            .textFieldStyle(.roundedBorder)
                            .focused($isFieldFocused)
                            .frame(width: 200)
                            .onSubmit {
                                saveNewSection()
                            }
                        
                        HStack {
                            Button("Add") {
                                saveNewSection()
                            }
                            .buttonStyle(.borderedProminent)
                            
                            Button("Cancel") {
                                cancelAdding()
                            }
                            .buttonStyle(.bordered)
                        }
                    }
                    .padding()
                    .background(Color.gray.opacity(0.1))
                    .cornerRadius(8)
                    .onAppear {
                        isFieldFocused = true
                    }
                } else {
                    Button(action: { isAddingSection = true }) {
                        SwiftUI.Label("Add Section", systemImage: "plus")
                            .frame(width: 200, height: 50)
                            .background(Color.gray.opacity(0.1))
                            .cornerRadius(8)
                    }
                }
            }
            .padding()
        }
        .navigationTitle(project.name ?? "Board")
    }
    
    private func saveNewSection() {
        let trimmedName = newSectionName.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedName.isEmpty else {
            cancelAdding()
            return
        }
        
        let newSection = Section(context: viewContext)
        newSection.id = UUID()
        newSection.name = trimmedName
        newSection.project = project
        newSection.sortOrder = Int16(sections.count)
        
        PersistenceController.shared.save(context: viewContext)
        
        cancelAdding()
    }
    
    private func cancelAdding() {
        isAddingSection = false
        newSectionName = ""
    }
}
