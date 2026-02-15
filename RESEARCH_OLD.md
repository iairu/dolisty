# Technical Architecture for Porting Todoist Features to Native Swift (macOS 12 & iOS 16)

## 1. Executive Summary and Architectural Strategy

Replicating the feature set of a mature, industry-leading productivity application like Todoist requires a sophisticated orchestration of native system frameworks, advanced data persistence strategies, and custom user interface implementations. This report provides an exhaustive technical analysis and implementation roadmap for porting Todoist’s core functionalities—including nested tasks, Kanban boards, natural language processing (NLP), smart recurrence, and cloud synchronization—to a Swift-based codebase targeting macOS 12 (Monterey) and iOS 16.

The selection of macOS 12 and iOS 16 as target platforms presents a unique architectural challenge known as the "framework divergence gap." While iOS 16 allows the utilization of modern Swift APIs such as `UICalendarView`, `NavigationStack`, and `RegexBuilder`, macOS 12 predates these innovations. This necessitates a bifurcated implementation strategy where the core business logic remains shared, but the user interface and specific platform integrations must adapt to the "lowest common denominator" or employ robust backward-compatible wrappers.

The proposed architecture adopts an "Offline-First" philosophy backed by a local relational database (Core Data) that synchronizes transparently via CloudKit. This ensures the application remains functional without network connectivity—a critical requirement for productivity tools—while leveraging the native Apple ecosystem for seamless state propagation across devices. The subsequent sections dissect each feature module, analyzing the specific engineering requirements to achieve feature parity with Todoist while adhering to the strict constraints of the specified operating systems.

## 2. Data Persistence and Synchronization Architecture

The foundation of a task management application capable of handling nested hierarchies, ordered lists, and complex metadata is its data layer. To support the requirements of nested tasks, projects, and seamless synchronization, a relational database model backed by `Core Data` and synchronized via `CloudKit` is the optimal native solution.

### 2.1 Core Data Schema Design

To replicate Todoist’s hierarchy, the data model must support self-referential relationships (for sub-tasks) and ordered associations (for Kanban columns and project lists). Unlike simple flat-file storage or document-based systems (like Realm or raw JSON), Core Data’s object graph management provides the necessary faulting and relationship handling required for deep task trees.

#### 2.1.1 Entity Modeling and Relationships

**The Task Entity (`TodoItem`)**

The central unit of the application is the `TodoItem`. Unlike flat to-do lists, Todoist tasks function as nodes in a potentially infinite tree structure. The schema must reflect this recursive nature.

| **Attribute**        | **Type**  | **Purpose**                                                  |
| -------------------- | --------- | ------------------------------------------------------------ |
| `id`                 | UUID      | Unique identifier for sync and reference.                    |
| `title`              | String    | The primary task content parsed from Quick Add.              |
| `notes`              | String    | Rich text description or comments.                           |
| `isChecked`          | Boolean   | Completion status.                                           |
| `dueDate`            | Date      | The next occurrence date (Nullable).                         |
| `isRecurring`        | Boolean   | Flag to trigger recurrence logic upon completion.            |
| `recurrenceRule`     | String    | Stores the iCalendar RRULE string (e.g., `FREQ=WEEKLY;BYDAY=FR`). |
| `priority`           | Integer16 | Mapped values: 4 (Red/P1), 3 (Orange/P2), 2 (Blue/P3), 1 (Grey/P4). |
| `kanbanOrder`        | Double    | Floating-point index for O(1) reordering.                    |
| `createdDate`        | Date      | Timestamp for sorting and "Age of Task" analytics.           |
| `attachmentBookmark` | Data      | Security-scoped bookmark for macOS file access.              |

**Relationships:**

- **`parent`**: A generic `TodoItem` relationship with an inverse `children`. This self-referential relationship enables the infinite nesting of sub-tasks required by the specification.
- **`children`**: A `Set<TodoItem>` (Inverse: `parent`).
- **`project`**: A relationship to the `Project` entity, serving as the top-level container.
- **`section`**: A relationship to a `Section` entity, determining the task's column in Kanban view.
- **`labels`**: A many-to-many relationship with the `Label` entity.

**The Project Entity**

Projects act as containers for tasks and sections.

- **Attributes:** `name`, `color` (Hex string for custom theming), `viewStyle` (Enum string: "List" or "Board") , `isFavorite` (Boolean).
- **Relationships:** `items` (One-to-many to `TodoItem`), `sections` (One-to-many to `Section`).

**The Section Entity (Kanban Columns)**

Sections facilitate the Kanban workflow within a project.

- **Attributes:** `name`, `sortOrder` (Integer).
- **Relationships:** `project` (Inverse: `sections`), `items` (Inverse: `section`).

#### 2.1.2 Solving the Ordering Problem

Native Core Data `NSSet` relationships are unordered. To maintain the user’s specific sort order—crucial for both List and Kanban views where a user might drag a generic task above a high-priority task—the architecture must implement an explicit ordering mechanism.

Three primary strategies exist for persisting order in a relational database:

1. **Lexicographical Ordering (Integer Sequence):** This involves assigning a generic integer (0, 1, 2...) to each item. While simple, moving an item from index 100 to index 0 requires updating the indices of all 99 intervening items. This O(N) write operation is expensive and can cause sync conflicts in CloudKit.
2. **Linked List Strategy:** Storing `previousItemID` and `nextItemID` pointers allows for O(1) insertions. However, fetching a sorted list becomes an expensive recursive operation (O(N) queries) rather than a single batched fetch, making it unsuitable for virtualized lists.
3. **Floating Point / LexoRank:** The recommended approach for this architecture is using floating-point indices. To insert an item between index `2.0` and `3.0`, the system assigns it `2.5`. This allows for O(1) writes during reordering operations in the Kanban view without disturbing adjacent records. Periodically, the system must "rebalance" these indices if the precision delta becomes too small for the database to distinguish.

### 2.2 CloudKit Synchronization Strategy

For seamless sync across macOS and iOS, `NSPersistentCloudKitContainer` is the standard integration. It mirrors the local Core Data store to the user's private iCloud container.

**Handling Deletions in a Hierarchy:**

A significant challenge with CloudKit is that it does not strictly enforce Core Data’s "Cascade" delete rules across devices immediately. If a user deletes a parent task on an iPhone, the deletion syncs to the Mac. However, if the network is slow, the child tasks might remain orphaned temporarily. To mitigate this on macOS 12 and iOS 16, the architecture should implement a "Soft Delete" pattern.

- **Mechanism:** Instead of `context.delete(object)`, set an attribute `isDeleted = true`.
- **Sanitization:** A background `NSBatchDeleteRequest` runs periodically to permanently remove objects marked `isDeleted` that have exceeded a specific retention period (e.g., 30 days), ensuring data consistency without immediate cascading sync storms.

**Public vs. Private Scopes:** Todoist allows collaboration. While the primary requirement is a personal task list (Private Database), supporting future collaboration requires the schema to be compatible with the CloudKit `Shared` database scope. `NSPersistentCloudKitContainer` supports mirroring specific record zones to the Shared database, allowing other iCloud users to view and edit specific Projects.

## 3. Natural Language Processing (NLP) & Quick Add Engine

The "Quick Add" feature is Todoist's hallmark, allowing users to type "Meeting every 3rd Friday #Work @Urgent" and have the system parse it into a structured task entity with the correct metadata. This requires a robust text processing pipeline.

### 3.1 The "Uncanny Valley" of RegexBuilder

On iOS 16, Apple introduced `RegexBuilder`, a Domain Specific Language (DSL) for writing readable, type-safe regular expressions. However, since the requirements include macOS 12 (Monterey), `RegexBuilder` cannot be the primary solution for the shared codebase, as it is unavailable on that platform.

The architectural decision here is to rely on `NSRegularExpression` for the shared logic core to ensure cross-platform compatibility without code duplication. While `NSDataDetector` (part of the Foundation framework) is excellent for simple date extraction, it lacks the specificity for Todoist’s advanced syntax (like "every 3rd Friday" or project/label delimiters). Therefore, a hybrid parser combining `NSDataDetector` for base date recognition and a custom Tokenizer for specific syntax is required.

### 3.2 Tokenization and Syntax State Machine

The parser operates by scanning the input string and tokenizing it based on specific "trigger characters."

| **Trigger** | **Detected Entity**   | **Regex Pattern (Legacy Safe)** | **Action**                                                   |
| ----------- | --------------------- | ------------------------------- | ------------------------------------------------------------ |
| **#**       | Project               | `/#(\w+)/`                      | Queries Core Data for `Project` with matching name. If found, link; else, propose creation. |
| **@**       | Label                 | `/@(\w+)/`                      | Queries Core Data for `Label`. Links multiple labels to the `TodoItem`. |
| **p1-p4**   | Priority              | `/(?:^                          | \s)p([1-4])(?:\s                                             |
| **Date**    | Due Date / Recurrence | Custom NLP + `NSDataDetector`   | Extracts date and removes substring from title.              |

**The Parsing Pipeline:**

1. **Input:** "Buy milk tomorrow at 5pm #Groceries p1"
2. **Normalization:** The string is normalized (case insensitivity where appropriate).
3. **Extraction Loop:** The parser iterates through the regex patterns. When a match is found (e.g., `#Groceries`), the metadata is stored in a temporary `TaskDraft` struct, and the matched substring is removed from the string.
4. **Date Processing:** After metadata extraction, the remaining string is passed to `NSDataDetector` to find absolute dates. If `NSDataDetector` fails (e.g., for complex recurrence), the custom "Smart Recurrence" engine is invoked.
5. **Final Cleanup:** The residual string ("Buy milk") becomes the task `title`.

### 3.3 Smart Recurrence Logic (The RRULE Engine)

Todoist’s recurrence engine is powerful because it bridges natural language and standard iCalendar (RFC 5545) rules. Swift’s `Calendar` API does not natively accept "every 3rd Friday." The parser must translate natural language into a standardized RRULE string for storage.

**The Translation Logic:**

- **Input:** "Every 3rd Friday"
- **Parsing:**
  - *Frequency:* "Every" implies repetition. The unit is derived from the target. "Friday" implies `WEEKLY` or `MONTHLY`. The modifier "3rd" confirms `MONTHLY` (specific instance within a month).
  - *ByDay:* "Friday" maps to `FR`.
  - *Position:* "3rd" maps to `+3`.
- **Output RRULE:** `FREQ=MONTHLY;BYDAY=3FR`.
- **Input:** "Every other day"
- **Output RRULE:** `FREQ=DAILY;INTERVAL=2`.

**Storage and Calculation:**

The `TodoItem` stores this string in the `recurrenceRule` attribute. It does not create infinite future tasks. Instead, it uses a "Just-in-Time" calculation strategy:

1. **Task Completion:** When the user checks off the task.
2. **Calculation:** The system reads the `recurrenceRule` and the `dueDate`.
3. **Projection:** It uses a lightweight recurrence calculator (parsing the RRULE) to determine the `nextDueDate`.
4. **Update:** The current task's `dueDate` is updated to the next occurrence, and `isChecked` is reset to `false`. (Alternatively, for history tracking, the current task is marked done, and a *new* task is generated with the new date).

### 3.4 UI Implementation: Real-Time Syntax Highlighting

The Quick Add input field requires real-time syntax highlighting (e.g., turning "tomorrow" red or "#Project" blue as it is typed). This is a complex UI requirement that diverges significantly between the platforms.

**iOS 16:** While SwiftUI’s `TextField` is improved, it lacks granular control over attributed strings during editing. The architecture must employ a `UIViewRepresentable` wrapping a `UITextView`. This allows access to the `NSTextStorage`, where attributes can be applied to specific ranges without resetting the cursor or interrupting the typing flow.

**macOS 12:** Similarly, `NSTextView` wrapped in `NSViewRepresentable` is necessary. The `TextEditor` view in SwiftUI on macOS 12 does not support `AttributedString` binding natively or efficiently enough for real-time regex-based highlighting logic.

**Highlighting Coordinator Logic:**

1. **Observation:** The Coordinator adopts `NSTextViewDelegate`/`UITextViewDelegate`.
2. **Processing:** On `textDidChange`:
   - The current text is sent to the Tokenizer (Section 3.2).
   - Ranges of detected tokens are returned.
3. **Application:** The Coordinator applies `NSAttributedString.Key.foregroundColor` to the detected ranges in the underlying text storage.
   - Dates: `Color.todoistRed`
   - Projects: `Color.todoistBlue`
   - Labels: `Color.todoistOrange`
4. **Feedback:** While identifying dates, if a valid date is parsed, the UI displays a "pill" or toast confirming the interpreted date (e.g., user types "tmrw", system highlights it and shows "Tomorrow, Feb 14").

## 4. Task Management UI: Hierarchy and Performance

Displaying the hierarchical data (tasks with sub-tasks) is a core requirement. The implementation differs significantly between macOS 12 and iOS 16 due to the maturity of SwiftUI's `List` component.

### 4.1 The macOS 12 Challenge: OutlineGroup Performance

In macOS 12 (Monterey), SwiftUI’s `List` with hierarchical support (`List(items, children: \.subtasks)`) and `OutlineGroup` utilize an eager-loading mechanism. If a project contains thousands of tasks, the view attempts to traverse and render the entire tree structure upon initialization. This results in significant performance degradation, main thread blocking, and potential crashes.

**The "Lazy Disclosure" Pattern:**

To circumvent this on macOS 12, the architecture replaces the standard hierarchical list with a custom recursive view structure using `DisclosureGroup`.

Swift

```
struct LazyTaskNode: View {
    let task: TodoItem
    @State private var isExpanded = false
    
    var body: some View {
        DisclosureGroup(isExpanded: $isExpanded) {
            if isExpanded { 
                // Lazy loading: Children are only fetched/rendered 
                // when the group is explicitly expanded by the user.
                ForEach(task.childrenSorted) { child in
                    LazyTaskNode(task: child)
                }
            }
        } label: {
            TaskRow(task: task)
        }
    }
}
```

This manual recursion forces the view hierarchy to instantiate child views only when necessary, simulating the row virtualization that `NSTableView` provides natively but `OutlineGroup` lacked in Monterey.

### 4.2 iOS 16 Implementation

On iOS 16, `List` performance with hierarchical data is significantly optimized and supports lazy loading of children natively. The architecture can use the standard API:

Swift

```
List(projects, children: \.items) { item in
    TaskRow(item: item)
}
```

This reduces boilerplate and leverages system-standard animations, swipe actions, and separators that are familiar to iOS users.

### 4.3 Sorting and Priority Visuals

Todoist sorting is multi-faceted. Tasks must be sorted by Priority, then by their Order Index, and potentially by Date.

**Priority Visualization:**

The `TaskRow` component includes a visual indicator (a circular checkbox ring) that changes color based on the `priority` attribute.

- **P1 (Red):** Uses a custom Hex color `#D1453B`.
- **P2 (Orange):** Uses `#EB8909`.
- **P3 (Blue):** Uses `#246FE0`.
- **P4 (Grey):** Uses standard system grey.

**Fetch Request Logic:**

The `NSFetchRequest` powering the list must use multiple `NSSortDescriptor`s to enforce the correct order:

1. **Primary Sort:** `priority` (Descending) – P1 items appear first.
2. **Secondary Sort:** `kanbanOrder` (Ascending) – User-defined order within the priority group.
3. **Tertiary Sort:** `createdDate` (Ascending) – Tie-breaker.

## 5. The Kanban Board: Grid Layout and Interaction

Porting the Kanban view involves transforming the data from a vertical hierarchy into a horizontal array of vertical lists. This requires distinct layout strategies for macOS and iOS.

### 5.1 Grid Architecture and Layout

The Kanban board consists of columns (Sections) containing cards (Tasks).

- **Container:** A `ScrollView(.horizontal)` serves as the main wrapper.
- **Columns:** Inside the scroll view, an `HStack` arranges the `KanbanColumn` views.
- **Column Internals:** Each `KanbanColumn` uses a `LazyVStack`. Using `LazyVStack` is preferred over a single monolithic `LazyVGrid` because it allows for independent scrolling within columns (if a column has many tasks) and simplifies the drag-and-drop hit testing logic.

### 5.2 Drag and Drop Implementation

SwiftUI’s native Drag and Drop APIs (`.onDrag` and `.onDrop`) provide the mechanism for reordering.

**The Drop Delegate Logic:**

1. **Drag Source:** Each `TaskCard` has an `.onDrag` modifier exporting its `NSItemProvider` containing the Task UUID.
2. **Drop Targets:**
   - **On a Card:** Dropping a task onto another task triggers a reorder *within* the column. The system calculates a new `kanbanOrder` index between the target task and its neighbor.
   - **On a Column Background:** Dropping a task into an empty area of a column triggers a *move* operation. The task’s `section` relationship is updated to the new column, and it is appended to the end of that column’s order.

**Platform Differences:**

- **iOS 16:** Supports the new `Transferable` protocol, which simplifies data marshalling during drags.
- **macOS 12:** Must rely on the older `NSItemProvider` API. The architecture must wrap the Task UUID in a standard string representation for the item provider to ensure compatibility across the shared codebase.

### 5.3 The "Seamless Switch" Animation

A defining feature of modern task apps is the fluid transition between List and Board views. This is achieved using `matchedGeometryEffect`.

**Implementation Mechanism:**

The architecture requires a global `@Namespace` passed down to both the List and Board views.

1. **Shared Identity:** Both the `TaskRow` (List) and `TaskCard` (Board) must be tagged with `.matchedGeometryEffect(id: task.id, in: animationNamespace)`.
2. **State Transition:** When the user toggles the view mode (e.g., via a segmented control), a state variable `viewStyle` changes.
3. **Animation:** The transition is wrapped in `withAnimation`. SwiftUI calculates the frame difference between the list row and the board card and interpolates the position and size.

**Performance Warning:** On macOS 12, transitioning huge datasets (1000+ items) with `matchedGeometryEffect` can cause frame drops. The architecture mitigates this by applying the effect only to *visible* items or by limiting the complexity of the matched views (e.g., matching the background container rather than every text element).

## 6. Calendar Integration: The Platform Divergence

The Calendar view represents the most significant divergence in implementation due to the availability of `UICalendarView` only on iOS 16 (and macOS 13+), leaving macOS 12 without a modern native equivalent.

### 6.1 iOS 16: The Native Path (`UICalendarView`)

iOS 16 introduces `UICalendarView`, a highly performant component.

- **Integration:** Since `UICalendarView` is UIKit-based, it is wrapped in a `UIViewRepresentable`.
- **Decorations:** The `UICalendarViewDelegate` is implemented to provide "decorations." The app queries the Core Data store for tasks on specific dates. If tasks exist, a `UICalendarView.Decoration.image` (a small dot colored by the highest priority task on that day) is returned.
- **Selection:** The `UICalendarSelectionSingleDateDelegate` handles user taps, updating a binding to the `selectedDate` state, which filters the task list below the calendar.

### 6.2 macOS 12: The Custom Grid Solution

macOS 12 lacks `UICalendarView` and `NSDatePicker` in "graphical" mode is too rigid for displaying task indicators (dots/bars) inside the day cells. Therefore, a custom calendar must be built from scratch.

**Custom Implementation:**

1. **Grid Layout:** A `LazyVGrid` with 7 flexible columns represents the weeks.
2. **Date Mathematics:** A helper class `CalendarGenerator` calculates the days to display. It determines the first day of the month and the number of "padding days" (from the previous month) required to align the grid correctly (e.g., if the 1st is a Wednesday, insert 3 padding cells).
3. **Cell View:** Each cell is a `VStack`:
   - Top: Day number (Text).
   - Bottom: `HStack` of small Circles. A Core Data count query determines how many tasks exist for this date and their priorities, rendering corresponding dots (Red for P1, etc.).
4. **Pagination:** Navigation buttons (Chevron Left/Right) modify the `visibleMonth` state. This triggers a recalculation of the `CalendarGenerator` and a new fetch for task decorations.

**Performance Optimization:**

Fetching task counts for 42 individual cells (6 weeks x 7 days) can trigger 42 separate Core Data requests. The architecture optimizes this by performing a single `NSFetchRequest` for the entire month's date range and mapping the results to the grid cells in memory.

## 7. Attachments and Sandboxing (macOS Specifics)

Todoist supports attaching files. On macOS, this interaction is governed by strict App Sandbox rules. Unlike iOS, where an app largely "owns" its container, macOS restricts access to user files.

### 7.1 Security Scoped Bookmarks

When a user drags a file (e.g., a PDF) onto a task, the app receives a URL. However, if the app quits and restarts, it loses permission to access that file unless the permission is persisted.

**The Bookmark Workflow:**

1. **Acquisition:** The user selects a file via `NSOpenPanel` or Drag-and-Drop.

2. **Bookmark Generation:** The app creates a "Security Scoped Bookmark" immediately.

   Swift

   ```
   let bookmarkData = try url.bookmarkData(options:.withSecurityScope, includingResourceValuesForKeys: nil, relativeTo: nil)
   ```

3. **Persistence:** This `Data` blob is saved to the `TodoItem` entity in the `attachmentBookmark` attribute. *Crucially*, the absolute path string is *not* relied upon, as it breaks if the file is moved or the volume name changes.

4. **Access:** When the user attempts to view the attachment:

   - The bookmark data is resolved back to a URL.
   - `url.startAccessingSecurityScopedResource()` is called.
   - The file is accessed (e.g., for QuickLook).
   - `url.stopAccessingSecurityScopedResource()` is called immediately after access is complete. Failure to balance these calls leaks kernel resources.

### 7.2 CloudKit Assets

For syncing attachments to iOS, `CKAsset` is used.

- **Challenge:** Core Data does not automatically handle large binary blobs efficiently in the main store.
- **Solution:** Use "External Storage" option in the Core Data model editor for the attachment data attribute. This tells Core Data to store the file on disk rather than in the SQLite database, keeping the database performant while allowing CloudKit to sync the file reference.

## 8. Themes and Design System Integration

Todoist allows users to switch themes (Dark, Neutral, Todoist Red, Tangerine, etc.), which changes the navigation bar, buttons, and accent colors.

### 8.1 Dependency Injection for Theming

Hardcoding colors (e.g., `Color.red`) renders theming impossible. The architecture uses Swift’s Environment system to inject a dynamic theme.

**Theme Definition:**

Swift

```
struct AppTheme {
    let primary: Color
    let secondary: Color
    let accent: Color
    let navigationBarBackground: Color
}
```

**Environment Injection:**

A custom `EnvironmentKey` is defined. The root view of the app holds the current `AppTheme` in state and injects it:

Swift

```
ContentView()
   .environment(\.appTheme, currentTheme)
```

Child views access this via `@Environment(\.appTheme) var theme` and use `theme.primary` instead of system colors. This allows for instantaneous, app-wide theme switching without restarting the app.

**System Appearance Override:** To support independent "Dark Mode" settings (e.g., App is Dark while System is Light), the architecture applies the `.preferredColorScheme` modifier to the root WindowGroup based on the user's preference setting.

## 9. Search Architecture

Search must be instantaneous and capable of filtering by multiple attributes (Name, Label, Project).

### 9.1 Core Data Predicates

Search is implemented using `NSPredicate`.

- **Simple Text:** `title CONTAINS[cd] %@` (Case and Diacritic insensitive).

- **Tokenized Search:** If the user types "@Work", the parser identifies this as a label search. The predicate shifts to targeting the relationship: `ANY labels.name == 'Work'`.

- **Deep Search (Sub-tasks):** To find a project that contains a matching sub-task, a `SUBQUERY` is required:

  Swift

  ```
  NSPredicate(format: "SUBQUERY(items, $item, $item.title CONTAINS[cd] %@).@count > 0", searchText)
  ```

  This allows parent items to appear in search results even if only their children match the query, preserving context.

### 9.2 Spotlight Integration

For system-wide search (Cmd+Space on macOS, Pull-down on iOS), the `NSCoreDataCoreSpotlightDelegate` is utilized.

- **Indexing:** Core Data automatically handles indexing of `TodoItem`s if the entity is configured for Spotlight.
- **Deep Linking:** When a user selects a result in Spotlight, the app receives `NSUserActivity`. The app uses the identifier from the activity to fetch the specific task and navigate the `NavigationStack` to the relevant project context.

## 10. Conclusion

Porting Todoist to a native Swift app for macOS 12 and iOS 16 demonstrates the power and complexity of the Apple ecosystem. While iOS 16 offers modern conveniences like `UICalendarView` and `Transferable`, macOS 12 demands rigorous architectural workarounds—specifically in Calendar rendering (Custom Grid), Hierarchical Lists (Manual Recursion), and Input Handling (RegEx fallback).

The "Offline-First" architecture using Core Data and CloudKit ensures robustness, while the custom NLP engine provides the "magic" that users expect from Todoist. By strictly adhering to the "Soft Delete" patterns for sync safety and utilizing "Security Scoped Bookmarks" for macOS sandboxing, the application can achieve feature parity with the industry leader while maintaining the performance and fluidity of a native application.

### Table 1: Feature Implementation Matrix

| **Feature**           | **iOS 16 Implementation**                      | **macOS 12 Implementation**                   | **Shared Code Strategy**                                    |
| --------------------- | ---------------------------------------------- | --------------------------------------------- | ----------------------------------------------------------- |
| **Hierarchical List** | Native `List` with `children` keypath.         | Custom `LazyTaskNode` with `DisclosureGroup`. | Data model (Core Data) is shared. View layer is bifurcated. |
| **Kanban Board**      | `LazyHStack` + `DragGesture` / `Transferable`. | `LazyHStack` + `NSItemProvider`.              | Shared Layout logic, distinct Drag Delegates.               |
| **Quick Add (NLP)**   | `UITextView` via Representable.                | `NSTextView` via Representable.               | Shared `NSRegularExpression` parser logic.                  |
| **Calendar View**     | `UICalendarView`.                              | Custom `LazyVGrid` implementation.            | None. Distinct implementations.                             |
| **Attachments**       | `fileImporter`.                                | `NSOpenPanel` + Security Bookmarks.           | Shared logic for `CKAsset` handling.                        |
| **Sync**              | `NSPersistentCloudKitContainer`.               | `NSPersistentCloudKitContainer`.              | 100% Shared.                                                |