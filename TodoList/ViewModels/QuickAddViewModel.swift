import SwiftUI
import CoreData

class QuickAddViewModel: ObservableObject {
    @Published var inputText: String = ""
    @Published var parsedResult: NLPResult?
    
    private let context: NSManagedObjectContext
    
    init(context: NSManagedObjectContext) {
        self.context = context
    }
    
    func processInput() {
        self.parsedResult = NLPParser.shared.parse(inputText)
    }
    
    func addTask() {
        guard !inputText.isEmpty else { return }
        
        // Reparse to be sure (or use parsedResult if up to date)
        let result = NLPParser.shared.parse(inputText)
        
        let newItem = TodoItem(context: context)
        newItem.id = UUID()
        newItem.title = result.title.isEmpty ? "New Task" : result.title
        newItem.createdDate = Date()
        newItem.isChecked = false
        newItem.priority = result.priority ?? 4 // Default to P4 (Grey)
        
        // HLC & Sync Fields
        let now = Date()
        newItem.updatedAt = now
        newItem.hlc_timestamp = HLC.shared.now()
        
        if let date = result.date {
            newItem.dueDate = date
        }
        
        // Handle Project finding/creation
        if let projectQuery = result.projectQuery {
            let request: NSFetchRequest<Project> = Project.fetchRequest()
            request.predicate = NSPredicate(format: "name ==[cd] %@", projectQuery) // Exact match preferred for creation? Or CONTAINS? NLPParser extracts exact string.
            
            do {
                let projects = try context.fetch(request)
                if let first = projects.first {
                    newItem.project = first
                } else {
                    let newProject = Project(context: context)
                    newProject.id = UUID()
                    newProject.name = projectQuery
                    newProject.viewStyle = "List"
                    newProject.isFavorite = false
                    newProject.sortOrder = 0
                    
                    // Sync fields
                    newProject.updatedAt = now
                    newProject.hlc_timestamp = HLC.shared.now() // Separate HLC tick or same? Same is fine, distinct entities.
                    
                    newItem.project = newProject
                }
            } catch {
                print("Error fetching project: \(error)")
            }
        }
        
        // Handle Labels
        for labelQuery in result.labelQueries {
            let request: NSFetchRequest<Label> = Label.fetchRequest()
            request.predicate = NSPredicate(format: "name ==[cd] %@", labelQuery)
            do {
                let foundLabels = try context.fetch(request)
                if let label = foundLabels.first {
                    newItem.addToLabels(label)
                } else {
                    let newLabel = Label(context: context)
                    newLabel.id = UUID()
                    newLabel.name = labelQuery
                    // Label sync not fully implemented in types.ts yet.
                    newItem.addToLabels(newLabel)
                }
            } catch {
                print("Error fetching label: \(error)")
            }
        }
        
        do {
            try context.save()
            // Schedule notification
            NotificationManager.shared.scheduleNotification(for: newItem)
            
            inputText = "" // Reset
            parsedResult = nil
        } catch {
            print("Failed to save task: \(error)")
        }
    }
}
