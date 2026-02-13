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
        
        if let date = result.date {
            newItem.dueDate = date
        }
        
        // Handle Project finding/creation
        if let projectQuery = result.projectQuery {
            // Fetch request logic to find project by name
            let request: NSFetchRequest<Project> = Project.fetchRequest()
            request.predicate = NSPredicate(format: "name CONTAINS[cd] %@", projectQuery)
            
            do {
                let projects = try context.fetch(request)
                if let first = projects.first {
                    newItem.project = first
                } else {
                    // Create new project if not found? Or just ignore?
                    // TodoList usually suggests creating. For now, let's create it to be friendly.
                    let newProject = Project(context: context)
                    newProject.id = UUID()
                    newProject.name = projectQuery
                    newProject.viewStyle = "List"
                    newItem.project = newProject
                }
            } catch {
                print("Error fetching project: \(error)")
            }
        } else {
             // Assign to "Inbox" if no project specified.
             // Implemented later: fetch Inbox project.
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
