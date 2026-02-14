import Foundation
import WebKit
import CoreData

class JSBridge: ObservableObject {
    let context = PersistenceController.shared.container.viewContext
    
    // Handle incoming messages from JS
    func handleMessage(_ body: [String: Any], webView: WKWebView?) {
        guard let name = body["name"] as? String,
              let callbackId = body["callbackId"] as? String else {
            print("Invalid message format")
            return
        }
        
        let payload = body["body"] as? [String: Any] ?? [:]
        
        Task {
            let response: Any
            do {
                switch name {
                case "getTasks":
                    response = try fetchTasks()
                case "saveTask":
                    try saveTask(payload)
                    response = ["success": true]
                case "deleteTask":
                    if let id = payload["id"] as? String {
                        try deleteTask(id)
                    }
                    response = ["success": true]
                case "getProjects":
                    response = try fetchProjects()
                case "saveProject":
                    try saveProject(payload)
                    response = ["success": true]
                default:
                    response = ["error": "Unknown method: \(name)"]
                }
                
                await sendResponse(callbackId: callbackId, data: response, webView: webView)
                
            } catch {
                print("Bridge Error: \(error)")
                await sendResponse(callbackId: callbackId, data: ["error": error.localizedDescription], webView: webView)
            }
        }
    }
    
    // Send response back to JS
    @MainActor
    private func sendResponse(callbackId: String, data: Any, webView: WKWebView?) {
        guard let webView = webView else { return }
        
        do {
            let jsonData = try JSONSerialization.data(withJSONObject: data, options: [])
            if let jsonString = String(data: jsonData, encoding: .utf8) {
                let script = "if(window['callback_\(callbackId)']) window['callback_\(callbackId)'](\(jsonString));"
                webView.evaluateJavaScript(script)
            }
        } catch {
            print("Failed to serialize response: \(error)")
        }
    }
    
    // MARK: - Core Data Operations
    
    private func fetchTasks() throws -> [[String: Any]] {
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.sortDescriptors = [NSSortDescriptor(keyPath: \TodoItem.createdDate, ascending: true)]
        
        let items = try context.fetch(request)
        return items.map { item in
            var dict: [String: Any] = [
                "id": item.id?.uuidString ?? UUID().uuidString,
                "title": item.title ?? "",
                "isChecked": item.isChecked,
                "priority": Int(item.priority),
                "isRecurring": item.isRecurring,
                "kanbanOrder": item.kanbanOrder
            ]
            
            if let created = item.createdDate {
                dict["createdDate"] = ISO8601DateFormatter().string(from: created)
            }
            if let due = item.dueDate {
                dict["dueDate"] = ISO8601DateFormatter().string(from: due)
            }
            if let notes = item.notes {
                dict["notes"] = notes
            }
            if let rule = item.recurrenceRule {
                dict["recurrenceRule"] = rule
            }
            
            return dict
        }
    }
    
    private func saveTask(_ data: [String: Any]) throws {
        guard let idString = data["id"] as? String,
              let uuid = UUID(uuidString: idString),
              let title = data["title"] as? String else {
            throw NSError(domain: "Bridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Invalid task data"])
        }
        
        // Find existing or create new
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        
        let item: TodoItem
        if let existing = try context.fetch(request).first {
            item = existing
        } else {
            item = TodoItem(context: context)
            item.id = uuid
            item.createdDate = Date()
        }
        
        item.title = title
        item.notes = data["notes"] as? String
        item.isChecked = data["isChecked"] as? Bool ?? false
        item.priority = Int16(data["priority"] as? Int ?? 4)
        item.isRecurring = data["isRecurring"] as? Bool ?? false
        item.recurrenceRule = data["recurrenceRule"] as? String
        item.kanbanOrder = data["kanbanOrder"] as? Double ?? 0.0
        
        saveContext()
    }
    
    private func deleteTask(_ idString: String) throws {
        guard let uuid = UUID(uuidString: idString) else { return }
        
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        
        if let item = try context.fetch(request).first {
            context.delete(item)
            saveContext()
        }
    }
    
    private func fetchProjects() throws -> [[String: Any]] {
        let request = NSFetchRequest<Project>(entityName: "Project")
        request.sortDescriptors = [NSSortDescriptor(keyPath: \Project.name, ascending: true)]
        
        let projects = try context.fetch(request)
        return projects.map { project in
             [
                "id": project.id?.uuidString ?? UUID().uuidString,
                "name": project.name ?? "Untitled",
                "color": project.color ?? "#000000",
                "viewStyle": project.viewStyle ?? "list",
                "isFavorite": project.isFavorite
            ]
        }
    }
    
    private func saveProject(_ data: [String: Any]) throws {
         // Similar to saveTask implementation
         guard let idString = data["id"] as? String,
               let uuid = UUID(uuidString: idString),
               let name = data["name"] as? String else {
             return
         }
         
         let request = NSFetchRequest<Project>(entityName: "Project")
         request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
         
         let project: Project
         if let existing = try context.fetch(request).first {
             project = existing
         } else {
             project = Project(context: context)
             project.id = uuid
         }
         
         project.name = name
         project.color = data["color"] as? String
         project.viewStyle = data["viewStyle"] as? String
         project.isFavorite = data["isFavorite"] as? Bool ?? false
         
         saveContext()
    }
    
    private func saveContext() {
        if context.hasChanges {
            do {
                try context.save()
            } catch {
                print("Core Data Save Error: \(error)")
            }
        }
    }
}
