import SwiftUI

private let calendarDay = 86_400.0

private func addDays(_ day: String, _ n: Int) -> String {
    guard let d = dayDate(day) else { return day }
    return dayString(Calendar(identifier: .gregorian).date(byAdding: .day, value: n, to: d) ?? d)
}

private func dayNumber(_ day: String) -> String {
    String(Int(day.suffix(2)) ?? 0)
}

private let monthTitle: DateFormatter = {
    let f = DateFormatter()
    f.setLocalizedDateFormatFromTemplate("MMMM yyyy")
    return f
}()

private let weekdayShort: DateFormatter = {
    let f = DateFormatter()
    f.setLocalizedDateFormatFromTemplate("EEE")
    return f
}()

private let dayAndMonth: DateFormatter = {
    let f = DateFormatter()
    f.setLocalizedDateFormatFromTemplate("EEE d MMM")
    return f
}()

private func isCompact() -> Bool {
    #if os(iOS)
    return UIDevice.current.userInterfaceIdiom == .phone
    #else
    return false
    #endif
}

/// The calendar: a month of days with their tasks, or a week as an hourly
/// timetable where tasks take as long as their duration. Drag a task onto
/// a day (or an hour) to move it there; tap a day or an hour to add there.
struct CalendarView: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject private var feeds = CalendarFeeds.shared
    let listId: String
    let showCompleted: Bool
    @AppStorage("calendar.week") private var week = false
    @State private var anchor = dayString(Date())
    @State private var picked = dayString(Date())
    @State private var adding: AddAt?
    @State private var opened: String?

    struct AddAt: Identifiable {
        let day: String
        let time: String?
        var id: String { day + (time ?? "") }
    }

    var body: some View {
        let _ = model.rev
        VStack(spacing: 0) {
            header
            Divider()
            if week {
                WeekGrid(listId: listId, start: model.core.weekStart(day: anchor), showCompleted: showCompleted, open: open, add: { adding = AddAt(day: $0, time: $1) })
            } else {
                month
            }
        }
        .sheet(item: $adding) { at in
            AddTaskSheet(listId: listId, day: at.day, time: at.time).environmentObject(model)
        }
        .onAppear { feeds.refreshIfOld() }
        #if os(iOS)
        .background(
            NavigationLink(
                destination: Group { if let id = opened { TaskView(taskId: id) } },
                isActive: Binding(get: { opened != nil }, set: { if !$0 { opened = nil } })
            ) { EmptyView() }
            .hidden()
        )
        #endif
    }

    private func open(_ id: String) {
        #if os(iOS)
        opened = id
        #else
        model.selectedTask = id
        #endif
    }

    private var header: some View {
        HStack(spacing: 10) {
            Button { anchor = shift(-1) } label: { Image(systemName: "chevron.backward") }
                .accessibilityLabel(T("Earlier"))
            Button(T("Today")) {
                anchor = dayString(Date())
                picked = anchor
            }
            Button { anchor = shift(1) } label: { Image(systemName: "chevron.forward") }
                .accessibilityLabel(T("Later"))
            Text(title)
                .font(.headline)
                .lineLimit(1)
            Spacer()
            Picker("", selection: $week) {
                Text(T("Month")).tag(false)
                Text(T("Week")).tag(true)
            }
            .pickerStyle(.segmented)
            .frame(width: 150)
        }
        .buttonStyle(.borderless)
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
    }

    private var title: String {
        guard let d = dayDate(anchor) else { return "" }
        if week {
            let start = model.core.weekStart(day: anchor)
            let end = addDays(start, 6)
            return (dayDate(start).map { dayAndMonth.string(from: $0) } ?? "") + " – " + (dayDate(end).map { dayAndMonth.string(from: $0) } ?? "")
        }
        return monthTitle.string(from: d)
    }

    private func shift(_ by: Int) -> String {
        guard let d = dayDate(anchor) else { return anchor }
        let cal = Calendar(identifier: .gregorian)
        let next = week ? cal.date(byAdding: .day, value: 7 * by, to: d) : cal.date(byAdding: .month, value: by, to: d)
        return dayString(next ?? d)
    }

    // MARK: Month

    private var month: some View {
        let first = String(anchor.prefix(8)) + "01"
        let start = model.core.weekStart(day: first)
        let days = (0..<42).map { addDays(start, $0) }
        let tasks = model.core.calendar(listId: listId, from: days[0], to: days[41], showCompleted: showCompleted)
        let byDay = Dictionary(grouping: tasks, by: { $0.dueDate ?? "" })
        let compact = isCompact()
        let monthPrefix = String(anchor.prefix(7))
        return ScrollView {
            VStack(spacing: 0) {
                HStack(spacing: 0) {
                    ForEach(0..<7, id: \.self) { i in
                        Text(dayDate(days[i]).map { weekdayShort.string(from: $0) } ?? "")
                            .font(.caption)
                            .foregroundColor(.secondary)
                            .frame(maxWidth: .infinity)
                    }
                }
                .padding(.vertical, 4)
                ForEach(0..<6, id: \.self) { row in
                    HStack(spacing: 0) {
                        ForEach(0..<7, id: \.self) { col in
                            let day = days[row * 7 + col]
                            MonthCell(
                                day: day,
                                tasks: byDay[day] ?? [],
                                events: feeds.on(day),
                                inMonth: day.hasPrefix(monthPrefix),
                                picked: day == picked,
                                compact: compact,
                                open: open
                            )
                            .onTapGesture {
                                if picked == day && !compact {
                                    adding = AddAt(day: day, time: nil)
                                }
                                picked = day
                            }
                        }
                    }
                }
                if compact {
                    dayList(byDay[picked] ?? [])
                }
            }
            .padding(.horizontal, 6)
        }
    }

    /// On a phone, the picked day's tasks under the month.
    private func dayList(_ tasks: [TaskRow]) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text(dayDate(picked).map { dayAndMonth.string(from: $0) } ?? picked)
                    .font(.headline)
                Spacer()
                Button { adding = AddAt(day: picked, time: nil) } label: { Image(systemName: "plus.circle.fill") }
                    .font(.title3)
                    .accessibilityLabel(T("Add task"))
            }
            ForEach(feeds.on(picked), id: \.key) { e in
                HStack {
                    Text(e.time ?? "").font(.caption.monospacedDigit()).frame(width: 44, alignment: .leading)
                    Text(e.title ?? "")
                    Spacer()
                }
                .foregroundColor(.secondary)
                .padding(8)
                .background(RoundedRectangle(cornerRadius: 8).fill(Color.secondary.opacity(0.08)))
            }
            if tasks.isEmpty && feeds.on(picked).isEmpty {
                Text(L("empty_list")).font(.callout).foregroundColor(.secondary)
            }
            ForEach(tasks, id: \.id) { row in
                TaskCard(row: row, open: open)
            }
        }
        .padding(12)
    }
}

private struct MonthCell: View {
    @EnvironmentObject private var model: AppModel
    let day: String
    let tasks: [TaskRow]
    let events: [CalendarFeeds.Event]
    let inMonth: Bool
    let picked: Bool
    let compact: Bool
    let open: (String) -> Void
    @State private var targeted = false

    var body: some View {
        let today = day == dayString(Date())
        VStack(alignment: .leading, spacing: 2) {
            Text(dayNumber(day))
                .font(.caption.weight(today ? .bold : .regular))
                .foregroundColor(today ? .white : (inMonth ? .primary : .secondary))
                .padding(.horizontal, 5)
                .padding(.vertical, 1)
                .background(Capsule().fill(today ? Color.brand : Color.clear))
            if compact {
                HStack(spacing: 2) {
                    ForEach(tasks.prefix(4), id: \.id) { t in
                        Circle().fill(Color.priority(t.priority)).frame(width: 5, height: 5)
                    }
                    ForEach(events.prefix(2), id: \.key) { _ in
                        Circle().fill(Color.secondary.opacity(0.5)).frame(width: 5, height: 5)
                    }
                }
                .frame(height: 6)
            } else {
                ForEach(events.prefix(2), id: \.key) { e in
                    Text((e.time.map { $0 + " " } ?? "") + (e.title ?? ""))
                        .font(.caption2)
                        .foregroundColor(.secondary)
                        .lineLimit(1)
                        .padding(.horizontal, 4)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(RoundedRectangle(cornerRadius: 3).fill(Color.secondary.opacity(0.12)))
                }
                ForEach(tasks.prefix(4), id: \.id) { t in
                    Text(t.title)
                        .font(.caption2)
                        .strikethrough(t.checked)
                        .lineLimit(1)
                        .padding(.horizontal, 4)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(RoundedRectangle(cornerRadius: 3).fill(model.taskColour(priority: t.priority, projectColor: t.projectColor).opacity(0.18)))
                        .onTapGesture { open(t.id) }
                        .onDrag { NSItemProvider(object: t.id as NSString) }
                }
                if tasks.count > 4 {
                    Text("+\(tasks.count - 4)").font(.caption2).foregroundColor(.secondary)
                }
            }
            Spacer(minLength: 0)
        }
        .padding(3)
        .frame(maxWidth: .infinity, minHeight: compact ? 44 : 92, alignment: .topLeading)
        .background(
            RoundedRectangle(cornerRadius: 6)
                .fill(targeted || picked ? Color.brand.opacity(0.12) : Color.secondary.opacity(inMonth ? 0.05 : 0.02))
        )
        .padding(1.5)
        .contentShape(Rectangle())
        .onDrop(of: [taskDragType], isTargeted: $targeted) { providers in
            dropTasks(providers, on: "date:" + day, before: nil)
        }
    }
}

/// Seven days side by side, hour by hour.
private struct WeekGrid: View {
    @EnvironmentObject private var model: AppModel
    @ObservedObject private var feeds = CalendarFeeds.shared
    let listId: String
    let start: String
    let showCompleted: Bool
    let open: (String) -> Void
    let add: (String, String?) -> Void
    private let hourHeight: CGFloat = 48
    private let gutter: CGFloat = 40

    var body: some View {
        let days = (0..<7).map { addDays(start, $0) }
        let tasks = model.core.calendar(listId: listId, from: days[0], to: days[6], showCompleted: showCompleted)
        let byDay = Dictionary(grouping: tasks, by: { $0.dueDate ?? "" })
        VStack(spacing: 0) {
            // Day names, and the tasks without a time.
            HStack(alignment: .top, spacing: 0) {
                Color.clear.frame(width: gutter, height: 1)
                ForEach(days, id: \.self) { day in
                    VStack(spacing: 3) {
                        Text(dayDate(day).map { weekdayShort.string(from: $0) + " " + dayNumber(day) } ?? day)
                            .font(.caption.weight(day == dayString(Date()) ? .bold : .regular))
                            .foregroundColor(day == dayString(Date()) ? .brand : .primary)
                        ForEach(feeds.on(day).filter { $0.time == nil }.prefix(2), id: \.key) { e in
                            Text(e.title ?? "")
                                .font(.caption2)
                                .foregroundColor(.secondary)
                                .lineLimit(1)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .background(RoundedRectangle(cornerRadius: 3).fill(Color.secondary.opacity(0.12)))
                        }
                        ForEach((byDay[day] ?? []).filter { $0.dueTime == nil }.prefix(3), id: \.id) { t in
                            chip(t)
                        }
                    }
                    .frame(maxWidth: .infinity, minHeight: 34, alignment: .top)
                    .contentShape(Rectangle())
                    .onTapGesture { add(day, nil) }
                    .onDrop(of: [taskDragType], isTargeted: nil) { providers in
                        loadDraggedTask(providers) { id in
                            if model.core.setDue(id: id, date: day, time: nil) { model.changed() }
                        }
                    }
                }
            }
            .padding(.vertical, 4)
            Divider()
            ScrollViewReader { proxy in
                ScrollView {
                    ZStack(alignment: .topLeading) {
                        hours(days)
                        HStack(alignment: .top, spacing: 0) {
                            Color.clear.frame(width: gutter)
                            ForEach(days, id: \.self) { day in
                                ZStack(alignment: .topLeading) {
                                    events(feeds.on(day).filter { $0.time != nil })
                                    timed((byDay[day] ?? []).filter { $0.dueTime != nil })
                                }
                                .frame(maxWidth: .infinity, alignment: .topLeading)
                            }
                        }
                    }
                    .frame(height: hourHeight * 24)
                }
                .onAppear { proxy.scrollTo(8, anchor: .top) }
            }
        }
    }

    private func hours(_ days: [String]) -> some View {
        VStack(spacing: 0) {
            ForEach(0..<24, id: \.self) { h in
                HStack(spacing: 0) {
                    Text(String(format: "%02d", h))
                        .font(.caption2)
                        .foregroundColor(.secondary)
                        .frame(width: gutter, alignment: .topTrailing)
                        .padding(.trailing, 4)
                    ForEach(days, id: \.self) { day in
                        Rectangle()
                            .fill(Color.secondary.opacity(0.001))
                            .overlay(Rectangle().stroke(Color.secondary.opacity(0.12), lineWidth: 0.5))
                            .contentShape(Rectangle())
                            .onTapGesture { add(day, String(format: "%02d:00", h)) }
                            .onDrop(of: [taskDragType], isTargeted: nil) { providers in
                                loadDraggedTask(providers) { id in
                                    if model.core.setDue(id: id, date: day, time: String(format: "%02d:00", h)) { model.changed() }
                                }
                            }
                    }
                }
                .frame(height: hourHeight)
                .id(h)
            }
        }
    }

    private func timed(_ tasks: [TaskRow]) -> some View {
        ZStack(alignment: .topLeading) {
            Color.clear
            ForEach(tasks, id: \.id) { t in
                let minutes = minutesOf(t.dueTime)
                let length = max(CGFloat(t.duration ?? 30), 20)
                Text(t.title)
                    .font(.caption2)
                    .strikethrough(t.checked)
                    .lineLimit(Int(max(1, length / 15)))
                    .padding(3)
                    .frame(maxWidth: .infinity, alignment: .topLeading)
                    .frame(height: length / 60 * hourHeight - 2, alignment: .topLeading)
                    .background(RoundedRectangle(cornerRadius: 4).fill((t.projectColor.isEmpty && !model.colourByPriority ? Color.brand : model.taskColour(priority: t.priority, projectColor: t.projectColor)).opacity(0.25)))
                    .overlay(alignment: .leading) {
                        Rectangle().fill(Color.priority(t.priority)).frame(width: 2)
                    }
                    .padding(.horizontal, 1)
                    .offset(y: CGFloat(minutes) / 60 * hourHeight)
                    .onTapGesture { open(t.id) }
                    .onDrag { NSItemProvider(object: t.id as NSString) }
            }
        }
    }

    private func events(_ list: [CalendarFeeds.Event]) -> some View {
        ZStack(alignment: .topLeading) {
            Color.clear
            ForEach(list, id: \.key) { e in
                Text(e.title ?? "")
                    .font(.caption2)
                    .foregroundColor(.secondary)
                    .lineLimit(2)
                    .padding(3)
                    .frame(maxWidth: .infinity, alignment: .topLeading)
                    .frame(height: CGFloat(e.minutes) / 60 * hourHeight - 2, alignment: .topLeading)
                    .background(RoundedRectangle(cornerRadius: 4).fill(Color.secondary.opacity(0.14)))
                    .padding(.horizontal, 1)
                    .offset(y: CGFloat(minutesOf(e.time)) / 60 * hourHeight)
                    .allowsHitTesting(false)
            }
        }
    }

    private func chip(_ t: TaskRow) -> some View {
        Text(t.title)
            .font(.caption2)
            .lineLimit(1)
            .padding(.horizontal, 3)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(RoundedRectangle(cornerRadius: 3).fill(Color.brand.opacity(0.15)))
            .onTapGesture { open(t.id) }
            .onDrag { NSItemProvider(object: t.id as NSString) }
    }

    private func minutesOf(_ time: String?) -> Int {
        let parts = (time ?? "0:0").split(separator: ":").compactMap { Int($0) }
        return (parts.first ?? 0) * 60 + (parts.count > 1 ? parts[1] : 0)
    }
}

/// Add a task on a day (and hour) picked in the calendar.
struct AddTaskSheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    let listId: String
    let day: String
    let time: String?
    @State private var text = ""
    /// The project the task goes to: the calendar's own project, or the
    /// Inbox ("") in other lists.
    @State private var project: String

    init(listId: String, day: String, time: String?) {
        self.listId = listId
        self.day = day
        self.time = time
        _project = State(initialValue: listId.hasPrefix("project:") ? String(listId.dropFirst("project:".count)) : "")
    }

    var body: some View {
        SheetContainer {
            Form {
                TextField(L("quick_add_hint"), text: $text)
                    .onSubmit(save)
                Text([dayDate(day).map { dayAndMonth.string(from: $0) } ?? day, time ?? ""].filter { !$0.isEmpty }.joined(separator: " "))
                    .foregroundColor(.secondary)
                Picker(L("project"), selection: $project) {
                    Text(L("list_inbox")).tag("")
                    ForEach(model.core.projects(), id: \.id) { Text($0.name).tag($0.id) }
                }
            }
            .groupedForm()
            .themedBackground()
            .navigationTitle(T("Add task"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Cancel")) { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(T("Add"), action: save).disabled(text.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
        }
        #if os(macOS)
        .frame(width: 400, height: 210)
        #endif
    }

    private func save() {
        let trimmed = text.trimmingCharacters(in: .whitespaces)
        guard !trimmed.isEmpty else { return }
        let list = project.isEmpty ? "inbox" : "project:" + project
        if let id = model.core.add(text: trimmed, listId: list, parentId: nil) {
            _ = model.core.setDue(id: id, date: day, time: time ?? model.core.task(id: id)?.dueTime)
        }
        model.changed()
        dismiss()
    }
}

/// The Eisenhower matrix: important against urgent, four boxes; drag a
/// task to another box to change its priority or date.
struct MatrixView: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    @State private var opened: String?

    var body: some View {
        let _ = model.rev
        let boxes = model.core.matrix(listId: listId)
        GeometryReader { geo in
            let stacked = geo.size.width < 620
            ScrollView(stacked ? .vertical : []) {
                if stacked {
                    VStack(spacing: 10) {
                        ForEach(boxes, id: \.key) { box($0, height: nil) }
                    }
                    .padding(10)
                } else {
                    let h = (geo.size.height - 30) / 2
                    VStack(spacing: 10) {
                        HStack(spacing: 10) {
                            if boxes.count == 4 {
                                box(boxes[0], height: h)
                                box(boxes[1], height: h)
                            }
                        }
                        HStack(spacing: 10) {
                            if boxes.count == 4 {
                                box(boxes[2], height: h)
                                box(boxes[3], height: h)
                            }
                        }
                    }
                    .padding(10)
                }
            }
        }
        #if os(iOS)
        .background(
            NavigationLink(
                destination: Group { if let id = opened { TaskView(taskId: id) } },
                isActive: Binding(get: { opened != nil }, set: { if !$0 { opened = nil } })
            ) { EmptyView() }
            .hidden()
        )
        #endif
    }

    private func open(_ id: String) {
        #if os(iOS)
        opened = id
        #else
        model.selectedTask = id
        #endif
    }

    private func colour(_ target: String) -> Color {
        switch target {
        case "matrix:1:1": return .brand
        case "matrix:1:0": return .priority(3)
        case "matrix:0:1": return .priority(2)
        default: return .secondary
        }
    }

    @ViewBuilder private func box(_ column: Column, height: CGFloat?) -> some View {
        let subtitle = column.key.split(separator: "|", maxSplits: 1).last.map(String.init) ?? ""
        let parts = column.target.split(separator: ":")
        let important = parts.count == 3 && parts[1] == "1"
        let urgent = parts.count == 3 && parts[2] == "1"
        VStack(alignment: .leading, spacing: 6) {
            HStack(alignment: .firstTextBaseline) {
                Text(column.title).font(.headline).foregroundColor(colour(column.target))
                Text(subtitle).font(.caption).foregroundColor(.secondary)
                Spacer()
                Text("\(column.tasks.count)").font(.callout.monospacedDigit()).foregroundColor(.secondary)
            }
            if height == nil {
                ForEach(column.tasks, id: \.id) { TaskCard(row: $0, open: open) }
            } else {
                ScrollView {
                    LazyVStack(spacing: 6) {
                        ForEach(column.tasks, id: \.id) { TaskCard(row: $0, open: open) }
                    }
                }
            }
        }
        .padding(10)
        .frame(maxWidth: .infinity, minHeight: height ?? 80, maxHeight: height, alignment: .topLeading)
        .background(RoundedRectangle(cornerRadius: 14).fill(colour(column.target).opacity(0.08)))
        .onDrop(of: [taskDragType], isTargeted: nil) { providers in
            loadDraggedTask(providers) { id in
                if model.core.matrixDrop(id: id, wantImportant: important, wantUrgent: urgent) { model.changed() }
            }
        }
    }
}

/// Five weeks across: each dated task as a bar from its date to its
/// deadline. Drag a bar to move it, or its ends to stretch it.
struct TimelineView: View {
    @EnvironmentObject private var model: AppModel
    let listId: String
    @State private var anchor = dayString(Date())
    @State private var opened: String?
    private let dayWidth: CGFloat = 34
    private let rowHeight: CGFloat = 30
    private let days = 35

    var body: some View {
        let _ = model.rev
        let start = model.core.weekStart(day: anchor)
        let bars = model.core.timeline(listId: listId, start: start, days: UInt32(days))
        VStack(spacing: 0) {
            HStack(spacing: 10) {
                Button { anchor = addDays(anchor, -7) } label: { Image(systemName: "chevron.left") }
                    .accessibilityLabel(T("Earlier"))
                Button(T("Today")) { anchor = dayString(Date()) }
                Button { anchor = addDays(anchor, 7) } label: { Image(systemName: "chevron.right") }
                    .accessibilityLabel(T("Later"))
                Text(range(start))
                    .font(.headline)
                Spacer()
            }
            .buttonStyle(.borderless)
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            // The bars are placed and dragged by x, so time runs left to
            // right in right-to-left languages too.
            .environment(\.layoutDirection, .leftToRight)
            Divider()
            if bars.isEmpty {
                EmptyState(text: T("No dated tasks in these five weeks. Give tasks a date and a deadline to see them as bars."), systemImage: "chart.bar.xaxis")
            } else {
                // From the top left: a scroll view alone centred the bars,
                // so a phone showed them halfway down an empty screen.
                GeometryReader { geo in
                    ScrollView([.horizontal, .vertical]) {
                        VStack(alignment: .leading, spacing: 0) {
                            dayHeader(start)
                            ZStack(alignment: .topLeading) {
                                grid(start, rows: bars.count)
                                ForEach(Array(bars.enumerated()), id: \.element.id) { i, bar in
                                    TimelineBarView(bar: bar, start: start, dayWidth: dayWidth, open: open)
                                        .offset(y: CGFloat(i) * rowHeight + 3)
                                }
                            }
                            .frame(width: dayWidth * CGFloat(days), height: CGFloat(bars.count) * rowHeight + 6, alignment: .topLeading)
                        }
                        .padding(8)
                        .frame(minWidth: geo.size.width, minHeight: geo.size.height, alignment: .topLeading)
                    }
                    .environment(\.layoutDirection, .leftToRight)
                }
            }
        }
        #if os(iOS)
        .background(
            NavigationLink(
                destination: Group { if let id = opened { TaskView(taskId: id) } },
                isActive: Binding(get: { opened != nil }, set: { if !$0 { opened = nil } })
            ) { EmptyView() }
            .hidden()
        )
        #endif
    }

    private func open(_ id: String) {
        #if os(iOS)
        opened = id
        #else
        model.selectedTask = id
        #endif
    }

    private func range(_ start: String) -> String {
        let end = addDays(start, days - 1)
        return (dayDate(start).map { dayAndMonth.string(from: $0) } ?? "") + " – " + (dayDate(end).map { dayAndMonth.string(from: $0) } ?? "")
    }

    private func dayHeader(_ start: String) -> some View {
        HStack(spacing: 0) {
            ForEach(0..<days, id: \.self) { i in
                let day = addDays(start, i)
                VStack(spacing: 1) {
                    Text(dayDate(day).map { weekdayShort.string(from: $0) } ?? "")
                        .font(.system(size: 9))
                    Text(dayNumber(day)).font(.caption2.weight(day == dayString(Date()) ? .bold : .regular))
                }
                .foregroundColor(day == dayString(Date()) ? .brand : .secondary)
                .frame(width: dayWidth)
            }
        }
        .padding(.bottom, 4)
    }

    private func grid(_ start: String, rows: Int) -> some View {
        HStack(spacing: 0) {
            ForEach(0..<days, id: \.self) { i in
                let day = addDays(start, i)
                let weekend = dayDate(day).map { Calendar.current.isDateInWeekend($0) } ?? false
                Rectangle()
                    .fill(day == dayString(Date()) ? Color.brand.opacity(0.10) : Color.secondary.opacity(weekend ? 0.07 : 0.02))
                    .overlay(Rectangle().stroke(Color.secondary.opacity(0.10), lineWidth: 0.5))
                    .frame(width: dayWidth)
            }
        }
    }
}

private struct TimelineBarView: View {
    @EnvironmentObject private var model: AppModel
    let bar: TimelineBar
    let start: String
    let dayWidth: CGFloat
    let open: (String) -> Void
    @State private var drag: CGFloat = 0
    @State private var part = "move"

    var body: some View {
        let from = daysBetween(start, bar.from)
        let length = daysBetween(bar.from, bar.to) + 1
        let x = CGFloat(from) * dayWidth
        let width = CGFloat(length) * dayWidth - 4
        let shownX = part == "end" ? x : x + drag
        let shownWidth = max(dayWidth - 4, part == "move" ? width : (part == "start" ? width - drag : width + drag))
        HStack(spacing: 0) {
            handle("start")
            Text(bar.title)
                .font(.caption)
                .lineLimit(1)
                .padding(.horizontal, 4)
                .frame(maxWidth: .infinity, alignment: .leading)
            if bar.hasDeadline {
                Image(systemName: "flag.fill").font(.system(size: 8)).padding(.trailing, 2)
            }
            handle("end")
        }
        .foregroundColor(.white)
        .frame(width: shownWidth, height: 24)
        .background(RoundedRectangle(cornerRadius: 6).fill(model.taskColour(priority: bar.priority, projectColor: bar.color)))
        .overlay(alignment: .leading) {
            RoundedRectangle(cornerRadius: 2).fill(Color.priority(bar.priority)).frame(width: 3).padding(.vertical, 3)
        }
        .offset(x: shownX + 2)
        .onTapGesture { open(bar.id) }
        .gesture(dragGesture("move"))
        .help(bar.project.isEmpty ? bar.title : bar.title + " · " + bar.project)
    }

    private func handle(_ which: String) -> some View {
        Rectangle()
            .fill(Color.white.opacity(0.001))
            .frame(width: 10)
            .contentShape(Rectangle())
            .gesture(dragGesture(which))
    }

    private func dragGesture(_ which: String) -> some Gesture {
        DragGesture(minimumDistance: 4)
            .onChanged { value in
                part = which
                drag = value.translation.width
            }
            .onEnded { value in
                let days = Int((value.translation.width / dayWidth).rounded())
                drag = 0
                if days != 0, model.core.timelineDrag(id: bar.id, part: which, days: Int32(days)) {
                    model.changed()
                }
                part = "move"
            }
    }

    private func daysBetween(_ a: String, _ b: String) -> Int {
        guard let da = dayDate(a), let db = dayDate(b) else { return 0 }
        return Int((db.timeIntervalSince(da) / calendarDay).rounded())
    }
}

/// "Plan my day": late, due and important tasks one at a time, each sent
/// to today, tomorrow, next week or some day, or done.
struct PlanDaySheet: View {
    @EnvironmentObject private var model: AppModel
    @Environment(\.dismiss) private var dismiss
    @State private var tasks: [TaskRow] = []
    @State private var at = 0
    @State private var planned = 0
    @State private var loaded = false

    var body: some View {
        SheetContainer {
            VStack(alignment: .leading, spacing: 14) {
                if at < tasks.count {
                    let task = tasks[at]
                    Text(T("{at} of {total}", ["at": String(at + 1), "total": String(tasks.count)]))
                        .font(.callout)
                        .foregroundColor(.secondary)
                    Text(task.title).font(.title3.weight(.semibold))
                    TaskMeta(row: task)
                    LazyVGrid(columns: [GridItem(.adaptive(minimum: 120), spacing: 10)], spacing: 10) {
                        step(T("Today"), "today", task, primary: true)
                        step(T("Tomorrow"), "tomorrow", task)
                        step(T("Next week"), "next week", task)
                        step(L("list_someday"), "someday", task)
                        step(T("Done"), "done", task)
                        Button(T("Skip")) { at += 1 }
                            .buttonStyle(.bordered)
                    }
                } else if loaded {
                    Text(tasks.isEmpty
                        ? T("Nothing to plan: no late, due or undated important tasks.")
                        : TN("Done. {n} task planned.", "Done. {n} tasks planned.", planned))
                        .font(.title3)
                    Button(T("Show Today")) {
                        model.selectedList = "today"
                        dismiss()
                    }
                    .buttonStyle(.borderedProminent)
                }
                Spacer()
            }
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .leading)
            .navigationTitle(T("Plan my day"))
            .inlineTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button(T("Stop planning")) { dismiss() } }
            }
        }
        .onAppear {
            if !loaded {
                tasks = model.core.planDay()
                loaded = true
            }
        }
        #if os(macOS)
        .frame(width: 480, height: 360)
        #endif
    }

    private func step(_ label: String, _ what: String, _ task: TaskRow, primary: Bool = false) -> some View {
        Group {
            if primary {
                Button(label) { run(what, task) }.buttonStyle(.borderedProminent)
            } else {
                Button(label) { run(what, task) }.buttonStyle(.bordered)
            }
        }
    }

    private func run(_ what: String, _ task: TaskRow) {
        if model.core.planStep(id: task.id, what: what) {
            planned += 1
            model.changed()
        }
        at += 1
    }
}
