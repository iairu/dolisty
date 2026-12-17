import SwiftUI

/// Settings → Calendar sync: calendar views kept in step with Google
/// Calendar, iCloud, Fastmail, Nextcloud or any CalDAV calendar, both ways.
/// The same sync as the desktop app's, in the Rust core; it runs while
/// Dolisty is on screen, and edits made meanwhile go out the next time.
struct CalendarSyncSection: View {
    @EnvironmentObject private var model: AppModel
    let tick: Int
    @State private var adding = false

    var body: some View {
        let _ = (model.rev, tick)
        let syncs = model.core.calendarSyncs()
        Section {
            ForEach(syncs, id: \.id) { s in
                row(s)
            }
            if syncs.contains(where: { $0.running }) {
                Button(T("Sync now")) { model.core.calendarSyncNow() }
            }
            if adding {
                AddCalendarSync { adding = false }
            } else {
                Button(T("Add a calendar sync…")) { adding = true }
            }
        } header: {
            Text(T("Calendar sync"))
        } footer: {
            Text(T("Keep any calendar view (Upcoming, Today, a project, a tag or a filter) in step with Google Calendar, iCloud, Fastmail, Nextcloud or any CalDAV calendar, both ways. Moving, renaming, ticking off or deleting a task there changes it here too. Dolisty talks to the calendar itself: there is no Dolisty server and no account. It syncs while Dolisty is open."))
        }
        if !syncs.isEmpty {
            CalendarSyncOptionsSection()
        }
    }

    @ViewBuilder private func row(_ s: CalendarSyncInfo) -> some View {
        HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text("\(s.serviceName): \(s.calendarName)").lineLimit(1)
                Text(s.viewName + " · " + T("{n} in the calendar", ["n": String(s.linked)]))
                    .font(.footnote).foregroundColor(.secondary)
                if s.service == "file" {
                    Text(T("A live .ics file of the desktop app: kept up to date there."))
                        .font(.footnote).foregroundColor(.secondary)
                } else if let e = s.error {
                    Text(e).font(.footnote).foregroundColor(.brand)
                } else if s.busy {
                    Text(T("Syncing…")).font(.footnote).foregroundColor(.secondary)
                } else if let at = s.lastSync {
                    Text(at).font(.footnote).foregroundColor(.secondary)
                }
            }
            Spacer()
            if s.busy { ProgressView() }
            Toggle("", isOn: Binding(
                get: { s.enabled },
                set: { on in
                    model.core.calendarSetEnabled(id: s.id, enabled: on)
                    model.changed()
                }
            ))
            .labelsHidden()
            Button {
                model.core.calendarRemove(id: s.id)
                model.changed()
            } label: { Image(systemName: "xmark.circle.fill").foregroundColor(.secondary) }
            .buttonStyle(.plain)
            .accessibilityLabel(T("Remove"))
        }
    }
}

/// The form that signs in, finds the calendars and starts a sync.
private struct AddCalendarSync: View {
    @EnvironmentObject private var model: AppModel
    let done: () -> Void
    @State private var service = "google"
    @State private var server = ""
    @State private var user = ""
    @State private var password = ""
    @State private var googleIDs = ""
    @State private var found: CalendarFound?
    @State private var chosen: CalendarChoice?
    @State private var view = "upcoming"
    @State private var todos = false
    @State private var onlyDated = true
    @State private var working = false
    @State private var error: String?
    @State private var loaded = false

    private var google: Bool { service == "google" }

    var body: some View {
        let services = model.core.calendarServices()
        Picker(T("Calendar"), selection: Binding(
            get: { service },
            set: { id in
                service = id
                server = services.first { $0.id == id }?.address ?? ""
                found = nil
                chosen = nil
                error = nil
            }
        )) {
            ForEach(services, id: \.id) { Text($0.name).tag($0.id) }
        }
        .onAppear {
            guard !loaded else { return }
            loaded = true
            // The Gmail address of a Google sync already on.
            user = model.core.calendarSyncs().first { $0.service == "google" }?.user ?? ""
        }
        if let help = services.first(where: { $0.id == service })?.help {
            Text(help).font(.footnote).foregroundColor(.secondary)
        }
        if !google {
            TextField(T("Server address"), text: $server)
                .plainInput(url: true)
        }
        TextField(google ? T("Gmail address") : T("User name"), text: $user)
            .plainInput()
        SecureField(T("App password"), text: $password)
        if google {
            TextField(T("Other calendar IDs (optional)"), text: $googleIDs)
                .plainInput()
            Text(T("Your main calendar is found by itself. For others, tick them at calendar.google.com/calendar/u/0/syncselect and paste their IDs here (Google Calendar → Settings → the calendar → Integrate calendar → Calendar ID)."))
                .font(.footnote).foregroundColor(.secondary)
        }
        HStack {
            Button(T("Find calendars")) { find() }
                .disabled(working || user.trimmingCharacters(in: .whitespaces).isEmpty || (!google && server.trimmingCharacters(in: .whitespaces).isEmpty))
            Spacer()
            if working { ProgressView() }
            Button(T("Cancel"), action: done)
        }
        if let error = error {
            Text(error).font(.footnote).foregroundColor(.brand)
        }
        if let f = found {
            if f.calendars.isEmpty {
                Text(T("No calendar here yet: make one for Dolisty.")).font(.footnote).foregroundColor(.secondary)
            }
            ForEach(f.calendars, id: \.url) { c in
                Button {
                    pick(c)
                } label: {
                    HStack {
                        Image(systemName: chosen?.url == c.url ? "checkmark.circle.fill" : "circle")
                            .foregroundColor(.brand)
                        Text(c.name).foregroundColor(c.taken ? .secondary : .primary)
                        if c.taken {
                            Text(T("synced")).font(.footnote).foregroundColor(.secondary)
                        }
                    }
                }
                .disabled(c.taken)
            }
            if !f.home.isEmpty && !f.calendars.contains(where: { $0.name == "Dolisty" }) {
                Button(T("Make a calendar named Dolisty")) { make(home: f.home) }
                    .disabled(working)
            }
            if let c = chosen {
                let views = model.core.calendarViews()
                Picker(T("Tasks to sync"), selection: $view) {
                    ForEach(views, id: \.id) { Text($0.name).tag($0.id) }
                }
                if !google && c.events && c.todos {
                    Picker(T("Show tasks as"), selection: $todos) {
                        Text(T("Events")).tag(false)
                        Text(T("To-dos with their tick")).tag(true)
                    }
                }
                if todos && !google {
                    Toggle(T("Only tasks with a date"), isOn: $onlyDated)
                }
                if google {
                    Text(T("Google Calendar keeps all-day, timed and multi-day events, not to-dos."))
                        .font(.footnote).foregroundColor(.secondary)
                }
                Button(T("Start syncing")) { start(c) }
                    .disabled(working)
            }
        }
    }

    private func pick(_ c: CalendarChoice) {
        chosen = c
        if !c.events { todos = true } else if !c.todos { todos = false }
    }

    private func lookUp(_ work: @escaping (Dolisty) -> CalendarFound) {
        working = true
        error = nil
        let core = model.core
        model.background({ work(core) }) { got in
            working = false
            error = got.error
            guard got.error == nil else { return }
            var list = got.calendars
            if let before = found?.calendars, got.calendars.count == 1,
               !before.contains(where: { $0.url == got.calendars[0].url }) {
                // A calendar just made joins the ones found.
                list = before + got.calendars
            }
            found = CalendarFound(calendars: list, home: got.home.isEmpty ? (found?.home ?? "") : got.home, error: nil)
            if let first = got.calendars.first(where: { !$0.taken }) { pick(first) }
        }
    }

    private func find() {
        let (sv, sr, u, p, g) = (service, server.trimmingCharacters(in: .whitespaces), user.trimmingCharacters(in: .whitespaces), password, googleIDs)
        lookUp { $0.calendarFind(service: sv, server: sr, user: u, password: p, googleIds: g) }
    }

    private func make(home: String) {
        let (sv, sr, u, p, t) = (service, server.trimmingCharacters(in: .whitespaces), user.trimmingCharacters(in: .whitespaces), password, todos)
        lookUp { $0.calendarMake(service: sv, server: sr, user: u, password: p, home: home, todos: t) }
    }

    private func start(_ c: CalendarChoice) {
        let problem = model.core.calendarAdd(
            service: service,
            server: server.trimmingCharacters(in: .whitespaces),
            user: user.trimmingCharacters(in: .whitespaces),
            password: password,
            calendar: c,
            view: view,
            todos: todos && !google,
            onlyDated: onlyDated
        )
        if let problem = problem {
            error = problem
            return
        }
        model.toast(T("Calendar sync is on."))
        model.changed()
        done()
    }
}

/// What every calendar sync follows: events as tasks, the days kept in
/// step and how long edits wait.
private struct CalendarSyncOptionsSection: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let _ = model.rev
        let o = model.core.calendarOptions()
        Section {
            Toggle(T("Every event is a task"), isOn: Binding(
                get: { o.eventsAsTasks },
                set: { v in save { $0.eventsAsTasks = v } }
            ))
            Stepper(value: Binding(get: { Int(o.daysBack) }, set: { v in save { $0.daysBack = UInt32(max(0, v)) } }), in: 0...365) {
                Text("\(o.daysBack) " + T("days back"))
            }
            Stepper(value: Binding(get: { Int(o.daysAhead) }, set: { v in save { $0.daysAhead = UInt32(max(1, v)) } }), in: 1...730, step: 7) {
                Text("\(o.daysAhead) " + T("days ahead"))
            }
            Stepper(value: Binding(get: { Int(o.sendDelay) }, set: { v in save { $0.sendDelay = UInt32(max(1, v)) } }), in: 1...600) {
                Text(T("Send edits after") + " \(o.sendDelay) s")
            }
        } footer: {
            Text(T("Every event is a task: events in synced calendars become tasks, and every task with a date is an event, all day when it has no time. Ticking a task off keeps its event.") + " " + T("Google Calendar and CalDAV syncs only read and send tasks and events in these days; the rest of the calendar is left as it is. A task moved out of them is still updated there."))
        }
    }

    private func save(_ change: (inout CalendarSyncOptions) -> Void) {
        var o = model.core.calendarOptions()
        change(&o)
        model.core.setCalendarOptions(options: o)
        model.changed()
    }
}
