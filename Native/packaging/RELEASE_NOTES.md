## Dolisty 0.5.5

**Windows:** download `Dolisty-0.5.5-x64.msi` (or the zip that holds it) and run it. It replaces any installed 0.4 or 0.5 and keeps your tasks.

**Mac:** download `Dolisty-0.5.5-macos.dmg` (or `Dolisty-0.5.5-macos-dmg.zip` if your browser will not hand over a `.dmg`), open it and drag Dolisty to Applications. It runs on Apple silicon and Intel Macs with macOS 11 or newer, and replaces the earlier Mac app in place with the same tasks. It is not notarized yet: the first time, right-click Dolisty and choose *Open*.

**Linux:** use the AppImage (`chmod +x` and run it) or install the `.deb`.

**Android:** install `Dolisty-0.5.5-android.apk`. **iPhone:** sideload `Dolisty-0.5.5-ios-unsigned.ipa` (for example with Sideloadly).

These builds are not code-signed, so Windows SmartScreen and macOS Gatekeeper may warn the first time. The Android APK is signed with a development key.

### What's new in 0.5.5

* **The Mac app is now the same app as on Windows and Linux.** Every view works exactly as it does on Windows; a click on a task in the list opens its details just like on the board. It has the Mac's own window buttons, a full menu bar with the usual shortcuts (⌘N, ⌘, ⌘Z, ⌘F, ⌘1–3 and more), shortcut hints written the Mac way (⌘Z, ⇧⌘Z, ⌫), and reminders in Notification Centre with *Done* and *Snooze* buttons, even when Dolisty is closed.
* **Reminders as real Windows notifications**, handed to Windows ahead of time so they come with Dolisty closed, with buttons to complete or snooze the task.
* **Colour by project or priority** in the list, board, matrix and timeline.
* **Menu and notification texts** translated into all 22 languages.

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows, `~/Library/Application Support/Dolisty/data.json` on a Mac).

## Dolisty 0.5.3

**Windows:** download `Dolisty-0.5.3-x64.msi` (or the zip that holds it) and run it. The setup wizard shows the license, asks you to accept it, then installs Dolisty for all users and adds it to the Start menu. It replaces an installed 0.4.0 or any 0.5 and keeps your tasks. Uninstall it from Apps & features.

**Linux:** use the AppImage (`chmod +x` and run it) or install the `.deb`.

**Android:** install `Dolisty-0.5.3-android.apk` (allow installs from your browser or file manager when Android asks).

**Web:** open [dolisty.app/app](https://dolisty.app/app), or unzip `Dolisty-0.5.3-web.zip` and serve the `app` folder from any static web server.

These builds are not code-signed, so Windows SmartScreen may warn about an unknown publisher (choose *More info* → *Run anyway*). The Android APK is signed with a development key.

### What's fixed in 0.5.3

* **Upgrading installs the new version.** Installing over an older Dolisty removed the old version but could leave the new one missing until you ran the installer again and chose *Repair*. The installer now replaces `dolisty.exe` in one go.

### What's new since 0.4.0

* **Project colours.** Right-click a project in the sidebar and pick *Colour* to choose any of 20 colours from a 5 × 4 palette. The colour shows in the sidebar, timeline and calendar.
* **Timeline in project colours.** Each bar takes its project's colour, with a matching dot by the project name. Tasks outside any project, such as the Inbox, stay grey.
* **Resize bars on the timeline.** Drag either end of a bar to change when a task starts or how long it runs; drag the middle to move it. Changes are saved and Undo puts them back. Task details show the new duration (such as `3d`) and the days the task covers, and durations can be typed in days.
* **Calendar in project colours.** Month and week views colour tasks by project, with a Project / Priority switch at the top of the calendar.
* **Assistant can act on tasks.** Ask it to complete, delete, reschedule, move, rename or sort tasks.
* **Project names with spaces** work in quick add and the assistant (`#"Home Renovation"`).
* **Right-click menus** show above the sidebar drawer in narrow windows.
* **Updated dependencies**, including the encryption libraries used by cloud and local network sync (same formats, existing sync files keep working).

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows).
