# Dolisty for iPhone, iPad and Mac

Native SwiftUI apps on top of the same Rust core as the Android app
([`Mobile/core`](../Mobile/core), which wraps [`Native/`](../Native)): the
same data file, quick add, repeat rules, reminders, translations, Wi-Fi sync
and Dropbox/WebDAV cloud sync as every other Dolisty.

| | Runs on | Built with |
| --- | --- | --- |
| iPhone and iPad | iOS / iPadOS 15 and newer | Xcode 14.2 (macOS 12) up to the newest Xcode |
| Mac | macOS 12 Monterey and newer, Apple silicon and Intel | the same |

Built with Xcode 26 or newer, the apps take on Liquid Glass on iOS and
macOS 26 and newer (the toolbars and lists by themselves, and the quick-add
bar, chips and messages through `glassEffect`, behind `#available` checks).
Built with an older Xcode, they look like any app of that SDK.

```
Apple/
  Dolisty.xcodeproj   the project: "Dolisty iOS" (with "Dolisty Widget"), "Dolisty macOS", DolistyTests
  Shared/             the screens and logic both apps share
  iOS/                the iPhone/iPad app's entry point, voice capture, Shortcuts, Info.plist, icon
  Widget/             the Home Screen and Lock Screen widget extension
  Watch/              the Apple Watch app (watchOS 9 and newer)
  macOS/              the Mac app's entry point (three columns, menus, Settings window)
  Core/               the Swift bindings of the Rust core (written by UniFFI, committed)
  Resources/          Localizable.strings for the 23 languages
  Tests/              tests of the core through Swift, on a simulator
  Scripts/            build-core.sh (run by Xcode), make-dmg.sh, and the generators
```

## Building on a Mac

1. Xcode 14.2 or newer, and [Rust](https://rustup.rs):

   ```sh
   curl https://sh.rustup.rs -sSf | sh
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios \
     aarch64-apple-darwin x86_64-apple-darwin
   ```

2. `open Apple/Dolisty.xcodeproj`, pick the **Dolisty iOS** or **Dolisty
   macOS** scheme and press Run. The first build compiles the Rust core
   (a few minutes; the "Rust core" build phase runs `Scripts/build-core.sh`),
   later builds only what changed.

3. For a real iPhone, pick your Apple ID's team under Signing & Capabilities
   of the Dolisty iOS and Dolisty Widget targets (Xcode → Settings →
   Accounts to add it); both use the App Group `group.app.dolisty.ios`. The
   Mac app is signed "to run locally" and needs no account.

From the command line:

```sh
cd Apple
xcodebuild -scheme "Dolisty macOS" -configuration Release build
xcodebuild -scheme "Dolisty iOS" -destination 'platform=iOS Simulator,name=iPhone 14' test   # any simulator you have
Scripts/make-dmg.sh          # the Mac app in a branded .dmg, in Apple/build/
```

## Apple Watch

The **Dolisty Watch** scheme is the watch app: today's tasks, a tap to
complete one, and "Add a task" to dictate one (or write it with Scribble or
the keyboard). It keeps no data of its own: the iPhone app sends it today's
tasks after every change over WatchConnectivity (`iOS/WatchLink.swift`),
and does what was ticked or dictated on the watch, so it syncs on from the
iPhone. What is done while the iPhone is out of reach is delivered once it
is back.

The project does not embed the watch app in the iPhone app, so the iPhone
app builds without the watchOS platform. In Xcode, run the Dolisty Watch
scheme on the watch paired with your iPhone. CI builds it on its own and
puts it into the release's `.ipa` (under `Dolisty.app/Watch/`) when it
builds; the iPhone then offers it in the Watch app.

## Installing without building

The [Apple workflow](../.github/workflows/apple.yml) builds both on every
push to `master` (and on pull requests); download them from the run's
artifacts.

**iPhone: `Dolisty-<version>-ios-unsigned.ipa`.** Not in the App Store.
Sideload it with your own Apple ID, for example from Windows with
[Sideloadly](https://sideloadly.io/), or from a Mac with Sideloadly or
AltStore; see [Mobile/README.md](../Mobile/README.md#iphone-without-a-mac)
for the steps. With a free Apple ID the app has to be refreshed every 7 days.

**Mac: `Dolisty-<version>-macos.dmg`.** Open it and drag Dolisty to
Applications. It is not notarized (that needs a paid Developer ID), so the
first time macOS says it cannot check it: right-click Dolisty in
Applications and choose Open (on macOS 15 and newer: try to open it once,
then System Settings → Privacy & Security → Open Anyway).

The Mac app keeps its data where the desktop app does,
`~/Library/Application Support/Dolisty/data.json`.

## What they do

Everything the phone apps do (lists, subtasks, quick add with live chips,
the task screen, reminders that come with the app closed and a Done button,
location reminders on iPhone, on-device voice capture on iPhone, Wi-Fi sync
with your computers, karma, JSON backup), plus:

* **A Today widget** on the Home Screen (small, medium, large) and the
  Lock Screen (iOS 16+): today's and overdue tasks, a tap opens one, + opens
  quick add, and from iOS 17 the circle completes a task without opening
  the app (`Widget/`). The app writes the widget's tasks to an App Group
  (`group.app.dolisty.ios`) after every change; a sideloading tool that
  renames the group is followed through the provisioning profile.
* **Shortcuts and Siri** (iOS 16+, `iOS/Shortcuts.swift`): Add Task (read
  like quick add), Get Today's Tasks, Complete Task and Show Today, and
  `dolisty://today`, `dolisty://task/<id>` and `dolisty://add?title=…` links.
* **Cloud sync through Dropbox or WebDAV** (Settings → Cloud sync): the same
  encrypted sync file and passphrase as the desktop and web apps,
  so an iPhone, a Mac, a Windows PC and the web app all stay the same. The
  Dropbox sign-in opens Dropbox in the browser, which shows a code to paste
  back, like the desktop app.
* **Everything the desktop app organises with** (see `ROADMAP.md`):
  project groups, sections, saved filters with the query language, tags,
  group and sort per list, board view, deadlines, durations, custom repeats,
  Markdown notes, comments, attachments, multi-select, undo and redo with
  the History Log, a month and week calendar, the Eisenhower matrix, the
  five-week timeline, Plan my day, the focus timer, habits, achievements,
  statistics, the per-task mind map, the 20 themes, templates, and import
  and export of Todoist/TickTick CSV, .ics, outlines and JSON.
* **On the Mac:** three columns (lists, tasks, the task), ⌘N for a new task,
  ⌘1 to ⌘5 for the smart lists, ⌘R to sync, ⌘, for Settings, ⌘Z and ⇧⌘Z to undo and redo. Ctrl+Alt+Space
  quick-adds a task from any app, a menu bar item lists today's tasks, and
  subscribed .ics calendars and the Ollama assistant work as on Windows. The Mac finds
  computers on the network by itself. It keeps and shows location
  reminders but cannot deliver them (macOS has no place triggers).

## Changing things

* A Swift file added or removed, or a language added: run
  `python3 Apple/Scripts/make-project.py` and commit the project.
* The Rust core's interface (`Mobile/core/src/lib.rs`) changed: run
  `Apple/Scripts/update-bindings.sh` (on a Mac or Linux) and commit `Core/`.
* A text: edit `Mobile/strings/en.json` (translations come from `i18n/`),
  then `python3 Mobile/strings/generate.py`.
* The icons and the disk image art: `python3 Apple/Scripts/make-art.py`
  draws them from the mark's geometry in the brand book.

CI checks that all of these are up to date, and parses every Swift file with
Swift 5.7 (Xcode 14.2's compiler) and runs the core's bindings with it, so
nothing newer slips in.

## Later

* A one-tap Dropbox sign-in (it needs a `dolisty://` address registered for
  Dolisty's Dropbox app).
* TestFlight or the App Store, and a notarized `.dmg`, once there is a paid
  Apple Developer account.
