import LocalAuthentication
import SwiftUI

// MARK: - Weekly review

/// The guided weekly review: one step at a time, as on the desktop.
struct ReviewView: View {
    @EnvironmentObject private var model: AppModel
    @State private var at = 0

    var body: some View {
        let _ = model.rev
        let info = model.core.review()
        let index = min(max(at, 0), info.steps.count - 1)
        let step = info.steps[index]
        List {
            Section {
                Text(info.lastDone).foregroundColor(.secondary)
                Picker(T("Review day"), selection: Binding(
                    get: { Int(info.reviewDay) },
                    set: { model.core.setReviewDay(day: UInt8($0)); model.changed() }
                )) {
                    ForEach(Array(info.dayNames.enumerated()), id: \.offset) { i, name in
                        Text(name).tag(i)
                    }
                }
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(Array(info.steps.enumerated()), id: \.offset) { i, s in
                            Button { at = i } label: {
                                Text(s.id == "finish" || s.count == 0 ? "\(i + 1). \(s.title)" : "\(i + 1). \(s.title) (\(s.count))")
                                    .font(.callout)
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 6)
                                    .background(Capsule().fill(i == index ? Color.brand.opacity(0.18) : Color.secondary.opacity(0.1)))
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
            }
            Section {
                switch step.id {
                case "projects":
                    if step.projects.isEmpty { Text(step.empty).foregroundColor(.secondary) }
                    ForEach(step.projects, id: \.id) { p in
                        Button { model.selectedList = "project:" + p.id } label: { projectRow(p) }
                            .buttonStyle(.plain)
                    }
                case "finish":
                    ForEach(info.steps.filter { $0.id != "finish" }, id: \.id) { s in
                        HStack { Text(s.title); Spacer(); Text("\(s.count)").foregroundColor(.secondary) }
                    }
                    Button(T("Finish the review")) {
                        model.toast(model.core.finishReview())
                        model.changed()
                        at = 0
                        model.selectedList = "today"
                    }
                    .buttonStyle(.borderedProminent)
                default:
                    if step.tasks.isEmpty { Text(step.empty).foregroundColor(.secondary) }
                    ForEach(step.tasks, id: \.id) { row in
                        TaskRowView(row: row)
                    }
                }
            } header: {
                VStack(alignment: .leading, spacing: 4) {
                    Text(T("Step {n} of {total}: {title}", ["n": "\(index + 1)", "total": "\(info.steps.count)", "title": step.title]))
                        .font(.headline)
                    Text(step.hint).font(.footnote).foregroundColor(.secondary)
                }
                .textCase(nil)
            }
            Section {
                HStack {
                    if index > 0 { Button(T("Back")) { at = index - 1 }.buttonStyle(.bordered) }
                    Spacer()
                    if index < info.steps.count - 1 { Button(T("Next step")) { at = index + 1 }.buttonStyle(.borderedProminent) }
                }
            }
        }
        .navigationTitle(T("Weekly review"))
    }

    private func projectRow(_ p: ReviewProject) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            HStack {
                Circle().fill(Color(hex: p.color)).frame(width: 10, height: 10)
                Text(p.name).font(.body.weight(.medium))
                Spacer()
                Text(TN("{n} open", "{n} open", Int(p.open))).font(.caption).foregroundColor(.secondary)
                if p.overdue > 0 {
                    Text(TN("{n} overdue", "{n} overdue", Int(p.overdue))).font(.caption).foregroundColor(.red)
                }
            }
            if let next = p.next {
                Text(T("Next: {task}", ["task": next])).font(.footnote).foregroundColor(.secondary)
            } else {
                Text(T("No next step")).font(.footnote).foregroundColor(.red)
            }
        }
        .contentShape(Rectangle())
    }
}

// MARK: - App lock

enum Biometrics {
    /// The device can unlock with Face ID or Touch ID.
    static var available: Bool {
        LAContext().canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
    }

    static var isFaceID: Bool {
        let context = LAContext()
        _ = context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: nil)
        return context.biometryType == .faceID
    }

    /// Kept on this device: unlock with Face ID or Touch ID.
    static var wanted: Bool {
        get { UserDefaults.standard.object(forKey: "lock.biometrics") as? Bool ?? true }
        set { UserDefaults.standard.set(newValue, forKey: "lock.biometrics") }
    }

    static func ask(_ reason: String, done: @escaping () -> Void) {
        let context = LAContext()
        context.localizedFallbackTitle = T("Use passcode")
        context.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: reason) { ok, _ in
            if ok { DispatchQueue.main.async(execute: done) }
        }
    }
}

/// Over everything while the app is locked.
struct LockView: View {
    @EnvironmentObject private var model: AppModel
    @State private var code = ""
    @State private var error: String?
    @FocusState private var focused: Bool

    private var biometrics: Bool { !model.needsPasscode && Biometrics.wanted && Biometrics.available }

    var body: some View {
        VStack(spacing: 14) {
            Spacer()
            Image(systemName: "lock.fill").font(.system(size: 40)).foregroundColor(.brand)
            Text(T("Dolisty is locked")).font(.title2.weight(.semibold))
            Text(T("Type your passcode to open your tasks.")).foregroundColor(.secondary).multilineTextAlignment(.center)
            SecureField(T("Passcode"), text: $code)
                .textFieldStyle(.roundedBorder)
                .focused($focused)
                .onSubmit(tryCode)
                .frame(maxWidth: 300)
            if let error { Text(error).foregroundColor(.red).font(.footnote) }
            Button(T("Unlock"), action: tryCode)
                .buttonStyle(.borderedProminent)
            if biometrics {
                Button(Biometrics.isFaceID ? T("Use Face ID") : T("Use Touch ID"), action: askBiometrics)
                    .buttonStyle(.bordered)
            }
            Text(T("A forgotten passcode cannot be recovered: without it the data file cannot be read."))
                .font(.caption)
                .foregroundColor(.secondary)
                .multilineTextAlignment(.center)
                .frame(maxWidth: 320)
            Spacer()
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(ThemeState.color { $0.bg }.ignoresSafeArea())
        .onAppear {
            if biometrics { askBiometrics() } else { focused = true }
        }
    }

    private func askBiometrics() {
        Biometrics.ask(T("Unlock Dolisty")) { model.unlocked() }
    }

    private func tryCode() {
        guard !code.isEmpty else { return }
        if model.unlock(code) {
            code = ""
            error = nil
        } else {
            code = ""
            error = T("That is not the passcode.")
        }
    }
}

/// "Immediately", "5 minutes", "1 hour".
func lockAfterLabel(_ minutes: Int) -> String {
    if minutes == 0 { return T("Immediately") }
    if minutes % 60 == 0 { return TN("{n} hour", "{n} hours", minutes / 60) }
    return TN("{n} minute", "{n} minutes", minutes)
}

/// Settings → App lock.
struct LockSettings: View {
    @EnvironmentObject private var model: AppModel
    @State private var current = ""
    @State private var code = ""
    @State private var again = ""
    @State private var changing = false
    @State private var message: String?
    @State private var biometrics = Biometrics.wanted

    var body: some View {
        let _ = model.rev
        let enabled = model.core.lockEnabled()
        Section {
            if !enabled {
                SecureField(T("New passcode"), text: $code)
                SecureField(T("Repeat it"), text: $again)
                Button(T("Turn on app lock")) { apply(old: nil, new: code) }
            } else {
                if Biometrics.available {
                    Toggle(Biometrics.isFaceID ? T("Unlock with Face ID") : T("Unlock with Touch ID"), isOn: $biometrics)
                        .onChange(of: biometrics) { Biometrics.wanted = $0 }
                }
                Picker(T("Ask again after"), selection: Binding(
                    get: { Int(model.core.lockAfterMinutes()) },
                    set: { model.core.setLockAfterMinutes(minutes: UInt32($0)); model.changed() }
                )) {
                    ForEach(model.core.lockAfterChoices().map { Int($0) }, id: \.self) { m in
                        Text(lockAfterLabel(m)).tag(m)
                    }
                }
                Button(T("Lock now")) { model.lockNow() }
                Button(T("Change or turn off…")) { changing.toggle(); message = nil }
                if changing {
                    SecureField(T("Current passcode"), text: $current)
                    SecureField(T("New passcode"), text: $code)
                    SecureField(T("Repeat it"), text: $again)
                    Button(T("Change passcode")) { apply(old: current, new: code) }
                    Button(T("Turn off app lock"), role: .destructive) { apply(old: current, new: nil) }
                }
            }
            if let message { Text(message).font(.footnote) }
        } header: {
            Text(T("App lock"))
        } footer: {
            Text(enabled
                ? T("The data file on this device is encrypted with your passcode.") + " " + T("A forgotten passcode cannot be recovered: without it the data file cannot be read. Exports, auto export, .ics copies and attached files are not encrypted.")
                : T("Lock Dolisty with a passcode. The data file is then encrypted with it, and Dolisty asks for it when it starts and after you have been away."))
        }
    }

    private func apply(old: String?, new: String?) {
        if let new, new != again {
            message = T("The two passcodes are not the same.")
            return
        }
        let was = model.core.lockEnabled()
        if let error = model.core.setPasscode(current: old, passcode: new) {
            message = error
            return
        }
        if let new { Passcode.save(new) } else { Passcode.forget() }
        message = new == nil
            ? T("App lock is off. The data file is plain JSON again.")
            : (was ? T("The passcode is changed.") : T("App lock is on. The data file is encrypted."))
        current = ""
        code = ""
        again = ""
        changing = false
        model.unlocked()
        model.changed()
    }
}
