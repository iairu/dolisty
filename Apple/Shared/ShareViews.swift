import SwiftUI

/// The project a Share sheet is for; an empty id joins a shared project,
/// with an invitation link already filled in when one was opened.
struct ShareTarget: Identifiable {
    let id: String
    var invitation: String = ""
}

/// Who the task is for, in one row: the name with ⓧ to unassign, or a
/// field for a name with a menu of the people already known.
struct AssigneeRow: View {
    @EnvironmentObject private var model: AppModel
    let task: TaskDetail
    @State private var typed = ""

    var body: some View {
        RowWithIcon(task.assignee == nil ? "person" : "person.fill", tint: task.assignee == nil ? nil : .brand) {
            if let name = task.assignee {
                HStack {
                    Text(name).lineLimit(1)
                    Spacer()
                    ClearButton(label: T("Unassign")) { set(nil) }
                }
            } else {
                HStack {
                    TextField(T("Assigned to"), text: $typed, prompt: Text(T("Assigned to")))
                        .labelsHidden()
                        .plainInput()
                        .submitLabel(.done)
                        .onSubmit {
                            let name = typed.trimmingCharacters(in: .whitespaces)
                            if !name.isEmpty { set(name) }
                            typed = ""
                        }
                    let people = model.core.people()
                    if !people.isEmpty {
                        Menu {
                            ForEach(people, id: \.self) { name in
                                Button(name) { set(name) }
                            }
                        } label: {
                            Image(systemName: "person.2.circle").font(.title3).foregroundColor(.brand)
                        }
                        .menuStyle(.borderlessButton)
                        .fixedSize()
                        .accessibilityLabel(T("Assigned to"))
                        .help(T("Assigned to"))
                    }
                }
            }
        }
    }

    private func set(_ name: String?) {
        _ = model.core.setAssignee(id: task.id, name: name)
        model.changed()
    }
}

/// Share a project by invitation link, or join one with a link: the default.
/// "Use your own WebDAV folder instead" switches to `WebDavShareSheet`.
struct ShareSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let projectId: String
    var invitation: String = ""
    @State private var webdav = false
    @State private var link: String?
    @State private var pasted = ""
    @State private var name = ""
    @State private var error: String?
    @State private var loaded = false

    private var joining: Bool { projectId.isEmpty }

    var body: some View {
        if webdav {
            WebDavShareSheet(projectId: projectId)
        } else {
            invite
        }
    }

    private var invite: some View {
        SheetContainer {
            Form {
                Section {
                    TextField(T("Your name"), text: $name, prompt: Text(T("How the others see you")))
                    if joining {
                        TextField(T("Invitation link"), text: $pasted, prompt: Text("https://dolisty.app/join#…"))
                            .plainInput(url: true)
                        Button(T("Paste")) { pasted = Platform.pastedText ?? "" }
                    } else if let link = link {
                        Text(link).font(.system(.footnote, design: .monospaced)).textSelection(.enabled)
                        Button(T("Copy link")) {
                            Platform.copy(link)
                            model.toast(T("Link copied."))
                        }
                    } else {
                        Button(T("Create invitation link")) {
                            saveName()
                            link = model.core.inviteToProject(projectId: projectId)
                            if let link = link { Platform.copy(link) }
                            model.toast(T("Invitation link copied. Send it to the people you want in this project."))
                            model.changed()
                        }
                    }
                } footer: {
                    Text(joining
                        ? T("Paste the invitation link someone sent you.")
                        : link != nil
                        ? T("Anyone with this link can open this project and change its tasks. Send it only to the people you want in it. The tasks are encrypted with the secret in the link; the relay on dolisty.app keeps only that encrypted copy.")
                        : T("Create a link and send it to the people you want in this project. Whoever opens it sees its tasks and sections and can change them; your other projects are not shared. The tasks are encrypted on your device with a secret that only the link holds."))
                }
                if joining && !pasted.trimmingCharacters(in: .whitespaces).isEmpty && !model.core.isInvitation(text: pasted) {
                    Text(T("That is not a Dolisty invitation link.")).font(.footnote).foregroundColor(.brand)
                }
                if let error = error {
                    Text(error).font(.footnote).foregroundColor(.brand)
                }
                if let members = model.core.shares().first(where: { !joining && $0.projectId == projectId })?.members, !members.isEmpty {
                    Section {
                        Text(T("Members: {names}", ["names": members.joined(separator: ", ")]))
                    }
                }
                if link != nil {
                    Button(T("Stop sharing"), role: .destructive) {
                        model.core.stopShare(projectId: projectId)
                        model.toast(T("Stopped sharing. The tasks stay here."))
                        model.changed()
                        dismiss()
                    }
                } else {
                    Button(joining ? T("Join through a WebDAV folder instead…") : T("Use your own WebDAV folder instead…")) {
                        webdav = true
                    }
                }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(joining ? T("Join a shared project") : T("Share \"{project}\"", ["project": model.data.project(projectId)?.name ?? ""]))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(joining ? T("Cancel") : T("Close")) { dismiss() } }
                if joining {
                    ToolbarItem(placement: .confirmationAction) {
                        Button(T("Join"), action: join).disabled(!model.core.isInvitation(text: pasted))
                    }
                }
            }
            .onAppear {
                guard !loaded else { return }
                loaded = true
                name = model.core.yourName()
                pasted = invitation
                if !joining, let share = model.core.shares().first(where: { $0.projectId == projectId }) {
                    if let l = share.invitation { link = l } else { webdav = true }
                }
            }
        }
    }

    private func saveName() {
        if name.trimmingCharacters(in: .whitespaces) != model.core.yourName() {
            model.core.setYourName(name: name)
        }
    }

    private func join() {
        saveName()
        error = model.core.joinInvitation(link: pasted)
        model.changed()
        if error == nil {
            model.toast(T("Joined. The project appears once it has been read."))
            dismiss()
        }
    }
}

/// Share a project through an encrypted file in a WebDAV folder, or join one.
struct WebDavShareSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let projectId: String
    @State private var address = ""
    @State private var user = ""
    @State private var password = ""
    @State private var passphrase = ""
    @State private var name = ""
    @State private var working = false
    @State private var error: String?
    @State private var loaded = false

    private var joining: Bool { projectId.isEmpty }
    private var existing: ShareInfo? {
        joining ? nil : model.core.shares().first { $0.projectId == projectId }
    }

    var body: some View {
        SheetContainer {
            Form {
                Section {
                    TextField(T("Your name"), text: $name, prompt: Text(T("How the others see you")))
                    TextField(T("File address"), text: $address, prompt: Text("https://cloud.example.com/remote.php/dav/files/me/Shared/Party.dolisty"))
                        .plainInput(url: true)
                    TextField(T("User name"), text: $user).plainInput()
                    SecureField(T("App password"), text: $password)
                    SecureField(T("Passphrase"), text: $passphrase, prompt: Text(T("At least 8 characters")))
                } footer: {
                    Text(joining
                        ? T("Paste the address and the passphrase the person who shared it sent you. You need a sign-in to the same WebDAV server or shared folder.")
                        : T("Everyone who opens this project's file sees its tasks and sections and can change them. The file is encrypted with the passphrase, kept in a WebDAV folder you all can reach (a shared Nextcloud folder, a NAS and others). Your other projects are not shared."))
                }
                if let members = existing?.members, !members.isEmpty {
                    Section {
                        Text(T("Members: {names}", ["names": members.joined(separator: ", ")]))
                    }
                }
                if let error = error {
                    Text(error).font(.footnote).foregroundColor(.brand)
                }
                if working { ProgressView() }
                if existing != nil {
                    Button(T("Stop sharing"), role: .destructive) {
                        model.core.stopShare(projectId: projectId)
                        model.toast(T("Stopped sharing. The tasks stay here."))
                        model.changed()
                        dismiss()
                    }
                }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(joining ? T("Join a shared project") : T("Share \"{project}\"", ["project": model.data.project(projectId)?.name ?? ""]))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(joining ? T("Join") : (existing != nil ? T("Save") : T("Share")), action: share)
                        .disabled(working || address.trimmingCharacters(in: .whitespaces).isEmpty
                            || passphrase.trimmingCharacters(in: .whitespaces).count < 8)
                }
            }
            .onAppear {
                guard !loaded else { return }
                loaded = true
                name = model.core.yourName()
                if let e = existing {
                    address = e.address
                    user = e.user
                } else {
                    let cloud = model.core.cloudInfo()
                    if cloud.provider == "webdav" { user = cloud.webdavUser }
                }
            }
        }
    }

    private func share() {
        if name.trimmingCharacters(in: .whitespaces) != model.core.yourName() {
            model.core.setYourName(name: name)
        }
        working = true
        error = nil
        let core = model.core
        let (pid, a, u, p, pass) = (projectId, address, user, password, passphrase)
        let done = joining
            ? T("Joined. The project appears once it has been read.")
            : T("Shared. Send the others the address and the passphrase.")
        model.background({ core.shareProject(projectId: pid, address: a, user: u, password: p, passphrase: pass) }) { problem in
            working = false
            error = problem
            model.changed()
            if problem == nil {
                model.toast(done)
                dismiss()
            }
        }
    }
}

/// Settings → Shared projects: your name, the shares, and joining one.
struct SharesSection: View {
    @EnvironmentObject private var model: AppModel
    let tick: Int
    @State private var name = ""
    @State private var sharing: ShareTarget?
    @State private var loaded = false

    var body: some View {
        let _ = (model.rev, tick)
        Section {
            TextField(T("Your name"), text: $name, prompt: Text(T("How the others see you")))
                .onSubmit { model.core.setYourName(name: name); model.changed() }
            ForEach(model.core.shares(), id: \.address) { s in
                HStack {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(s.projectName).lineLimit(1)
                        Text(s.error ?? (s.busy ? T("Syncing…") : (s.lastSync ?? T("Waiting to sync."))))
                            .font(.footnote)
                            .foregroundColor(s.error != nil ? .brand : .secondary)
                        if !s.members.isEmpty {
                            Text(T("Members: {names}", ["names": s.members.joined(separator: ", ")]))
                                .font(.footnote).foregroundColor(.secondary)
                        }
                    }
                    Spacer()
                    if !s.projectId.isEmpty {
                        Button(T("Edit…")) { sharing = ShareTarget(id: s.projectId) }.buttonStyle(.borderless)
                    }
                }
            }
            Button(T("Join a shared project…")) { sharing = ShareTarget(id: "") }
            if !model.core.shares().isEmpty {
                Button(T("Sync now")) { model.core.shareSyncNow() }
            }
        } header: {
            Text(T("Shared projects"))
        } footer: {
            Text(T("Share a project from its menu. Type +Name in a task to assign it; filter with \"assigned to me\"."))
        }
        .onAppear {
            guard !loaded else { return }
            loaded = true
            name = model.core.yourName()
        }
        .shareSheet($sharing)
    }
}

extension View {
    func shareSheet(_ item: Binding<ShareTarget?>) -> some View {
        sheet(item: item) { target in
            ShareSheet(projectId: target.id, invitation: target.invitation)
                .environmentObject(AppModel.shared)
                .themed(AppModel.shared)
        }
    }
}
