# Feature Plan & LLM Prompts

## ./synchronize_project.rb
**Current Status**:
- **Intent**: Utility script to synchronize project state or configuration.
- **Robustness**: Should handle missing files gracefully.
- **Features**: Sync logic.

**LLM Prompt**:
> **Role**: Ruby Developer
> **Task**: Implement or Verify `synchronize_project.rb`.
> **Specs**:
> - **Intent**: Utility script to synchronize project state or configuration.
> - **Robustness**: Should handle missing files gracefully.
> - **Features**: Sync logic.
> **Verification**:
> - Run `ruby synchronize_project.rb --dry-run` to verify it doesn't crash.
> - Create a test case where a file is missing and ensure it warns rather than crashes.

## ./scripts/build_all.sh
**Current Status**:
- **Intent**: Master build script to build Web, iOS, and macOS targets.
- **Robustness**: Checks for exit codes of subprocesses.
- **Features**: Orchestrates full project build.

**LLM Prompt**:
> **Role**: DevOps Engineer
> **Task**: Implement or Verify `scripts/build_all.sh`.
> **Specs**:
> - **Intent**: Master build script to build Web, iOS, and macOS targets.
> - **Robustness**: Checks for exit codes of subprocesses.
> - **Features**: Orchestrates full project build.
> **Verification**:
> - Run `bash -n scripts/build_all.sh` to check syntax.
> - Mock subprocesses and assert that failure in one stops the execution.

## ./Web/src/main.ts
**Current Status**:
- **Intent**: Application entry point; mounts the Svelte app.
- **Robustness**: Ensures the target DOM element exists.
- **Features**: App initialization.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/main.ts`.
> **Specs**:
> - **Intent**: Application entry point; mounts the Svelte app.
> - **Robustness**: Ensures the target DOM element exists.
> - **Features**: App initialization.
> - **Fixes**: Improve responsivity (check viewport meta tag).
> **Verification (DOM Tests)**:
> - Use Vitest/JSDOM.
> - **Test 1**: Verify `new App(...)` is called with the correct target.
> - **Test 2**: Assert error is thrown or handled if `#app` element is missing.
> - **Self-Correction**: Run `npm test` until fixed.

## ./Web/src/app.css
**Current Status**:
- **Intent**: Global styles and resets.
- **Robustness**: CSS variable fallback.
- **Features**: Base styling.

**LLM Prompt**:
> **Role**: CSS/UI Developer
> **Task**: Implement or Verify `Web/src/app.css` & `design-system.css`.
> **Specs**:
> - **Intent**: Global styles, resets, and design system.
> - **Features**: 
>   - **Compact Mode**: Make compact mode the *default* and *only* option. Reduce padding/margins significantly to increase productivity.
>   - **Animations**: Add subtle animations for interactions (hover, transitions).
>   - **Cleanup**: Remove unnecessary padding and margins from the entire app.
> **Verification**:
> - Visual Inspection: Verify density of information is high (compact).
> - Verify no large white spaces or redundant margins.

## ./Web/src/App.svelte
**Current Status**:
- **Intent**: Separate Main application controller handles global state, routing, and data synchronization.
- **Robustness**: Uses reactive statements for filtering and sorting to ensure UI consistency; handles data loading errors gracefully.
- **Features**: Sidebar toggling, View switching (List/Board/Calendar), Global Search, Hotkey support, Data interactions.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/App.svelte`.
> **Specs**:
> - **Intent**: Separate Main application controller handles global state, routing, and data synchronization.
> - **Robustness**: Uses reactive statements for filtering and sorting to ensure UI consistency; handles data loading errors gracefully.
> - **Features**: Sidebar toggling, View switching, Global Search, Hotkey support, Data interactions.
> - **Fixes/Improvements**:
>   - **View Switching**: Fix "Calendar" button doing nothing. Fix "Board" view highlighting but not showing board. Fix "List" button not updating highlight. Fix massive delay/freeze when switching views.
>   - **Sidebar Navigation**: Fix click on "Inbox", "Today", "Upcoming" doing nothing.
>   - **Task Logic**: Fix `filteredTasks` to properly visualize "Group By" and "Sort By".
>   - **Theme Switcher**: Fix icon stopping to change after extended use.
>   - **Keybindings**: Add global keybindings for features (Add Task, Switch View, Search).
>   - **Search**: Fix search stopping to work after using the app for a while.
> **Verification (DOM Tests)**:
> - Use Testing Library.
> - **Test 1**: Click "Calendar". Verify `currentView` updates.
> - **Test 2**: Click "Inbox" in sidebar. Verify title updates and task list filters.
> - **Test 3**: Toggle Theme. Verify icon updates (check reactivity).
> - **Test 4**: Performance profiler: Trigger view switch, ensure duration < 100ms.

## ./Web/src/lib/types.ts
**Current Status**:
- **Intent**: TypeScript interface definitions for core data models.
- **Robustness**: Shared source of truth for types; prevents shape mismatches.
- **Features**: TodoItem, Project, Section, ChangeLog definitions.

**LLM Prompt**:
> **Role**: TypeScript Developer
> **Task**: Implement or Verify `Web/src/lib/types.ts`.
> **Specs**:
> - **Intent**: TypeScript interface definitions for core data models.
> - **Robustness**: Shared source of truth for types; prevents shape mismatches.
> - **Features**: TodoItem, Project, Section, ChangeLog definitions.
> **Verification**:
> - Run `tsc --noEmit` to ensure no circular dependency or invalid type definitions.
> - Create a dummy file importing these types and assigning objects to them to verify structural correctness.

## ./Web/src/lib/SmartInput/InputParser.ts
**Current Status**:
- **Intent**: Parses natural language input on the frontend.
- **Robustness**: regex safety checks.
- **Features**: Date/Priority parsing.

**LLM Prompt**:
> **Role**: TypeScript Logic Developer
> **Task**: Implement or Verify `Web/src/lib/SmartInput/InputParser.ts`.
> **Specs**:
> - **Intent**: Parses natural language input on the frontend.
> - **Robustness**: regex safety checks.
> - **Features**: Date/Priority parsing.
> - **Fixes**: "Add smart features that actually work" -> Improve regex to be more robust and support more natural phrasing.
> **Verification (Unit Tests)**:
> - **Test 1**: Input "Buy milk tomorrow p1" -> Result { title: "Buy milk", date: [tomorrow], priority: 1 }.
> - **Test 2**: Input "Project meeting #Work" -> Result { title: "Project meeting", project: "Work" }.
> - **Test 3**: Input "InvalidRegex[" -> Should handle gracefully without crash.

## ./Web/src/services/Adapter.ts
**Current Status**:
- **Intent**: Abstraction layer for data access (Web LocalStorage vs Native Bridge).
- **Robustness**: Fallback to mock data if bridge fails; handles async boundaries.
- **Features**: Native/Web switching, CRUD operations.

**LLM Prompt**:
> **Role**: TypeScript Developer
> **Task**: Implement or Verify `Web/src/services/Adapter.ts`.
> **Specs**:
> - **Intent**: Abstraction layer for data access (Web LocalStorage vs Native Bridge).
> - **Robustness**: Fallback to mock data if bridge fails; handles async boundaries.
> - **Features**: Native/Web switching, CRUD operations.
> - **Fixes**: Verify task addition persistence (Active list not updating issues).
> **Verification**:
> - **Test 1 (Web)**: Mock `window.webkit` as undefined. Call `saveTask`. Verify `localStorage` is updated.
> - **Test 2 (Native)**: Mock `window.webkit.messageHandlers`. Call `saveTask`. Verify `postMessage` is called with correct payload.
> - **Test 3**: Simulate bridge timeout/error and verify promise rejection handling.

## ./Web/src/components/Task/TaskItem.svelte
**Current Status**:
- **Intent**: Renders a single task row.
- **Robustness**: Optimistic UI updates; drag handle safety.
- **Features**: Checkmark toggle, inline details, context menu trigger.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Task/TaskItem.svelte`.
> **Specs**:
> - **Intent**: Renders a single task row.
> - **Robustness**: Optimistic UI updates; drag handle safety.
> - **Features**: Checkmark toggle, inline details, context menu trigger.
> - **Fixes**:
>   - **Context Menu**: Fix "No right click menu shows up". Ensure event is correctly dispatched/handled.
>   - **Compact Mode**: Apply compact styling (reduce padding).
> **Verification (DOM Tests)**:
> - **Test 1**: Render with `task.isChecked = true`. Verify checkbox state.
> - **Test 2**: Click checkbox. Verify `toggle` event is dispatched with task payload.
> - **Test 3**: Right-click background. Verify `contextmenu` event.
> - **Test 4**: Ensure drag handle element exists and has correct class.

## ./Web/src/components/Task/TaskInput.svelte
**Current Status**:
- **Intent**: Input field for creating new tasks.
- **Robustness**: Input validation; prevents empty submissions.
- **Features**: NLP parsing preview, quick add.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Task/TaskInput.svelte`.
> **Specs**:
> - **Intent**: Input field for creating new tasks.
> - **Robustness**: Input validation; prevents empty submissions.
> - **Features**: NLP parsing preview, quick add.
> - **Fixes**: 
>   - **Addition Logic**: Fix "adding by add button and enter seems to not always add it". Ensure reliable optimistic update.
>   - **Improve Task Addition**: General UX improvements.
> **Verification (DOM Tests)**:
> - **Test 1**: Type "New Task". Press Enter. Verify `submit` event.
> - **Test 2**: Click "Add" button. Verify `submit` event.
> - **Test 3**: Verify input clears after submission.

## ./Web/src/components/Task/TaskDetailModal.svelte
**Current Status**:
- **Intent**: Modal for editing task details.
- **Features**: Date picker, Note editing, Priority selection.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Task/TaskDetailModal.svelte`.
> **Specs**:
> - **Intent**: Modal for editing task details.
> - **Features**: Date picker, Note editing, Priority selection.
> **Verification**:
> - **Test 1**: Render with task. Verify fields (title, notes) match task data.
> - **Test 2**: Change Priority. Click Save. Verify `save` event transmits updated data.
> - **Test 3**: Click Close/Overlay. Verify `close` event.

## ./Web/src/components/Task/ContextMenu.svelte
**Current Status**:
- **Intent**: Custom right-click menu for tasks.
- **Robustness**: Boundary detection to keep menu on screen.
- **Features**: Quick actions (Priority, Date, Delete).

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Task/ContextMenu.svelte`.
> **Specs**:
> - **Intent**: Custom right-click menu for tasks.
> - **Robustness**: Boundary detection to keep menu on screen.
> - **Features**: Quick actions (Priority, Date, Delete).
> - **Fixes**: "Improve right click menu" (Styling, actions).
> **Verification**:
> - **Test 1**: Render at coordinates (x, y). Verify style `top: y, left: x`.
> - **Test 2**: Render near screen edge. Verify adjustment logic (styles).
> - **Test 3**: Click "Delete". Verify `action` event with `delete` payload.

## ./Web/src/components/Layout/Sidebar.svelte
**Current Status**:
- **Intent**: Navigation sidebar logic and rendering.
- **Robustness**: Handles mobile responsiveness and touch events.
- **Features**: Project list, Standard filters, Search input.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Layout/Sidebar.svelte`.
> **Specs**:
> - **Intent**: Navigation sidebar logic and rendering.
> - **Robustness**: Handles mobile responsiveness and touch events.
> - **Features**: Project list, Standard filters, Search input.
> - **Fixes**:
>   - **Counts**: Fix Inbox showing number "4" when empty.
>   - **Project Creation**: Fix "clicking tiny plus button next to projects does not add new project".
>   - **Search**: Fix "search in sidebar stops working".
> **Verification**:
> - **Test 1**: Mock empty task list. Verify Inbox count is 0/Hidden.
> - **Test 2**: Click Project "+". Verify `createProject` event.
> - **Test 3**: Type in search box. Verify `search` event fires consistently over multiple attempts.

## ./Web/src/components/Views/ListView.svelte
**Current Status**:
- **Intent**: Standard vertical list of tasks.
- **Features**: Sorting, filtering.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Views/ListView.svelte`.
> **Specs**:
> - **Intent**: Standard vertical list of tasks.
> - **Features**: Sorting, filtering.
> - **Fixes**: "Relaxing image does not exist remove it from code". Handle empty state gracefully without missing assets.
> **Verification**:
> - **Test 1**: Render with 0 tasks. Verify Empty State is rendered WITHOUT missing image icon.
> - **Test 2**: Render with 5 tasks. Verify 5 `TaskItem` components.

## ./Web/src/components/Views/KanbanView.svelte
**Current Status**:
- **Intent**: Kanban board implementation.
- **Features**: Drag and drop columns.

**LLM Prompt**:
> **Role**: Svelte Developer
> **Task**: Implement or Verify `Web/src/components/Views/KanbanView.svelte`.
> **Specs**:
> - **Intent**: Kanban board implementation.
> - **Features**: Drag and drop columns.
> - **Fixes**: Fix "highlighted but doesn't show real board view". Ensure column mapping logic is correct.
> **Verification**:
> - **Test 1**: Render with tasks. Verify they are visibly grouped into columns.
> - **Test 2**: Verify tasks appear in correct columns based on Status/Project.

## ./TodoList/App/Persistence.swift
**Current Status**:
- **Intent**: CoreData stack management.
- **Robustness**: CloudKit sync support; error handling during store load.
- **Features**: Database setup, History tracking.

**LLM Prompt**:
> **Role**: Swift/iOS Developer
> **Task**: Implement or Verify `TodoList/App/Persistence.swift`.
> **Specs**:
> - **Intent**: CoreData stack management.
> - **Robustness**: CloudKit sync support; error handling during store load.
> - **Features**: Database setup, History tracking.
> **Verification**:
> - Create a Unit Test `PersistenceTests.swift`.
> - **Test 1**: Initialize `PersistenceController(inMemory: true)`. Assert `container` is not nil.
> - **Test 2**: Write a `TodoItem`. Save. Fetch. Assert item exists.
> - **Test 3**: Verify `NSPersistentHistoryTrackingKey` option is set on store description.

## ./TodoList/Models/TodoItem.swift
**Current Status**:
- **Intent**: CoreData Managed Object for Tasks.
- **Robustness**: Type-safe accessors.
- **Features**: Task properties, Relationships.

**LLM Prompt**:
> **Role**: Swift Developer
> **Task**: Implement or Verify `TodoList/Models/TodoItem.swift`.
> **Specs**:
> - **Intent**: CoreData Managed Object for Tasks.
> - **Robustness**: Type-safe accessors.
> - **Features**: Task properties, Relationships.
> **Verification**:
> - **Test 1**: Create `TodoItem`. Assign properties. Verify types (e.g., `priority` is Int16).
> - **Test 2**: Test `childrenSorted` accessor. Add child tasks with different orders. Verify returned array is sorted.

## ./TodoList/Models/Project.swift
**Current Status**:
- **Intent**: CoreData Managed Object for Projects.
- **Features**: Project properties.

**LLM Prompt**:
> **Role**: Swift Developer
> **Task**: Implement or Verify `TodoList/Models/Project.swift`.
> **Specs**:
> - **Intent**: CoreData Managed Object for Projects.
> - **Features**: Project properties.
> **Verification**:
> - **Test 1**: Create `Project`. Set `viewStyle`. Save. Fetch. Verify persistence.

## ./TodoList/ViewModels/QuickAddViewModel.swift
**Current Status**:
- **Intent**: Logic for the native Quick Add feature.
- **Robustness**: Uses NLPParser for safety; robust CoreData insertion.
- **Features**: NLP input processing, Task creation.

**LLM Prompt**:
> **Role**: Swift Developer
> **Task**: Implement or Verify `TodoList/ViewModels/QuickAddViewModel.swift`.
> **Specs**:
> - **Intent**: Logic for the native Quick Add feature.
> - **Robustness**: Uses NLPParser for safety; robust CoreData insertion.
> - **Features**: NLP input processing, Task creation.
> - **Feature Request**: "Add quick add popup from Todoist into macOS app specifically".
>   - Global hotkey support (e.g., Cmd+Shift+A).
>   - Popup window design.
> **Verification**:
> - **Test 1**: Trigger Global Hotkey (Mock). Verify Popup toggle.
> - **Test 2**: Submit task via Popup. Verify task added to CoreData.

## ./TodoList/Services/JSBridge.swift
**Current Status**:
- **Intent**: Bridges logic between Web and Native.
- **Robustness**: Message dispatch safety; data serialization validity checks.
- **Features**: getTasks, saveTask, native commands support.

**LLM Prompt**:
> **Role**: Swift Developer
> **Task**: Implement or Verify `TodoList/Services/JSBridge.swift`.
> **Specs**:
> - **Intent**: Bridges logic between Web and Native.
> - **Robustness**: Message dispatch safety; data serialization validity checks.
> - **Features**: getTasks, saveTask, native commands support.
> **Verification**:
> - **Test 1**: Call `handleMessage` with valid `getTasks` payload. Verify `webView.evaluateJavaScript` is called with response.
> - **Test 2**: Call `handleMessage` with malformed JSON. Verify error response is sent back.
> - **Test 3**: Mock CoreData context. Call `saveTask`. Verify item is inserted into context.

## ./TodoList/Services/NLPParser.swift
**Current Status**:
- **Intent**: Parses natural language strings into task data.
- **Robustness**: Regex patterns guard against invalid inputs; Date detection using NSDataDetector.
- **Features**: #Project, @Label, p1-p4 priority, Date extraction.

**LLM Prompt**:
> **Role**: Swift Logic Developer
> **Task**: Implement or Verify `TodoList/Services/NLPParser.swift`.
> **Specs**:
> - **Intent**: Parses natural language strings into task data.
> - **Robustness**: Regex patterns guard against invalid inputs; Date detection using NSDataDetector.
> - **Features**: #Project, @Label, p1-p4 priority, Date extraction.
> - **Fixes**: "Add smart features that actually work". Improve accuracy.
> **Verification**:
> - Unit Test `NLPParserTests.swift`.
> - **Test 1**: `parse("Buy milk #Groceries")` -> `projectQuery` == "Groceries".
> - **Test 2**: `parse("Meeting tomorrow")` -> `date` is recognized.
> - **Test 3**: `parse("Fix bug p1")` -> `priority` == 1.

## ./TodoList/Services/NotificationManager.swift
**Current Status**:
- **Intent**: Manages local push notifications.
- **Robustness**: Checks authorization status; handles CoreData changes via observers.
- **Features**: Schedule/Remove notifications specific to tasks.

**LLM Prompt**:
> **Role**: Swift Developer
> **Task**: Implement or Verify `TodoList/Services/NotificationManager.swift`.
> **Specs**:
> - **Intent**: Manages local push notifications.
> - **Robustness**: Checks authorization status; handles CoreData changes via observers.
> - **Features**: Schedule/Remove notifications specific to tasks.
> **Verification**:
> - **Test 1**: Mock `UNUserNotificationCenter`. Schedule notification. Verify `add(_ request)` is called.
> - **Test 2**: Update task to `isChecked = true`. Verify `removePendingNotificationRequests` is called.

## ./TodoList/Views/Shared/WebViewContainer.swift
**Current Status**:
- **Intent**: SwiftUI wrapper for WKWebView.
- **Robustness**: Manages bridge lifecycle; thread safety for JS messages.
- **Features**: Two-way JS/Swift communication.

**LLM Prompt**:
> **Role**: Swift UI Developer
> **Task**: Implement or Verify `TodoList/Views/Shared/WebViewContainer.swift`.
> **Specs**:
> - **Intent**: SwiftUI wrapper for WKWebView.
> - **Robustness**: Manages bridge lifecycle; thread safety for JS messages.
> - **Features**: Two-way JS/Swift communication.
> **Verification**:
> - UI Test.
> - **Test 1**: Render view. Verify `WKWebView` is present in hierarchy.
> - **Test 2**: Check console logs for bridge initialization message.
