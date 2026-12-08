<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="_Assets/dolisty-logo-dark.png">
    <img alt="Dolisty" src="_Assets/dolisty-logo.png" width="380">
  </picture>
</p>

<p align="center"><strong>The to-do list where finishing feels like something.</strong></p>

<p align="center">
  A fast, native desktop task manager for people who run their day from the keyboard.<br>
  Tasks inside tasks, a mind map for each one, board, calendar and timeline views, and a game mode that pays you in karma for every tick.
</p>

<p align="center">
  <a href="https://github.com/iairu/dolisty/actions/workflows/dolisty.yml"><img alt="Build" src="https://github.com/iairu/dolisty/actions/workflows/dolisty.yml/badge.svg?branch=master"></a>
  <img alt="Version 0.3.0" src="https://img.shields.io/badge/version-0.3.0-E8321F">
  <img alt="Windows and Linux" src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20(source)-1a1a1a">
  <img alt="Rust and egui" src="https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-1a1a1a">
  <a href="https://github.com/iairu/dolisty/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/iairu/dolisty?style=flat&logo=github&color=E8321F"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-1a1a1a"></a>
</p>

<p align="center">
  <a href="https://dolisty.vercel.app"><strong>Website</strong></a> ·
  <a href="#download">Download</a> ·
  <a href="#features">Features</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="https://github.com/iairu/dolisty/issues">Report a problem</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/today-dark.webp">
    <img alt="Dolisty's Today view with overdue and due tasks, nested subtasks, tags and projects in the sidebar" src="website/assets/shots/today-light.webp" width="860">
  </picture>
</p>

Dolisty was formerly **2DoListy**. Version 0.3 is a ground-up rewrite in Rust with a native interface ([egui](https://github.com/emilk/egui)): no browser engine inside, no account, no Dolisty cloud. It opens instantly and keeps all your tasks in one JSON file on your computer.

## Contents

* [Highlights](#highlights)
* [Screenshots](#screenshots)
* [How Dolisty compares](#how-dolisty-compares)
* [Download](#download)
* [Project status](#project-status)
* [Features](#features)
* [Quick add syntax](#quick-add-syntax)
* [Keyboard shortcuts](#keyboard-shortcuts)
* [Command line](#command-line)
* [Your data](#your-data)
* [Assistant (Ollama)](#assistant-ollama)
* [Languages](#languages)
* [Sync between your computers](#sync-between-your-computers)
* [Cloud sync (Dropbox, WebDAV)](#cloud-sync-dropbox-webdav)
* [Build from source](#build-from-source)
* [Roadmap](#roadmap)
* [Repository layout](#repository-layout)
* [Brand](#brand)
* [Legacy web and Tauri app](#legacy-web-and-tauri-app)
* [Star history](#star-history)
* [License](#license)

## Highlights

* **Type it the way you'd say it.** `Weekly review every friday 16:00 p2 #Work @planning` becomes a task with a date, time, priority, project, tag and repeat. No forms.
* **Subtasks all the way down**, each with its own notes, files, comments and a mind map.
* **Six ways to look at one list:** list, board, calendar (month and week timetable), Eisenhower priority matrix, five-week timeline, and the task window.
* **Planning built in:** deadlines apart from due dates, durations, multiple reminders, Someday, saved filters with a query language, and "Plan my day".
* **Game mode:** karma, levels, daily streaks and 12 achievements. Uncheck a task and the points go back. One switch turns it off.
* **20 themes**, including Retro 98, Retro XP, Classic 2012 and Ponyhoof with their own title bars and controls.
* **A local AI assistant:** a chat pane answered by your own [Ollama](https://ollama.com) model that suggests tasks you add with one click. Nothing leaves your computer.
* **Speaks your language:** the whole interface is translatable, available in English, Slovak, Czech, German, French, Spanish, Italian and Portuguese (Brazil), with 15 more languages ready for translators.
* **Yours:** one JSON file on disk, optional encrypted sync over your own Wi-Fi or LAN or through your own Dropbox or WebDAV storage, import from Todoist, TickTick, Microsoft To Do, .ics and plain dashed lists, and a command line.

## Screenshots

All screenshots are taken automatically by CI from the demo data on every build, in both light and dark (GitHub shows the one matching your theme).

<table>
  <tr>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/board-dark.webp">
        <img alt="Board view with sections as columns" src="website/assets/shots/board-light.webp">
      </picture>
      <p align="center"><b>Board</b>: sections as columns, drag tasks between them</p>
    </td>
    <td width="50%">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/calendar-dark.webp">
        <img alt="Calendar view" src="website/assets/shots/calendar-light.webp">
      </picture>
      <p align="center"><b>Calendar</b>: month view and an hourly week timetable</p>
    </td>
  </tr>
  <tr>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/task-dark.webp">
        <img alt="Task window with properties, notes, subtasks, files and comments" src="website/assets/shots/task-light.webp">
      </picture>
      <p align="center"><b>Task window</b>: properties, notes, subtasks, files and comments on one page</p>
    </td>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/upcoming-dark.webp">
        <img alt="Upcoming view grouped by day" src="website/assets/shots/upcoming-light.webp">
      </picture>
      <p align="center"><b>Upcoming</b>: everything ahead, grouped by day</p>
    </td>
  </tr>
  <tr>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="_Assets/screenshots/matrix-dark.webp">
        <img alt="Eisenhower priority matrix" src="_Assets/screenshots/matrix-light.webp">
      </picture>
      <p align="center"><b>Priority matrix</b> <sup>new in 0.3</sup>: do first, schedule, fit in, later</p>
    </td>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="_Assets/screenshots/timeline-dark.webp">
        <img alt="Five-week timeline" src="_Assets/screenshots/timeline-light.webp">
      </picture>
      <p align="center"><b>Timeline</b> <sup>new in 0.3</sup>: five weeks at a glance, per project</p>
    </td>
  </tr>
  <tr>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="_Assets/screenshots/plan-dark.webp">
        <img alt="Plan my day walking through overdue tasks" src="_Assets/screenshots/plan-light.webp">
      </picture>
      <p align="center"><b>Plan my day</b> <sup>new in 0.3</sup>: decide on each overdue task in one click</p>
    </td>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/karma-dark.webp">
        <img alt="Karma and activity page with level, streak and achievements" src="website/assets/shots/karma-light.webp">
      </picture>
      <p align="center"><b>Karma &amp; Activity</b>: levels, streaks and achievements</p>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="_Assets/screenshots/stats-dark.webp">
        <img alt="Statistics page with completions per day and per project" src="_Assets/screenshots/stats-light.webp" width="50%">
      </picture>
      <p align="center"><b>Statistics</b> <sup>new in 0.3</sup>: completions per day and per project, on-time rate and focus time</p>
    </td>
  </tr>
</table>

## How Dolisty compares

From the [comparison on dolisty.vercel.app](https://dolisty.vercel.app/#compare): Dolisty against five popular task managers across **55 features** in 7 categories. A feature counts as 1, a partial one as ½. The other apps are scored on their current paid plans, so a feature behind a paywall still counts; Dolisty is free.

| App | Score | | Has it | Partly |
| --- | ---: | --- | ---: | ---: |
| TickTick | 91% | `██████████████████░░` | 48 | 4 |
| **Dolisty** | **85%** | `█████████████████░░░` | 44 | 6 |
| Todoist | 85% | `█████████████████░░░` | 46 | 2 |
| Any.do | 66% | `█████████████░░░░░░░` | 29 | 15 |
| Things 3 | 55% | `███████████░░░░░░░░░` | 24 | 13 |
| MS To Do | 46% | `█████████░░░░░░░░░░░` | 18 | 15 |

**By category** (points out of the number of features; 🏆 marks the best score):

| Category | Features | **Dolisty** | Todoist | TickTick | MS To Do | Things 3 | Any.do |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Capture | 5 | 3.5 | 5 🏆 | 5 🏆 | 1.5 | 4 | 4.5 |
| Organize | 11 | 11 🏆 | 11 🏆 | 11 🏆 | 5 | 6 | 7.5 |
| Schedule | 8 | 7 🏆 | 7 🏆 | 7 🏆 | 3.5 | 5.5 | 6 |
| Views | 9 | 8.5 🏆 | 5.5 | 7.5 | 4 | 4 | 5.5 |
| Focus and motivation | 5 | 5 🏆 | 3 | 4.5 | 0 | 0 | 1 |
| Platforms and data | 11 | 6 | 9.5 🏆 | 9.5 🏆 | 7.5 | 5.5 | 8 |
| Interface | 6 | 6 🏆 | 6 🏆 | 5.5 | 4 | 5.5 | 4 |

**Dolisty has, most others don't:** Eisenhower matrix · Timeline · Mind map per task · Focus or Pomodoro timer · Habit tracker · Points, levels, streaks, achievements · Works without an account · Free, open source.

**Dolisty missing or partial:** Capture from email, browser or chat · Voice or AI capture (partly) · Location reminders · Calendar sync (partly) · Sync between devices (partly) · Mobile apps · Desktop on Windows, macOS and Linux (partly) · Web app · Sharing and assignees · API, automation or command line (partly) · Tray, widgets or menu bar (partly).

Other apps were checked against their help pages and changelogs on 8 December 2026. Products change often, so treat a single cell as a guide. Names belong to their owners and are used only for comparison.

<details>
<summary><b>Full feature table</b> (● has it, ◐ partly, ○ missing; <sup>0.3</sup> = new or improved in Dolisty 0.3)</summary>

| Feature | Dolisty | Todoist | TickTick | MS To Do | Things 3 | Any.do |
| --- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Capture** | | | | | | |
| Quick add with natural language | ● | ● | ● | ◐ | ● | ● |
| Quick add from any app (global shortcut) <sup>0.3</sup> | ● | ● | ● | ○ | ● | ◐ |
| Capture from email, browser or chat | ○ | ● | ● | ● | ● | ● |
| Voice or AI capture <sup>0.3</sup> | ◐ | ● | ● | ○ | ◐ | ● |
| Task and project templates <sup>0.3</sup> | ● | ● | ● | ○ | ◐ | ● |
| **Organize** | | | | | | |
| Projects or lists | ● | ● | ● | ● | ● | ● |
| Folders or groups of projects | ● | ● | ● | ● | ● | ◐ |
| Sections or headings | ● | ● | ● | ○ | ● | ● |
| Subtasks | ● | ● | ● | ◐ | ◐ | ◐ |
| Tags | ● | ● | ● | ○ | ● | ● |
| Priorities | ● | ● | ● | ◐ | ○ | ◐ |
| Saved filters or smart lists <sup>0.3</sup> | ● | ● | ● | ◐ | ◐ | ◐ |
| Markdown notes | ● | ● | ● | ◐ | ● | ◐ |
| Attachments with previews | ● | ● | ● | ● | ○ | ● |
| Comments | ● | ● | ● | ○ | ○ | ● |
| Notes without a checkbox | ● | ● | ● | ○ | ○ | ○ |
| **Schedule** | | | | | | |
| Due date and time | ● | ● | ● | ● | ● | ● |
| Recurring tasks | ● | ● | ● | ● | ● | ● |
| Deadline apart from the do date <sup>0.3</sup> | ● | ● | ● | ○ | ● | ○ |
| Durations or time estimates <sup>0.3</sup> | ● | ● | ● | ○ | ○ | ○ |
| Reminders with snooze | ● | ● | ● | ● | ● | ● |
| Early or multiple reminders <sup>0.3</sup> | ● | ● | ● | ◐ | ◐ | ● |
| Location reminders | ○ | ● | ● | ○ | ○ | ● |
| Someday or later list <sup>0.3</sup> | ● | ○ | ○ | ○ | ● | ● |
| **Views** | | | | | | |
| Today, upcoming and inbox | ● | ● | ● | ● | ● | ● |
| Kanban board | ● | ● | ● | ○ | ○ | ● |
| Calendar, month and week | ● | ● | ● | ○ | ◐ | ● |
| Calendar sync <sup>0.3</sup> | ◐ | ● | ● | ● | ◐ | ● |
| Eisenhower matrix <sup>0.3</sup> | ● | ○ | ● | ○ | ○ | ○ |
| Timeline <sup>0.3</sup> | ● | ○ | ● | ○ | ○ | ○ |
| Daily planning <sup>0.3</sup> | ● | ◐ | ◐ | ● | ● | ● |
| Logbook of finished tasks <sup>0.3</sup> | ● | ● | ● | ● | ● | ◐ |
| Mind map per task | ● | ○ | ○ | ○ | ○ | ○ |
| **Focus and motivation** | | | | | | |
| Focus or Pomodoro timer <sup>0.3</sup> | ● | ○ | ● | ○ | ○ | ○ |
| Habit tracker <sup>0.3</sup> | ● | ○ | ● | ○ | ○ | ○ |
| Points, levels, streaks, achievements | ● | ● | ◐ | ○ | ○ | ○ |
| Productivity statistics <sup>0.3</sup> | ● | ● | ● | ○ | ○ | ○ |
| AI assistant <sup>0.3</sup> | ● | ● | ● | ○ | ○ | ● |
| **Platforms and data** | | | | | | |
| Sync between devices <sup>0.3</sup> | ◐ | ● | ● | ● | ● | ● |
| Mobile apps | ○ | ● | ● | ● | ◐ | ● |
| Desktop on Windows, macOS and Linux | ◐ | ● | ● | ◐ | ◐ | ◐ |
| Web app | ○ | ● | ● | ● | ○ | ● |
| Works without an account | ● | ◐ | ◐ | ◐ | ● | ◐ |
| Export and backups | ● | ● | ● | ◐ | ◐ | ◐ |
| Import from other apps <sup>0.3</sup> | ● | ● | ● | ◐ | ◐ | ◐ |
| Sharing and assignees | ○ | ● | ● | ● | ○ | ● |
| API, automation or command line <sup>0.3</sup> | ◐ | ● | ● | ◐ | ◐ | ● |
| Tray, widgets or menu bar <sup>0.3</sup> | ◐ | ● | ● | ◐ | ● | ● |
| Free, open source | ● | ○ | ○ | ◐ | ○ | ○ |
| **Interface** | | | | | | |
| Undo and redo | ● | ● | ◐ | ● | ● | ◐ |
| Keyboard shortcuts | ● | ● | ● | ◐ | ● | ◐ |
| Drag and drop | ● | ● | ● | ● | ● | ● |
| Multi-select and bulk edit | ● | ● | ● | ○ | ● | ◐ |
| Themes | ● | ● | ● | ◐ | ◐ | ◐ |
| Languages other than English <sup>0.3</sup> | ● | ● | ● | ● | ● | ● |

</details>

## Download

| Platform | Package | Notes |
| --- | --- | --- |
| **Windows** 10 / 11, 64-bit | `Dolisty-<version>-x64.msi` (also as a `.zip`) | Setup wizard with license page; installs for all users and adds a Start menu entry. Uninstall from Apps & features. |
| **Linux** x86-64 | `.AppImage` or `.deb` | AppImage runs on any distribution: `chmod +x` it and start it. |
| **Any browser**, phones included | [dolisty.vercel.app/app](https://dolisty.vercel.app/app/) | Nothing to install. Tasks stay in that browser only (no server, no account); export a backup to move them. Can be added to the Home Screen and works offline. No network sync or global shortcut. See [`Native/web/`](Native/web/README.md). |
| **macOS** | build from source | `cargo run --release` in `Native/`. A signed `.dmg` is not offered yet (see [Project status](#project-status)). |

Installers are published on the [Releases page](https://github.com/iairu/dolisty/releases) for every `dolisty-v*` tag, and the [website](https://dolisty.vercel.app) links straight to the newest ones.

> [!NOTE]
> **No 0.3 release has been published yet.** Until the first `dolisty-v*` tag is pushed, the newest installers are the build artifacts of the latest successful [Dolisty workflow run](https://github.com/iairu/dolisty/actions/workflows/dolisty.yml) on `master` (`dolisty-windows-installer`, `dolisty-x86_64-unknown-linux-gnu`). You need to be signed in to GitHub to download them. The `v0.1.0` release on the Releases page is the old Svelte/Tauri app.

## Project status

Dolisty **0.3.0** is on `master`. Every push runs the [Dolisty workflow](.github/workflows/dolisty.yml), and the latest run on `master` is green for every job:

| Check | What it does | State |
| --- | --- | --- |
| Tests | `cargo test` (core logic and UI tests with `egui_kittest`) and `cargo clippy` | ✅ passing |
| Window smoke test | Opens all 17 pages (Today, Upcoming, Board, Calendar, Task, Karma, History, Tags, Settings, Matrix, Timeline, Stats, Habits, Focus, Logbook, Templates, Plan) in light and dark under Xvfb and saves a screenshot of each | ✅ passing |
| Linux packages | Builds the AppImage and `.deb` and checks that the packaged Dolisty starts | ✅ passing |
| Windows installer | Cross-builds the MSI with its setup wizard | ✅ passing |
| Windows install test | Installs the MSI on a clean Windows runner, checks the icons and that the window opens, then uninstalls it | ✅ passing |
| Release | Publishes the installers on a `dolisty-v*` tag | ⏳ no tag pushed yet |

What still needs a human:

* **Tray icon and global quick-add hotkey** (Ctrl+Alt+Space) are built and compile on Windows, but **have not been hand-tested on a real Windows desktop** yet. CI cannot press global keys or click the tray.
* **Local network sync** is covered by unit tests; real-world testing on more networks is welcome.
* **macOS installers** are switched off in CI until they have been tried on a real Mac. Building from source works.

Found a problem? [Open an issue](https://github.com/iairu/dolisty/issues).

## Features

### Tasks

* **Nested subtasks** as deep as the work goes. A parent shows how many subtasks are done and folds them away.
* **Task window** with properties (priority, date, time, repeat, deadline, duration, reminders, Someday, project, section, tags) on the left and notes, subtasks with a progress bar, files and comments on the right. On narrow windows the properties get their own tab.
* **Mind map** per task: an infinite, draggable, zoomable canvas. The main node follows the task title, subtasks appear as nodes and stay in sync, and you can add your own nodes and connect them freely.
* **Markdown notes**, attachments with picture and text previews, and a searchable comment thread.
* **Priorities** p1 to p4 as ring colours, always with a label so colour is never the only signal.
* **Notes without a checkbox:** start a line with `!`.
* **Bulk actions:** multi-select to move tasks between projects and sections or delete them, subtasks included.
* **Undo and redo** for every change, from a tick to a deleted project, and a History Log of what happened.
* **Templates** for projects and tasks, and a **Logbook** of everything you have finished.

### Organisation and views

* **Projects → sections → tasks**, with projects grouped into project groups. Drag tasks, sections and whole projects between them.
* **Smart views:** Inbox, Today (with overdue), Upcoming and Someday.
* **Tags** with sidebar multi-tag filtering, and **saved filters** with a query language: `(today | overdue) & p1`, `@work & !#Errands`. Conditions cover dates, deadlines, priorities, projects, sections, tags, repeats, notes, files and more.
* **List, Board and Calendar** for every project and view, switched with two keys. The calendar has a month view and an hourly **week timetable** with an all-day row; drop a task on an hour to move it, or double-click a slot to add one there. Tasks with a duration fill their length, and events from subscribed `.ics` files show alongside.
* **Eisenhower matrix** and a **five-week timeline**.
* **Group** by date, project, section, priority or none, and **sort** manually or automatically.

### Scheduling and reminders

* **Repeats** every few hours, days, weeks or months, on chosen weekdays, at a set time, until an end date. Tick one and the next is ready.
* **Deadlines** separate from the due date, and **durations** that size the task in the week view.
* **Reminders in their own window** in the corner of the screen: complete the task, open it, or snooze for 10, 30 or 60 minutes. Several reminders per task, a default reminder time, optional sound, and a choice of closing after 8 seconds or staying until closed.
* **Plan my day** walks through overdue and unscheduled tasks and lets you send each one to today, tomorrow, next week or Someday in one click.

### Focus and game mode

* **Focus timer** (25 minutes of work, 5 of rest) tied to a task. Finished periods earn karma and count in the statistics.
* **Habits** with streaks: tick a day off by clicking it.
* **Karma** for every completed task, **levels**, a **daily goal** with streaks, **12 achievements**, and a sparkle on each tick. Unchecking a task takes the points back.
* **Statistics:** completed per day, per project, on-time rate, open and late tasks, and focus time over 14, 30 or 90 days.

### Desktop

* **Quick add from anywhere:** a global shortcut (Ctrl+Alt+Space by default) brings up quick add over whatever you are doing.
* **Tray** on Windows: close Dolisty into the tray and keep getting reminders.
* **Own title bar** with minimize, maximize and close, rounded corners on Windows 11, and the app icon in every size.
* **Fits any window:** below 1100 points wide Dolisty switches to compact mode and folds the view options into one menu, and below 760 points the sidebar becomes a drawer.
* **Text size, animations and keyboard hints** on buttons can all be adjusted in Settings.

### Themes

Twenty themes, with a favourite light and dark one that follows your system:

Dolisty Light · Dolisty Dark · Nord · Dracula · Solarized · Sepia · Ocean · Forest · Sakura · Midnight · Matrix · Arctic · Cyberpunk · Pastel · Sunset · Deep Space · **Retro 98** · **Retro XP** · **Classic 2012** · **Ponyhoof**

The last four bring their own title bars and controls.

### Import, export and calendars

* **Import** from Todoist and TickTick CSV, any CSV with a title column (Microsoft To Do and Outlook exports), `.ics` to-dos and events, `.txt` and `.md` lists, and Dolisty or 2DoListy JSON backups.
* **Paste a list:** paste several lines into the add field, and a dashed (`-`, `*`, `1.`, `[ ]`) or tab-indented list becomes tasks with subtasks. A line ending in `:` becomes a project or section, and each line can use quick-add syntax. <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes the whole paste back.
* **Export** JSON, a CSV that imports back into Dolisty, or an outline (open tasks as a dashed, tab-indented list in the same format), at any time, with optional automatic export.
* **Calendar feed:** write tasks with dates to an `.ics` file any calendar app can subscribe to.

## Quick add syntax

Press <kbd>Q</kbd> anywhere and write one line. Dolisty reads the details out of it:

| You type | Means |
| --- | --- |
| `today`, `tmrw`, `monday`, `next week`, `in 3 days`, `dec 24`, `12.12.` | due date |
| `9am`, `2:30pm`, `17:45` | time |
| `p1` … `p4` | priority |
| `#Work` | project |
| `@errands` | tag |
| `every 3 days`, `every friday`, `every weekday at 10:30am` | repeat |
| `{friday}` | deadline, apart from the due date |
| `for 45 min`, `for 1h30m` | duration |
| `!` at the start | a note without a checkbox |

Example: `Draft the landing page copy friday 10am for 2h p2 #Website @writing {dec 15}`

## Keyboard shortcuts

Press <kbd>?</kbd> in the app for the full list. Hints are also shown on the buttons (switchable in Settings).

| Keys | Action | Keys | Action |
| --- | --- | --- | --- |
| <kbd>Q</kbd> | Quick add | <kbd>V</kbd> <kbd>L</kbd> | List view |
| <kbd>N</kbd> | Type in the add field | <kbd>V</kbd> <kbd>B</kbd> | Board view |
| <kbd>/</kbd> | Search | <kbd>V</kbd> <kbd>C</kbd> | Calendar view |
| <kbd>G</kbd> <kbd>I</kbd> | Inbox | <kbd>V</kbd> <kbd>M</kbd> | Priority matrix |
| <kbd>G</kbd> <kbd>T</kbd> | Today | <kbd>V</kbd> <kbd>T</kbd> | Timeline |
| <kbd>G</kbd> <kbd>U</kbd> | Upcoming | <kbd>C</kbd> <kbd>P</kbd> | New project |
| <kbd>G</kbd> <kbd>K</kbd> | Karma & Activity | <kbd>C</kbd> <kbd>G</kbd> | New project group |
| <kbd>G</kbd> <kbd>H</kbd> | History Log | <kbd>H</kbd> | Show or hide completed |
| <kbd>G</kbd> <kbd>L</kbd> | Tags | <kbd>M</kbd> | Show or hide the sidebar |
| <kbd>Ctrl</kbd>+<kbd>Z</kbd> | Undo | <kbd>,</kbd> | Settings |
| <kbd>Ctrl</kbd>+<kbd>Y</kbd> | Redo | <kbd>Del</kbd> | Delete selected tasks |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> | Quick add from anywhere (global) | <kbd>Esc</kbd> | Close or clear selection |
| <kbd>A</kbd> | Show or hide the assistant | | |

## Command line

The same `dolisty` executable works from a terminal or a script, on the same data file. An open window picks up the change by itself.

```sh
dolisty add "Call Anna tomorrow 9am p1"     # quick-add syntax works
dolisty list today                          # today (default), inbox, upcoming, someday, all
dolisty list "@work & p1"                   # or any filter query
dolisty done 3f2a                           # the first characters of the id shown by list
dolisty import todoist-export.csv           # Todoist, TickTick, To Do / Outlook CSV, .ics, .txt/.md, backups
dolisty export-ics ~/tasks.ics              # tasks with dates as an iCalendar file
dolisty export-csv tasks.csv                # every task, in a CSV that imports back
dolisty export-txt tasks.txt                # open tasks as a dashed, tab-indented list
dolisty add-list groceries.txt              # add a dashed or indented list (or pipe it in)
dolisty help
```

## Your data

Everything lives in one JSON file you can back up, version, or read with any tool:

| OS | Location |
| --- | --- |
| Windows | `%APPDATA%\Dolisty\data.json` |
| Linux | `~/.local/share/Dolisty/data.json` |
| macOS | `~/Library/Application Support/Dolisty/data.json` |

Set `DOLISTY_HOME` to keep it somewhere else. Attached files are copied into the same folder.

Nothing is ever sent to us: no account, no telemetry. Settings → Data → Delete all data erases the tasks and attached files on that computer and turns sync off. See [Privacy and trust](https://dolisty.vercel.app/trust) for the full data inventory, GDPR and CCPA notice, and SOC 2 readiness.

**Coming from 2DoListy?** Export a JSON backup there (Settings → Data → Export JSON) and import it in Dolisty (Settings → Data → Import JSON backup).

## Assistant (Ollama)

Press `A`, or click Assistant in the header, to open a chat pane on the right. It is answered by a model on your own [Ollama](https://ollama.com) server, so nothing leaves your computer or network. Dolisty finds Ollama by itself:

* Ollama for Windows, macOS or Linux on the same computer (`127.0.0.1:11434`), or wherever `OLLAMA_HOST` points;
* Ollama inside WSL 2, reached from Windows through WSL's localhost forwarding or, failing that, at the WSL machine's own address (start it with `OLLAMA_HOST=0.0.0.0 ollama serve` for that);
* Ollama for Windows, when Dolisty itself runs inside WSL;
* any other address typed in Settings → Assistant.

Pick any installed model in the pane (`ollama pull llama3.2` installs one). The model is told today's date and your open tasks (switch this off in Settings). Tasks it suggests show up with an Add button and go through quick add, so dates, priorities, projects and tags are read from them; the assistant never changes your list by itself.

## Languages

The whole interface, including dates, plurals, the history log, karma, filters and repeats, goes through shared translation catalogs in [`i18n/`](i18n/). Choose a language under Settings → Appearance → Language, or let Dolisty match the system. Languages other than English use 24-hour times.

| Language | State |
| --- | --- |
| English | ✅ complete |
| Slovak (slovenčina) | ✅ complete |
| Czech (čeština) | ✅ complete |
| German (Deutsch) | ✅ complete |
| French (français) | ✅ complete |
| Spanish (español) | ✅ complete |
| Italian (italiano) | ✅ complete |
| Portuguese, Brazil (português) | ✅ complete |
| Dutch, Hindi, Hungarian, Indonesian, Japanese, Korean, Polish, Romanian, Russian, Swedish, Turkish, Ukrainian, Vietnamese, Chinese (Simplified and Traditional) | 📝 catalogs ready, translations welcome |

A missing text falls back to English. See [`i18n/README.md`](i18n/README.md) for how to add or improve a translation; `python3 Scripts/i18n.py` reports coverage.

## Sync between your computers

No server and no account. Turn on sync in Settings on two computers and type the same pairing code:

* They find each other on the same Wi-Fi or LAN (UDP broadcast on port **47322**, then TCP on **47321**).
* Changes are encrypted with a key made from the code (PBKDF2 → ChaCha20-Poly1305).
* Each task, project and filter is merged on its own: the newest edit wins, and deletions travel too.
* On networks that block broadcasts, add the other computer's address by hand.

## Cloud sync (Dropbox, WebDAV)

For devices that are not on the same network, and for the [web app](https://dolisty.app/app/), Dolisty can sync through storage you already have. Still no Dolisty server and no account. Turn it on in **Settings → Cloud sync** on each device:

1. Pick **Dropbox** or **WebDAV** (Nextcloud, ownCloud, a NAS and others).
2. Type a passphrase, the same on every device. It encrypts your data before it leaves the device (PBKDF2-SHA256, 600,000 rounds, then ChaCha20-Poly1305), so the provider only stores bytes it cannot read. Nobody can recover a forgotten passphrase.
3. **Dropbox:** click *Sign in with Dropbox* and allow Dolisty. The web app comes straight back; the desktop app asks you to paste the code Dropbox shows. Dolisty only gets its own folder (*Apps* in your Dropbox), never the rest. **WebDAV:** type the folder's address, user name and an app password, and click *Connect*. For the web app, the server must allow the page's origin (CORS).

Dolisty keeps one file, `dolisty.sync`, in that folder. Each device reads it every 30 seconds and a few seconds after you change something, merges it with its own copy exactly like network sync (the newest edit of each record wins), and writes the result back only if nobody else wrote in the meantime. A device with the wrong passphrase refuses the file and never overwrites it. Settings and attached files are not synced. The sign-in token stays in that device's settings.

Why these two: Dropbox is the only big provider whose sign-in works entirely in a browser with no server of ours (OAuth with PKCE, CORS on the API) and stays signed in. Google Drive's browser sign-in needs a server-held secret or a new sign-in every hour, OneDrive signs browser apps out every 24 hours, MEGA has no OAuth (it would need your password), and iCloud needs Apple's paid developer program. WebDAV covers everyone who hosts their own. Builds can use their own Dropbox app with `DOLISTY_DROPBOX_KEY=<app key>`.

## Build from source

You need a recent stable [Rust](https://rustup.rs) toolchain. On Linux, install the usual windowing libraries first (for example `libxkbcommon-dev libgtk-3-dev libxdo-dev` on Debian and Ubuntu).

```sh
cd Native
cargo run --release              # your own data
DOLISTY_DEMO=1 cargo run         # sample data, nothing is saved
DOLISTY_SIZE=420x760 cargo run   # start with a given window size
cargo test                       # unit and UI tests
```

Useful environment variables:

| Variable | Effect |
| --- | --- |
| `DOLISTY_HOME` | Folder for the data file and attachments |
| `DOLISTY_DEMO=1` | Start with demo data and save nothing |
| `DOLISTY_SIZE=WxH` | Initial window size in points |
| `DOLISTY_PAGE` | Open on a given page (`today`, `board`, `calendar`, `matrix`, `timeline`, `stats`, …) |
| `DOLISTY_THEME` | `light` or `dark` |
| `DOLISTY_SCREENSHOT=file.png` | Save a screenshot of the first frame and quit (used by CI) |

Installers are made with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) (AppImage, deb) and WiX (the Windows MSI, see [`packaging/windows/`](packaging/windows/)). On Windows, Dolisty falls back to Direct3D when there is no usable OpenGL driver.

## Roadmap

Being worked on now:

* **More translations:** catalogs for 15 more languages are in place and waiting for translators.
* **Web app** that runs locally in the browser, at [dolisty.vercel.app/app](https://dolisty.vercel.app/app).
* **Mobile app.**

Already landed after 0.3.0: the Ollama assistant pane, the translation system with Slovak, Czech, German, French, Spanish, Italian and Portuguese (Brazil), and plain-text list import and export.

Later:

* Publishing the first 0.3 release (`dolisty-v0.3.0`).
* macOS `.dmg` installers, once tested on a real Mac.
* Sharing lists and tasks with other people's accounts.

## Repository layout

| Path | What's there |
| --- | --- |
| [`Native/`](Native/) | **The Dolisty app** (Rust + egui): `src/core` for the data model, parser, filters, recurrence, karma, sync and importers; `src/ui` for the interface; `tests/` for UI tests |
| [`packaging/windows/`](packaging/windows/) | WiX MSI definition, wizard bitmaps and the Windows install test |
| [`i18n/`](i18n/) | Translation catalogs shared by every Dolisty app |
| [`website/`](website/) | The promo site at [dolisty.vercel.app](https://dolisty.vercel.app), plain HTML with no build step |
| [`_Assets/`](_Assets/) | Logo, mark, app icons and screenshots |
| [`.github/workflows/`](.github/workflows/) | `dolisty.yml` (tests, packages, Windows install test, release), plus the legacy `release.yml` and `web_deploy.yml` |
| `Web/`, `Tauri/`, `Scripts/` | The legacy Svelte web app and its Tauri shell |

## Brand

<img alt="Dolisty mark" src="_Assets/dolisty-mark.svg" width="56" align="right">

The mark is a red tick breaking out of a ring. Assets in [`_Assets/`](_Assets/):

* `dolisty-logo.png`, `dolisty-logo-dark.png`: the wordmark for light and dark backgrounds
* `dolisty-mark.svg`, `dolisty-mark-small.svg` (16 to 24 px): the mark on its own
* `dolisty-icon.svg`, `dolisty-icon-small.svg` (24 to 32 px), `dolisty-icon-tiny.svg` (16 to 20 px), `dolisty-icon.png`: the app icon

Colours and type: **Tick Red `#E8321F`**, Bricolage Grotesque for headings, Instrument Sans for text, JetBrains Mono for code.

## Phone apps (Android, iPhone)

Native apps for Android and iPhone, built on the same Rust core, are in
[`Mobile/`](Mobile/README.md): lists, quick add by typing or by voice
(recognised on the phone), reminders, location reminders, and Wi-Fi sync
with the desktop app. The [mobile workflow](.github/workflows/mobile.yml)
builds an APK and an unsigned iPhone .ipa; [Mobile/README.md](Mobile/README.md)
explains how to install the .ipa from Windows without a Mac.

## Legacy web and Tauri app

The original 2DoListy app, written in Svelte (`Web/`) with a Tauri shell (`Tauri/`), still builds with `release.yml` on `v*` tags, but it is no longer developed. The native app covers all of its features. See [`TAURI_MIGRATION.md`](TAURI_MIGRATION.md) and [`Scripts/README.md`](Scripts/README.md) for how it was built.

## Star history

<a href="https://star-history.com/#iairu/dolisty&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=iairu/dolisty&type=Date&theme=dark">
    <img alt="Star history chart for iairu/dolisty" src="https://api.star-history.com/svg?repos=iairu/dolisty&type=Date" width="640">
  </picture>
</a>

If Dolisty is useful to you, a ⭐ helps other people find it.

## License

[MIT](LICENSE) © 2026 Ondrej Špánik. Other apps are named only for comparison and belong to their owners.
