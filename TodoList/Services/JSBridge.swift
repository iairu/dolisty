import Foundation
import WebKit
import CoreData

@MainActor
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
        
        Task { @MainActor in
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
                case "getSections":
                    response = try fetchSections()
                case "saveSection":
                    try saveSection(payload)
                    response = ["success": true]
                case "deleteProject":
                    if let id = payload["id"] as? String {
                        try deleteProject(id)
                    }
                    response = ["success": true]
                case "getProjectGroups":
                    response = try fetchProjectGroups()
                case "saveProjectGroup":
                    try saveProjectGroup(payload)
                    response = ["success": true]
                case "deleteProjectGroup":
                    if let id = payload["id"] as? String {
                        try deleteProjectGroup(id)
                    }
                    response = ["success": true]
                case "logAction":
                    try saveActionLog(payload)
                    response = ["success": true]
                case "getCloudValue":
                    if let key = payload["key"] as? String {
                        response = ["value": NSUbiquitousKeyValueStore.default.string(forKey: key) ?? ""]
                    } else {
                        response = ["error": "Missing key"]
                    }
                case "setCloudValue":
                    if let key = payload["key"] as? String, let value = payload["value"] as? String {
                        NSUbiquitousKeyValueStore.default.set(value, forKey: key)
                        NSUbiquitousKeyValueStore.default.synchronize()
                        response = ["success": true]
                    } else {
                        response = ["error": "Missing key or value"]
                    }
                default:
                    response = ["error": "Unknown method: \(name)"]
                }
                
                self.sendResponse(callbackId: callbackId, data: response, webView: webView)
                
            } catch {
                print("Bridge Error: \(error)")
                self.sendResponse(callbackId: callbackId, data: ["error": error.localizedDescription], webView: webView)
            }
        }
    }
    
    // --- Restored Methods ---
    
    private func fetchTasks() throws -> [[String: Any]] {
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        let items = try context.fetch(request)
        let formatter = ISO8601DateFormatter()
        
        return items.map { item in
            var dict: [String: Any] = [
                "id": item.id?.uuidString ?? UUID().uuidString,
                "title": item.title ?? "",
                "isChecked": item.isChecked,
                "priority": Int(item.priority),
                "isRecurring": item.isRecurring,
                "kanbanOrder": item.kanbanOrder,
                "hlc_timestamp": String(item.hlc_timestamp)
            ]
            if let created = item.createdDate { dict["createdDate"] = formatter.string(from: created) }
            if let due = item.dueDate { dict["dueDate"] = formatter.string(from: due) }
            if let updated = item.updatedAt { dict["updatedAt"] = formatter.string(from: updated) }
            if let notes = item.notes { dict["notes"] = notes }
            if let rule = item.recurrenceRule { dict["recurrenceRule"] = rule }
            if let pid = item.project?.id?.uuidString { dict["projectId"] = pid }
            if let sid = item.section?.id?.uuidString { dict["sectionId"] = sid }
            if let pid = item.parent?.id?.uuidString { dict["parentId"] = pid }
            return dict
        }
    }

    private func saveTask(_ data: [String: Any]) throws {
        guard let idString = data["id"] as? String,
              let uuid = UUID(uuidString: idString),
              let title = data["title"] as? String else { return }
              
        let incomingHLC = Int64(data["hlc_timestamp"] as? String ?? "0") ?? 0
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        
        let item: TodoItem
        if let existing = try context.fetch(request).first {
             if existing.hlc_timestamp > incomingHLC { return }
             item = existing
        } else {
            item = TodoItem(context: context)
            item.id = uuid
            item.createdDate = Date()
        }
        
        item.hlc_timestamp = incomingHLC
        item.updatedAt = Date()
        item.title = title
        item.isChecked = data["isChecked"] as? Bool ?? false
        item.priority = Int16(data["priority"] as? Int ?? 4)
        item.isRecurring = data["isRecurring"] as? Bool ?? false
        item.recurrenceRule = data["recurrenceRule"] as? String
        item.kanbanOrder = Double(data["kanbanOrder"] as? Double ?? 0)
        if let notes = data["notes"] as? String { item.notes = notes }
        
        let formatter = ISO8601DateFormatter()
        if let dateStr = data["dueDate"] as? String { item.dueDate = formatter.date(from: dateStr) }
        else { item.dueDate = nil }
        
        if let pid = data["projectId"] as? String, let pUUID = UUID(uuidString: pid) {
             let pr = NSFetchRequest<Project>(entityName: "Project")
             pr.predicate = NSPredicate(format: "id == %@", pUUID as CVarArg)
             item.project = try context.fetch(pr).first
        } else { item.project = nil }
        
        if let sid = data["sectionId"] as? String, let sUUID = UUID(uuidString: sid) {
             let sr = NSFetchRequest<Section>(entityName: "Section")
             sr.predicate = NSPredicate(format: "id == %@", sUUID as CVarArg)
             item.section = try context.fetch(sr).first
        } else { item.section = nil }
        
        if let parId = data["parentId"] as? String, let parUUID = UUID(uuidString: parId) {
             let pr = NSFetchRequest<TodoItem>(entityName: "TodoItem")
             pr.predicate = NSPredicate(format: "id == %@", parUUID as CVarArg)
             item.parent = try context.fetch(pr).first
        } else { item.parent = nil }

        saveContext()
    }

    private func deleteTask(_ id: String) throws {
        guard let uuid = UUID(uuidString: id) else { return }
        let request = NSFetchRequest<TodoItem>(entityName: "TodoItem")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        if let item = try context.fetch(request).first {
            context.delete(item)
            saveContext()
        }
    }

    private func fetchProjects() throws -> [[String: Any]] {
        let request = NSFetchRequest<Project>(entityName: "Project")
        let projects = try context.fetch(request)
        return projects.map { p in
            [
                "id": p.id?.uuidString ?? UUID().uuidString,
                "name": p.name ?? "Untitled",
                "color": p.color ?? "#808080",
                "viewStyle": p.viewStyle ?? "list",
                "isFavorite": p.isFavorite,
                "hlc_timestamp": String(p.hlc_timestamp)
            ]
        }
    }

    private func sendResponse(callbackId: String, data: Any, webView: WKWebView?) {
        guard let webView = webView else { return }
        do {
            let jsonData = try JSONSerialization.data(withJSONObject: data, options: [])
            if let jsonString = String(data: jsonData, encoding: .utf8) {
                // Match the callback pattern expected by NativeIOSAdapter in Adapter.ts
                // The web code uses: window['callback_' + callbackId](response)
                let js = "if (window['callback_\(callbackId)']) { window['callback_\(callbackId)'](\(jsonString)); delete window['callback_\(callbackId)']; }"
                webView.evaluateJavaScript(js)
            }
        } catch {
            print("Serialization error: \(error)")
        }
    }

    private func saveProject(_ data: [String: Any]) throws {
         // ... (existing saveProject implementation) ...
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
    
    private func deleteProject(_ id: String) throws {
        guard let uuid = UUID(uuidString: id) else { return }
        let request = NSFetchRequest<Project>(entityName: "Project")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        if let project = try context.fetch(request).first {
            context.delete(project)
            saveContext()
        }
    }
    
    private func fetchProjectGroups() throws -> [[String: Any]] {
        if let data = NSUbiquitousKeyValueStore.default.data(forKey: "project_groups") ?? UserDefaults.standard.data(forKey: "project_groups"),
           let groups = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] {
            return groups
        }
        return []
    }
    
    private func saveProjectGroup(_ data: [String: Any]) throws {
        var groups = try fetchProjectGroups()
        guard let id = data["id"] as? String else { return }
        
        let incomingHLC = Int64(data["hlc_timestamp"] as? String ?? "0") ?? 0
        
        if let index = groups.firstIndex(where: { $0["id"] as? String == id }) {
            let existingHLC = Int64(groups[index]["hlc_timestamp"] as? String ?? "0") ?? 0
            if existingHLC > incomingHLC { return }
            groups[index] = data
        } else {
            groups.append(data)
        }
        
        if let encoded = try? JSONSerialization.data(withJSONObject: groups) {
            NSUbiquitousKeyValueStore.default.set(encoded, forKey: "project_groups")
            NSUbiquitousKeyValueStore.default.synchronize()
            UserDefaults.standard.set(encoded, forKey: "project_groups")
        }
    }
    
    private func deleteProjectGroup(_ id: String) throws {
        var groups = try fetchProjectGroups()
        groups.removeAll { $0["id"] as? String == id }
        if let encoded = try? JSONSerialization.data(withJSONObject: groups) {
            NSUbiquitousKeyValueStore.default.set(encoded, forKey: "project_groups")
            NSUbiquitousKeyValueStore.default.synchronize()
            UserDefaults.standard.set(encoded, forKey: "project_groups")
        }
    }
    
    private func fetchSections() throws -> [[String: Any]] {
        let request = NSFetchRequest<Section>(entityName: "Section")
        request.sortDescriptors = [NSSortDescriptor(keyPath: \Section.sortOrder, ascending: true)]
        
        let sections = try context.fetch(request)
        return sections.map { section in
            var dict: [String: Any] = [
                "id": section.id?.uuidString ?? UUID().uuidString,
                "name": section.name ?? "",
                "sortOrder": Int(section.sortOrder),
                "hlc_timestamp": String(section.hlc_timestamp)
            ]
            if let pid = section.project?.id?.uuidString {
                dict["projectId"] = pid
            }
            return dict
        }
    }
    
    private func saveSection(_ data: [String: Any]) throws {
        guard let idString = data["id"] as? String,
              let uuid = UUID(uuidString: idString),
              let name = data["name"] as? String,
              let projectId = data["projectId"] as? String else {
            return
        }
        
        let incomingHLC = Int64(data["hlc_timestamp"] as? String ?? "0") ?? 0
        
        let request = NSFetchRequest<Section>(entityName: "Section")
        request.predicate = NSPredicate(format: "id == %@", uuid as CVarArg)
        
        let section: Section
        if let existing = try context.fetch(request).first {
            if existing.hlc_timestamp > incomingHLC { return }
            section = existing
        } else {
            section = Section(context: context)
            section.id = uuid
        }
        
        section.hlc_timestamp = incomingHLC
        section.updatedAt = Date()
        
        section.name = name
        section.sortOrder = Int16(data["sortOrder"] as? Int ?? 0)
        
        // Relationship
        if let pid = data["projectId"] as? String, let pUUID = UUID(uuidString: pid) {
             let pReq: NSFetchRequest<Project> = Project.fetchRequest()
             pReq.predicate = NSPredicate(format: "id == %@", pUUID as CVarArg)
             section.project = try context.fetch(pReq).first
        } else {
             section.project = nil
        }
        
        saveContext()
    }
    
    private func fetchActionLogs() throws -> [[String: Any]] {
        if let data = NSUbiquitousKeyValueStore.default.data(forKey: "action_logs") ?? UserDefaults.standard.data(forKey: "action_logs"),
           let logs = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] {
            return logs
        }
        return []
    }
    
    private func saveActionLog(_ data: [String: Any]) throws {
        var logs = try fetchActionLogs()
        var entry = data
        
        // Ensure ID and Timestamp exist if not provided by JS
        if entry["id"] == nil {
            entry["id"] = UUID().uuidString
        }
        if entry["timestamp"] == nil {
            let formatter = ISO8601DateFormatter()
            entry["timestamp"] = formatter.string(from: Date())
        }
        
        logs.append(entry)
        
        // Keep last 500 entries to match WebAdapter and avoid bloat
        if logs.count > 500 {
            logs = Array(logs.suffix(500))
        }
        
        if let encoded = try? JSONSerialization.data(withJSONObject: logs) {
            NSUbiquitousKeyValueStore.default.set(encoded, forKey: "action_logs")
            NSUbiquitousKeyValueStore.default.synchronize()
            UserDefaults.standard.set(encoded, forKey: "action_logs")
        }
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
