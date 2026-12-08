import SwiftUI
import UniformTypeIdentifiers
import UserNotifications

struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @State private var code = ""
    @State private var deviceName = ""
    @State private var newPeer = ""
    @State private var reminderTime = ""
    @State private var tick = 0
    @State private var exporting = false
    @State private var importing = false
    @State private var notificationsAllowed = true

    var body: some View {
        let _ = (model.rev, tick)
        let prefs = model.core.preferences()
        let sync = model.core.syncInfo()
        Form {
            Section(L("reminders")) {
                Toggle(L("notifications"), isOn: Binding(
                    get: { prefs.notifications },
                    set: { on in var p = prefs; p.notifications = on; model.core.setPreferences(prefs: p); model.changed() }
                ))
                if !notificationsAllowed {
                    Button(L("allow_notifications")) {
                        if let url = URL(string: UIApplication.openSettingsURLString) { UIApplication.shared.open(url) }
                    }
                }
                TextField(L("default_reminder_time"), text: $reminderTime)
                    .keyboardType(.numbersAndPunctuation)
                    .submitLabel(.done)
                    .onSubmit {
                        var p = prefs
                        p.defaultReminderTime = reminderTime
                        model.core.setPreferences(prefs: p)
                        reminderTime = model.core.preferences().defaultReminderTime
                        model.changed()
                    }
            }
            Section(L("lists")) {
                Toggle(L("show_completed"), isOn: Binding(
                    get: { prefs.showCompleted },
                    set: { on in var p = prefs; p.showCompleted = on; model.core.setPreferences(prefs: p); model.changed() }
                ))
                Toggle(L("game_mode"), isOn: Binding(
                    get: { prefs.gameMode },
                    set: { on in var p = prefs; p.gameMode = on; model.core.setPreferences(prefs: p); model.changed() }
                ))
            }
            Section {
                Toggle(L("sync_on"), isOn: Binding(get: { sync.enabled }, set: { save(enabled: $0, peers: sync.peers) }))
                TextField(L("sync_code"), text: $code)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .submitLabel(.done)
                    .onSubmit { save(enabled: sync.enabled, peers: sync.peers) }
                if !code.isEmpty && !sync.codeOk {
                    Text(L("code_short")).font(.footnote).foregroundStyle(.red)
                }
                HStack {
                    Button(L("new_code")) {
                        code = model.core.newSyncCode()
                        save(enabled: sync.enabled, peers: sync.peers)
                    }
                    Spacer()
                    Button(L("sync_now")) {
                        save(enabled: sync.enabled, peers: sync.peers)
                        model.core.syncNow()
                    }
                }
                .buttonStyle(.borderless)
                TextField(L("device_name"), text: $deviceName)
                    .submitLabel(.done)
                    .onSubmit { save(enabled: sync.enabled, peers: sync.peers) }
            } header: {
                Text(L("sync"))
            } footer: {
                Text(L("sync_explain"))
            }
            Section {
                ForEach(sync.peers, id: \.self) { peer in
                    Text(peer)
                }
                .onDelete { idx in
                    var peers = sync.peers
                    peers.remove(atOffsets: idx)
                    save(enabled: sync.enabled, peers: peers)
                }
                TextField("192.168.1.20", text: $newPeer)
                    .keyboardType(.numbersAndPunctuation)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .submitLabel(.done)
                    .onSubmit {
                        let peer = newPeer.trimmingCharacters(in: .whitespaces)
                        if !peer.isEmpty { save(enabled: sync.enabled, peers: sync.peers + [peer]) }
                        newPeer = ""
                    }
                if sync.enabled {
                    if let address = sync.address {
                        Text(L("this_phone_at", address)).font(.footnote)
                    }
                    if let error = sync.error { Text(error).foregroundStyle(.red) }
                    if sync.devices.isEmpty {
                        Text(L("looking")).font(.footnote).foregroundStyle(.secondary)
                    }
                    ForEach(sync.devices, id: \.address) { d in
                        Text("\(d.name): \(d.error ?? d.lastSync ?? "…")")
                            .font(.footnote)
                            .foregroundStyle(d.error == nil ? Color.primary : Color.red)
                    }
                }
            } header: {
                Text(L("computers"))
            } footer: {
                Text(L("computers_explain"))
            }
            Section(L("backup")) {
                Button(L("export_json")) { exporting = true }
                Button(L("import_json")) { importing = true }
            }
            Section {
                Text(L("about")).font(.footnote).foregroundStyle(.secondary)
            }
        }
        .navigationTitle(L("settings"))
        .onAppear {
            code = sync.code
            deviceName = sync.deviceName
            reminderTime = prefs.defaultReminderTime
            UNUserNotificationCenter.current().getNotificationSettings { s in
                DispatchQueue.main.async { notificationsAllowed = s.authorizationStatus != .denied }
            }
        }
        .task {
            // The sync status changes on its own; look again every two seconds.
            while !Task.isCancelled {
                try? await Task.sleep(for: .seconds(2))
                tick += 1
            }
        }
        .fileExporter(isPresented: $exporting, document: JSONFile(text: model.core.exportJson()), contentType: .json, defaultFilename: "dolisty-backup.json") { result in
            if case .success = result { model.toast(L("exported")) }
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json, .plainText]) { result in
            guard case .success(let url) = result else { return }
            let scoped = url.startAccessingSecurityScopedResource()
            defer { if scoped { url.stopAccessingSecurityScopedResource() } }
            if let text = try? String(contentsOf: url, encoding: .utf8) {
                model.toast(model.core.importJson(text: text))
                model.changed()
            }
        }
    }

    private func save(enabled: Bool, peers: [String]) {
        model.core.setSync(enabled: enabled, code: code, deviceName: deviceName, peers: peers)
        model.changed()
    }
}

struct JSONFile: FileDocument {
    static var readableContentTypes: [UTType] { [.json] }
    var text: String

    init(text: String) { self.text = text }

    init(configuration: ReadConfiguration) throws {
        text = configuration.file.regularFileContents.flatMap { String(data: $0, encoding: .utf8) } ?? ""
    }

    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: Data(text.utf8))
    }
}
