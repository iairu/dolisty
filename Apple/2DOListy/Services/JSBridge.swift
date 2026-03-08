import Foundation
import WebKit

@MainActor
class JSBridge: ObservableObject {
    func handleMessage(_ body: [String: Any], webView: WKWebView?) {
        guard let name = body["name"] as? String,
              let callbackId = body["callbackId"] as? String else { return }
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
                    let key = payload["key"] as? String ?? ""
                    response = ["value": UserDefaults.standard.string(forKey: key) ?? ""]
                case "setCloudValue":
                    if let key = payload["key"] as? String, let value = payload["value"] as? String {
                        UserDefaults.standard.set(value, forKey: key)
                        response = ["success": true]
                    } else { response = ["error": "Missing key or value"] }
                default: response = ["error": "Unknown method: \(name)"]
                }
                self.sendResponse(callbackId: callbackId, data: response, webView: webView)
            } catch {
                self.sendResponse(callbackId: callbackId, data: ["error": error.localizedDescription], webView: webView)
            }
        }
    }

    private func handleGetRequest(_ name: String, payload: [String: Any]) throws -> Any {
        let key = "todolist_" + name.replacingOccurrences(of: "get", with: "").lowercased() + "_v1"
        return getDataArray(forKey: key)
    }

    private func handleSaveRequest(_ name: String, payload: [String: Any]) throws {
        let key = "todolist_" + name.replacingOccurrences(of: "save", with: "").lowercased() + "s_v1"
        try saveDataItem(forKey: key, item: payload)
    }

    private func handleDeleteRequest(_ name: String, payload: [String: Any]) throws {
        let key = "todolist_" + name.replacingOccurrences(of: "delete", with: "").lowercased() + "s_v1"
        guard let id = payload["id"] as? String else { throw NSError(domain: "JSBridge", code: 400, userInfo: nil) }
        try deleteDataItem(forKey: key, id: id)
    }

    private func getDataArray(forKey key: String) -> [[String: Any]] {
        guard let data = UserDefaults.standard.data(forKey: key),
              let array = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else { return [] }
        return array
    }

    private func saveDataArray(forKey key: String, array: [[String: Any]]) throws {
        let data = try JSONSerialization.data(withJSONObject: array)
        UserDefaults.standard.set(data, forKey: key)
    }

    private func saveDataItem(forKey key: String, item: [String: Any]) throws {
        guard let id = item["id"] as? String else { throw NSError(domain: "JSBridge", code: 400, userInfo: nil) }
        var array = getDataArray(forKey: key)
        if let idx = array.firstIndex(where: { $0["id"] as? String == id }) { array[idx] = item } else { array.append(item) }
        try saveDataArray(forKey: key, array: array)
    }

    private func deleteDataItem(forKey key: String, id: String) throws {
        var array = getDataArray(forKey: key)
        array.removeAll { ($0["id"] as? String) == id }
        try saveDataArray(forKey: key, array: array)
    }

    private func sendResponse(callbackId: String, data: Any, webView: WKWebView?) {
        guard let webView = webView else { return }
        do {
            let jsonData = try JSONSerialization.data(withJSONObject: data, options: [])
            if let jsonString = String(data: jsonData, encoding: .utf8) {
                let js = "if (window['callback_\(callbackId)']) { window['callback_\(callbackId)'](\(jsonString)); delete window['callback_\(callbackId)']; }"
                webView.evaluateJavaScript(js)
            }
        } catch { print("[JSBridge] Serialization error: \(error)") }
    }
}
