import SwiftUI
import WatchKit

/// Dolisty on the Apple Watch: today's tasks from the iPhone, a tap to
/// complete one, and a new task by dictation (or Scribble, or the
/// keyboard of the newer watches).
@main
struct DolistyWatchApp: App {
    @StateObject private var store = WatchStore.shared

    init() {
        WatchStore.shared.start()
    }

    var body: some Scene {
        WindowGroup {
            NavigationStack {
                TodayView()
            }
            .environmentObject(store)
        }
    }
}

struct TodayView: View {
    @EnvironmentObject private var store: WatchStore
    @State private var newTask = ""

    var body: some View {
        // Redrawn each minute, so that a new day shows its tasks.
        SwiftUI.TimelineView(.everyMinute) { context in
            let tasks = store.tasks(on: context.date)
            List {
                TextField(text: $newTask) {
                    Label(store.text("widget_add"), systemImage: "mic.fill")
                }
                .onSubmit {
                    store.add(newTask)
                    newTask = ""
                }
                .accessibilityHint(store.text("voice"))
                if let note = store.note {
                    Label(note, systemImage: "checkmark.circle.fill")
                        .font(.footnote)
                        .foregroundColor(.green)
                        .listRowBackground(Color.clear)
                }
                if tasks.isEmpty {
                    Text(store.hasFeed ? store.text("widget_empty") : store.text("widget_open_app"))
                        .font(.footnote)
                        .foregroundColor(.secondary)
                        .listRowBackground(Color.clear)
                }
                ForEach(tasks) { task in
                    TaskRow(task: task, detail: store.feed?.detail(task, on: context.date) ?? "",
                            overdue: store.feed?.isOverdue(task, on: context.date) ?? false)
                }
            }
            .navigationTitle(store.text("list_today"))
        }
    }
}

struct TaskRow: View {
    @EnvironmentObject private var store: WatchStore
    let task: WatchTask
    let detail: String
    let overdue: Bool

    var body: some View {
        Button {
            store.complete(task)
        } label: {
            HStack(alignment: .firstTextBaseline, spacing: 8) {
                if !task.isNote {
                    Image(systemName: "circle")
                        .font(.body.weight(.semibold))
                        .foregroundColor(ring)
                }
                VStack(alignment: .leading, spacing: 2) {
                    Text(task.title)
                        .lineLimit(3)
                    if !detail.isEmpty {
                        Text(detail)
                            .font(.footnote)
                            .foregroundColor(overdue ? .red : .secondary)
                            .lineLimit(1)
                    }
                }
            }
        }
        .disabled(task.isNote)
        .accessibilityLabel(task.title)
        .accessibilityHint(task.isNote ? "" : NSLocalizedString("widget_complete", comment: ""))
    }

    /// The priority's colour, as in the app and the widget.
    private var ring: Color {
        switch task.priority {
        case 1: return Color(red: 0.91, green: 0.20, blue: 0.12)
        case 2: return Color(red: 0.90, green: 0.54, blue: 0.0)
        case 3: return Color(red: 0.23, green: 0.48, blue: 0.84)
        default: return .secondary
        }
    }
}
