## Dolisty 0.4.0

**Windows:** download `Dolisty-0.4.0-x64.msi` (or the zip that holds it) and run it. The setup wizard shows the license, asks you to accept it, then installs Dolisty for all users (Windows asks for permission) and adds it to the Start menu. Uninstall it from Apps & features.

**Linux:** use the AppImage (`chmod +x` and run it) or install the `.deb`.

**Android:** install `Dolisty-0.4.0-android.apk` (allow installs from your browser or file manager when Android asks).

These builds are not code-signed, so Windows SmartScreen may warn about an unknown publisher (choose *More info* → *Run anyway*). The Android APK is signed with a development key, so a later APK signed with a release key will need Dolisty uninstalled first (export a backup before that).

### What's new since 0.2.3

* **Cloud sync.** Keep devices in step through your own Dropbox or a WebDAV folder. The sync file is end-to-end encrypted with a passphrase only you know, and devices never overwrite each other's changes.
* **Sync over your local network.** Dolisty finds other copies on the same network and exchanges tasks over an encrypted connection, merging the newest edits.
* **22 languages.** The whole interface is translated: Slovak, Czech, German, French, Spanish, Italian, Portuguese (Brazil), Polish, Russian, Ukrainian, Dutch, Hungarian, Romanian, Swedish, Turkish, Japanese, Korean, Chinese (Simplified and Traditional), Indonesian, Vietnamese and Hindi. Dates use the chosen language too.
* **Assistant.** A side pane answered by a local Ollama model on your computer (or in WSL). Suggested tasks get an Add button.
* **Planning views.** Priority matrix, a five-week timeline, Plan my day, saved filters, focus timer with karma, habits, logbook, statistics and templates.
* **Quick add from anywhere.** A global shortcut opens quick add over any app, and Windows gets a tray icon.
* **Command line.** `dolisty add`, `list`, `done`, `import` and `export-ics`.
* **More ways in and out.** Import from Todoist, TickTick and CSV; export and import `.ics` calendars; paste and export dashed, indented task lists; CSV export that imports back.
* **Deadlines, durations and someday**, plus reminders a set time before a task is due.
* **Phone and browser.** Dolisty now also runs on Android and iPhone, and in the browser at [dolisty.app](https://dolisty.app), with the same data model and sync.

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows). To bring tasks over from the old 2DoListy app, export a JSON backup there and import it in Dolisty under Settings → Data.
