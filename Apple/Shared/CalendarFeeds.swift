import SwiftUI
import UniformTypeIdentifiers

/// Calendars from .ics files, shown greyed in the calendar views and read
/// again every 10 minutes. On a Mac they are the desktop app's list of
/// files (Settings → Calendars, the same paths); on iPhone the files are
/// copied into Dolisty when added.
final class CalendarFeeds: ObservableObject {
    static let shared = CalendarFeeds()

    struct Event: Decodable, Identifiable {
        var id: String?
        var title: String?
        var start: String?
        var end: String?
        var allDay: Bool?
        var location: String?
        var source: String?

        var key: String { (id ?? "") + (start ?? "") + (title ?? "") }
        /// `YYYY-MM-DD`.
        var day: String { String((start ?? "").prefix(10)) }
        /// `HH:MM`, or nil for a whole day.
        var time: String? {
            guard !(allDay ?? false), let s = start, s.count >= 16 else { return nil }
            return String(s.dropFirst(11).prefix(5))
        }
        var minutes: Int {
            guard let s = start.flatMap(stamp), let e = end.flatMap(stamp) else { return 60 }
            return max(15, Int(e.timeIntervalSince(s) / 60))
        }
    }

    @Published private(set) var events: [Event] = []
    /// Other apps' events in the calendars synced in Settings → Calendar sync.
    @Published private(set) var synced: [Event] = []
    private var loadedAt: Date?

    /// Read the synced calendars' events again (after sync brought something).
    func refreshSynced() {
        let core = AppModel.shared.core
        DispatchQueue.global(qos: .utility).async {
            let json = core.calendarSyncEvents()
            let got = (try? JSONDecoder().decode([Event].self, from: Data(json.utf8))) ?? []
            DispatchQueue.main.async { self.synced = got }
        }
    }

    /// The files (paths) the calendars come from.
    var files: [String] {
        #if os(macOS)
        return AppModel.shared.data.prefs.calendarFiles ?? []
        #else
        let dir = Self.folder
        let names = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
        return names.filter { $0.lowercased().hasSuffix(".ics") }.sorted().map { dir.appendingPathComponent($0).path }
        #endif
    }

    static var folder: URL {
        let dir = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("Dolisty/calendars", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir
    }

    func refreshIfOld() {
        refreshSynced()
        if let at = loadedAt, Date().timeIntervalSince(at) < 600 { return }
        reload()
    }

    func reload() {
        loadedAt = Date()
        let files = self.files
        let core = AppModel.shared.core
        DispatchQueue.global(qos: .utility).async {
            var all: [Event] = []
            for path in files {
                guard let text = try? String(contentsOfFile: path, encoding: .utf8) else { continue }
                let json = core.calendarEvents(text: text, source: path)
                all += (try? JSONDecoder().decode([Event].self, from: Data(json.utf8))) ?? []
            }
            DispatchQueue.main.async { self.events = all }
        }
    }

    func on(_ day: String) -> [Event] {
        events.filter { $0.day == day } + synced.filter { $0.day == day }
    }

    func add(_ url: URL) {
        #if os(macOS)
        var list = files
        if !list.contains(url.path) { list.append(url.path) }
        AppModel.shared.patchSettings(["calendarFiles": list])
        #else
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        let target = Self.folder.appendingPathComponent(url.lastPathComponent)
        try? FileManager.default.removeItem(at: target)
        try? FileManager.default.copyItem(at: url, to: target)
        #endif
        reload()
    }

    func remove(_ path: String) {
        #if os(macOS)
        AppModel.shared.patchSettings(["calendarFiles": files.filter { $0 != path }])
        #else
        try? FileManager.default.removeItem(atPath: path)
        #endif
        reload()
    }
}

private func stamp(_ s: String) -> Date? {
    let f = DateFormatter()
    f.locale = Locale(identifier: "en_US_POSIX")
    f.dateFormat = "yyyy-MM-dd'T'HH:mm:ss"
    return f.date(from: String(s.prefix(19)))
}

/// Settings → Calendars.
struct CalendarsSection: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject private var feeds = CalendarFeeds.shared
    @State private var picking = false

    var body: some View {
        let _ = model.rev
        Section {
            ForEach(feeds.files, id: \.self) { path in
                HStack {
                    Image(systemName: "calendar")
                    Text((path as NSString).lastPathComponent).lineLimit(1)
                    Spacer()
                    Button {
                        feeds.remove(path)
                    } label: { Image(systemName: "xmark.circle.fill").foregroundColor(.secondary) }
                    .buttonStyle(.plain)
                    .accessibilityLabel(T("Remove"))
                }
            }
            Button(T("Add .ics file…")) { picking = true }
        } header: {
            Text(T("Calendars"))
        } footer: {
            Text(T("Events show greyed in the calendar views, read again every 10 minutes. Export a calendar as .ics from Google, Outlook or Apple Calendar."))
        }
        .fileImporter(isPresented: $picking, allowedContentTypes: [UTType(filenameExtension: "ics") ?? .data], allowsMultipleSelection: true) { result in
            guard case .success(let urls) = result else { return }
            urls.forEach { feeds.add($0) }
        }
    }
}
