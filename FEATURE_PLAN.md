# Feature Implementation Plan: TodoList (macOS 12 + iOS 16)

This document outlines the phased development roadmap for the `TodoList` application, mapping architectural requirements from `RESEARCH.md` to concrete implementation steps within the file structure defined in `FILE_HIERARCHY.md`.

## 1. Versioning Strategy

### 1.1 Alpha Version (MVP - Core Functionality)
**Goal:** Functional "Offline-First" task list with basic persistence and simple UI.
*   **Core Data:** `TodoItem` entity (title, isChecked, priority). No relationships yet.
*   **UI (iOS):** Standard `List` with `TaskRow`.
*   **UI (macOS):** Simple `List` (no hierarchy yet).
*   **Quick Add:** Basic text entry (no NLP).
*   **Theme:** Hardcoded "Todolist Red".
*   **Persistence:** Local storage only (no CloudKit).

### 1.2 Beta Version (Feature Complete - Complex Interactions)
**Goal:** Implementation of complex unique features and platform divergence handling.
*   **Core Data:** Full schema with `Project`, `Section`, `Label` and recursive `parent`/`children`.
*   **NLP:** Regex-based parsing for `#Project`, `@Label`, `p1-p4`.
*   **Hierarchy:** 
    *   *macOS:* `LazyTaskNode` with `DisclosureGroup`.
    *   *iOS:* `List` with `children` keypath.
*   **Kanban:** Horizontal scroll view with drag-and-drop.
*   **Smart Recurrence:** parsing "every Friday" to RRULE.
*   **Calendar:**
    *   *macOS:* Custom `MacCalendarGrid`.
    *   *iOS:* `UICalendarView`.
*   **Sync:** `NSPersistentCloudKitContainer` enabled.

### 1.3 Release Version (Polished & Production Ready)
**Goal:** Edge cases, aesthetics, and app ecosystem integration.
*   **Attachments:** Security Scoped Bookmarks (macOS) & File Importer (iOS).
*   **Search:** Tokenized search (e.g., "meeting @work").
*   **Themes:** Dynamic `ThemeManager` with user selection.
*   **Refinement:**
    *   Animations for `matchedGeometryEffect` (List <-> Board).
    *   Haptics (iOS).
    *   Keyboard shortcuts (macOS).
    *   Empty states and onboarding.

---

## 2. Component Map & file Responsibilities

This section maps the file hierarchy to specific functionalities.

### App & lifecycle
*   `TodoListApp.swift`: 
    *   **Static:** "TodoList" (App Name).
    *   **Dynamic:** Inject `ManagedObjectContext` and `ThemeManager`.
    *   **Settings:** Handle `CMD+,` preference pane on macOS.
*   `Persistence.swift`: 
    *   **Func:** Setup `NSPersistentCloudKitContainer`.
    *   **Config:** Enable "History Tracking" for robust sync.

### Models (Core Data)
*   `TodoItem`: task data.
    *   *Attributes:* `title`, `notes`, `priority` (Int16), `isRecurring`, `recurrenceRule`, `attachmentBookmark` (Binary).
*   `Project`: Container.
    *   *Attributes:* `viewStyle` ("list" | "board"), `color` (Hex).
*   `Section`: Kanban column.
    *   *Attributes:* `sortOrder`.

### Services
*   `NLPParser.swift`:
    *   **Input:** User string ("Buy milk #Home").
    *   **Output:** `DraftTask` struct with `projectID`, `priority`, `date`.
    *   **Logic:** `NSRegularExpression` (safe for macOS 12).
*   `SmartRecurrenceRenderer.swift`:
    *   **Input:** "every 2nd Friday".
    *   **Output:** `FREQ=MONTHLY;BYDAY=2FR`.

### Views (The "Two-Platform" Strategy)

#### Task List (`ProjectListView.swift`)
*   **Dynamic Source:** `FetchRequest<TodoItem>` filtered by Project.
*   **macOS 12:**
    *   Uses `ScrollView` + `LazyVStack`.
    *   Renders `LazyTaskNode` for recursion.
*   **iOS 16:**
    *   Uses `List` with `.onDelete` and slide actions.
    *   Renders `TaskRow`.

#### Kanban Board (`KanbanBoardView.swift`)
*   **Structure:** `ScrollView(.horizontal)`.
*   **D&D:**
    *   *macOS:* `NSItemProvider` (String/URL).
    *   *iOS:* `.draggable` / `.dropDestination` (Transferable).
*   **Components:** `KanbanColumn` -> `KanbanCard`.

#### Quick Add (`QuickAddView.swift`)
*   **UI:** Floating Text Field.
*   **Highlighting:**
    *   *iOS:* `UITextView` wrapper (UIViewRepresentable).
    *   *macOS:* `NSTextView` wrapper (NSViewRepresentable).
*   **Feedback:** Real-time extraction of dates displayed in a "toast".

#### Calendar (`CalendarView.swift`)
*   **Wrapper:** Switches based on `#if os(iOS)`.
*   **iOS:** `iOSCalendarView` (wraps `UICalendarView`).
    *   *Decorations:* Dots for tasks.
*   **macOS:** `MacCalendarGrid`.
    *   *Grid:* `LazyVGrid(columns: 7)`.
    *   *Nav:* `< Month >` buttons.

---

## 3. Navigation & Toolbar Map

### macOS 12 (Sidebar + Split View)

**Toolbar (Top):**
*   **Left:** Sidebar Toggle (System).
*   **Center:** search bar (if active).
*   **Right:**
    *   `[ + ]` (Quick Add).
    *   `[ Sort ]` (Menu: Priority, Date, Name).
    *   `[ View ]` (Segmented: List | Board).
    *   `[ ... ]` (More: Theme, Show Completed).

**Sidebar (`SidebarView.swift`):**
*   **Static Items:**
    *   Inbox (Icon: `tray`).
    *   Today (Icon: `calendar`).
    *   Upcoming (Icon: `calendar.badge.clock`).
*   **Dynamic Sections:**
    *   **Favorites:** List of `Project` where `isFavorite == true`.
    *   **Projects:** Expandable list of all `Project` entities.

### iOS 16 (NavigationStack)

**Navigation Bar:**
*   **Title:** Dynamic (Project Name).
*   **Trailing:** `Edit` button (reorder sections), `[ ... ]` Menu.
*   **Floating Action Button (FAB):**
    *   Bottom Right: `+` button triggers `QuickAddView` sheet.

**Tab Bar (Optional - if not using Sidebar):**
*   Tasks, Calendar, Search, Settings.

---

## 4. Settings Options (`SettingsView.swift`)

**General:**
*   **Home View:** Select start page (Inbox/Today).
*   **Swipe Actions:** Configure Left/Right swipe (Complete, Schedule, Delete).

**Theme:**
*   **Grid:** Selection of `AppTheme` presets.
    *   *Todolist Red* (Default).
    *   *Dark*, *Noir*, *Neutral*.
    *   *Blue*, *Tangerine*.

**Advanced:**
*   **Smart Date Recognition:** Toggle On/Off.
*   **Delete All Completed:** Destructive action.

---

## 5. Static & Dynamic Text Map

| Location | Text/Label | Static/Dynamic | Source |
| :--- | :--- | :--- | :--- |
| **Common** | | | |
| App Title | "TodoList" | Static | `Info.plist` |
| **Sidebar** | | | |
| Item | "Inbox" | Static | `SidebarView` |
| Item | "Today" | Static | `SidebarView` |
| Header | "Projects" | Static | `SidebarView` |
| List Item | "{Project Name}" | Dynamic | `Project.name` |
| Badge | "{Count}" | Dynamic | `Project.items.count` |
| **Task Row** | | | |
| Title | "{Task Title}" | Dynamic | `TodoItem.title` |
| Subtitle | "{Date} • {Project}" | Dynamic | `TodoItem.dueDate` |
| **Quick Add** | | | |
| Placeholder | "e.g., Buy milk #Home p1" | Static | `QuickAddView` |
| Scrubber | "Tomorrow" | Dynamic | `NLPParser.result` |
| **Calendar** | | | |
| Header | "February 2024" | Dynamic | `DateFormatter` |
| **Settings** | | | |
| Theme | "App Icon" | Static | `SettingsView` |
| Version | "v1.0 (Build 42)" | Dynamic | `Bundle.main` |
