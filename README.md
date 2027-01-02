<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="_Assets/dolisty-logo-dark.png">
    <img alt="Dolisty: free, open-source to-do list app" src="_Assets/dolisty-logo.png" width="380">
  </picture>
</h1>

<p align="center"><strong>The to-do list where finishing feels like something.</strong></p>

<p align="center">
  A free, open-source to-do list app and task manager for people who run their day from the keyboard: native on Windows, Mac and Linux, on Android and iPhone, and in any browser.<br>
  Tasks inside tasks, a mind map for each one, board, calendar and timeline views, and a game mode that pays you in karma for every tick.<br>
  Local-first and offline: no account, no subscription, your tasks in one file you own. A private alternative to Todoist, TickTick, Microsoft To Do and Things.
</p>

<p align="center">
  <a href="https://github.com/iairu/dolisty/actions/workflows/dolisty.yml"><img alt="Desktop build" src="https://github.com/iairu/dolisty/actions/workflows/dolisty.yml/badge.svg?branch=master"></a>
  <a href="https://github.com/iairu/dolisty/actions/workflows/mobile.yml"><img alt="Mobile build" src="https://github.com/iairu/dolisty/actions/workflows/mobile.yml/badge.svg?branch=master"></a>
  <a href="https://github.com/iairu/dolisty/actions/workflows/web-app.yml"><img alt="Web app build" src="https://github.com/iairu/dolisty/actions/workflows/web-app.yml/badge.svg?branch=master"></a>
  <br>
  <a href="https://github.com/iairu/dolisty/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/iairu/dolisty?filter=dolisty-v*&label=release&color=E8321F"></a>
  <img alt="Windows, macOS, Linux, Android, iOS and web" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20iOS%20%7C%20Web-1a1a1a">
  <img alt="25 languages" src="https://img.shields.io/badge/languages-25-1a1a1a">
  <img alt="Rust and egui" src="https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-1a1a1a">
  <a href="https://github.com/iairu/dolisty/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/iairu/dolisty?style=flat&logo=github&color=E8321F"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-1a1a1a"></a>
</p>

<p align="center">
  <a href="https://dolisty.app"><strong>Website</strong></a> ·
  <a href="https://dolisty.app/app/"><strong>Open in the browser</strong></a> ·
  <a href="#download">Download</a> ·
  <a href="#videos">Videos</a> ·
  <a href="#features">Features</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="https://dolisty.app/trust">Privacy</a> ·
  <a href="https://dolisty.app/brand">Brand book</a> ·
  <a href="#support">Get help</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/today-dark.webp">
    <img alt="Dolisty's Today view with overdue and due tasks, nested subtasks, tags and projects in the sidebar" src="website/assets/shots/today-light.webp" width="860">
  </picture>
</p>

Dolisty was formerly **2DoListy**. Version 0.3 is a ground-up rewrite in Rust with a native interface ([egui](https://github.com/emilk/egui)): no browser engine inside, no account, no Dolisty cloud. It opens instantly and keeps all your tasks in one JSON file on your computer. The same Rust core runs the [Android and iPhone apps](#phone-apps-android-and-iphone) and the [web app](#web-app) at [dolisty.app/app](https://dolisty.app/app/), and the desktop and phones sync with each other over your own Wi-Fi, or through your own Dropbox or WebDAV storage (the web app too).

## Contents

* [Highlights](#highlights)
* [Videos](#videos)
* [Screenshots](#screenshots)
* [How Dolisty compares](#how-dolisty-compares)
* [Download](#download)
* [Support](#support)
* [Project status](#project-status)
* [Features](#features)
* [Quick add syntax](#quick-add-syntax)
* [Keyboard shortcuts](#keyboard-shortcuts)
* [Command line](#command-line)
* [Phone apps (Android and iPhone)](#phone-apps-android-and-iphone)
* [Web app](#web-app)
* [Assistant (Ollama)](#assistant-ollama)
* [Integrations: AI apps (MCP) and webhooks](#integrations-ai-apps-mcp-and-webhooks)
* [Languages](#languages)
* [Sync](#sync)
* [Cloud sync (Dropbox, WebDAV)](#cloud-sync-dropbox-webdav)
* [Shared projects](#shared-projects)
* [Your data and privacy](#your-data-and-privacy)
* [Build from source](#build-from-source)
* [Roadmap](#roadmap)
* [Repository layout](#repository-layout)
* [Brand](#brand)
* [Security](#security)
* [Legacy web app](#legacy-web-app)
* [Star history](#star-history)
* [License](#license)

## Highlights

* **Type it the way you'd say it.** `Weekly review every friday 16:00 p2 #Work @planning` becomes a task with a date, time, priority, project, tag and repeat. No forms.
* **Subtasks all the way down**, each with its own notes, files, comments and a mind map.
* **Six ways to look at one list:** list, board, calendar (month and week timetable), Eisenhower priority matrix, five-week timeline, and the task window.
* **Planning built in:** deadlines apart from due dates, start dates that keep a task hidden until its day, dependencies ("blocked by"), "won't do" kept apart from done in karma and statistics, archived projects, durations, multiple reminders, Someday, saved filters with a query language, "Plan my day" and a guided weekly review.
* **Game mode:** karma, levels, daily streaks and 12 achievements. Uncheck a task and the points go back. One switch turns it off.
* **20 themes**, including Retro 98, Retro XP, Classic 2012 and Ponyhoof with their own title bars and controls.
* **A local AI assistant:** a chat pane answered by your own [Ollama](https://ollama.com) model that suggests tasks you add with one click. Nothing leaves your computer.
* **Speaks 25 languages:** the whole interface, dates and plurals included, on desktop, web and phones, with Arabic and Hebrew laid out right to left.
* **On every screen you use:** Windows, Mac and Linux apps, native Android and iPhone apps, and a web app that installs to the Home Screen and works offline. All of them read the same quick-add syntax and the same data file.
* **Catch tasks anywhere:** quick add from any app with a global shortcut on the desktop, by voice on the phone, and reminders that fire when you arrive at or leave a place.
* **Yours:** one JSON file on disk, optional encrypted sync between computers and phones over your own Wi-Fi or LAN, or through your own Dropbox or WebDAV storage, no telemetry, import from Todoist, TickTick, Microsoft To Do, .ics and plain dashed lists, and a command line.

## Videos

[![Dolisty in 2:43](website/assets/video/dolisty-intro.webp)](https://dolisty.app/assets/video/dolisty-intro.mp4)

* [**Dolisty in 2:43**](https://dolisty.app/assets/video/dolisty-intro.mp4): views, quick add, the task window and mind map, game mode, themes, sync, and adding the web app to an iPhone Home Screen. Filmed in the real app with the demo data.
* [**Dropbox sync between iPhone and Windows, 1:40**](https://dolisty.app/assets/video/dolisty-dropbox-sync.mp4): Settings → Cloud sync on the Windows app, the same passphrase in the iPhone web app, sign in, and a task added on the phone showing up on the PC.

Both are also on the [website](https://dolisty.app/#watch). The Dropbox sign-in page in the sync video is an illustration; the real one may look a little different.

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
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/matrix-dark.webp">
        <img alt="Eisenhower priority matrix" src="website/assets/shots/matrix-light.webp">
      </picture>
      <p align="center"><b>Priority matrix</b> <sup>new in 0.3</sup>: do first, schedule, fit in, later</p>
    </td>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/timeline-dark.webp">
        <img alt="Five-week timeline" src="website/assets/shots/timeline-light.webp">
      </picture>
      <p align="center"><b>Timeline</b> <sup>new in 0.3</sup>: five weeks at a glance, per project</p>
    </td>
  </tr>
  <tr>
    <td>
      <picture>
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/plan-dark.webp">
        <img alt="Plan my day walking through overdue tasks" src="website/assets/shots/plan-light.webp">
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
        <source media="(prefers-color-scheme: dark)" srcset="website/assets/shots/stats-dark.webp">
        <img alt="Statistics page with completions per day and per project" src="website/assets/shots/stats-light.webp" width="50%">
      </picture>
      <p align="center"><b>Statistics</b> <sup>new in 0.3</sup>: completions per day and per project, on-time rate and focus time</p>
    </td>
  </tr>
</table>

## How Dolisty compares

<!--GAPS-->
From the [feature gaps page on dolisty.app](https://dolisty.app/feature-gaps): Dolisty against 10 to-do and notes apps across **57 features** in 7 categories. A feature counts as 1, a partial one as ½. The other apps are scored on their current paid plans, so a feature behind a paywall still counts; Dolisty is free. The [home page](https://dolisty.app/#compare) has the same rows for five of them, with a page for each ([vs Todoist](https://dolisty.app/vs/todoist) · [vs TickTick](https://dolisty.app/vs/ticktick) · [vs Microsoft To Do](https://dolisty.app/vs/microsoft-to-do) · [vs Things 3](https://dolisty.app/vs/things-3) · [vs Any.do](https://dolisty.app/vs/any-do)).

This section is generated from `website/feature-gaps.html` by `node Scripts/website_seo.mjs`; edit the data there.

| App | Score | | Has it | Partly |
| --- | ---: | --- | ---: | ---: |
| **Dolisty** | **98%** | `████████████████████` | 55 | 2 |
| TickTick | 91% | `██████████████████░░` | 50 | 4 |
| Todoist | 88% | `██████████████████░░` | 49 | 2 |
| Notion | 75% | `███████████████░░░░░` | 36 | 13 |
| Any.do | 66% | `█████████████░░░░░░░` | 30 | 15 |
| Apple Reminders | 61% | `████████████░░░░░░░░` | 29 | 11 |
| Evernote | 61% | `████████████░░░░░░░░` | 30 | 9 |
| Things 3 | 55% | `███████████░░░░░░░░░` | 25 | 13 |
| OneNote | 51% | `██████████░░░░░░░░░░` | 22 | 14 |
| MS To Do | 46% | `█████████░░░░░░░░░░░` | 19 | 14 |
| Google Tasks | 39% | `████████░░░░░░░░░░░░` | 17 | 10 |

**By category** (points out of the number of features; 🏆 marks the best score):

| Category | Features | **Dolisty** | Todoist | TickTick | MS To Do | Things 3 | Any.do | OneNote | Google Tasks | Apple Reminders | Notion | Evernote |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Capture | 5 | **5** 🏆 | 5 🏆 | 5 🏆 | 1.5 | 4 | 4.5 | 3.5 | 2 | 4 | 3.5 | 3.5 |
| Organize | 11 | **11** 🏆 | 11 🏆 | 11 🏆 | 5 | 6 | 7.5 | 8.5 | 2.5 | 7.5 | 11 🏆 | 7.5 |
| Schedule | 8 | **8** 🏆 | 7 | 7 | 3.5 | 5.5 | 6 | 2 | 2.5 | 4.5 | 4.5 | 4.5 |
| Views | 10 | **10** 🏆 | 6.5 | 8.5 | 4 | 4 | 5.5 | 0.5 | 3.5 | 5 | 5.5 | 3.5 |
| Focus and motivation | 5 | **5** 🏆 | 3 | 4.5 | 0 | 0 | 1 | 1 | 1 | 0.5 | 2 | 1 |
| Platforms and data | 11 | **10** | 10.5 🏆 | 9.5 | 7 | 5.5 | 8 | 7.5 | 6 | 6.5 | 9.5 | 8.5 |
| Interface | 7 | **7** 🏆 | 7 🏆 | 6.5 | 5 | 6.5 | 5 | 6 | 4.5 | 6.5 | 6.5 | 6 |

**Dolisty has, at most one other app does:** Eisenhower matrix · Mind map · Pomodoro or focus timer · Habit tracker · Points, levels, streaks, achievements · Works without an account, data stays local.

**Dolisty missing or partial:** Mobile apps (partly) · Sharing and assignees (partly).

<details>
<summary><b>Full feature table</b> (● has it, ◐ partly, ○ missing)</summary>

| Feature | Dolisty | Todoist | TickTick | MS To Do | Things 3 | Any.do | OneNote | Google Tasks | Apple Reminders | Notion | Evernote |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Capture** | | | | | | | | | | | |
| Quick add with natural language | ● | ● | ● | ◐ | ● | ● | ○ | ○ | ◐ | ◐ | ○ |
| Global quick-add hotkey from any app | ● | ● | ● | ○ | ● | ◐ | ◐ | ○ | ◐ | ○ | ◐ |
| Capture from email, browser or chat apps | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |
| Voice or AI capture | ● | ● | ● | ○ | ◐ | ● | ● | ● | ● | ● | ● |
| Task and project templates | ● | ● | ● | ○ | ◐ | ● | ● | ○ | ● | ● | ● |
| **Organize** | | | | | | | | | | | |
| Projects or lists | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |
| Folders or groups of projects | ● | ● | ● | ● | ● | ◐ | ● | ○ | ● | ● | ● |
| Sections or headings | ● | ● | ● | ○ | ● | ● | ● | ○ | ● | ● | ◐ |
| Subtasks | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ◐ | ◐ | ● | ○ |
| Tags | ● | ● | ● | ○ | ● | ● | ● | ○ | ● | ● | ◐ |
| Priorities | ● | ● | ● | ◐ | ○ | ◐ | ◐ | ◐ | ● | ● | ◐ |
| Saved filters or custom smart lists | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ○ | ● | ● | ● |
| Markdown notes | ● | ● | ● | ◐ | ● | ◐ | ● | ◐ | ◐ | ● | ● |
| Attachments with previews | ● | ● | ● | ● | ○ | ● | ● | ○ | ◐ | ● | ● |
| Comments | ● | ● | ● | ○ | ○ | ● | ○ | ○ | ○ | ● | ○ |
| Non-task notes in a list | ● | ● | ● | ○ | ○ | ○ | ● | ○ | ○ | ● | ● |
| **Schedule** | | | | | | | | | | | |
| Due date and time | ● | ● | ● | ● | ● | ● | ◐ | ● | ● | ● | ● |
| Recurring tasks | ● | ● | ● | ● | ● | ● | ◐ | ● | ● | ◐ | ● |
| Separate deadline and do date | ● | ● | ● | ○ | ● | ○ | ○ | ○ | ○ | ● | ◐ |
| Durations or time estimates | ● | ● | ● | ○ | ○ | ○ | ○ | ○ | ○ | ◐ | ○ |
| Reminders with snooze | ● | ● | ● | ● | ● | ● | ◐ | ◐ | ● | ◐ | ● |
| Early or multiple reminders | ● | ● | ● | ◐ | ◐ | ● | ◐ | ○ | ◐ | ◐ | ● |
| Location reminders | ● | ● | ● | ○ | ○ | ● | ○ | ○ | ● | ○ | ○ |
| Someday or later list | ● | ○ | ○ | ○ | ● | ● | ○ | ○ | ○ | ◐ | ○ |
| **Views** | | | | | | | | | | | |
| Today, upcoming and inbox views | ● | ● | ● | ● | ● | ● | ○ | ◐ | ● | ◐ | ● |
| Kanban board | ● | ● | ● | ○ | ○ | ● | ○ | ○ | ● | ● | ○ |
| Calendar, month and week | ● | ● | ● | ○ | ◐ | ● | ○ | ● | ● | ● | ◐ |
| External calendar sync | ● | ● | ● | ● | ◐ | ● | ◐ | ● | ● | ● | ● |
| Calendar feed other apps subscribe to | ● | ● | ● | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ |
| Eisenhower matrix | ● | ○ | ● | ○ | ○ | ○ | ○ | ○ | ○ | ◐ | ○ |
| Timeline or Gantt | ● | ○ | ● | ○ | ○ | ○ | ○ | ○ | ○ | ● | ○ |
| Daily planning ritual | ● | ◐ | ◐ | ● | ● | ● | ○ | ○ | ○ | ○ | ○ |
| Completed log | ● | ● | ● | ● | ● | ◐ | ○ | ● | ● | ◐ | ● |
| Mind map | ● | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ |
| **Focus and motivation** | | | | | | | | | | | |
| Pomodoro or focus timer | ● | ○ | ● | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ |
| Habit tracker | ● | ○ | ● | ○ | ○ | ○ | ○ | ○ | ○ | ◐ | ○ |
| Points, levels, streaks, achievements | ● | ● | ◐ | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ○ |
| Productivity statistics | ● | ● | ● | ○ | ○ | ○ | ○ | ○ | ○ | ◐ | ○ |
| AI assistant | ● | ● | ● | ○ | ○ | ● | ● | ● | ◐ | ● | ● |
| **Platforms and data** | | | | | | | | | | | |
| Sync across devices | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |
| Mobile apps | ◐ | ● | ● | ● | ◐ | ● | ● | ● | ● | ● | ● |
| Desktop on Windows, macOS and Linux | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ○ | ◐ | ◐ | ◐ |
| Web app | ● | ● | ● | ● | ○ | ● | ● | ● | ● | ● | ● |
| Works without an account, data stays local | ● | ◐ | ◐ | ◐ | ● | ◐ | ○ | ○ | ◐ | ○ | ○ |
| Export and backups | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ◐ | ○ | ● | ● |
| Import from other apps | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ○ | ○ | ● | ● |
| Sharing and assignees | ◐ | ● | ● | ● | ○ | ● | ● | ◐ | ● | ● | ● |
| API, automation or integrations | ● | ● | ● | ◐ | ◐ | ● | ● | ● | ◐ | ● | ● |
| Command line | ● | ● | ○ | ○ | ○ | ○ | ○ | ○ | ○ | ● | ○ |
| Widgets, tray or menu bar | ● | ● | ● | ◐ | ● | ● | ● | ● | ● | ● | ● |
| **Interface** | | | | | | | | | | | |
| Undo and redo | ● | ● | ◐ | ● | ● | ◐ | ● | ◐ | ● | ● | ● |
| Keyboard shortcuts | ● | ● | ● | ◐ | ● | ◐ | ● | ◐ | ● | ● | ● |
| Drag and drop | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |
| Multi-select and bulk edit | ● | ● | ● | ○ | ● | ◐ | ◐ | ○ | ● | ● | ◐ |
| Themes | ● | ● | ● | ◐ | ◐ | ◐ | ◐ | ◐ | ◐ | ◐ | ◐ |
| Help docs and support | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |
| Languages other than English | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● | ● |

**Notes**

* **Quick add with natural language:** Dolisty parses dates, times, p1–p4, #project, @tag, +assignee and repeats. Things parses dates only. Reminders and Notion (@today) read dates.
* **Global quick-add hotkey from any app:** Dolisty: Ctrl+Alt+Space by default, and you can change it. Under Wayland on Linux, bind dolisty --quick-add to a key instead. Reminders adds from Control Center, the Action button or Siri. OneNote and Evernote have quick-note shortcuts.
* **Capture from email, browser or chat apps:** Dolisty: a Send to Dolisty extension for Chrome, Edge, Brave, Opera and Firefox (toolbar button, right-click menu, Alt+Shift+S), and email to task in the Windows, Linux and Mac apps, which turns new mail in one folder or Gmail label into tasks. A Gmail filter on an address such as name+dolisty@gmail.com then works as a forwarding address. There is also a Save to Dolisty bookmark, a Mac Services menu item, sharing from other apps on Android and to the installed web app, and .eml files dropped on the window. Others: forwarding address, browser extension, Outlook flags, Mail to Things, WhatsApp.
* **Voice or AI capture:** Dolisty phones turn speech into tasks on the device, and the desktop assistant suggests tasks. Todoist has Ramble and Extract tasks, and TickTick has AI Voice Add. Things only works through Siri Shortcuts.
* **Task and project templates:** Things duplicates projects or uses Shortcuts.
* **Folders or groups of projects:** Dolisty project groups, Things areas, To Do list groups.
* **Subtasks:** Dolisty: unlimited levels. Todoist 4, TickTick 5, Notion sub-items nest. To Do steps, Things checklists, Any.do, Google Tasks and Reminders subtasks are one level. OneNote has indented checkboxes.
* **Tags:** Dolisty filters by several tags at once from the sidebar.
* **Priorities:** To Do has only an Important star. Google Tasks has stars, OneNote an Important tag and Evernote a flag.
* **Saved filters or custom smart lists:** Dolisty: queries such as (today \| overdue) & p1, pinned in the sidebar.
* **Markdown notes:** Dolisty: web addresses and links in notes open with a click.
* **Attachments with previews:** Dolisty previews pictures and text files.
* **Comments:** Dolisty can search comments.
* **Non-task notes in a list:** Dolisty: a title starting with ! drops the checkbox.
* **Recurring tasks:** Dolisty: every n hours, days, weeks, months, years, weekdays, end date.
* **Separate deadline and do date:** Things When and Deadline, Todoist deadlines, TickTick start and due. Evernote separates the due date from the reminder.
* **Durations or time estimates:** Dolisty durations size the blocks in the week view. Todoist has durations, and TickTick has estimated Pomos and durations.
* **Reminders with snooze:** Dolisty: themed corner window, snooze 10, 30 or 60 minutes.
* **Early or multiple reminders:** Dolisty: several per task, plus a default time for undated reminders. To Do and Things allow one reminder.
* **Location reminders:** Dolisty, on Android and iPhone.
* **Today, upcoming and inbox views:** To Do: My Day and Planned.
* **Kanban board:** Reminders shows lists as columns.
* **Calendar, month and week:** Dolisty: in the week view, drag a task's bottom edge to change its length; moves snap to 15 minutes. Google Tasks shows in Google Calendar, and Reminders in Apple Calendar.
* **External calendar sync:** Any calendar view, such as Upcoming, a project or a filter, syncs both ways with Google Calendar, iCloud, Fastmail, Nextcloud or any CalDAV calendar, on Windows, Linux, Mac, Android and iPhone. The web app reaches calendars through a relay you run yourself. Google signs in with your Google account through your own free Google Cloud client, with an app password as a fallback. Each project can have its own calendar, and an option turns every event into a task. Todoist shows Google or Outlook events read-only beside tasks; since its old integration retired in March 2025, events can no longer become tasks.
* **Calendar feed other apps subscribe to:** Dolisty keeps a live .ics file for any calendar view, and edits other calendar apps make to that file come back as task changes. With cloud sync on, it can also publish the feed to your Dropbox or WebDAV storage as a link Google Calendar subscribes to. Todoist has a feed for all tasks or one project, and TickTick a subscription link. Google Tasks and Reminders show only in their own calendars.
* **Eisenhower matrix:** TickTick can save several matrix views. Notion can build one from a database.
* **Timeline or Gantt:** Dolisty: a five-week timeline; drag a bar to move its dates.
* **Daily planning ritual:** To Do My Day suggestions, Things This Evening, Any.do Plan my Day.
* **Completed log:** Dolisty: a searchable logbook by day.
* **Mind map:** Only Dolisty.
* **Pomodoro or focus timer:** Dolisty focus periods earn karma.
* **Habit tracker:** Notion only through templates.
* **Points, levels, streaks, achievements:** Dolisty game mode, Todoist Karma, TickTick achievement score.
* **Productivity statistics:** Dolisty: completed per day, focus minutes, by project, on-time rate. Notion only through database charts.
* **AI assistant:** Dolisty answers with your own Ollama model, kept on your machine. It suggests tasks and can complete, reschedule, move, rename, sort, tag and add subtasks to them and edit their notes, on every platform, after you approve. OneNote has Copilot, Google Tasks has Gemini, Reminders has Apple Intelligence suggestions.
* **Sync across devices:** Dolisty syncs over Wi-Fi, or through your own Dropbox or WebDAV folder on every platform, Android included, end-to-end encrypted with a passphrase. It needs no Dolisty server or account. Things syncs through its own free Things Cloud.
* **Mobile apps:** Dolisty has native Android, iPhone and iPad apps on the desktop's Rust core, shipped as APK and IPA files. They are not in the app stores yet. Things is iPhone and iPad only.
* **Desktop on Windows, macOS and Linux:** Dolisty has Windows, Linux and a native Mac app (macOS 11+). Google Tasks has no desktop app, and Reminders and Things are Mac only. To Do, Any.do, OneNote, Notion and Evernote have no Linux app.
* **Web app:** Dolisty runs at dolisty.app/app: the same app compiled to WebAssembly and installable as an offline web app. It has Dropbox or WebDAV sync, place reminders and voice capture.
* **Works without an account, data stays local:** Reminders works on-device without iCloud.
* **Export and backups:** Dolisty exports JSON, full CSV, .ics and a dashed text list, with timed auto-export, and any view or selection exports to CSV in the order shown. To Do's export tool is promised before retirement.
* **Import from other apps:** Dolisty imports Todoist, TickTick, any CSV (To Do and Outlook too), .ics, and pasted or saved dashed and indented lists.
* **Sharing and assignees:** Dolisty shares a project with an invitation link, without accounts: members edit the same tasks, sections and comments, assign tasks with +Name and filter by "assigned to me". The project is encrypted on each device, and a relay on dolisty.app passes on a file it cannot read. A WebDAV folder of your own works too.
* **API, automation or integrations:** Dolisty has an Integrations page in the desktop and web app: one-click MCP setup for Claude Desktop, Cursor, VS Code, Windsurf, Gemini CLI and LM Studio, webhooks for Zapier, Make, n8n, IFTTT, Home Assistant, Slack and Discord, plus the command line and dolisty:add links. On iPhone, Shortcuts and Siri can add, list and complete tasks. Todoist and TickTick have APIs and MCP servers. Things has a URL scheme and Shortcuts.
* **Command line:** Dolisty installs a dolisty command (add, list, done, import, export) that PowerShell, Terminal and Linux shells find, and Settings has a button that adds or repairs it. Todoist has the official td command and Notion a Notion CLI in beta. The others have only third-party tools.
* **Widgets, tray or menu bar:** Dolisty has a Today widget on Android and iPhone home screens and the iPhone Lock Screen, a tray icon on Windows and Linux, and a menu bar icon on Mac. Opening Dolisty again brings the running window forward from the tray.
* **Undo and redo:** Dolisty logs every change and can undo it.
* **Keyboard shortcuts:** Dolisty shows key hints on buttons.
* **Multi-select and bulk edit:** Dolisty: Ctrl-click picks single tasks and Shift-click a range, in the list, the matrix and the board.
* **Themes:** Dolisty has 20 themes, including retro styles with their own title bars.
* **Help docs and support:** Dolisty has documentation at dolisty.app/docs in English and 22 other languages, with search, screenshots and steps for each platform. Questions go to GitHub Issues, with forms for problems, ideas and questions, and every app has Submit feedback. Every other app has a help center and a support contact.
* **Languages other than English:** Dolisty speaks 24 languages plus English on desktop and phone, including Arabic and Hebrew, which mirror the whole window right to left. Quick add reads dates and repeats in your own language, and in English.

</details>
<!--/GAPS-->

## Download

| Platform | Package | Notes |
| --- | --- | --- |
| **Windows** 10 / 11, 64-bit | `Dolisty-<version>-x64.msi` (also as a `.zip`) | Setup wizard with license page; installs for all users and adds a Start menu entry. Uninstall from Apps & features. |
| **Linux** x86-64 | `.AppImage` or `.deb` | AppImage runs on any distribution: `chmod +x` it and start it. |
| **Android** 8 or newer | `Dolisty-android.apk` | Allow installing from your browser or file manager when asked. Test builds are signed with a throwaway key, so a newer build may need the old one uninstalled first. |
| **iPhone** | `Dolisty-ios-unsigned.ipa` | Not in the App Store. Sideload it with your own Apple ID, from Windows with [Sideloadly](https://sideloadly.io/) (no Mac needed); see [Phone apps](#phone-apps-android-and-iphone). |
| **Any browser**, phones included | [dolisty.app/app](https://dolisty.app/app/) | Nothing to install. Tasks stay in that browser only (no server, no account). Add it to the Home Screen to use it offline. See [Web app](#web-app). |
| **macOS** 11 or newer | `Dolisty-<version>-macos.dmg` (also as a `.zip`) | The same native app as on Windows and Linux, for Apple silicon and Intel, with the Mac's menu bar, ⌘ shortcuts and Notification Centre reminders. Not notarized yet: the first time, right-click the app and choose Open. |

Installers are published on the [Releases page](https://github.com/iairu/dolisty/releases) for every `dolisty-v*` tag, and the [website](https://dolisty.app) links straight to the newest ones.

The newest release is **[Dolisty 0.5.3](https://github.com/iairu/dolisty/releases/latest)**. Builds from the latest `master` are also kept as artifacts of the [Dolisty](https://github.com/iairu/dolisty/actions/workflows/dolisty.yml), [mobile](https://github.com/iairu/dolisty/actions/workflows/mobile.yml) and [Apple](https://github.com/iairu/dolisty/actions/workflows/apple.yml) workflows (you need to be signed in to GitHub to download them). The `v0.1.0` release is the old Svelte/Tauri app.

## Support

[GitHub Issues](https://github.com/iairu/dolisty/issues) is where you get help with Dolisty. **[Open a new issue](https://github.com/iairu/dolisty/issues/new/choose) and we will get back to you.** Pick the kind of issue that fits:

* **[Report a problem](https://github.com/iairu/dolisty/issues/new?template=bug_report.yml)**: something doesn't work the way it should.
* **[Suggest an idea](https://github.com/iairu/dolisty/issues/new?template=feature_request.yml)**: a feature or a change you'd like (check [Feature gaps](https://dolisty.app/feature-gaps) first).
* **[Ask a question](https://github.com/iairu/dolisty/issues/new?template=question.yml)**: how something works or how to set it up.
* **[Send feedback](https://github.com/iairu/dolisty/issues/new?template=feedback.yml)**: anything else you'd like to tell us.

The apps link here too: **Help → Submit feedback…** in the Mac menu bar, and the **Help** section of Settings on Windows, Linux, the web app, Android and iPhone, which open a new issue with your version and platform filled in. The [documentation](https://dolisty.app/docs) covers setting up and using every feature. Please report security problems privately (see [Security](#security)), not in a public issue.

## Project status

Dolisty **0.5.3** is the latest release, and `master` carries the next one. Four workflows build and test it on every change; the badges at the top show their current state.

| Workflow | What it checks |
| --- | --- |
| [Dolisty](.github/workflows/dolisty.yml) (desktop) | `cargo test` (core logic and UI tests with `egui_kittest`) and `cargo clippy`; opens all 17 pages in light and dark in a real window and saves a screenshot of each; builds the AppImage and `.deb` and starts the packaged app; builds the Mac app for Apple silicon and Intel into a `.dmg`, runs the tests on a Mac and clicks tasks in the list and on the board in a real Mac window; cross-builds the Windows MSI, then installs it on a clean Windows runner, checks the icons and window, and uninstalls it; publishes everything on a `dolisty-v*` tag |
| [Dolisty mobile](.github/workflows/mobile.yml) | Tests the shared Rust core; builds the Android APK and runs its tests on an emulator |
| [Dolisty for iPhone](.github/workflows/ios.yml) | Builds the native iPhone/iPad app, runs its tests on a simulator and packs an unsigned `.ipa`. Optional: a release never waits for it, and the `.ipa` is added to the release once built |
| [Dolisty for Apple](.github/workflows/apple.yml) | Builds the Mac `.dmg` and checks the iPhone app's sources against Xcode 14.2's Swift 5.7 |
| [Dolisty web app](.github/workflows/web-app.yml) | Builds the WebAssembly app that is served at [dolisty.app/app](https://dolisty.app/app/) |

| Platform | State |
| --- | --- |
| Windows | ✅ Builds, installs and starts in CI. Tray icon and global quick-add hotkey not yet hand-tested on a real desktop (CI can't press global keys or click the tray). |
| Linux | ✅ Builds and starts in CI (AppImage, `.deb`). Tray icon checked against a stand-in tray in an X11 session; not yet hand-tested on a real desktop. |
| Web app | ✅ Live at [dolisty.app/app](https://dolisty.app/app/). |
| Android | 🧪 Built and tested on an emulator in CI; sideload the APK. Not in Google Play. |
| iPhone | 🧪 Built and tested on a simulator in CI; sideload the unsigned `.ipa`. Not in the App Store or TestFlight. |
| macOS | 🧪 The desktop app (macOS 11+, Apple silicon and Intel) built and click-tested in CI as a `.dmg`; not notarized yet. |
| Sync | ✅ Covered by unit tests on desktop and phones; real-world testing on more networks is welcome. |

Found a problem or have a question? [Open a new issue](https://github.com/iairu/dolisty/issues/new/choose) and we will get back to you (see [Support](#support)).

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
* **Trash:** deleted tasks wait in the Trash for 30 days, subtasks included, and come back with one click, even after a restart.
* **Links between tasks:** write `[[Task title]]` in a task's notes to link to another task (typing `[[` suggests titles). The linked task lists it under *Linked from*, and renaming a task updates the links to it.
* **Print or save as PDF:** print any list as it is shown, with subtasks, dates, tags and notes (Ctrl+P on the desktop, the list menu on phones).
* **Templates** for projects and tasks, and a **Logbook** of everything you have finished.
* **Shared projects and assignees:** share a project with other people through an encrypted file in a WebDAV folder you all reach, assign tasks with `+Anna`, see who wrote each comment, and filter with `assigned to me`. See [Shared projects](#shared-projects).

### Organisation and views

* **Projects → sections → tasks**, with projects grouped into project groups. Drag tasks, sections and whole projects between them.
* **Smart views:** Inbox, Today (with overdue), Upcoming and Someday.
* **Tags** with sidebar multi-tag filtering, and **saved filters** with a query language: `(today | overdue) & p1`, `@work & !#Errands`. Conditions cover dates, deadlines, priorities, projects, sections, tags, assignees (`assigned to me`, `+Anna`, `unassigned`), repeats, notes, files, `blocked`, `not started`, `won't do` and more.
* **List, Board and Calendar** for every project and view, switched with two keys. The calendar has a month view and an hourly **week timetable** with an all-day row; drop a task on an hour to move it, or double-click a slot to add one there. Tasks with a duration fill their length, and events from subscribed `.ics` files show alongside.
* **Eisenhower matrix** and a **five-week timeline**.
* **Group** by date, project, section, priority or none, and **sort** manually or automatically.

### Scheduling and reminders

* **Repeats** every few hours, days, weeks or months, on chosen weekdays, at a set time, until an end date. Tick one and the next is ready.
* **Deadlines** separate from the due date, and **durations** that size the task in the week view.
* **Time tracking:** a start/stop timer on each task, time logged by hand (`15m`, `1h 30m`) and focus sessions add up to the time spent, shown next to the duration as the estimate ("1h 10m of 2h").
* **Reminders** as notifications of the system, or in Dolisty's own window in the corner of the screen, also while Dolisty is minimized: complete the task, open it, or snooze for 10, 30 or 60 minutes. Several reminders per task, a default reminder time, optional sound, and a choice of closing after 8 seconds or staying until closed.
* **Location reminders:** "remind me when I arrive at / leave a place", fired by the phone apps and by the web app while it is open. The desktop keeps and shows them.
* **Plan my day** walks through overdue and unscheduled tasks and lets you send each one to today, tomorrow, next week or Someday in one click.
* **Weekly review**, a guided walk through everything once a week (Getting Things Done style): empty the Inbox, look back at what you finished, catch up on overdue tasks, look at the next two weeks, check that every project has a next step, go through Someday, and mark the week reviewed. Pick its day; the sidebar marks it when it is due. `G W` opens it on the desktop.

### Focus and game mode

* **Focus timer** (25 minutes of work, 5 of rest) tied to a task. Finished periods earn karma and count in the statistics. On Android the running timer stays on the lock screen and in the notifications, with buttons to pause, skip or stop it (a Live Update from Android 16).
* **Habits** with streaks: tick a day off by clicking it.
* **Karma** for every completed task, **levels**, a **daily goal** with streaks, **12 achievements**, and a sparkle on each tick. Unchecking a task takes the points back.
* **Statistics:** completed per day, per project, on-time rate, open and late tasks, and focus time over 14, 30 or 90 days.

### Desktop

* **Quick add from anywhere:** a global shortcut (Ctrl+Alt+Space by default) brings up quick add over whatever you are doing.
* **Send to Dolisty browser extension** ([Extension/](Extension/README.md)): a toolbar button, right-click menu items for pages, links and selected text, and Alt+Shift+S, for Chrome, Edge, Brave and Firefox. Pages go to the desktop app (or the web app) the way the bookmark sends them. Each release has it as `Dolisty-<version>-browser-extension.zip`.
* **Email to task:** the desktop app can look in one folder of your mailbox (a Gmail label, an iCloud or Fastmail folder, any IMAP server) every few minutes and make each new email a task in the Inbox, with the subject read like quick add. Make a filter that moves mail sent to you+dolisty@… into that folder, and forwarding an email there makes it a task. It signs in with an app password, straight from your computer. Settings → Save from other apps.
* **Save from other apps:** Settings → Save from other apps copies a *Save to Dolisty* bookmark: click it in any browser and the page, its link and any selected text land in the Inbox of the Windows, Linux, Mac or web app (through `dolisty:add?title=…&url=…&text=…` links, which scripts can open too, and which start Dolisty when it is closed). Emails saved as `.eml` files can be dropped on the window. On a Mac, an `.eml` can also be opened with Dolisty from Finder or dropped on its Dock icon, and *Save to Dolisty* in any app's Services menu (or right-click menu) saves the selected text. On Android, share a page, an email or a message to Dolisty; the installed web app takes shares too.
* **Home screen widget** on Android and iPhone: today's tasks; tap the circle to complete one, + to add one. On iPhone also on the Lock Screen.
* **Shortcuts and Siri** on iPhone: add a task, get today's tasks, complete a task or open Today from the Shortcuts app or by voice.
* **Tray** on Windows and Linux: close Dolisty into the tray and keep getting reminders. On Linux the icon shows on KDE, Xfce, Cinnamon, MATE, LXQt and GNOME with the AppIndicator extension (Ubuntu has it on); under Wayland, closing minimises the window instead of hiding it, and `dolisty --quick-add` bound to a key in the system's keyboard settings stands in for the global shortcut.
* **Own title bar** with minimize, maximize and close, rounded corners on Windows 11, and the app icon in every size.
* **Fits any window:** below 1100 points wide Dolisty switches to compact mode and folds the view options into one menu, and below 760 points the sidebar becomes a drawer.
* **Sharp at every size:** zoom the whole interface from 50% to 300% (Ctrl++, Ctrl+-, Ctrl+0 or Ctrl and the mouse wheel), pick any installed font, and choose how smooth letters look.
* **Opens where you left it:** the window comes back at its place and size, on the same monitor.
* **Every script:** Dolisty draws characters its own fonts lack, emoji included, with the fonts of your computer.
* **Animations and keyboard hints** on buttons can be adjusted in Settings. Animations follow the system's reduce-motion setting unless you choose otherwise.
* **Screen readers:** dialogs, messages, reminders, fields and task rows have names a screen reader can say, and the keyboard goes into a dialog and back to where it was.

### Themes

Twenty themes, with a favourite light and dark one that follows your system:

Dolisty Light · Dolisty Dark · Nord · Dracula · Solarized · Sepia · Ocean · Forest · Sakura · Midnight · Matrix · Arctic · Cyberpunk · Pastel · Sunset · Deep Space · **Retro 98** · **Retro XP** · **Classic 2012** · **Ponyhoof**

The last four bring their own title bars and controls.

### Import, export and calendars

* **Import** from Todoist and TickTick CSV, any CSV with a title column (Microsoft To Do and Outlook exports), `.ics` to-dos and events, `.txt` and `.md` lists, and Dolisty or 2DoListy JSON backups.
* **Paste a list:** paste several lines into the add field, and a dashed (`-`, `*`, `1.`, `[ ]`) or tab-indented list becomes tasks with subtasks. A line ending in `:` becomes a project or section, and each line can use quick-add syntax. <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes the whole paste back.
* **Export** JSON, a CSV that imports back into Dolisty, or an outline (open tasks as a dashed, tab-indented list in the same format), at any time, with optional automatic export.
* **Calendar feed:** write tasks with dates to an `.ics` file any calendar app can subscribe to.
* **Follow calendars:** paste a Google, Outlook or iCloud calendar's secret iCal (`https://` or `webcal://`) address in Settings and its events show in the calendar views, read again every 10 minutes.
* **Two-way calendar sync (CalDAV):** in Settings → Calendar sync, sign in to iCloud, Fastmail, Nextcloud or any CalDAV server with an app password and pick a calendar (or let Dolisty make one). Tasks show there as events, or as to-dos with their tick for Nextcloud Tasks, Thunderbird or Tasks.org; moving, renaming, ticking off or deleting them in the calendar changes them in Dolisty, and to-dos made there become tasks. Only Dolisty's own fields are rewritten, so alarms, places and notes added in the calendar app stay. A project and "only dated tasks" choose what goes. Other events in that calendar show in the week view. Desktop app (Windows, Mac, Linux), Android and iPhone (they sync while the app is open, and use a Google sign-in made on the desktop that cloud sync brings over); in the web app a work in progress, through [a relay you run yourself](Native/web/calendar-relay/README.md). No Dolisty server.

## Quick add syntax

Press <kbd>Q</kbd> anywhere and write one line. Dolisty reads the details out of it:

| You type | Means |
| --- | --- |
| `today`, `tmrw`, `monday`, `next week`, `in 3 days`, `dec 24`, `12.12.` | due date |
| `9am`, `2:30pm`, `17:45` | time |
| `p1` … `p4` | priority |
| `#Work` | project |
| `#"Home Renovation"` | project with spaces (an existing project also works without quotes) |
| `@errands` | tag |
| `+Anna` | who the task is for (in a shared project) |
| `every 3 days`, `every friday`, `every weekday at 10:30am` | repeat |
| `every 2nd tuesday`, `every last friday`, `every last workday`, `monthly on the 15th` | repeat on a day of the month |
| `{friday}` | deadline, apart from the due date |
| `start:monday`, `start:2027-01-04`, `start:next-week` | start date: the task stays out of the lists (Upcoming shows it) until then |
| `for 45 min`, `for 1h30m` | duration |
| `!` at the start | a note without a checkbox |

Example: `Draft the landing page copy friday 10am for 2h p2 #Website @writing {dec 15}`

Dates and repeats also work in the language Dolisty is set to, in all 25 languages: `zajtra`, `übermorgen`, `vendredi prochain`, `o 3 dni`, `24. decembra`, `každý pondelok`, `alle 2 Wochen`, `明日`, `每周一`. English keeps working alongside.

A repeating task comes back a set time after you tick it off. In the task, **Count from the due date, not from completion** keeps it on a fixed schedule instead (rent on the 1st stays on the 1st, however late you pay), and **Skip this one** moves it to its next date without ticking it off.

## Keyboard shortcuts

Press <kbd>?</kbd> in the app for the full list. Hints are also shown on the buttons (switchable in Settings).

<kbd>Ctrl</kbd>+<kbd>K</kbd> opens the command palette, which finds every command, project, filter, tag, setting and task. After the first key of a two-key shortcut, a small box shows the keys that can follow. Every shortcut can be changed in Settings → Keyboard shortcuts, with a warning when the keys are already in use.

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
| <kbd>A</kbd> | Show or hide the assistant | <kbd>Ctrl</kbd>+<kbd>K</kbd> | Command palette |

On a Mac the same single keys work, <kbd>⌘</kbd> takes the place of <kbd>Ctrl</kbd> (<kbd>⌘</kbd><kbd>Z</kbd> undo, <kbd>⇧</kbd><kbd>⌘</kbd><kbd>Z</kbd> redo), <kbd>⌫</kbd> deletes the selected tasks, and the menu bar adds <kbd>⌘</kbd><kbd>N</kbd> new task, <kbd>⌘</kbd><kbd>,</kbd> Settings, <kbd>⌘</kbd><kbd>F</kbd> search, <kbd>⌘</kbd><kbd>1</kbd>–<kbd>3</kbd> Inbox, Today and Upcoming, and <kbd>⌥</kbd><kbd>⌘</kbd><kbd>1</kbd>–<kbd>5</kbd> list, board, calendar, matrix and timeline.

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

## Phone apps (Android and iPhone)

Native apps, Kotlin with Jetpack Compose on Android and SwiftUI on iPhone, on top of the desktop app's own Rust code (through [UniFFI](https://mozilla.github.io/uniffi-rs/)). Quick add, repeat rules, reminders, translations and sync are the same code as on the desktop. Source and build steps: [`Mobile/`](Mobile/README.md) for Android, [`Apple/`](Apple/README.md) for iPhone and iPad (iOS 15 or newer). The Mac app is the desktop app itself (see [Download](#download)).

* **Lists:** Inbox, Today, Upcoming, Someday, Logbook, projects, saved filters and tags, with subtasks, search, and swipe to complete or delete.
* **Quick add** with a live preview of what it reads, and a task screen for date and time, repeat, priority, project, tags, reminders, place and subtasks.
* **Voice capture**, recognised on the phone itself: "priority one" becomes `p1`, "9 a.m." becomes `9am`.
* **Reminders that come with the app closed:** the next two weeks are handed to the system, with a Done button.
* **Location reminders** when you arrive at or leave a place. Android asks for location only when the first one is set and needs no Google Play services; iPhone needs only "While using the app".
* **Sync with the desktop** over Wi-Fi with the same pairing code and encryption. Android finds computers by itself; on iPhone, type the computer's address shown in the desktop's Settings → Sync.
* Settings, JSON backup export and import, karma, and every language of the desktop app.

**Installing.** Android: install `Dolisty-android.apk` on Android 8 or newer. iPhone without a Mac: install [Sideloadly](https://sideloadly.io/) on Windows, connect the phone, drag in `Dolisty-ios-unsigned.ipa` and sign in with your Apple ID, then turn on Developer Mode and trust your Apple ID on the phone. With a free Apple ID the app has to be refreshed every 7 days (Sideloadly can do it over Wi-Fi). Details in [`Mobile/README.md`](Mobile/README.md#installing).

## Web app

[**dolisty.app/app**](https://dolisty.app/app/) is the desktop app compiled to WebAssembly: same views, quick add, themes, game mode and languages, in any modern browser.

* **Local only.** Tasks are kept in the browser's storage, in the same JSON format as the desktop's `data.json`. No server, no account. Use Export and Import in Settings → Data to move them.
* **Install it.** Add it to the Home Screen or install it as an app; it then works offline.
* **Reminders** show in the app with a sound, and as system notifications while the tab is in the background once allowed (on iPhone, add it to the Home Screen first). **Location reminders** fire while the app is open, and the microphone button on quick add uses the browser's speech recognition where available.
* **Assistant.** The Ollama pane works too: start Ollama with `OLLAMA_ORIGINS=https://dolisty.app` (Chrome and Edge).
* **Cloud sync** through your Dropbox or WebDAV storage keeps it in step with your other devices; see [Cloud sync](#cloud-sync-dropbox-webdav).
* **Calendar sync** (work in progress): most calendar servers block web pages, so it goes through [a free relay you run yourself](Native/web/calendar-relay/README.md). Without one, a calendar that cannot be reached shows a notice once and the rest of the app works as usual.
* **Not in the browser:** network sync, the global shortcut, the tray, the command line and writing files to a folder.

`?demo` opens the sample data without saving anything. Build it yourself with `Scripts/build_web_app.sh`; see [`Native/web/`](Native/web/README.md).

## Assistant (Ollama)

Press `A`, or click Assistant in the header, to open a chat pane on the right. It is answered by a model on your own [Ollama](https://ollama.com) server, so nothing leaves your computer or network. Dolisty finds Ollama by itself:

* Ollama for Windows, macOS or Linux on the same computer (`127.0.0.1:11434`), or wherever `OLLAMA_HOST` points;
* Ollama inside WSL 2, reached from Windows through WSL's localhost forwarding or, failing that, at the WSL machine's own address (start it with `OLLAMA_HOST=0.0.0.0 ollama serve` for that);
* Ollama for Windows, when Dolisty itself runs inside WSL;
* any other address typed in Settings → Assistant.

Pick any installed model in the pane (`ollama pull llama3.2` installs one). The model is told today's date and your open tasks (switch this off in Settings). Tasks it suggests show up with an Add button and go through quick add, so dates, priorities, projects and tags are read from them. It can also propose changes to your existing tasks, each with an Apply button and an Apply all; every change is one Undo step. Nothing changes until you press Apply, unless you allow it in Settings → Assistant. The model writes one change per line, and the pane shows each in words:

| Line the model writes | What Apply does |
| --- | --- |
| `/due t4 tomorrow 9am` | Reschedules (any date words, with a time if wanted; `none` takes the date off) |
| `/rename t6 Call the plumber` | Changes the title |
| `/notes t6 Bring the receipt` | Replaces the notes (`none` clears them) |
| `/tag t3 @errand` · `/untag t3 @home` | Adds or takes off tags |
| `/priority t2 p1` · `/move t5 #"Home Renovation"` | Changes the priority or the project |
| `/subtask t8 Book flights fri p2` | Adds a subtask, read with quick add (button: Add) |
| `/done t3` · `/delete t9` · `/sort priority` | Completes, deletes, or sorts the list (sorting on the desktop and web only) |

Try "Reschedule what is overdue", "Break the open task into subtasks" or "Tag everything I can do from home with @home". The phones and the Apple apps have the same assistant and the same changes.

## Integrations: AI apps (MCP) and webhooks

**Integrations** in the sidebar (above Settings) gathers everything Dolisty connects to, each as a card that says whether it is on: AI apps (MCP), webhooks, calendars, cloud sync, sync over Wi-Fi, the Ollama assistant, the browser bookmark and email, the command line and `dolisty:` links, and import and export. AI apps and webhooks are set up there; the others open their setup in place or in Settings.

### AI apps (MCP)

Dolisty has a built-in [MCP](https://modelcontextprotocol.io) server, so Claude Desktop, Claude Code, Cursor, VS Code (GitHub Copilot), Windsurf, Gemini CLI, LM Studio, Codex and any other MCP client can read and manage your tasks. It is off until you turn on **Integrations → AI apps (MCP) → Let AI apps use Dolisty**, on Windows, Mac and Linux. For each app it finds on the computer, **Add to this app** writes Dolisty into that app's MCP settings file (keeping everything else in it; a file with comments is left for you), **Remove** takes it out again, and **Copy settings** gives the block to paste by hand. Claude Code and Codex get a line to run once:

```sh
claude mcp add --scope user dolisty -- /path/to/dolisty mcp
codex mcp add dolisty -- /path/to/dolisty mcp
```

The app starts `dolisty mcp` itself and talks to it over standard input and output; no network port is opened. It works on the same data file as the window, which picks up the changes by itself. The tools are `list_tasks` (a view or any filter query), `get_task`, `list_projects`, `add_task` (quick-add syntax, subtasks), `add_task_list`, `update_task`, `complete_task`, `delete_task` and `add_project`. With **Read only** on, the app gets only the first three. Turning the setting off stops every app's access at once: the server refuses to start, and one already running refuses every call. What the app reads is sent to its AI service, so leave it off if your tasks must stay on this computer.

### Webhooks

Each webhook is a web address that Dolisty posts to when a task is added, completed, reopened, changed or deleted, on the desktop and in the web app. Pick the events, optionally one project, and **Send a test**. Only changes made on that device are sent (a change that arrives by sync was sent by the device it was made on), straight from the device, at most 50 after one save.

* **Zapier, Make, n8n, Pipedream, Home Assistant** or your own server get JSON: `{"event": "task.completed", "occurredAt", "device", "summary", "task": {"id", "title", "notes", "completed", "priority", "dueDate", "dueTime", "deadline", "project", "tags", "assignee", "parentTitle", …}}`, with the event also in the `X-Dolisty-Event` header.
* **IFTTT** (`maker.ifttt.com/trigger/…`) gets `value1` (title), `value2` (event) and `value3` (due date or project).
* **Slack** and **Discord** incoming webhooks get a short message, such as "Completed: Send the invoice (Work)".
* **Sign requests** adds `X-Dolisty-Signature: sha256=<HMAC-SHA256 of the body>` with a secret shown in the app, as GitHub signs its webhooks.

Webhooks are kept with the device's other settings: they are not synced or exported. In the web app the browser may block services that refuse requests from web pages (Slack does); the desktop app can post anywhere.

## Languages

Dolisty speaks **24 languages** besides English, on the desktop, in the web app and on the phones. The whole interface, including dates, plurals, the history log, karma, filters and repeats, goes through shared translation catalogs in [`i18n/`](i18n/). Choose a language under Settings → Appearance → Language, or let Dolisty follow the system. Languages other than English use 24-hour times.

| | | | |
| --- | --- | --- | --- |
| English | Slovak (slovenčina) | Czech (čeština) | German (Deutsch) |
| French (français) | Spanish (español) | Italian (italiano) | Portuguese, Brazil (português) |
| Dutch (Nederlands) | Polish (polski) | Russian (русский) | Ukrainian (українська) |
| Hungarian (magyar) | Romanian (română) | Swedish (svenska) | Turkish (Türkçe) |
| Japanese (日本語) | Korean (한국어) | Chinese, Simplified (简体中文) | Chinese, Traditional (繁體中文) |
| Hindi (हिन्दी) | Indonesian (Bahasa Indonesia) | Vietnamese (Tiếng Việt) | Arabic (العربية) |
| Hebrew (עברית) | | | |

Arabic and Hebrew mirror the whole window: the sidebar sits on the right and text reads right to left, on the desktop, in the web app and on the phones. A text that has no translation yet (usually one added in the last few days) shows in English. See [`i18n/README.md`](i18n/README.md) to add or improve a translation; `python3 Scripts/i18n.py` reports coverage.

## Sync

No server and no account. Turn on sync in Settings on two or more computers or phones and type the same pairing code:

* They find each other on the same Wi-Fi or LAN (UDP broadcast on port **47322**, then TCP on **47321**). On networks that block broadcasts, and on iPhone, add the other device's address by hand.
* Changes are encrypted with a key made from the code (PBKDF2 → ChaCha20-Poly1305).
* Each task, project and filter is merged on its own: the newest edit wins, and deletions travel too.
* Sync runs while the app is open. The web app cannot use network sync; use [cloud sync](#cloud-sync-dropbox-webdav) there.

## Cloud sync (Dropbox, WebDAV)

For devices that are not on the same network, and for the [web app](#web-app), Dolisty can sync through storage you already have. Still no Dolisty server and no account. Turn it on in **Settings → Cloud sync** on each device (the desktop app, the web app, and the iPhone, iPad and Mac apps; the Android app does not have it yet, but the web app installs on phones):

1. Pick **Dropbox** or **WebDAV** (Nextcloud, ownCloud, a NAS and others).
2. Type a passphrase, the same on every device. It encrypts your data before it leaves the device (PBKDF2-SHA256, 600,000 rounds, then ChaCha20-Poly1305), so the provider only stores bytes it cannot read. Nobody can recover a forgotten passphrase.
3. **Dropbox:** click *Sign in with Dropbox* and allow Dolisty. The web app comes straight back; the desktop app asks you to paste the code Dropbox shows. Dolisty only gets its own folder (*Apps* in your Dropbox), never the rest. **WebDAV:** type the folder's address, user name and an app password, and click *Connect*. For the web app, the server must allow the page's origin (CORS).

**Your own Dropbox app (optional).** Dropbox lets an app link only a limited number of people until it approves the app for production. If signing in to Dropbox fails for that reason, open *Use your own Dropbox app* under the sign-in button and make one for yourself in the [Dropbox App Console](https://www.dropbox.com/developers/apps):

1. *Create app* → *Scoped access* → *App folder*. Any name without the word "Dropbox" (Dropbox's naming rules), for example "Dolisty sync Anna".
2. *Permissions* tab: tick `files.content.read` and `files.content.write`, then *Submit*.
3. *Settings* tab: leave *Allow public clients (PKCE)* on. The desktop, Android, iPhone and Mac apps need no redirect URI (Dropbox shows a code to paste). The web app needs its own address under *OAuth 2 Redirect URIs* (for the hosted one, `https://dolisty.app/app/`); Settings shows the exact address.
4. Copy the *App key* (never the App secret) into Dolisty, on every device. Each Dropbox app has its own folder (*Apps/&lt;your app's name&gt;*), so devices on different apps do not see each other's file.

The app stays in development status, which is fine: it is linked only to your own account. The key is kept with the sign-in and stays when you sign out.

Dolisty keeps one file, `dolisty.sync`, in that folder. Each device reads it every 30 seconds and a few seconds after you change something, merges it with its own copy exactly like network sync (the newest edit of each record wins), and writes the result back only if nobody else wrote in the meantime. A device with the wrong passphrase refuses the file and never overwrites it. How each device reaches the cloud stays on that device, the sign-in token included.

**Attached files** sync too, through cloud sync and network sync. In the cloud they are in the folder `dolisty.files` next to `dolisty.sync`, cut into pieces and encrypted with the same passphrase; the storage sees neither their names nor what is in them. The task shows a progress bar while a file is sent or fetched. Files come to the desktop by themselves; the phones fetch files over 25 MB, and the web app every file, when you open them. A file taken off its last task is deleted from the cloud, while copies already on your other computers stay in their `attachments` folder. Files in shared projects are not sent to the other members.

Why these two: Dropbox is the only big provider whose sign-in works entirely in a browser with no server of ours (OAuth with PKCE, CORS on the API) and stays signed in. Google Drive's browser sign-in needs a server-held secret or a new sign-in every hour, OneDrive signs browser apps out every 24 hours, MEGA has no OAuth (it would need your password), and iCloud needs Apple's paid developer program. WebDAV covers everyone who hosts their own. Builds can use their own Dropbox app with `DOLISTY_DROPBOX_KEY=<app key>`.

## Shared projects

A project can be shared with other people, each using their own Dolisty on any platform. There is no account: **Share project…** creates an invitation link, and whoever opens it joins. The project is encrypted on each device with a secret only the link holds, and a small relay on dolisty.app passes on a file it cannot read. To keep the file on your own server instead, use a WebDAV folder every member can reach, such as a shared Nextcloud folder or a NAS:

1. Set **Your name** under **Settings → Shared projects**, so the others see who wrote a comment and who a task is for.
2. Open a project's menu and choose **Share project…**. Type the file's address (for example `https://cloud.example.com/remote.php/dav/files/me/Shared/Party.dolisty`; a folder address uses `dolisty.share` in it), the user name and app password, and a passphrase.
3. Send the address and the passphrase to the others. They choose **Join a shared project…** in Settings, sign in to the same server, and the project appears.

Only that project's tasks, sections and comments go into the file, encrypted like cloud sync. Each change is merged task by task (the newest edit wins), deletions stay inside the project, and a task moved out of it leaves the others' copies. Type `+Anna` in quick add or pick a person in the task window to assign a task; `assigned to me` and `unassigned` work in filters, and the command line and MCP server show and set the assignee. Sharing runs while the app is open, and on the phones while it is on screen. Dropbox app folders cannot be shared, so sharing needs WebDAV.


## Your data and privacy

Everything lives in one JSON file you can back up, version, or read with any tool:

| OS | Location |
| --- | --- |
| Windows | `%APPDATA%\Dolisty\data.json` |
| Linux | `~/.local/share/Dolisty/data.json` |
| macOS | `~/Library/Application Support/Dolisty/data.json` |

Set `DOLISTY_HOME` to keep it somewhere else.

**App lock.** Settings → App lock locks Dolisty with a passcode, on every platform. The data file is then encrypted with it (PBKDF2-SHA256, 600,000 rounds, then ChaCha20-Poly1305), and Dolisty asks for it when it starts and after you have been away for the minutes you pick (Ctrl+Shift+L locks at once on the desktop). On Android and iPhone a fingerprint, Face ID or Touch ID can open it, the passcode is kept in the phone's keychain so reminders still come, and the widget shows no tasks while the lock is on. The command line and the MCP server read a locked file when `DOLISTY_PASSCODE` holds the passcode. A forgotten passcode cannot be recovered. Exports, .ics copies and attached files are not encrypted. Attached files are copied into the same folder. The phone apps keep the same file inside the app, and the web app keeps it in the browser's storage.

**Sign-ins.** Passwords, tokens and sync codes are encrypted in the data file with a key that Windows Credential Manager, the macOS Keychain or the Linux keyring (Secret Service) keeps, so a copied file does not give them away. Without such a store, and with `DOLISTY_HOME` set, they stay as plain text; Settings → Data says which.

**Backups.** Settings → Auto export writes one zip file for each day with changes (`dolisty-backup_<computer>_<date>.zip`) with tasks, projects, settings and attached files, without sign-ins. It reads each new one back before deleting older ones and keeps as many days as you pick (5). With a password the files are encrypted in the [age](https://age-encryption.org) format: `age -d -o backup.zip backup.zip.age` opens one without Dolisty. Restore a backup… brings one back, on a new computer too.

Nothing is ever sent to us: no account, no telemetry. Once a day the desktop app asks GitHub whether a newer version is out and, if so, shows a note with a link; Settings → About turns that off. Settings → Data → Delete all data erases the tasks and attached files on that computer and turns network and cloud sync off. The [Privacy and trust](https://dolisty.app/trust) page has the full data inventory, the GDPR and CCPA notice, and an honest account of where Dolisty stands on SOC 2.

**Coming from 2DoListy?** Export a JSON backup there (Settings → Data → Export JSON) and import it in Dolisty (Settings → Data → Import JSON backup).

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

The web app and the phone apps:

```sh
Scripts/build_web_app.sh                     # WebAssembly build into website/app (needs trunk)
cd Mobile/android && ./gradlew assembleDebug # Android APK (Android SDK, NDK and cargo-ndk)
open Apple/Dolisty.xcodeproj                 # iPhone and iPad (Xcode 14.2+ and Rust; the core builds itself)
Native/packaging/macos/build-app.sh          # the Mac app: universal Dolisty.app and .dmg (on a Mac)
cd Mobile/core && cargo test                 # the phones' Rust core on its own
```

See [`Native/web/README.md`](Native/web/README.md), [`Mobile/README.md`](Mobile/README.md#building) and [`Apple/README.md`](Apple/README.md) for the toolchains.

Installers are made with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager) (AppImage, deb) and WiX (the Windows MSI, see [`packaging/windows/`](packaging/windows/)). On Windows, Dolisty falls back to Direct3D when there is no usable OpenGL driver.

### Branches and CI

Work happens on feature branches, which are squash-merged into `develop`; `develop` is merged into `master` once it has 10 or more commits since the last merge and its CI is green, and stays around afterwards.

- **Feature branches, feature pull requests into `develop` and pushes to `develop`** run no CI. They are checked locally before they are squash-merged: `cargo test` and `cargo clippy` in `Native/` and `Mobile/core/`, and any build the change touches.
- **`develop` → `master` pull requests** (the release PR) and **pushes to `master`** run all of CI (`.github/workflows/builds.yml`): unit and UI tests, Clippy, the phone core's tests, the WebAssembly compile, the Swift 5.7 and generated-files check, and the app builds kept as workflow artifacts: the Linux AppImage and deb, the Windows MSI (installed and uninstalled on Windows), the Android APK (run on an emulator), the unsigned iPhone IPA (tested on a simulator), the Mac app and its checks, and the screenshots. To run the basic checks on GitHub for a feature branch anyway, start a workflow by hand (Actions → Run workflow).
- **After a release**, sign it on your own computer with `Scripts/sign_release.ps1`; winget and Windows code signing are prepared and switched on with secrets. See [docs/RELEASING.md](docs/RELEASING.md).
- **All failures in one list:** `python3 Scripts/test.py` runs the tests, goes on after a failure or a crash, and lists what failed; `--failed` runs only those again.
- **Releases** come only from a merged `develop` → `master` pull request, published on the [releases page](https://github.com/iairu/dolisty/releases) once all of that CI has passed (`.github/workflows/builds.yml`), as `dolisty-v<version>` (the version in `Native/Cargo.toml`). Other pushes to `master`, such as hotfixes, are built and tested but publish nothing; website-only changes run no CI. Each release needs a new version: bump it on `develop` with `Scripts/version.sh bump` (or `bump minor`, or `set 0.6.0`), which updates the desktop, phone, Android and Apple versions together. The release PR's "Release version" check fails if that version is already released, and the release job refuses to publish a version twice rather than adding a suffix.

## Roadmap

Landed after 0.3.0: cloud sync through Dropbox or WebDAV, the Ollama assistant, 22 languages, plain-text list import and export, the Android and iPhone apps with voice capture and location reminders, the web app at [dolisty.app/app](https://dolisty.app/app/), the [privacy and trust page](https://dolisty.app/trust), the [brand book](https://dolisty.app/brand), comparison pages against each app, and the move to [dolisty.app](https://dolisty.app).

Next:

* Publishing the first release (`dolisty-v0.3.0`) with desktop installers, the APK and the `.ipa`.
* Signed phone builds: Google Play, and TestFlight or the App Store.
* A notarized macOS `.dmg`, once there is a Developer ID.

## Repository layout

| Path | What's there |
| --- | --- |
| [`Native/`](Native/) | **The Dolisty app** (Rust + egui): `src/core` for the data model, parser, filters, recurrence, karma, sync and importers; `src/ui` for the interface; `tests/` for UI tests; `web/` for the WebAssembly build |
| [`Mobile/`](Mobile/) | The Android app (Kotlin, Compose), and `core/`, the phone API over `Native/` that the Apple apps use too |
| [`Apple/`](Apple/) | The native iPhone and iPad app (SwiftUI). Its Mac target is no longer shipped: the Mac app is `Native/` (`Native/packaging/macos/`) |
| [`i18n/`](i18n/) | Translation catalogs shared by every Dolisty app |
| [`packaging/test/`](packaging/test/) | Installs, updates, uses, kills and removes the real Linux and Mac packages |
| [`packaging/winget/`](packaging/winget/) | The winget manifest |
| [`packaging/windows/`](packaging/windows/) | WiX MSI definition, wizard bitmaps and the Windows install test |
| [`website/`](website/) | [dolisty.app](https://dolisty.app): the promo page, the [trust page](https://dolisty.app/trust), the [brand book](https://dolisty.app/brand), the comparison pages in `vs/` and the built web app in `app/`, plain files with no build step |
| [`_Assets/`](_Assets/) | Logo, mark and app icons |
| [`.github/workflows/`](.github/workflows/) | `dolisty.yml` (desktop tests, packages for Windows, Mac and Linux, Windows install test, Mac click check, release), `mobile.yml` (Android), `apple.yml` (Mac, Swift checks), `ios.yml` (iPhone and iPad, optional), `web-app.yml` (WebAssembly), plus the legacy `web_deploy.yml` |
| [`SECURITY.md`](SECURITY.md) | How to report a vulnerability |
| `Web/` | The legacy Svelte web app |
| [`Scripts/`](Scripts/) | Version, release, website, web app and translation helpers |

## Brand

<img alt="Dolisty mark" src="_Assets/dolisty-mark.svg" width="56" align="right">

The mark is a red tick breaking out of a ring. Assets in [`_Assets/`](_Assets/):

* `dolisty-logo.png`, `dolisty-logo-dark.png`: the wordmark for light and dark backgrounds
* `dolisty-mark.svg`, `dolisty-mark-small.svg` (16 to 24 px): the mark on its own
* `dolisty-icon.svg`, `dolisty-icon-small.svg` (24 to 32 px), `dolisty-icon-tiny.svg` (16 to 20 px), `dolisty-icon.png`: the app icon

Colours and type: **Tick Red `#E8321F`**, Bricolage Grotesque for headings, Instrument Sans for text, JetBrains Mono for code. The full brand book, with the logo and its construction, the palette, type, interface rules and voice, is at [dolisty.app/brand](https://dolisty.app/brand).

## Security

Please report vulnerabilities privately through [GitHub's private vulnerability reporting](https://github.com/iairu/dolisty/security/advisories/new), not in a public issue. See [`SECURITY.md`](SECURITY.md) for response times and supported versions.

## Legacy web app

The original 2DoListy app was written in Svelte (`Web/`) and shipped on the desktop in a Tauri shell. It is no longer developed and the Tauri shell has been removed; the native app covers all of its features. `Web/` can still be run with `Scripts/launch_web.sh`.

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
