<picture>
  <source media="(prefers-color-scheme: dark)" srcset="_Assets/dolisty-logo-dark.png">
  <img alt="dolisty" src="_Assets/dolisty-logo.png" width="420">
</picture>

# Dolisty

A fast to-do list with nested tasks, boards, a calendar and karma. Formerly **2DoListy**.

![Dolisty](_Assets/dolisty-screenshot.png)

## Native app (Windows, Linux)

The desktop app is now written in Rust with a native interface ([egui](https://github.com/emilk/egui)), in [`Native/`](Native/). It needs no web view, starts instantly, and keeps your tasks in one JSON file on your computer:

* Windows: `%APPDATA%\Dolisty\data.json`
* Linux: `~/.local/share/Dolisty/data.json`
* macOS: `~/Library/Application Support/Dolisty/data.json`

Set `DOLISTY_HOME` to keep the data somewhere else. To bring tasks over from the old app, export a JSON backup there (Settings → Data → Export JSON) and import it in Dolisty (Settings → Data → Import JSON backup).

Installers are built by the [Dolisty workflow](.github/workflows/dolisty.yml) and published on every `dolisty-v*` tag: a Windows setup wizard (`Dolisty-<version>-x64.msi`, also as a zip) and a Linux AppImage and deb. Every Windows build is installed, started and uninstalled on a clean Windows runner before it is released.

The window draws its own title bar with minimize, maximize and close buttons, and the layout follows the window size: below 1100 points wide the app switches to compact mode by itself and folds the view options into one menu, and below 760 points the sidebar becomes a drawer behind the menu button.

### New in 0.3

Everything works without a server or an account:

* **Sync over your own network.** Turn on sync in Settings on two computers and type the same pairing code. They find each other on the Wi-Fi or LAN (UDP broadcast on port 47322, then TCP on 47321) and exchange changes encrypted with a key made from the code (ChaCha20-Poly1305). Each task, project and filter is merged on its own, newest edit wins, and deletions travel too. For networks that block broadcasts, add the other computer's address by hand.
* **Quick add from anywhere.** A global shortcut (Ctrl+Alt+Space by default) brings up quick add over whatever you are doing. On Windows, Dolisty can close into the tray and keep reminding you.
* **Command line.** `dolisty add "Call Anna tomorrow 9am p1"`, `dolisty list today`, `dolisty list "@work & p1"`, `dolisty done <id>`, `dolisty import <file>`, `dolisty export-ics <file>`. An open window picks the change up by itself.
* **Import** from Todoist and TickTick CSV, any CSV with a title column (Microsoft To Do and Outlook exports), .ics to-dos and events, and Dolisty backups.
* **Calendars.** Write your tasks to an .ics file that any calendar can subscribe to, and show events from .ics files in the week view.
* **Planning.** Deadlines (`{friday}`) apart from the due date, durations (`for 1h30m`) that size the week view, several reminders per task and a default reminder time, Someday, saved filters with a query language (`(today | overdue) & p1`), an Eisenhower priority matrix, a five-week timeline, and "Plan my day".
* **Focus and habits.** A focus timer tied to a task, habits with streaks, a logbook of finished tasks, statistics, and project and task templates.

Build it yourself:

```sh
cd Native
cargo run --release          # your own data
DOLISTY_DEMO=1 cargo run     # sample data, nothing is saved
DOLISTY_SIZE=420x760 cargo run   # start with a given window size
cargo test                   # unit and interface tests
```

The brand assets (mark, app icon, wordmark) are in [`_Assets/`](_Assets/): `dolisty-mark.svg`, `dolisty-mark-small.svg` (16 to 24 px), `dolisty-icon.svg`, `dolisty-icon-small.svg` and `dolisty-icon-tiny.svg` (the 24 to 32 px and 16 to 20 px app icon) and `dolisty-logo.png`.

## Legacy web and Tauri app

The Svelte app in `Web/` and its Tauri shell in `Tauri/` still build as before (`release.yml`, tags `v*`). The feature list below describes them; the native app covers all of them. Its reminders appear in a window of their own, and it has every theme, including Retro 98, Retro XP, Classic 2012 and Ponyhoof.

## Features

### 🎯 Core Task Management

* **Quick Add:** Fast task creation with auto-focus, supporting Q-button keybind and inline additions.
* **Nested Architecture:** Support for infinite subtasks, grouped under parent tasks.
* **Rich Task Details:**
* Markdown support for inline text editing.
* ~~Custom fields permanently visible in the task modal per project.~~
* Tagging system with ~~dedicated tag pages and~~ sidebar multi-tag filtering.
* Comment section for tasks (with inline search and deletion).


* **Attachments:** Upload, ~~rename,~~ and preview attachments directly within tasks.
* **Priority Levels:** Visual P1 (Red), P2 (Orange), P3 (Blue) priority indicators for tasks ~~and notes~~.
* **Task-to-Note Conversion:** Prepending a task with `!` removes the checkbox and turns it into a standard text note.
* **Bulk Actions:** Multi-select tasks to perform bulk movements (between projects/sections) or bulk deletions including subtasks.

### 📅 Advanced Scheduling & Recurrence

* **Smart Recurrence Syntax:** * Repeat every *n* days/weeks/months. Not fully tested.
* Specific weekday toggles (Mon-Sun).
* Specific time-of-day support (e.g., "7am").
* Stop date configuration.
* Auto-scheduling of the next instance upon completion.


* **Time Management:** Due dates and specific time inputs managed via a robust context menu and date picker.

### 🗂 Organization & Views

* **Hierarchy:** Tasks → Sections → Projects → Project Groups (with a mandatory "Default" group).
* **Multiple App Views:**
* **List View:** Traditional vertical task list.
* **Kanban (Board) View:** Scrollable columns based on sections/projects, with seamless switching from the List view.
* **Calendar View:** Switchable between Month view and WIP Week view (with specific hourly time slots and pinned all-day tasks).
* **Smart Views:** Inbox, Today (with overdue tasks), and Upcoming.


* **Sorting & Grouping:** Group tasks by Date, Project, Section, Priority, or None. Sort tasks manually or automatically.

### 🧠 Advanced Task Modal & Mindmap

* **Interactive Tabs:** Dedicated tabs for Description (Markdown), Mindmap with MAIN+SUB task nodes, Subtasks, and Comments.
* **Node-Based Mindmap:** * Infinite, draggable, and zoomable area.
* Main node (undeletable, synced with task title).
* Subtask nodes (auto-synced with subtasks, marked with "SUB").
* Custom nodes with inline markdown.
* Free-form connection points to map out ideas visually.



### 🎮 Gamification & Activity (Game Mode)

* **Karma System:** EXP bar, leveling system, and earned points for completing tasks (points are deducted if checked tasks are unchecked).
* **Achievements:** Gallery of unlockable achievements tracking user milestones (e.g., daily streaks).
* **Visual Rewards:** Customizable "sparkle" animation effect around the checkbox upon task completion.
* **History Log:** Dedicated page showing the 5 most recent actions (creations, edits, deletions, undo/redo) with a "show more" button.

### 🖱 UI/UX & Interaction

* **Drag & Drop Ecosystem:** Reorder tasks, move tasks to different projects/sections, reorder projects, and move projects between groups.
* **Advanced Right-Click Menus:** Custom context menus overriding the browser default to allow quick priority changes, date setting, and project movements.
* **Keyboard Shortcuts:** Comprehensive keybinds with visual hints rendered directly on UI buttons (toggleable in settings).
* **Undo/Redo State:** WIP `Cmd+Z`/`Cmd+Y` history state tracking for task movements, deletions, and edits.
* **Responsive Design & Compact Mode:**
* Compact Mode (removes padding, aligns metadata to the title row, recommended!).
* ~~Auto-enforced Compact Mode and hidden keybind hints on mobile/small screens.~~
* Dynamic sidebar that converts to a hamburger menu on small screens.



### 🔔 Custom Notifications

* **Custom Desktop Window:** Native-feeling, themed Tauri notification window (bypassing default OS limitations). WIP!!!
* **Smart Triggers:** Scheduled task alerts showing title, project, time, priority, and a quick-complete checkbox.
* **Snooze Controls:** Options to snooze for 10min, 30min, or 1 hour.
* **Settings:** Configurable behavior (Disabled, 8-second timeout, or Manual close) and dedicated notification sounds.

### 🎨 Theming & Customization

* **Theme Engine:** Remembers dark/light preferences and auto-switches.
* **Custom Themes:**
* Default Light & Default Dark
* Retro (Windows 98-style with inset borders and classic gradients)
* Windows XP
* 2012 (Facebook-style with noise backgrounds and blue checkmarks)
* Ponyhoof (Light)
* Matrix (Dark ~~with animated background~~)


* **Visual Polish:** Liquid glass highlight animations on hover, customizable font sizes, and toggleable app animations.

### ⚙️ Technical Specs, Data & Sync

* **Cross-Platform Build:** Built using Svelte and Tauri (WIP ~~CI/CD pipeline for macOS, Windows, Linux~~) alongside ~~an iOS/SwiftUI shell and~~ Web (browser) fallback.
* **Data Persistence:** Deep LocalStorage integration for instant loads without waiting on skeleton screens.
* **Export/Import:** Manual JSON/CSV exports, UNTESTED auto-export on app exit/interval, and JSON import merging.
* **Local Network Sync:** NYI ~~Device-to-device syncing on the same WiFi network using a shared "Sync Group Name".~~
* **Lightweight Footprint:** Entire application is **less than 10MB in size** by utilizing native Tauri packaging and minimal dependencies.