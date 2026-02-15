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
                "kanbanOrder": item.kanbanOrder,
                "hlc_timestamp": String(item.hlc_timestamp), // Send as string to avoid precision loss in JS? JS handles 53-bit integers. Int64 fits? No, Int64 is 64-bit. JS Number is Double.
                // Web uses string for HLC usually to be safe.
            ]
            
            if let created = item.createdDate {
                dict["createdDate"] = ISO8601DateFormatter().string(from: created)
            }
            if let due = item.dueDate {
                dict["dueDate"] = ISO8601DateFormatter().string(from: due)
            }
            if let updated = item.updatedAt {
                dict["updatedAt"] = ISO8601DateFormatter().string(from: updated)
            }
            if let notes = item.notes {
                dict["notes"] = notes
            }
            if let rule = item.recurrenceRule {
                dict["recurrenceRule"] = rule
            }
            if let pid = item.project?.id?.uuidString {
                dict["projectId"] = pid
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
        
        // Incoming HLC
        let incomingHLC = Int64(data["hlc_timestamp"] as? String ?? "0") ?? 0
        
        // Find existing or create new
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        
        let item: TodoItem
        var isNew = false
        
        if let existing = try context.fetch(request).first {
             // Conflict Resolution: LWW based on HLC
             if existing.hlc_timestamp > incomingHLC {
                 print("Native version is newer (Native: \(existing.hlc_timestamp), Incoming: \(incomingHLC)). Ignoring update.")
                 return
             }
            item = existing
        } else {
            item = TodoItem(context: context)
            item.id = uuid
            item.createdDate = Date()
            isNew = true
        }
        
        // Update HLC
        // We accept the incoming HLC as the new state version. 
        // We should also tick our local HLC to ensure we are causally linked?
        // Actually, if we just accept the state, we accept the HLC.
        // But if we merge, we might generate a new HLC. 
        // Here we assume "Full Object Replacement" from Web, so we take incoming HLC.
        item.hlc_timestamp = incomingHLC
        item.updatedAt = Date() // Local modify time? Or incoming? Incoming usually.
        // Using local time for 'updatedAt' reflects when it was persisted here.
        
        item.title = title
        item.notes = data["notes"] as? String
        item.isChecked = data["isChecked"] as? Bool ?? false
        item.priority = Int16(data["priority"] as? Int ?? 4)
        item.isRecurring = data["isRecurring"] as? Bool ?? false
        item.recurrenceRule = data["recurrenceRule"] as? String
        item.kanbanOrder = data["kanbanOrder"] as? Double ?? 0.0
        
        // Handle dates
        let formatter = ISO8601DateFormatter()
        if let dueStr = data["dueDate"] as? String, let date = formatter.date(from: dueStr) {
            item.dueDate = date
        } else {
            item.dueDate = nil
        }
        
        // Handle Project Rel
        if let pid = data["projectId"] as? String, let pUUID = UUID(uuidString: pid) {
             let pReq: NSFetchRequest<Project> = Project.fetchRequest()
             pReq.predicate = NSPredicate(format: "id == %@", pUUID as CVarArg)
             if let p = try context.fetch(pReq).first {
                 item.project = p
             }
        }
        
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
                "isFavorite": project.isFavorite,
                "hlc_timestamp": String(project.hlc_timestamp)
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
         
         let incomingHLC = Int64(data["hlc_timestamp"] as? String ?? "0") ?? 0
         
         let request = NSFetchRequest<Project>(entityName: "Project")
         request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
         
         let project: Project
         if let existing = try context.fetch(request).first {
             if existing.hlc_timestamp > incomingHLC { return }
             project = existing
         } else {
             project = Project(context: context)
             project.id = uuid
         }
         
         project.hlc_timestamp = incomingHLC
         project.updatedAt = Date()
         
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
