import SwiftUI
import WidgetKit
#if compiler(>=5.9)
// Button(intent:) comes from SwiftUI and App Intents together.
import AppIntents
#endif

// The home screen and Lock Screen widget: today's and overdue tasks, like
// the Android app's Today widget. Tap the circle to complete a task (iOS 17
// and newer), the task to open it, + to add one. The app writes what it
// shows (Widget/WidgetShared.swift).

@main
struct DolistyWidgets: WidgetBundle {
    var body: some Widget {
        TodayWidget()
    }
}

private func W(_ key: String) -> String {
    NSLocalizedString(key, comment: "")
}

struct TodayWidget: Widget {
    var body: some WidgetConfiguration {
        StaticConfiguration(kind: "today", provider: TodayProvider()) { entry in
            TodayWidgetView(entry: entry)
        }
        .configurationDisplayName(W("widget_name"))
        .description(W("widget_description"))
        .supportedFamilies(TodayWidget.families)
    }

    static var families: [WidgetFamily] {
        var out: [WidgetFamily] = [.systemSmall, .systemMedium, .systemLarge, .systemExtraLarge]
        if #available(iOS 16.0, *) {
            out += [.accessoryRectangular, .accessoryInline, .accessoryCircular]
        }
        return out
    }
}

struct TodayEntry: TimelineEntry {
    let date: Date
    /// Nil until the app has run once (or without the shared App Group).
    let feed: TodayFeed?
}

struct TodayProvider: TimelineProvider {
    func placeholder(in context: Context) -> TodayEntry {
        TodayEntry(date: Date(), feed: TodayFeed.sample)
    }

    func getSnapshot(in context: Context, completion: @escaping (TodayEntry) -> Void) {
        let feed = SharedBox.readFeed()
        completion(TodayEntry(date: Date(), feed: feed ?? (context.isPreview ? TodayFeed.sample : nil)))
    }

    /// Now, and each of the next midnights: tomorrow's tasks join the list
    /// and today's turn overdue even if the app does not run. The app asks
    /// for a new timeline whenever its data changes.
    func getTimeline(in context: Context, completion: @escaping (Timeline<TodayEntry>) -> Void) {
        let feed = SharedBox.readFeed()
        var entries = [TodayEntry(date: Date(), feed: feed)]
        let calendar = Calendar.current
        var day = calendar.startOfDay(for: Date())
        for _ in 0..<3 {
            guard let next = calendar.date(byAdding: .day, value: 1, to: day) else { break }
            day = next
            entries.append(TodayEntry(date: day, feed: feed))
        }
        completion(Timeline(entries: entries, policy: .atEnd))
    }
}

extension TodayFeed {
    static var sample: TodayFeed {
        let today = TodayFeed.dayString(Date())
        return TodayFeed(day: today, tasks: [
            FeedTask(id: "1", title: "Call Anna", isNote: false, priority: 1, day: today, time: "09:00", dueLabel: "9:00", project: "Work"),
            FeedTask(id: "2", title: "Buy milk", isNote: false, priority: 4, day: today, time: nil, dueLabel: nil, project: ""),
            FeedTask(id: "3", title: "Finish the report", isNote: false, priority: 2, day: today, time: nil, dueLabel: nil, project: "Work"),
        ], counts: ["1", "2", "3"])
    }
}

private let brand = Color(red: 0xE8 / 255, green: 0x32 / 255, blue: 0x1F / 255)

private func ring(_ priority: Int) -> Color {
    switch priority {
    case 1: return brand
    case 2: return Color(red: 0xE6 / 255, green: 0x8A / 255, blue: 0)
    case 3: return Color(red: 0x3A / 255, green: 0x7B / 255, blue: 0xD5 / 255)
    default: return .secondary
    }
}

struct TodayWidgetView: View {
    @Environment(\.widgetFamily) private var family
    let entry: TodayEntry

    private var tasks: [FeedTask] { entry.feed?.tasks(on: entry.date) ?? [] }

    var body: some View {
        content
            .widgetURL(DolistyLink.today)
            .widgetBackground(padded: isHome)
    }

    private var isHome: Bool {
        let home: [WidgetFamily] = [.systemSmall, .systemMedium, .systemLarge, .systemExtraLarge]
        return home.contains(family)
    }

    @ViewBuilder private var content: some View {
        if isHome {
            home
        } else {
            if #available(iOS 16.0, *) {
                accessory
            }
        }
    }

    /// The Lock Screen's shapes (iOS 16 and newer).
    @available(iOS 16.0, *)
    @ViewBuilder private var accessory: some View {
        if family == .accessoryInline {
            Label(inline, systemImage: "checklist")
        } else if family == .accessoryCircular {
            ZStack {
                AccessoryWidgetBackground()
                VStack(spacing: 0) {
                    Text(String(tasks.count)).font(.title2.bold())
                    Image(systemName: "checklist").font(.caption2)
                }
            }
        } else {
            VStack(alignment: .leading, spacing: 1) {
                Text(header).font(.headline).lineLimit(1)
                ForEach(tasks.prefix(2)) { task in
                    Text(task.title).font(.caption).lineLimit(1)
                }
                if tasks.isEmpty {
                    Text(entry.feed == nil ? W("widget_open_app") : W("widget_empty")).font(.caption).lineLimit(2)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }

    private var header: String {
        let count = entry.feed?.count(tasks.count) ?? ""
        return count.isEmpty ? W("list_today") : W("list_today") + " · " + count
    }

    private var inline: String {
        guard let feed = entry.feed else { return W("list_today") }
        return tasks.isEmpty ? W("widget_empty") : W("list_today") + ": " + feed.count(tasks.count)
    }

    private var rows: Int {
        switch family {
        case .systemSmall: return 3
        case .systemMedium: return 3
        case .systemLarge: return 8
        default: return 12
        }
    }

    private var home: some View {
        VStack(alignment: .leading, spacing: family == .systemSmall ? 4 : 6) {
            HStack(alignment: .firstTextBaseline) {
                Text(W("list_today"))
                    .font(.headline)
                    .lineLimit(1)
                Spacer(minLength: 4)
                Text(entry.feed?.count(tasks.count) ?? "")
                    .font(.caption)
                    .foregroundColor(.secondary)
                    .lineLimit(1)
                if family != .systemSmall {
                    Link(destination: DolistyLink.add) {
                        Image(systemName: "plus.circle.fill")
                            .font(.title3)
                            .foregroundColor(brand)
                    }
                    .accessibilityLabel(W("widget_add"))
                }
            }
            if tasks.isEmpty {
                Spacer(minLength: 0)
                Text(entry.feed == nil ? W("widget_open_app") : W("widget_empty"))
                    .font(.subheadline)
                    .foregroundColor(.secondary)
                    .frame(maxWidth: .infinity, alignment: .center)
                    .multilineTextAlignment(.center)
                Spacer(minLength: 0)
            } else {
                ForEach(tasks.prefix(rows)) { task in
                    row(task)
                    if family != .systemSmall && task.id != tasks.prefix(rows).last?.id {
                        Divider()
                    }
                }
                Spacer(minLength: 0)
            }
        }
    }

    @ViewBuilder private func row(_ task: FeedTask) -> some View {
        let small = family == .systemSmall
        HStack(spacing: small ? 6 : 10) {
            check(task, size: small ? 13 : 18)
            if small {
                Text(task.title).font(.caption).lineLimit(1)
            } else {
                Link(destination: DolistyLink.task(task.id)) {
                    VStack(alignment: .leading, spacing: 1) {
                        Text(task.title)
                            .font(.subheadline)
                            .foregroundColor(.primary)
                            .lineLimit(1)
                        let detail = entry.feed?.detail(task, on: entry.date) ?? ""
                        if !detail.isEmpty {
                            Text(detail)
                                .font(.caption2)
                                .foregroundColor(entry.feed?.isOverdue(task, on: entry.date) == true ? brand : .secondary)
                                .lineLimit(1)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
    }

    @ViewBuilder private func check(_ task: FeedTask, size: CGFloat) -> some View {
        let circle = Circle()
            .strokeBorder(ring(task.priority), lineWidth: 1.6)
            .frame(width: size, height: size)
            .opacity(task.isNote ? 0 : 1)
        #if compiler(>=5.9)
        if #available(iOS 17.0, *), !task.isNote {
            Button(intent: CompleteFromWidgetIntent(taskId: task.id)) { circle }
                .buttonStyle(.plain)
                .accessibilityLabel(W("widget_complete"))
        } else {
            circle
        }
        #else
        circle
        #endif
    }
}

private extension View {
    /// The system background, as iOS 17 and newer ask widgets to declare
    /// it (and add their own margins); older iOS gets the margins here.
    @ViewBuilder func widgetBackground(padded: Bool) -> some View {
        #if compiler(>=5.9)
        if #available(iOS 17.0, *) {
            containerBackground(.background, for: .widget)
        } else if padded {
            padding()
        } else {
            self
        }
        #else
        if padded { padding() } else { self }
        #endif
    }
}
