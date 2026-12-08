## Dolisty 0.2.3

**Windows:** download `Dolisty-0.2.1-x64.msi` (or the zip that holds it) and run it. The setup wizard shows the license, asks you to accept it, then installs Dolisty for all users (Windows asks for permission) and adds it to the Start menu. Uninstall it from Apps & features.

**Linux:** use the AppImage (`chmod +x` and run it) or install the `.deb`.

### What's new

* **App icon fixed after upgrading.** Windows could keep showing the blank icon it had cached for an older Dolisty. Dolisty now refreshes the icon cache, and the Start menu shortcut uses the icon inside Dolisty.exe.
* **Properties on the left.** In the task window, priority, date, time, repeat, project, section and tags sit in a pane on the left, next to the notes. In a narrow window they get a Properties tab.
* **One page for the task.** Notes, subtasks (with a progress bar), files and comments are on one page, and the mind map has its own tab. Notes show as formatted text, and a click switches to editing.
* **Reminders in their own window.** When a task with a time comes due, a small window appears in the corner of the screen. From there you can complete the task, snooze it for 10 or 30 minutes or 1 hour, or open it. The window closes after 8 seconds or stays until you close it, and it can play a sound. You'll find the settings under Settings → Reminders.
* **File previews.** Attached pictures and text files show a preview in the task, and a click opens them larger.
* **Week timetable.** The week calendar has hourly slots and an all-day row. Drop a task on an hour to move it there, or double-click a slot to add a task at that time.
* **More themes.** Retro 98, Retro XP, Classic 2012 and Ponyhoof each have their own title bar and controls. Cyberpunk, Pastel, Sunset and Deep Space are new too. The light/dark switch remembers your favourite light and dark themes.
* **Smaller touches.** You can search comments, play a sound when you complete a task, and see a softly animated highlight when you hover over a task.
* From 0.2.1: the title bar is inside the window, the icon comes in every size, and the layout fits small windows.

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows). To bring tasks over from the old 2DoListy app, export a JSON backup there and import it in Dolisty under Settings → Data.
