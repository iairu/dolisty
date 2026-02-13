# File Hierarchy for TodoList

This document outlines the file structure for the new `TodoList` project, derived from the architectural requirements in `RESEARCH.md`.

```
TodoList/
├── App/
│   ├── TodoListApp.swift            // Entry point. Sets up the Main Window/WindowGroup.
│   └── Persistence.swift            // Core Data stack configuration (NSPersistentCloudKitContainer).
├── Models/
│   ├── TodoItem+CoreDataProperties.swift  // Core Data entity for Tasks.
│   ├── Project+CoreDataProperties.swift   // Core Data entity for Projects.
│   ├── Section+CoreDataProperties.swift   // Core Data entity for Kanban Columns.
│   ├── Label+CoreDataProperties.swift     // Core Data entity for Tags/Labels.
│   └── Extensions/
│       ├── TodoItem+Extensions.swift      // Computed properties (isOverdue, recursiveChildren).
│       └── Project+Extensions.swift       // Helpers for default projects (Inbox).
├── ViewModels/
│   ├── HomeViewModel.swift          // Manages global state, selected project, and navigation.
│   ├── ProjectViewModel.swift       // Manages tasks for a specific project/view.
│   └── QuickAddViewModel.swift      // Handles NLP parsing and task creation state.
├── Views/
│   ├── Main/
│   │   ├── SidebarView.swift        // Navigation sidebar (Projects, Filters).
│   │   └── ContentView.swift        // Main split view container.
│   ├── Task/
│   │   ├── TaskRow.swift            // Individual task row (checkbox, title, priority).
│   │   ├── TaskDetailView.swift     // Edit view for tasks (subtasks, notes).
│   │   └── LazyTaskNode.swift       // [macOS] Recursive view for hierarchical lists.
│   ├── Project/
│   │   ├── ProjectListView.swift    // Standard vertical list of tasks.
│   │   ├── KanbanBoardView.swift    // Horizontal scroll view for Kanban.
│   │   └── KanbanColumn.swift       // Vertical stack for a single section.
│   ├── Calendar/
│   │   ├── CalendarView.swift       // Platform-agnostic wrapper.
│   │   ├── iOSCalendarView.swift    // [iOS] Wrapper for UICalendarView.
│   │   └── MacCalendarGrid.swift    // [macOS] Custom LazyVGrid implementation.
│   ├── Shared/
│   │   ├── CheckboxView.swift       // Custom animated checkbox.
│   │   └── EmptyStateView.swift     // Placeholder for empty lists.
│   └── Modals/
│       └── QuickAddView.swift       // Floating input bar with NLP highlighting.
├── Services/
│   ├── NLPParser.swift              // Regex-based natural language parser.
│   ├── SmartRecurrenceRenderer.swift // Handles RRULE calculation.
│   └── SyncEngine.swift             // (Optional) Specialized CloudKit logic if needed beyond Persistence.
├── Utilities/
│   ├── Constants.swift              // App-wide constants (Colors, Defaults).
│   ├── ThemeManager.swift           // Dependency Injection for themes.
│   └── Extensions/
│       ├── Date+Extensions.swift    // Date formatting helpers.
│       └── Color+Extensions.swift   // Todolist-specific colors (Red, Orange, etc.).
├── Resources/
│   ├── Assets.xcassets              // App Icon, Colors, Images.
│   └── TodoList.xcdatamodeld        // Core Data Model file.
└── TodoList.entitlements            // App Sandbox and capability entitlements.
```
