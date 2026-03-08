import Foundation
import WebKit

@MainActor
class JSBridge: ObservableObject {

    // Handle incoming messages from JS
    func handleMessage(_ body: [String: Any], webView: WKWebView?) {
        guard let name = body["name"] as? String,
              let callbackId = body["callbackId"] as? String else {
            print("[JSBridge] Invalid message format")
            return
        }

        let payload = body["body"] as? [String: Any] ?? [:]

        Task { @MainActor in
            let response: Any
            
            do {
                switch name {
                case "getTasks", "getProjects", "getSections", "getProjectGroups", "getActionLogs":
                    response = try handleGetRequest(name, payload: payload)
                case "saveTask", "saveProject", "saveSection", "saveProjectGroup", "logAction":
                    try handleSaveRequest(name, payload: payload)
                    response = ["success": true]
                case "deleteTask", "deleteProject", "deleteSection", "deleteProjectGroup":
                    try handleDeleteRequest(name, payload: payload)
                    response = ["success": true]
                case "getCloudValue":
                    if let key = payload["key"] as? String {
                        response = ["value": UserDefaults.standard.string(forKey: key) ?? ""]
                    } else {
                        response = ["error": "Missing key"]
                    }
                case "setCloudValue":
                    if let key = payload["key"] as? String, let value = payload["value"] as? String {
                        UserDefaults.standard.set(value, forKey: key)
                        response = ["success": true]
                    } else {
                        response = ["error": "Missing key or value"]
                    }
                case "saveAttachment":
                    response = try saveAttachment(payload)
                case "getAttachment":
                    response = try getAttachment(payload)
                case "addComment":
                    response = try addComment(payload)
                default:
                    response = ["error": "Unknown method: \(name)"]
                }

                self.sendResponse(callbackId: callbackId, data: response, webView: webView)

            } catch {
                print("[JSBridge] Error handling \(name): \(error)")
                self.sendResponse(callbackId: callbackId, data: ["error": error.localizedDescription], webView: webView)
            }
        }
    }

    // MARK: - GET Requests

    private func handleGetRequest(_ name: String, payload: [String: Any]) throws -> Any {
        switch name {
        case "getTasks":
            return getDataArray(forKey: "todolist_tasks_v1")
        case "getProjects":
            let projects = getDataArray(forKey: "todolist_projects_v1")
            if projects.isEmpty {
                return [[
                    "id": "inbox",
                    "name": "Inbox",
                    "color": "#808080",
                    "viewStyle": "list",
                    "isFavorite": false,
                    "updatedAt": ISO8601DateFormatter().string(from: Date()),
                    "hlc_timestamp": "0"
                ]]
            }
            return projects
        case "getSections":
            return getDataArray(forKey: "todolist_sections_v1")
        case "getProjectGroups":
            return getDataArray(forKey: "todolist_project_groups_v1")
        case "getActionLogs":
            return getDataArray(forKey: "todolist_action_logs_v1")
        default:
            throw NSError(domain: "JSBridge", code: 404, userInfo: [NSLocalizedDescriptionKey: "Unknown method: \(name)"])
        }
    }

    // MARK: - SAVE Requests

    private func handleSaveRequest(_ name: String, payload: [String: Any]) throws {
        switch name {
        case "saveTask":
            try saveDataItem(forKey: "todolist_tasks_v1", item: payload)
        case "saveProject":
            try saveDataItem(forKey: "todolist_projects_v1", item: payload)
        case "saveSection":
            try saveDataItem(forKey: "todolist_sections_v1", item: payload)
        case "saveProjectGroup":
            try saveDataItem(forKey: "todolist_project_groups_v1", item: payload)
        case "logAction":
            var log = payload
            if log["id"] == nil {
                log["id"] = UUID().uuidString
            }
            if log["timestamp"] == nil {
                log["timestamp"] = ISO8601DateFormatter().string(from: Date())
            }
            try appendToDataArray(forKey: "todolist_action_logs_v1", item: log, maxCount: 500)
        default:
            throw NSError(domain: "JSBridge", code: 404, userInfo: [NSLocalizedDescriptionKey: "Unknown method: \(name)"])
        }
    }

    // MARK: - DELETE Requests

    private func handleDeleteRequest(_ name: String, payload: [String: Any]) throws {
        guard let id = payload["id"] as? String else {
            throw NSError(domain: "JSBridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Missing id"])
        }

        switch name {
        case "deleteTask":
            try deleteDataItem(forKey: "todolist_tasks_v1", id: id)
        case "deleteProject":
            try deleteDataItem(forKey: "todolist_projects_v1", id: id)
        case "deleteSection":
            try deleteDataItem(forKey: "todolist_sections_v1", id: id)
        case "deleteProjectGroup":
            try deleteDataItem(forKey: "todolist_project_groups_v1", id: id)
        default:
            throw NSError(domain: "JSBridge", code: 404, userInfo: [NSLocalizedDescriptionKey: "Unknown method: \(name)"])
        }
    }

    // MARK: - Attachments

    private func saveAttachment(_ payload: [String: Any]) throws -> [String: String] {
        guard let data = payload["data"] as? String else {
            throw NSError(domain: "JSBridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Missing attachment data"])
        }
        
        let attachmentId = UUID().uuidString
        UserDefaults.standard.set(data, forKey: "attachment_\(attachmentId)")
        return ["id": attachmentId]
    }

    private func getAttachment(_ payload: [String: Any]) throws -> [String: String?] {
        guard let id = payload["id"] as? String else {
            throw NSError(domain: "JSBridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Missing attachment id"])
        }
        
        let data = UserDefaults.standard.string(forKey: "attachment_\(id)")
        return ["data": data]
    }

    private func addComment(_ payload: [String: Any]) throws -> [String: Any] {
        guard let taskId = payload["taskId"] as? String,
              let text = payload["text"] as? String else {
            throw NSError(domain: "JSBridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Missing taskId or text"])
        }

        var tasks = getDataArray(forKey: "todolist_tasks_v1")

        for i in 0..<tasks.count {
            if tasks[i]["id"] as? String == taskId {
                var task = tasks[i]
                var comments = task["comments"] as? [[String: Any]] ?? []

                let newComment: [String: Any] = [
                    "id": UUID().uuidString,
                    "text": text,
                    "createdAt": ISO8601DateFormatter().string(from: Date()),
                    "author": "User"
                ]
                comments.append(newComment)
                task["comments"] = comments
                tasks[i] = task
                break
            }
        }

        try saveDataArray(forKey: "todolist_tasks_v1", array: tasks)

        return [
            "id": UUID().uuidString,
            "text": text,
            "createdAt": ISO8601DateFormatter().string(from: Date()),
            "author": "User"
        ]
    }

    // MARK: - Data Helpers

    private func getDataArray(forKey key: String) -> [[String: Any]] {
        guard let data = UserDefaults.standard.data(forKey: key),
              let array = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else {
            return []
        }
        return array
    }

    private func saveDataArray(forKey key: String, array: [[String: Any]]) throws {
        let data = try JSONSerialization.data(withJSONObject: array)
        UserDefaults.standard.set(data, forKey: key)
    }

    private func saveDataItem(forKey key: String, item: [String: Any]) throws {
        guard let id = item["id"] as? String else {
            throw NSError(domain: "JSBridge", code: 400, userInfo: [NSLocalizedDescriptionKey: "Missing item id"])
        }

        var array = getDataArray(forKey: key)
        
        for i in 0..<array.count {
            if array[i]["id"] as? String == id {
                array[i] = item
                try saveDataArray(forKey: key, array: array)
                return
            }
        }
        
        array.append(item)
        try saveDataArray(forKey: key, array: array)
    }

    private func deleteDataItem(forKey key: String, id: String) throws {
        var array = getDataArray(forKey: key)
        array.removeAll { ($0["id"] as? String) == id }
        try saveDataArray(forKey: key, array: array)
    }

    private func appendToDataArray(forKey key: String, item: [String: Any], maxCount: Int) throws {
        var array = getDataArray(forKey: key)
        array.append(item)
        if array.count > maxCount {
            array = Array(array.suffix(maxCount))
        }
        try saveDataArray(forKey: key, array: array)
    }

    // MARK: - Response

    private func sendResponse(callbackId: String, data: Any, webView: WKWebView?) {
        guard let webView = webView else { return }
        do {
            let jsonData = try JSONSerialization.data(withJSONObject: data, options: [])
            if let jsonString = String(data: jsonData, encoding: .utf8) {
                let js = "if (window['callback_\(callbackId)']) { window['callback_\(callbackId)'](\(jsonString)); delete window['callback_\(callbackId)']; }"
                webView.evaluateJavaScript(js)
            }
        } catch {
            print("[JSBridge] Serialization error: \(error)")
        }
    }
}
