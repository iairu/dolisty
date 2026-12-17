import Foundation
import SwiftUI

/// A text from the desktop app's translations, by its English wording
/// (the same catalogs as Windows, Linux and the web app): T("Rename tag").
func T(_ english: String) -> String {
    if let hit = translations[english] { return hit }
    let value = AppModel.shared.core.translate(key: english)
    translations[english] = value
    return value
}

/// With `{slots}`: T("{count} open", ["count": "3"]).
func T(_ english: String, _ args: [String: String]) -> String {
    var out = T(english)
    for (key, value) in args {
        out = out.replacingOccurrences(of: "{" + key + "}", with: value)
    }
    return out
}

/// A plural text by its English forms: TN("{n} task", "{n} tasks", 3).
func TN(_ one: String, _ other: String, _ n: Int) -> String {
    AppModel.shared.core.translateN(one: one, other: other, n: Int64(n))
}

private var translations: [String: String] = [:]

// The data as the screens read it: Dolisty's JSON (data.json), decoded
// once per change. Every field is optional so that newer data from
// another device still reads.

struct DData: Decodable {
    var tasks: [DTask]?
    var projects: [DProject]?
    var projectGroups: [DGroup]?
    var sections: [DSection]?
    var filters: [DFilter]?
    var habits: [DHabit]?
    var focusSessions: [DFocus]?
    var templates: [DTemplate]?
    var actionLogs: [DLog]?
    var unlockedAchievements: [String]?
    var settings: DSettings?

    static let empty = DData()

    /// The settings, with the desktop's defaults where a field is missing.
    var prefs: DSettings { settings ?? DSettings() }
}

/// The settings the Apple apps read (Settings in model.rs).
struct DSettings: Decodable {
    var theme: String?
    var lastLightTheme: String?
    var lastDarkTheme: String?
    var fontSize: String?
    var compactMode: Bool?
    var gameMode: Bool?
    var sparkles: Bool?
    var animations: Bool?
    var confirmDelete: Bool?
    var completionSound: Bool?
    var notificationSound: Bool?
    var defaultView: String?
    var defaultSort: String?
    var defaultGroupBy: String?
    var firstDayOfWeek: Int?
    var showCompleted: Bool?
    var focusMinutes: Int?
    var breakMinutes: Int?
    var planDayPrompt: Bool?
    var calendarFiles: [String]?
    var icsExport: String?
    var calendarColour: String?
    var globalHotkey: String?
    var closeToTray: Bool?
    var assistant: DAssistant?

    var focusLength: Int { max(1, focusMinutes ?? 25) }
    var breakLength: Int { max(1, breakMinutes ?? 5) }
}

struct DAssistant: Decodable {
    var open: Bool?
    var width: Double?
    var url: String?
    var model: String?
    var shareTasks: Bool?
    var autoApply: Bool?
}

struct DTask: Decodable, Identifiable {
    var id: String
    var title: String?
    var notes: String?
    var isChecked: Bool?
    var priority: Int?
    var dueDate: String?
    var dueTime: String?
    var projectId: String?
    var sectionId: String?
    var parentId: String?
    var tags: [String]?
    var attachments: [String]?
    var comments: [DComment]?
    var deadline: String?
    var duration: Int?
    var kanbanOrder: Double?
    var completedAt: String?
    var createdDate: String?
    var someday: Bool?
}

struct DComment: Decodable, Identifiable, Hashable {
    var id: String
    var text: String?
    var createdAt: String?
    var author: String?
}

struct DProject: Decodable, Identifiable {
    var id: String
    var name: String?
    var color: String?
    var viewStyle: String?
    var isFavorite: Bool?
    var parentId: String?
    var sortOrder: Double?
}

struct DGroup: Decodable, Identifiable {
    var id: String
    var name: String?
    var isCollapsed: Bool?
    var sortOrder: Double?
}

struct DSection: Decodable, Identifiable {
    var id: String
    var name: String?
    var projectId: String?
    var sortOrder: Double?
}

struct DFilter: Decodable, Identifiable {
    var id: String
    var name: String?
    var query: String?
    var color: String?
    var sortOrder: Double?
}

struct DHabit: Decodable, Identifiable {
    var id: String
    var name: String?
    var color: String?
    var daysOfWeek: [Int]?
    var done: [String]?
    var archived: Bool?
    var sortOrder: Double?
}

struct DFocus: Decodable, Identifiable {
    var id: String
    var taskId: String?
    var taskName: String?
    var startedAt: String?
    var minutes: Int?
}

struct DTemplate: Decodable, Identifiable {
    var id: String
    var name: String?
    var kind: String?
}

struct DLog: Decodable, Identifiable {
    var id: String
    var taskId: String?
    var actionType: String?
    var timestamp: String?
    var taskName: String?
    var projectName: String?
    var fieldChanged: String?
}

extension DData {
    func project(_ id: String?) -> DProject? {
        guard let id = id else { return nil }
        return projects?.first { $0.id == id }
    }

    func task(_ id: String?) -> DTask? {
        guard let id = id else { return nil }
        return tasks?.first { $0.id == id }
    }

    func sections(of project: String?) -> [DSection] {
        guard let project = project else { return [] }
        return (sections ?? []).filter { $0.projectId == project }.sorted { ($0.sortOrder ?? 0) < ($1.sortOrder ?? 0) }
    }

    /// Groups in their order, Default first, from the core (the desktop's rules).
    var orderedGroups: [DGroup] {
        let known = projectGroups ?? []
        return AppModel.shared.core.projectGroups().map { g in
            DGroup(id: g.id, name: g.name, isCollapsed: known.first { $0.id == g.id }?.isCollapsed ?? false,
                   sortOrder: known.first { $0.id == g.id }?.sortOrder)
        }
    }

    /// A group's projects in order; those of an unknown group are in Default.
    func projects(in group: String) -> [DProject] {
        guard let ids = AppModel.shared.core.projectGroups().first(where: { $0.id == group })?.projectIds else { return [] }
        let all = projects ?? []
        return ids.compactMap { id in all.first { $0.id == id } }
    }

    var orderedFilters: [DFilter] {
        (filters ?? []).sorted { ($0.sortOrder ?? 0) < ($1.sortOrder ?? 0) }
    }
}

extension AppModel {
    /// The data at this revision (decoded again after a change).
    var data: DData {
        if let cached = dataCache, cached.rev == rev { return cached.data }
        let json = core.dataJson()
        let decoded = (try? JSONDecoder().decode(DData.self, from: Data(json.utf8))) ?? .empty
        dataCache = (rev, decoded)
        return decoded
    }

    /// Add a record (task, project, group, section, filter, habit, focus,
    /// template) with these fields; `label` names it in the undo list.
    @discardableResult
    func create(_ kind: String, _ fields: [String: Any], label: String) -> String? {
        let id = core.createRecord(kind: kind, json: jsonText(fields), label: label)
        if id != nil { changed() }
        return id
    }

    /// Change some fields of a record. NSNull() clears a field.
    @discardableResult
    func patch(_ kind: String, _ id: String, _ fields: [String: Any], label: String) -> Bool {
        let ok = core.patchRecord(kind: kind, id: id, json: jsonText(fields), label: label)
        if ok { changed() }
        return ok
    }

    @discardableResult
    func remove(_ kind: String, _ id: String, label: String) -> Bool {
        let ok = core.deleteRecord(kind: kind, id: id, label: label)
        if ok {
            if kind == "project", selectedList == "project:" + id { selectedList = "inbox" }
            if kind == "filter", selectedList == "filter:" + id { selectedList = "today" }
            changed()
        }
        return ok
    }

    func patchSettings(_ fields: [String: Any]) {
        if core.patchSettings(json: jsonText(fields)) { changed() }
    }

    // MARK: Colour by project or priority (one switch for every view)

    /// The open list's tasks are coloured by priority rather than by
    /// project, as on the desktop. Each list keeps its own choice; one
    /// never chosen follows the `calendarColour` setting.
    var colourByPriority: Bool { ListLook.colour(selectedList ?? "", model: self) == "priority" }

    /// A task's colour in the calendar and on the timeline: its priority's,
    /// or its project's (grey outside any project).
    func taskColour(priority: UInt8, projectColor: String) -> Color {
        if colourByPriority { return .priority(priority) }
        return Color(hex: projectColor.isEmpty ? "#6B6163" : projectColor)
    }

    /// The checkbox ring's color in the list, on the board and in the
    /// matrix: none (grey) outside any project, or without a priority.
    func checkColour(_ row: TaskRow) -> Color? {
        if colourByPriority { return row.priority < 4 ? .priority(row.priority) : nil }
        return row.projectColor.isEmpty ? nil : Color(hex: row.projectColor)
    }

    func undo() {
        if let what = core.undo() {
            toast(T("Undone: {label}.", ["label": what]))
            changed()
        }
    }

    func redo() {
        if let what = core.redo() {
            toast(T("Redone: {label}.", ["label": what]))
            changed()
        }
    }
}

func jsonText(_ fields: [String: Any]) -> String {
    guard JSONSerialization.isValidJSONObject(fields),
          let data = try? JSONSerialization.data(withJSONObject: fields)
    else { return "{}" }
    return String(decoding: data, as: UTF8.self)
}

/// Per-list view choices, kept on this device: list, board, calendar,
/// matrix or timeline, grouping, sorting, completed tasks and colours. A
/// project's list/board choice is its own (synced). Completed tasks and
/// colours follow the settings until a list picks its own.
struct ListLook: Equatable {
    var mode: String
    var group: String
    var sort: String
    var showCompleted: Bool
    /// `project` or `priority`.
    var colour: String

    var board: Bool { mode == "board" }

    static let modes = ["list", "board", "calendar", "matrix", "timeline"]

    static func of(_ listId: String, model: AppModel) -> ListLook {
        let defaults = UserDefaults.standard
        let stored = defaults.dictionary(forKey: "look." + listId) as? [String: String] ?? [:]
        let prefs = model.data.prefs
        var group = stored["group"] ?? ListLook.defaultGroup(listId, prefs: prefs)
        if group.isEmpty { group = "none" }
        var mode = stored["mode"] ?? prefs.defaultView ?? "list"
        if !modes.contains(mode) { mode = "list" }
        if listId.hasPrefix("project:") {
            let id = String(listId.dropFirst("project:".count))
            let style = model.data.project(id)?.viewStyle
            if style == "board" {
                mode = "board"
            } else if mode == "board" {
                mode = "list"
            }
        }
        let showCompleted: Bool
        switch stored["completed"] {
        case "1": showCompleted = true
        case "0": showCompleted = false
        default: showCompleted = model.core.preferences().showCompleted
        }
        return ListLook(
            mode: mode, group: group, sort: stored["sort"] ?? prefs.defaultSort ?? "default",
            showCompleted: showCompleted, colour: colour(listId, model: model)
        )
    }

    /// What colours a list's tasks, read on its own (it is asked for every row).
    static func colour(_ listId: String, model: AppModel) -> String {
        let stored = UserDefaults.standard.dictionary(forKey: "look." + listId) as? [String: String] ?? [:]
        if let c = stored["colour"], c == "priority" || c == "project" { return c }
        return model.data.prefs.calendarColour ?? "project"
    }

    func save(_ listId: String, model: AppModel) {
        UserDefaults.standard.set(
            ["mode": mode, "group": group, "sort": sort, "completed": showCompleted ? "1" : "0", "colour": colour],
            forKey: "look." + listId
        )
        if listId.hasPrefix("project:"), mode == "list" || mode == "board" {
            let id = String(listId.dropFirst("project:".count))
            if (model.data.project(id)?.viewStyle == "board") != board {
                model.patch("project", id, ["viewStyle": board ? "board" : "list"], label: T("View"))
            }
        }
    }

    static func defaultGroup(_ listId: String, prefs: DSettings) -> String {
        if listId.hasPrefix("project:") { return "section" }
        switch listId {
        case "inbox", "someday": return "none"
        default: return prefs.defaultGroupBy ?? "date"
        }
    }

    /// What a board's columns are: a project's sections, otherwise the
    /// list's grouping (by priority when it has none).
    var boardGroup: String {
        switch group {
        case "none", "section", "name": return "priority"
        default: return group
        }
    }
}

/// GitHub Issues is where people get help: "Get help" opens the issue
/// chooser (bug, idea, question), "Submit feedback" a new feedback issue
/// with the version field filled in, like "0.5.7 on iPhone".
enum Support {
    static let getHelp = URL(string: "https://github.com/iairu/dolisty/issues/new/choose")!

    static func feedback(version: String) -> URL {
        #if os(macOS)
        let platform = "Mac"
        #else
        let platform = UIDevice.current.userInterfaceIdiom == .pad ? "iPad" : "iPhone"
        #endif
        var c = URLComponents(string: "https://github.com/iairu/dolisty/issues/new")!
        c.queryItems = [
            URLQueryItem(name: "template", value: "feedback.yml"),
            URLQueryItem(name: "version", value: "\(version) on \(platform)"),
        ]
        return c.url ?? getHelp
    }
}
