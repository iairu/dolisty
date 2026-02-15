.
./LICENSE
./FEATURE_PLAN.md
./RESEARCH.md
./PROMPT_HISTORY.md
./synchronize_project.rb
  - **Intent**: Utility script to synchronize project state or configuration.
  - **Robustness**: Should handle missing files gracefully.
  - **Features**: Sync logic.

./scripts
./scripts/build_all.sh
  - **Intent**: Master build script to build Web, iOS, and macOS targets.
  - **Robustness**: Checks for exit codes of subprocesses.
  - **Features**: Orchestrates full project build.
./scripts/build_ios.sh
  - **Intent**: Builds the iOS target using xcodebuild.
  - **Robustness**: Verifies Xcode environment and provisioning profiles.
  - **Features**: iOS app compilation.
./scripts/build_web.sh
  - **Intent**: Builds the Web frontend using Vite.
  - **Robustness**: Ensures Node modules are installed.
  - **Features**: Web asset generation.
./scripts/build_macos.sh
  - **Intent**: Builds the macOS target using xcodebuild.
  - **Robustness**: Handles signing and capability checks.
  - **Features**: macOS app compilation.
./scripts/launch_web.sh
  - **Intent**: Launches the Web dev server.
  - **Robustness**: Ports availability check.
  - **Features**: Hot module replacement server.
./scripts/launch_ios.sh
  - **Intent**: Launches the iOS simulator or device.
  - **Robustness**: simulator availability check.
  - **Features**: App deployment.
./scripts/launch_macos.sh
  - **Intent**: Launches the macOS app.
  - **Features**: Debug execution.

./Web
./Web/index.html
  - **Intent**: HTML entry point for the Web application.
  - **Robustness**: Minimal logic, relies on script injection.
  - **Features**: Root mount point.
./Web/package.json
  - **Intent**: NPM dependency and script definition.
  - **Robustness**: Locked versions for stability.
  - **Features**: dependency management.
./Web/svelte.config.js
  - **Intent**: Svelte configuration.
  - **Features**: Preprocessing setup.
./Web/tsconfig.json
  - **Intent**: TypeScript compiler configuration.
  - **Robustness**: Strict mode enabled for type safety.
  - **Features**: Path aliases, compilation targets.
./Web/vite.config.ts
  - **Intent**: Vite build configuration.
  - **Robustness**: Environment-specific overrides.
  - **Features**: Plugin integration, proxy setup.
./Web/src
./Web/src/main.ts
  - **Intent**: Application entry point; mounts the Svelte app.
  - **Robustness**: Ensures the target DOM element exists.
  - **Features**: App initialization.
./Web/src/App.svelte
  - **Intent**: separate Main application controller handles global state, routing, and data synchronization.
  - **Robustness**: Uses reactive statements for filtering and sorting to ensure UI consistency; handles data loading errors gracefully.
  - **Features**: Sidebar toggling, View switching (List/Board/Calendar), Global Search, Hotkey support, Data interactions.
./Web/src/app.css
  - **Intent**: Global styles and resets.
  - **Robustness**: CSS variable fallback.
  - **Features**: Base styling.
./Web/src/styles
./Web/src/styles/design-system.css
  - **Intent**: Centralized design tokens (colors, typography, spacing).
  - **Robustness**: Uses CSS variables for theming support.
  - **Features**: Dark/Light mode tokens.
./Web/src/lib
./Web/src/lib/types.ts
  - **Intent**: TypeScript interface definitions for core data models.
  - **Robustness**: Shared source of truth for types; prevents shape mismatches.
  - **Features**: TodoItem, Project, Section, ChangeLog definitions.
./Web/src/lib/SmartInput
./Web/src/lib/SmartInput/InputParser.ts
  - **Intent**: Parses natural language input on the frontend.
  - **Robustness**: regex safety checks.
  - **Features**: Date/Priority parsing.
./Web/src/services
./Web/src/services/Adapter.ts
  - **Intent**: Abstraction layer for data access (Web LocalStorage vs Native Bridge).
  - **Robustness**: Fallback to mock data if bridge fails; handles async boundaries.
  - **Features**: Native/Web switching, CRUD operations.
./Web/src/services/DataService.ts
  - **Intent**: Handles data import/export functionality.
  - **Robustness**: Validates JSON structure on import; explicit error handling.
  - **Features**: JSON/CSV Export, JSON Import, Clear Data.
./Web/src/services/SoundService.ts
  - **Intent**: Manages audio feedback (completion sounds).
  - **Robustness**: Error swallowing if audio context blocked.
  - **Features**: Sound playback.
./Web/src/components
./Web/src/components/Layout
./Web/src/components/Layout/MainView.svelte
  - **Intent**: Wrapper for the main content area.
  - **Features**: Header actions, slot rendering.
./Web/src/components/Layout/Sidebar.svelte
  - **Intent**: Navigation sidebar logic and rendering.
  - **Robustness**: Handles mobile responsiveness and touch events.
  - **Features**: Project list, Standard filters, Search input.
./Web/src/components/Layout/SettingsView.svelte
  - **Intent**: User settings interface.
  - **Features**: App configuration.
./Web/src/components/Layout/ThemeSwitcher.svelte
  - **Intent**: Toggle for dark/light mode.
  - **Robustness**: Persists preference to local storage.
  - **Features**: Theme switching.
./Web/src/components/Task
./Web/src/components/Task/TaskItem.svelte
  - **Intent**: Renders a single task row.
  - **Robustness**: Optimistic UI updates; drag handle safety.
  - **Features**: Checkmark toggle, inline details, context menu trigger.
./Web/src/components/Task/TaskInput.svelte
  - **Intent**: Input field for creating new tasks.
  - **Robustness**: Input validation; prevents empty submissions.
  - **Features**: NLP parsing preview, quick add.
./Web/src/components/Task/TaskDetailModal.svelte
  - **Intent**: Modal for editing task details.
  - **Features**: Date picker, Note editing, Priority selection.
./Web/src/components/Task/ContextMenu.svelte
  - **Intent**: Custom right-click menu for tasks.
  - **Robustness**: Boundary detection to keep menu on screen.
  - **Features**: Quick actions (Priority, Date, Delete).
./Web/src/components/Task/AttachmentList.svelte
  - **Intent**: Displays file attachments.
  - **Features**: File preview.
./Web/src/components/Views
./Web/src/components/Views/ListView.svelte
  - **Intent**: Standard vertical list of tasks.
  - **Features**: Sorting, filtering.
./Web/src/components/Views/BoardView.svelte (implied/renamed KanbanView?)
  - **Intent**: Kanban board visualization.
  - **Robustness**: Drag-and-drop state management.
  - **Features**: Columns by status/section.
./Web/src/components/Views/CalendarView.svelte
  - **Intent**: Calendar grid visualization.
  - **Robustness**: Date math correctness.
  - **Features**: Month view.
./Web/src/components/Views/UpcomingView.svelte
  - **Intent**: List of tasks grouped by date.
  - **Features**: Future planning.
./Web/src/components/Views/GroupedListView.svelte
  - **Intent**: List grouped by property (Priority/Project).
  - **Features**: Sectioned rendering.
./Web/src/components/Views/KanbanView.svelte
  - **Intent**: Kanban board implementation.
  - **Features**: Drag and drop columns.
./Web/src/components/Views/TaskNode.svelte
  - **Intent**: Recursive node for hierarchical tasks.
  - **Robustness**: Cycle detection (implied).
  - **Features**: Subtask rendering.

./TodoList
./TodoList/App
./TodoList/App/TodoListApp.swift
  - **Intent**: Native App Entry Point.
  - **Robustness**: Initializes CoreData and Services on launch.
  - **Features**: Window management, Menu commands.
./TodoList/App/Persistence.swift
  - **Intent**: CoreData stack management.
  - **Robustness**: CloudKit sync support; error handling during store load.
  - **Features**: Database setup, History tracking.
./TodoList/Models
./TodoList/Models/TodoItem.swift
  - **Intent**: CoreData Managed Object for Tasks.
  - **Robustness**: Type-safe accessors.
  - **Features**: Task properties, Relationships.
./TodoList/Models/Project.swift
  - **Intent**: CoreData Managed Object for Projects.
  - **Features**: Project properties.
./TodoList/Models/Section.swift
  - **Intent**: CoreData Managed Object for Sections.
  - **Features**: Section properties.
./TodoList/Models/Label.swift
  - **Intent**: CoreData Managed Object for Labels.
  - **Features**: Label properties.
./TodoList/Models/Attachment.swift
  - **Intent**: CoreData Managed Object for Attachments.
  - **Features**: File references.
./TodoList/ViewModels
./TodoList/ViewModels/QuickAddViewModel.swift
  - **Intent**: Logic for the native Quick Add feature.
  - **Robustness**: Uses NLPParser for safety; robust CoreData insertion.
  - **Features**: NLP input processing, Task creation.
./TodoList/Views
./TodoList/Views/Main/ContentView.swift
  - **Intent**: Main view hosting the WebView.
  - **Robustness**: Handles WebView loading failures.
  - **Features**: Hybrid view integration.
./TodoList/Views/Main/RootView.swift.bak
  - **Intent**: Backup of legacy root view.
./TodoList/Views/Settings/SettingsView.swift
  - **Intent**: Native Settings interface.
  - **Features**: App preferences.
./TodoList/Views/Modals/QuickAddView.swift
  - **Intent**: Text input view for Quick Add.
  - **Features**: Input field.
./TodoList/Views/Shared/WebViewContainer.swift
  - **Intent**: SwiftUI wrapper for WKWebView.
  - **Robustness**: Manages bridge lifecycle; thread safety for JS messages.
  - **Features**: Two-way JS/Swift communication.
./TodoList/Views/Calendar/CalendarView.swift
  - **Intent**: Native Calendar implementation.
  - **Features**: Date grid.
./TodoList/Views/Calendar/MacCalendarGrid.swift
  - **Intent**: macOS specific calendar grid.
  - **Features**: Desktop layout.
./TodoList/Views/Calendar/iOSCalendarView.swift
  - **Intent**: iOS specific calendar view.
  - **Features**: Touch layout.
./TodoList/Views/Project/ProjectListView.swift
  - **Intent**: Sidebar or list of projects.
  - **Features**: Navigation.
./TodoList/Views/Project/KanbanBoardView.swift
  - **Intent**: Native Kanban board.
  - **Features**: Column layout.
./TodoList/Views/Task/TaskDetailView.swift
  - **Intent**: Native task detail inspector.
  - **Features**: Editing task properties.
./TodoList/Views/Task/TaskRow.swift
  - **Intent**: Native task list row.
  - **Features**: Quick toggle.
./TodoList/Services
./TodoList/Services/JSBridge.swift
  - **Intent**: Bridges logic between Web and Native.
  - **Robustness**: Message dispatch safety; data serialization validity checks.
  - **Features**: getTasks, saveTask, native commands support.
./TodoList/Services/NLPParser.swift
  - **Intent**: Parses natural language strings into task data.
  - **Robustness**: Regex patterns guard against invalid inputs; Date detection using NSDataDetector.
  - **Features**: #Project, @Label, p1-p4 priority, Date extraction.
./TodoList/Services/NotificationManager.swift
  - **Intent**: Manages local push notifications.
  - **Robustness**: Checks authorization status; handles CoreData changes via observers.
  - **Features**: Schedule/Remove notifications specific to tasks.
./TodoList/Services/SmartRecurrenceRenderer.swift
  - **Intent**: Utilities for recurrence rules.
  - **Features**: RRule parsing/rendering.
./TodoList/Utilities
./TodoList/Utilities/ThemeManager.swift
  - **Intent**: Manages app-wide theming.
  - **Features**: Color scheme management.
./TodoList/Utilities/HapticManager.swift
  - **Intent**: Manages haptic feedback on iOS.
  - **Features**: Taptic engine integration.
./TodoList/Utilities/Extensions/Color+Extensions.swift
  - **Intent**: Color helpers.
  - **Features**: Hex support.
./TodoList/TodoList.xcdatamodeld
./TodoList/TodoList.entitlements
  - **Intent**: App capability definitions.
  - **Features**: iCloud, Push Notifications.
