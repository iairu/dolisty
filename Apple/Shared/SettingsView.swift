import SwiftUI
import UniformTypeIdentifiers
import UserNotifications

/// The parts of Settings. On a Mac each one is a page of its own, picked in
/// the sidebar, so every setting has its place and the page scrolls when
/// the window is small. On a phone they follow one another in one list.
enum SettingsPane: String, CaseIterable, Identifiable {
    case appearance, preferences, reminders, cloud, sharing, computers, calendarSync, calendars, assistant, quickAdd, lock, data

    var id: String { rawValue }

    static var shown: [SettingsPane] {
        #if os(macOS)
        return allCases
        #else
        return allCases.filter { $0 != .quickAdd }
        #endif
    }

    var title: String {
        switch self {
        case .appearance: return T("Appearance")
        case .preferences: return T("Preferences")
        case .reminders: return L("reminders")
        case .cloud: return L("cloud_sync")
        case .sharing: return T("Shared projects")
        case .computers: return L("computers")
        case .calendarSync: return T("Calendar sync")
        case .calendars: return T("Calendars")
        case .assistant: return T("Assistant")
        case .quickAdd: return T("Quick add")
        case .lock: return T("App lock")
        case .data: return T("Data")
        }
    }

    var icon: String {
        switch self {
        case .appearance: return "paintbrush"
        case .preferences: return "slider.horizontal.3"
        case .reminders: return "bell"
        case .cloud: return "icloud"
        case .sharing: return "person.2"
        case .computers: return "desktopcomputer"
        case .calendarSync: return "calendar.badge.clock"
        case .calendars: return "calendar"
        case .assistant: return "sparkles"
        case .quickAdd: return "keyboard"
        case .lock: return "lock"
        case .data: return "externaldrive"
        }
    }
}

struct SettingsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var code = ""
    @State private var deviceName = ""
    @State private var newPeer = ""
    @State private var reminderTime = ""
    @State private var tick = 0
    @State private var notificationsAllowed = true
    @AppStorage("settings.pane") private var paneID = SettingsPane.appearance.rawValue
    @AppStorage(compactListKey) private var compactList = false

    var body: some View {
        let _ = (model.rev, tick)
        let prefs = model.core.preferences()
        let sync = model.core.syncInfo()
        content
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
                    try? await Task.sleep(nanoseconds: 2_000_000_000)
                    tick += 1
                }
            }
    }

    #if os(macOS)
    private var pane: SettingsPane {
        SettingsPane(rawValue: paneID) ?? .appearance
    }

    /// A sidebar of the parts of Settings, and the picked one beside it in
    /// a page of its own that scrolls.
    private var content: some View {
        HStack(spacing: 0) {
            VStack(spacing: 0) {
                List(selection: Binding<SettingsPane?>(
                    get: { pane },
                    set: { if let p = $0 { paneID = p.rawValue } }
                )) {
                    ForEach(SettingsPane.shown) { p in
                        Label(p.title, systemImage: p.icon).tag(Optional(p))
                    }
                }
                .listStyle(.sidebar)
                Divider()
                about.padding(12)
            }
            .frame(width: 210)
            Divider()
            Form {
                sections(pane)
            }
            .settingsPage()
            .themedBackground()
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            // A new page starts at its top.
            .id(pane)
        }
        .background(ResizableWindow())
        .navigationTitle(pane.title)
    }
    #else
    private var content: some View {
        Form {
            ForEach(SettingsPane.shown) { sections($0) }
            Section { about }
        }
        .groupedForm()
        .themedBackground()
        .navigationTitle(L("settings"))
    }
    #endif

    private var about: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text("Dolisty \(appVersion)").font(.footnote.weight(.semibold))
            Text(LP("about", mac: "about_mac"))
                .font(.footnote)
                .foregroundColor(.secondary)
                .fixedSize(horizontal: false, vertical: true)
            Text(T("Questions, problems and ideas go to GitHub Issues. Open a new issue and we will get back to you."))
                .font(.footnote)
                .foregroundColor(.secondary)
                .fixedSize(horizontal: false, vertical: true)
                .padding(.top, 4)
            Link(T("Get help on GitHub"), destination: Support.getHelp)
                .font(.footnote)
            Link(T("Submit feedback…"), destination: Support.feedback(version: appVersion))
                .font(.footnote)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder private func sections(_ pane: SettingsPane) -> some View {
        switch pane {
        case .appearance: AppearanceSection()
        case .preferences: preferences
        case .reminders: reminders
        case .cloud: CloudSyncSection(tick: tick)
        case .sharing: SharesSection(tick: tick)
        case .computers: computers
        case .calendarSync: CalendarSyncSection(tick: tick)
        case .calendars: CalendarsSection()
        case .assistant: AssistantSection()
        case .quickAdd:
            #if os(macOS)
            HotkeySection()
            #else
            EmptyView()
            #endif
        case .lock: LockSettings()
        case .data: DataSection()
        }
    }

    @ViewBuilder private var preferences: some View {
        let prefs = model.core.preferences()
        PreferencesSection()
        Section(L("lists")) {
            Toggle(L("show_completed"), isOn: Binding(
                get: { prefs.showCompleted },
                set: { on in var p = prefs; p.showCompleted = on; model.core.setPreferences(prefs: p); model.changed() }
            ))
            Toggle(T("Compact mode"), isOn: $compactList)
        }
    }

    @ViewBuilder private var reminders: some View {
        let prefs = model.core.preferences()
        Section(L("reminders")) {
            Toggle(L("notifications"), isOn: Binding(
                get: { prefs.notifications },
                set: { on in var p = prefs; p.notifications = on; model.core.setPreferences(prefs: p); model.changed() }
            ))
            Toggle(T("Skip reminders of tasks completed before their time"), isOn: Binding(
                get: { prefs.skipDoneReminders },
                set: { on in var p = prefs; p.skipDoneReminders = on; model.core.setPreferences(prefs: p); model.changed() }
            ))
            if !notificationsAllowed {
                Button(L("allow_notifications")) { Platform.openSettings() }
            }
            TextField(L("default_reminder_time"), text: $reminderTime)
                .plainInput(numbers: true)
                .submitLabel(.done)
                .onSubmit(saveReminderTime)
                // Kept when another page of Settings is picked without Return.
                .onDisappear { if reminderTime != model.core.preferences().defaultReminderTime { saveReminderTime() } }
        }
    }

    @ViewBuilder private var computers: some View {
        let _ = tick
        let sync = model.core.syncInfo()
        Section {
            Toggle(L("sync_on"), isOn: Binding(get: { sync.enabled }, set: { save(enabled: $0, peers: sync.peers) }))
            TextField(L("sync_code"), text: $code)
                .plainInput()
                .submitLabel(.done)
                .onSubmit { save(enabled: sync.enabled, peers: sync.peers) }
            if !code.isEmpty && !sync.codeOk {
                Text(L("code_short")).font(.footnote).foregroundColor(.brand)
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
            TextField(LP("device_name", mac: "device_name_mac"), text: $deviceName)
                .submitLabel(.done)
                .onSubmit { save(enabled: sync.enabled, peers: sync.peers) }
                .onDisappear {
                    let now = model.core.syncInfo()
                    if deviceName != now.deviceName || code != now.code { save(enabled: now.enabled, peers: now.peers) }
                }
        } header: {
            Text(L("sync"))
        } footer: {
            Text(LP("sync_explain", mac: "sync_mac_explain"))
        }
        Section {
            ForEach(sync.peers, id: \.self) { peer in
                HStack {
                    Text(peer)
                    Spacer()
                    Button {
                        save(enabled: sync.enabled, peers: sync.peers.filter { $0 != peer })
                    } label: { Image(systemName: "xmark.circle.fill").foregroundColor(.secondary) }
                    .buttonStyle(.plain)
                    .accessibilityLabel(L("remove"))
                }
            }
            TextField("192.168.1.20", text: $newPeer)
                .plainInput(numbers: true)
                .submitLabel(.done)
                .onSubmit {
                    let peer = newPeer.trimmingCharacters(in: .whitespaces)
                    if !peer.isEmpty { save(enabled: sync.enabled, peers: sync.peers + [peer]) }
                    newPeer = ""
                }
            if sync.enabled {
                if let address = sync.address {
                    Text(LP("this_phone_at", mac: "this_mac_at").replacingOccurrences(of: "%1$@", with: address))
                        .font(.footnote)
                        .textSelection(.enabled)
                }
                if let error = sync.error { Text(error).foregroundColor(.brand) }
                if sync.devices.isEmpty {
                    Text(L("looking")).font(.footnote).foregroundColor(.secondary)
                }
                ForEach(sync.devices, id: \.address) { d in
                    Text("\(d.name): \(d.error ?? d.lastSync ?? "…")")
                        .font(.footnote)
                        .foregroundColor(d.error == nil ? .primary : .brand)
                }
            }
        } header: {
            Text(L("computers"))
        } footer: {
            Text(L("computers_explain"))
        }
    }

    private var appVersion: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
    }

    private func saveReminderTime() {
        var p = model.core.preferences()
        p.defaultReminderTime = reminderTime
        model.core.setPreferences(prefs: p)
        reminderTime = model.core.preferences().defaultReminderTime
        model.changed()
    }

    private func save(enabled: Bool, peers: [String]) {
        model.core.setSync(enabled: enabled, code: code, deviceName: deviceName, peers: peers)
        model.changed()
    }
}

/// Settings → Cloud sync: Dropbox or a WebDAV folder, and the passphrase
/// that encrypts the file there. The same encrypted file as the
/// desktop and web apps, so all of them sync through it.
struct CloudSyncSection: View {
    @EnvironmentObject private var model: AppModel
    let tick: Int
    @State private var provider = "dropbox"
    @State private var passphrase = ""
    @State private var showPassphrase = false
    @State private var webdavURL = ""
    @State private var webdavUser = ""
    @State private var webdavPassword = ""
    @State private var dropboxCode = ""
    /// The Dropbox page this sign-in opened, kept to open it again: a new
    /// address would start a new sign-in and the first page's code would
    /// no longer match.
    @State private var dropboxURL: URL? = DropboxSignIn.url
    @State private var waitingForCode = DropboxSignIn.url != nil
    @State private var working = false
    @State private var error: String?
    @State private var loaded = false
    /// The App key of the person's own Dropbox app (empty: Dolisty's).
    @State private var dropboxAppKey = ""
    @State private var ownDropboxApp = false

    var body: some View {
        let _ = (model.rev, tick)
        let info = model.core.cloudInfo()
        Section {
            if info.enabled {
                signedIn(info)
            } else {
                signIn
            }
            if let error = error {
                Text(error).font(.footnote).foregroundColor(.brand)
            }
        } header: {
            Text(L("cloud_sync"))
        } footer: {
            Text(L("cloud_explain"))
        }
        .onAppear {
            guard !loaded else { return }
            loaded = true
            if !info.provider.isEmpty { provider = info.provider }
            webdavURL = info.webdavUrl
            webdavUser = info.webdavUser
            dropboxAppKey = info.dropboxAppKey
            ownDropboxApp = !info.dropboxAppKey.isEmpty
        }
    }

    @ViewBuilder private func signedIn(_ info: CloudInfo) -> some View {
        HStack {
            Image(systemName: info.provider == "dropbox" ? "shippingbox" : "server.rack")
                .foregroundColor(.brand)
            VStack(alignment: .leading, spacing: 2) {
                Text(info.provider == "dropbox" ? L("cloud_dropbox") : info.webdavUrl)
                    .lineLimit(1)
                if info.provider == "dropbox" && !info.dropboxAppKey.isEmpty {
                    Text(L("own_dropbox_using", info.dropboxAppKey))
                        .font(.footnote)
                        .foregroundColor(.secondary)
                }
                Text(info.busy ? L("syncing") : (info.lastSync ?? L("waiting_sync")))
                    .font(.footnote)
                    .foregroundColor(.secondary)
            }
            Spacer()
            if info.busy { ProgressView() }
        }
        if let e = info.error {
            Text(e).font(.footnote).foregroundColor(.brand)
        }
        if info.wrongPassphrase {
            passphraseField
            Button(L("use_passphrase")) {
                error = model.core.setCloudPassphrase(passphrase: passphrase)
                model.changed()
            }
        }
        Button(L("sync_now")) { model.core.cloudSyncNow() }
        if info.signedOut {
            Button(L("sign_in_again")) {
                provider = info.provider
                model.core.cloudSignOut()
                model.changed()
            }
        }
        Button(L("sign_out_cloud"), role: .destructive) {
            model.core.cloudSignOut()
            waitingForCode = false
            model.changed()
        }
    }

    @ViewBuilder private var signIn: some View {
        Picker(L("storage"), selection: $provider) {
            Text(L("cloud_dropbox")).tag("dropbox")
            Text(L("cloud_webdav")).tag("webdav")
        }
        passphraseField
        Text(L("passphrase_explain")).font(.footnote).foregroundColor(.secondary)
        if provider == "webdav" {
            TextField(L("folder_address"), text: $webdavURL, prompt: Text("https://cloud.example.com/remote.php/dav/files/me/Dolisty"))
                .plainInput(url: true)
            Text(L("folder_explain")).font(.footnote).foregroundColor(.secondary)
            TextField(L("user_name"), text: $webdavUser).plainInput()
            SecureField(L("app_password"), text: $webdavPassword)
            Button(L("connect")) {
                let (u, n, p, pass) = (webdavURL, webdavUser, webdavPassword, passphrase)
                run { $0.webdavConnect(url: u, user: n, password: p, passphrase: pass) }
            }
            .disabled(!passphraseOK || webdavURL.trimmingCharacters(in: .whitespaces).isEmpty || working)
        } else if waitingForCode {
            Text(L("dropbox_code_explain")).font(.footnote).foregroundColor(.secondary)
            if let url = dropboxURL {
                Button(L("dropbox_reopen")) { Platform.open(url) }
                    .buttonStyle(.borderless)
            }
            HStack {
                TextField(L("dropbox_code"), text: $dropboxCode).plainInput()
                Button {
                    dropboxCode = Platform.pastedText?.trimmingCharacters(in: .whitespacesAndNewlines) ?? dropboxCode
                } label: { Image(systemName: "doc.on.clipboard") }
                .buttonStyle(.borderless)
            }
            HStack {
                Button(L("finish_sign_in")) {
                    let (code, pass) = (dropboxCode, passphrase)
                    run { $0.dropboxFinish(code: code, passphrase: pass) }
                }
                .disabled(dropboxCode.trimmingCharacters(in: .whitespaces).isEmpty || !passphraseOK || working)
                Spacer()
                Button(L("cancel")) {
                    waitingForCode = false
                    DropboxSignIn.url = nil
                }
            }
            .buttonStyle(.borderless)
        } else {
            Button(L("sign_in_dropbox")) {
                // The person's own Dropbox app, when they gave one (empty: Dolisty's).
                if let problem = model.core.setDropboxAppKey(key: dropboxAppKey) {
                    error = problem
                    return
                }
                error = nil
                if let url = URL(string: model.core.dropboxSignInUrl()) {
                    waitingForCode = true
                    dropboxCode = ""
                    dropboxURL = url
                    DropboxSignIn.url = url
                    Platform.open(url)
                }
            }
            .disabled(!passphraseOK)
            DisclosureGroup(L("own_dropbox_app"), isExpanded: $ownDropboxApp) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(L("own_dropbox_app_explain"))
                    ForEach(model.core.ownDropboxAppSteps(), id: \.self) { Text($0) }
                }
                .font(.footnote)
                .foregroundColor(.secondary)
                if let console = URL(string: "https://www.dropbox.com/developers/apps") {
                    Button(L("open_app_console")) { Platform.open(console) }
                        .buttonStyle(.borderless)
                }
                TextField(L("app_key"), text: $dropboxAppKey, prompt: Text(L("app_key_hint")))
                    .plainInput()
            }
        }
        if !passphrase.isEmpty && !passphraseOK {
            Text(L("passphrase_short")).font(.footnote).foregroundColor(.brand)
        }
        if working { ProgressView() }
    }

    @ViewBuilder private var passphraseField: some View {
        HStack {
            if showPassphrase {
                TextField(L("passphrase"), text: $passphrase, prompt: Text(L("passphrase_hint"))).plainInput()
            } else {
                SecureField(L("passphrase"), text: $passphrase, prompt: Text(L("passphrase_hint")))
            }
            Button { showPassphrase.toggle() } label: {
                Image(systemName: showPassphrase ? "eye.slash" : "eye").foregroundColor(.secondary)
            }
            .buttonStyle(.borderless)
        }
    }

    private var passphraseOK: Bool {
        passphrase.trimmingCharacters(in: .whitespaces).count >= 8
    }

    /// A sign-in that talks to the network, off the main thread.
    private func run(_ work: @escaping (Dolisty) -> String?) {
        working = true
        error = nil
        let core = model.core
        model.background({ work(core) }) { problem in
            working = false
            error = problem
            if problem == nil {
                waitingForCode = false
                DropboxSignIn.url = nil
                dropboxCode = ""
                webdavPassword = ""
                model.toast(L("cloud_on"))
            }
            model.changed()
        }
    }
}

/// A Dropbox sign-in waiting for its code. Kept outside Settings so that
/// closing the Settings window to copy the code from the browser does not
/// lose it: a new sign-in page would not accept the first page's code.
enum DropboxSignIn {
    static var url: URL?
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
