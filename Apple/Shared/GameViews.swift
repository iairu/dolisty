import Combine
import SwiftUI
import UserNotifications
#if os(iOS)
import AudioToolbox
import UIKit
#else
import AppKit
#endif

// MARK: - Focus timer

/// The focus timer: a work period, then a break. Finished work periods are
/// kept as focus sessions (and earn karma); the timer runs across screens.
final class FocusClock: ObservableObject {
    static let shared = FocusClock()

    enum Phase { case work, rest }

    @Published private(set) var phase = Phase.work
    @Published private(set) var startedAt: Date?
    @Published private(set) var banked: TimeInterval = 0
    @Published var taskId: String?
    @Published private(set) var now = Date()
    private var ticker: AnyCancellable?
    private static let notificationId = "dolisty.focus"

    var running: Bool { startedAt != nil }
    var elapsed: TimeInterval { banked + (startedAt.map { now.timeIntervalSince($0) } ?? 0) }

    var length: TimeInterval {
        let prefs = AppModel.shared.data.prefs
        return TimeInterval(60 * (phase == .work ? prefs.focusLength : prefs.breakLength))
    }

    var left: TimeInterval { max(0, length - elapsed) }
    var active: Bool { running || banked > 0 }

    func toggle() {
        if let started = startedAt {
            banked += Date().timeIntervalSince(started)
            startedAt = nil
            ticker = nil
            cancelNotice()
        } else {
            startedAt = Date()
            now = Date()
            ticker = Timer.publish(every: 0.5, on: .main, in: .common).autoconnect().sink { [weak self] t in
                self?.now = t
                self?.check()
            }
            scheduleNotice()
        }
    }

    func reset() {
        startedAt = nil
        banked = 0
        ticker = nil
        cancelNotice()
    }

    func focus(on id: String) {
        taskId = id
        phase = .work
        reset()
        toggle()
        AppModel.shared.selectedList = "page:focus"
    }

    /// Skip to the break, or skip the break.
    func skip() {
        reset()
        phase = phase == .work ? .rest : .work
    }

    private func check() {
        guard running, elapsed >= length else { return }
        let finished = phase
        let minutes = Int((length / 60).rounded())
        reset()
        let model = AppModel.shared
        if model.data.prefs.notificationSound ?? true { Sound.play(.reminder) }
        switch finished {
        case .work:
            model.core.addFocus(taskId: taskId, minutes: UInt32(minutes))
            model.changed()
            phase = .rest
            if model.data.prefs.gameMode ?? true {
                model.toast(T("Focus done: {minutes} minutes, +{karma} karma. Time for a break.", ["minutes": String(minutes), "karma": "5"]))
            } else {
                model.toast(T("Focus done: {minutes} minutes. Time for a break.", ["minutes": String(minutes)]))
            }
        case .rest:
            phase = .work
            model.toast(T("Break over. Ready for the next focus period."))
        }
    }

    /// Off screen (or in the background on a phone) the end of the period
    /// still shows, as a notification.
    private func scheduleNotice() {
        let content = UNMutableNotificationContent()
        content.title = phase == .work ? T("Focus") : T("Break")
        content.body = phase == .work ? T("Focus done: {minutes} minutes. Time for a break.", ["minutes": String(Int(length / 60))]) : T("Break over. Ready for the next focus period.")
        content.sound = .default
        let trigger = UNTimeIntervalNotificationTrigger(timeInterval: max(1, left), repeats: false)
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: Self.notificationId, content: content, trigger: trigger))
    }

    private func cancelNotice() {
        UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: [Self.notificationId])
    }

    /// When the app comes back, a period that ended while it was away is finished.
    func catchUp() {
        now = Date()
        check()
    }
}

func mmss(_ secs: TimeInterval) -> String {
    let s = Int(max(0, secs).rounded())
    return String(format: "%02d:%02d", s / 60, s % 60)
}

/// Minutes as "1h 30m".
func hoursMinutes(_ minutes: Int) -> String {
    if minutes < 60 { return "\(minutes)m" }
    return minutes % 60 == 0 ? "\(minutes / 60)h" : "\(minutes / 60)h \(minutes % 60)m"
}

struct FocusView: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject private var clock = FocusClock.shared

    var body: some View {
        let _ = model.rev
        let data = model.data
        let work = clock.phase == .work
        List {
            Section {
                VStack(spacing: 16) {
                    ZStack {
                        Circle().stroke(Color.secondary.opacity(0.15), lineWidth: 12)
                        Circle()
                            .trim(from: 0, to: CGFloat(min(1, clock.elapsed / clock.length)))
                            .stroke(work ? Color.brand : Color.green, style: StrokeStyle(lineWidth: 12, lineCap: .round))
                            .rotationEffect(.degrees(-90))
                            .animation(.linear(duration: 0.5), value: clock.elapsed)
                        VStack(spacing: 4) {
                            Text(work ? T("Focus") : T("Break"))
                                .font(.headline)
                                .foregroundColor(.secondary)
                            Text(mmss(clock.left))
                                .font(.system(size: 52, weight: .semibold, design: .rounded).monospacedDigit())
                        }
                    }
                    .frame(width: 230, height: 230)
                    HStack(spacing: 12) {
                        Button(clock.running ? T("Pause") : (clock.banked > 0 ? T("Carry on") : T("Start"))) { clock.toggle() }
                            .buttonStyle(.borderedProminent)
                            .keyboardShortcut(.space, modifiers: [])
                        Button(T("Reset")) { clock.reset() }
                            .buttonStyle(.bordered)
                        Button(work ? T("Skip to break") : T("Skip break")) { clock.skip() }
                            .buttonStyle(.bordered)
                    }
                }
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
            }
            Section {
                Picker(T("Working on"), selection: Binding(get: { clock.taskId ?? "" }, set: { clock.taskId = $0.isEmpty ? nil : $0 })) {
                    Text(T("No task")).tag("")
                    ForEach(candidates(data)) { t in
                        Text(t.title ?? "").tag(t.id)
                    }
                }
            } footer: {
                Text(T("Lists tasks due today, overdue ones and P1 or P2. Any task can be picked from its menu: Focus on this."))
            }
            Section(T("Today")) {
                let today = todaysSessions(data)
                if today.isEmpty {
                    Text(T("No focus periods yet today.")).foregroundColor(.secondary)
                }
                ForEach(today) { s in
                    HStack {
                        Text((s.taskName ?? "").isEmpty ? T("No task") : (s.taskName ?? ""))
                        Spacer()
                        Text(T("{minutes} min", ["minutes": String(s.minutes ?? 0)])).foregroundColor(.secondary)
                    }
                }
            }
        }
        .navigationTitle(T("Focus"))
    }

    private func candidates(_ data: DData) -> [DTask] {
        let today = dayString(Date())
        var list = (data.tasks ?? []).filter { t in
            !(t.isChecked ?? false) && ((t.dueDate.map { $0 <= today } ?? false) || (t.priority ?? 4) <= 2)
        }
        if let id = clock.taskId, !list.contains(where: { $0.id == id }), let t = data.task(id) { list.insert(t, at: 0) }
        return list
    }

    private func todaysSessions(_ data: DData) -> [DFocus] {
        let today = Calendar.current.startOfDay(for: Date())
        return (data.focusSessions ?? []).filter { s in
            guard let d = parseStamp(s.startedAt) else { return false }
            return d >= today
        }
        .reversed()
    }
}

func parseStamp(_ stamp: String?) -> Date? {
    guard let stamp = stamp else { return nil }
    let f = ISO8601DateFormatter()
    f.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
    return f.date(from: stamp) ?? ISO8601DateFormatter().date(from: stamp)
}

// MARK: - Habits

struct HabitsView: View {
    @EnvironmentObject private var model: AppModel
    @State private var adding = false
    @State private var editing: DHabit?

    var body: some View {
        let _ = model.rev
        let habits = (model.data.habits ?? []).filter { !($0.archived ?? false) }.sorted { ($0.sortOrder ?? 0) < ($1.sortOrder ?? 0) }
        let days = (0..<7).reversed().map { dayString(Date().addingTimeInterval(-Double($0) * 86_400)) }
        Group {
            if habits.isEmpty {
                VStack(spacing: 16) {
                    EmptyState(text: T("Habits"), systemImage: "repeat.circle")
                    Button(T("Add habit")) { adding = true }.buttonStyle(.borderedProminent)
                }
            } else {
                List {
                    ForEach(habits) { h in
                        HabitRow(habit: h, days: days)
                            .contextMenu {
                                Button { editing = h } label: { Label(T("Edit"), systemImage: "pencil") }
                                Button(role: .destructive) { remove(h) } label: { Label(T("Delete habit"), systemImage: "trash") }
                            }
                            .swipeActions {
                                Button(role: .destructive) { remove(h) } label: { Label(T("Delete"), systemImage: "trash") }
                            }
                    }
                }
            }
        }
        .navigationTitle(T("Habits"))
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { adding = true } label: { Image(systemName: "plus") }
                    .accessibilityLabel(T("Add habit"))
            }
        }
        .sheet(isPresented: $adding) { HabitEditor(habit: nil).environmentObject(model) }
        .sheet(item: $editing) { h in HabitEditor(habit: h).environmentObject(model) }
    }

    private func remove(_ h: DHabit) {
        if model.remove("habit", h.id, label: T("Delete habit")) {
            model.toast(T("Habit deleted. Ctrl+Z brings it back."))
        }
    }
}

private struct HabitRow: View {
    @EnvironmentObject private var model: AppModel
    let habit: DHabit
    let days: [String]

    var body: some View {
        let done = Set(habit.done ?? [])
        let streak = model.core.habitStreak(id: habit.id)
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Circle().fill(Color(hex: habit.color ?? "#1E9E6A")).frame(width: 10, height: 10)
                Text(habit.name ?? "").font(.headline)
                Spacer()
                if streak > 0 {
                    Label(TN("{n} day", "{n} days", Int(streak)), systemImage: "flame")
                        .font(.caption)
                        .foregroundColor(.orange)
                }
            }
            HStack(spacing: 6) {
                ForEach(days, id: \.self) { day in
                    let on = done.contains(day)
                    let planned = planned(day)
                    Button {
                        if model.core.toggleHabit(id: habit.id, day: day) { model.changed() }
                    } label: {
                        VStack(spacing: 2) {
                            Text(weekday(day)).font(.caption2).foregroundColor(.secondary)
                            ZStack {
                                Circle()
                                    .fill(on ? Color(hex: habit.color ?? "#1E9E6A") : Color.secondary.opacity(planned ? 0.15 : 0.05))
                                if on {
                                    Image(systemName: "checkmark").font(.system(size: 11, weight: .bold)).foregroundColor(.white)
                                }
                            }
                            .frame(width: 30, height: 30)
                        }
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(weekday(day))
                }
            }
        }
        .padding(.vertical, 4)
    }

    private func planned(_ day: String) -> Bool {
        let wanted = habit.daysOfWeek ?? []
        guard !wanted.isEmpty, let d = dayDate(day) else { return true }
        let weekday = Calendar(identifier: .gregorian).component(.weekday, from: d) - 1
        return wanted.contains(weekday)
    }

    private func weekday(_ day: String) -> String {
        guard let d = dayDate(day) else { return "" }
        let f = DateFormatter()
        f.setLocalizedDateFormatFromTemplate("EEEEE")
        return f.string(from: d)
    }
}

private struct HabitEditor: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let habit: DHabit?
    @State private var name = ""
    @State private var colour = "#1E9E6A"
    @State private var days: Set<Int> = []
    @State private var loaded = false

    var body: some View {
        SheetContainer {
            Form {
                TextField(T("Read 20 pages"), text: $name)
                Section {
                    HStack {
                        ForEach([1, 2, 3, 4, 5, 6, 0], id: \.self) { d in
                            let on = days.contains(d)
                            Button(dayLetter(d)) {
                                if on { days.remove(d) } else { days.insert(d) }
                            }
                            .buttonStyle(.bordered)
                            .tint(on ? Color.brand : Color.secondary)
                        }
                    }
                } footer: {
                    Text(days.isEmpty ? T("Every day") : "")
                }
                Section(T("Color")) { ColourGrid(selected: $colour) }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(habit == nil ? T("New habit") : T("Edit"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(T("Save"), action: save).disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        .onAppear {
            guard !loaded else { return }
            loaded = true
            if let h = habit {
                name = h.name ?? ""
                colour = h.color ?? colour
                days = Set(h.daysOfWeek ?? [])
            }
        }
        #if os(macOS)
        .frame(width: 440, height: 420)
        #endif
    }

    private func dayLetter(_ d: Int) -> String {
        [T("Su"), T("Mo"), T("Tu"), T("We"), T("Th"), T("Fr"), T("Sa")][d]
    }

    private func save() {
        let trimmed = name.trimmingCharacters(in: .whitespaces)
        // The core keeps the days as the desktop does (all seven is every day).
        let picked = days.sorted().map { Int32($0) }
        let ok: Bool
        if let h = habit {
            ok = model.core.editHabit(id: h.id, name: trimmed, colour: colour, days: picked)
        } else {
            ok = model.core.newHabit(name: trimmed, colour: colour, days: picked) != nil
        }
        if ok { model.changed() }
        dismiss()
    }
}

// MARK: - Karma and achievements

struct KarmaView: View {
    @EnvironmentObject private var model: AppModel

    var body: some View {
        let _ = model.rev
        let karma = model.core.karma()
        let stats = model.core.stats(days: 7)
        let achievements = model.core.achievements()
        let unlocked = achievements.filter { $0.unlocked }.count
        List {
            if !(model.data.prefs.gameMode ?? true) {
                Text(T("Game mode is off. Turn it on in Settings to earn karma.")).foregroundColor(.secondary)
            }
            Section {
                VStack(alignment: .leading, spacing: 10) {
                    HStack(alignment: .firstTextBaseline) {
                        Text(T("LVL {level}", ["level": String(karma.level)]))
                            .font(.title.weight(.bold))
                            .foregroundColor(.brand)
                        Spacer()
                        Text(T("{points} karma", ["points": String(karma.points)]))
                            .font(.headline)
                    }
                    ProgressView(value: Double(karma.progress)).tint(.brand)
                    HStack {
                        tile(T("TODAY"), "\(karma.today) / \(stats.dailyGoal)")
                        tile(T("STREAK"), TN("{n} day", "{n} days", Int(karma.streak)))
                        tile(T("LAST 7 DAYS"), "\(stats.week) / \(stats.weeklyGoal)")
                    }
                }
                .padding(.vertical, 6)
            }
            Section(T("Last seven days")) {
                Bars(values: stats.perDay, colour: .brand)
                    .frame(height: 120)
                    .padding(.vertical, 6)
            }
            Section(T("Achievements  {done} / {all}", ["done": String(unlocked), "all": String(achievements.count)])) {
                ForEach(achievements, id: \.id) { a in
                    HStack(spacing: 12) {
                        Image(systemName: a.unlocked ? "rosette" : "lock")
                            .font(.title2)
                            .foregroundColor(a.unlocked ? .brand : .secondary)
                            .frame(width: 32)
                        VStack(alignment: .leading, spacing: 3) {
                            Text(a.title).font(.headline)
                            Text(a.description).font(.caption).foregroundColor(.secondary)
                            if !a.unlocked {
                                ProgressView(value: Double(min(a.value, a.target)), total: Double(max(a.target, 1)))
                                    .tint(.brand)
                            }
                        }
                    }
                    .opacity(a.unlocked ? 1 : 0.75)
                }
            }
        }
        .navigationTitle(T("Karma & Activity"))
    }

    private func tile(_ title: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title).font(.caption2).foregroundColor(.secondary)
            Text(value).font(.headline.monospacedDigit())
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// A simple bar chart of counts per day (Swift Charts needs iOS 16).
struct Bars: View {
    let values: [DayCount]
    let colour: Color

    var body: some View {
        let top = max(1, values.map { Int($0.count) }.max() ?? 1)
        GeometryReader { geo in
            HStack(alignment: .bottom, spacing: values.count > 40 ? 1 : 3) {
                ForEach(values, id: \.day) { v in
                    VStack(spacing: 2) {
                        Spacer(minLength: 0)
                        if v.count > 0 && values.count <= 31 {
                            Text("\(v.count)").font(.system(size: 9)).foregroundColor(.secondary)
                        }
                        RoundedRectangle(cornerRadius: 2)
                            .fill(v.count > 0 ? colour : Color.secondary.opacity(0.15))
                            .frame(height: max(2, (geo.size.height - 14) * CGFloat(v.count) / CGFloat(top)))
                    }
                    .frame(maxWidth: .infinity)
                    .help(v.day + ": \(v.count)")
                }
            }
        }
    }
}

// MARK: - Statistics

struct StatsView: View {
    @EnvironmentObject private var model: AppModel
    @AppStorage("stats.days") private var days = 14

    var body: some View {
        let _ = model.rev
        let s = model.core.stats(days: UInt32(days))
        List {
            Section {
                Picker("", selection: $days) {
                    Text(T("14 days")).tag(14)
                    Text(T("30 days")).tag(30)
                    Text(T("90 days")).tag(90)
                }
                .pickerStyle(.segmented)
                LazyVGrid(columns: [GridItem(.adaptive(minimum: 120), spacing: 12)], alignment: .leading, spacing: 12) {
                    tile(T("COMPLETED"), "\(s.completed)")
                    tile(T("PER DAY"), String(format: "%.1f", Double(s.completed) / Double(days)))
                    tile(T("ADDED"), "\(s.created)")
                    tile(T("ON TIME"), s.withDue == 0 ? "–" : String(format: "%.0f%%", 100 * Double(s.onTime) / Double(s.withDue)))
                    tile(T("OPEN"), T("{open} ({late} late)", ["open": String(s.open), "late": String(s.overdue)]))
                    tile(T("FOCUS"), hoursMinutes(Int(s.focusMinutes)))
                    if s.cancelled > 0 { tile(T("WON'T DO"), "\(s.cancelled)") }
                }
                .padding(.vertical, 6)
            }
            Section(T("Completed per day")) {
                Bars(values: s.perDay, colour: .brand).frame(height: 140).padding(.vertical, 6)
            }
            if s.focusMinutes > 0 {
                Section(T("Focus minutes per day")) {
                    Bars(values: s.focusPerDay, colour: .priority(3)).frame(height: 120).padding(.vertical, 6)
                }
            }
            if let best = s.bestWeekday {
                let names = [T("Sundays"), T("Mondays"), T("Tuesdays"), T("Wednesdays"), T("Thursdays"), T("Fridays"), T("Saturdays")]
                Section {
                    Text(T("You finish the most on {days}.", ["days": names[Int(best) % 7]]))
                }
            }
            if !s.perProject.isEmpty {
                let top = max(1, Int(s.perProject.first?.count ?? 1))
                Section(T("By project")) {
                    ForEach(s.perProject.prefix(12), id: \.name) { p in
                        HStack {
                            Text(p.name).lineLimit(1).frame(width: 130, alignment: .leading)
                            GeometryReader { geo in
                                RoundedRectangle(cornerRadius: 3)
                                    .fill(Color.brand.opacity(0.8))
                                    .frame(width: max(2, geo.size.width * CGFloat(p.count) / CGFloat(top)), height: 12)
                                    .frame(maxHeight: .infinity, alignment: .center)
                            }
                            .frame(height: 18)
                            Text("\(p.count)").font(.callout.monospacedDigit()).foregroundColor(.secondary)
                        }
                    }
                }
            }
        }
        .navigationTitle(T("Statistics"))
    }

    private func tile(_ title: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title).font(.caption2).foregroundColor(.secondary)
            Text(value).font(.title3.weight(.semibold).monospacedDigit()).lineLimit(1).minimumScaleFactor(0.7)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

// MARK: - Sparkle and sound

enum Sound {
    case done, reminder

    static func play(_ sound: Sound) {
        #if os(iOS)
        AudioServicesPlaySystemSound(sound == .done ? 1407 : 1005)
        #else
        NSSound(named: sound == .done ? "Glass" : "Ping")?.play()
        #endif
    }
}

/// A burst of brand-coloured sparks where a task was completed.
struct SparkleOverlay: ViewModifier {
    @ObservedObject var model: AppModel

    func body(content: Content) -> some View {
        content.overlay {
            if let burst = model.sparkle {
                SparkBurst().id(burst).allowsHitTesting(false)
            }
        }
    }
}

private struct SparkBurst: View {
    @State private var out = false
    private let colours: [Color] = [.brand, .orange, .yellow, .pink, .brand]

    var body: some View {
        ZStack {
            ForEach(0..<18, id: \.self) { i in
                let angle = Double(i) / 18 * 2 * .pi
                Circle()
                    .fill(colours[i % colours.count])
                    .frame(width: 8, height: 8)
                    .offset(x: out ? cos(angle) * 120 : 0, y: out ? sin(angle) * 120 : 0)
                    .opacity(out ? 0 : 1)
                    .scaleEffect(out ? 0.4 : 1.2)
            }
        }
        .onAppear {
            withAnimation(.easeOut(duration: 0.8)) { out = true }
        }
    }
}

extension View {
    func sparkles(_ model: AppModel) -> some View { modifier(SparkleOverlay(model: model)) }
}
