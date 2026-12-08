## Dolisty 0.5.3

**Windows:** download `Dolisty-0.5.3-windows-x64-msi.zip`, unzip it and run `Dolisty-0.5.3-x64.msi`. The setup wizard shows the license, asks you to accept it, then installs Dolisty for all users (Windows asks for permission) and adds it to the Start menu. It replaces an installed 0.4.0 or any 0.5 and keeps your tasks. Uninstall it from Apps & features.

This build is not code-signed, so Windows SmartScreen may warn about an unknown publisher (choose *More info* → *Run anyway*).

### What's fixed in 0.5.3

* **Upgrading installs the new version.** Installing over an older Dolisty removed the old version but could leave the new one missing until you ran the installer again and chose *Repair*. The installer now replaces `dolisty.exe` in one go.

### What's new since 0.4.0

* **Project colours.** Right-click a project in the sidebar and pick *Colour* to choose any of 20 colours from a 5 × 4 palette. The new colour shows everywhere: sidebar, timeline and calendar. Undo puts the old one back.
* **Calendar in project colours.** Month and week views colour tasks by their project (grey outside any project). A Project / Priority switch at the top of the calendar brings back priority colours.
* **Timeline changes stick.** Resizing or moving a bar on the timeline is saved (in 0.5.0 the bar snapped back). The task details show the new duration, such as `3d`, and the days the task covers on the timeline. Durations can be typed in days too (`3d`).
* **Timeline in project colours.** Each bar on the timeline takes its project's colour, with a matching dot by the project name. Tasks outside any project, such as the Inbox, stay grey.
* **Resize bars on the timeline.** Drag either end of a bar to change when a task starts or how long it runs. Dragging the end sets the task's duration in days, or moves its deadline when it has a date and a later deadline. Dragging the middle still moves the whole task, and Undo puts it back.
* **Assistant can act on tasks.** Ask it to complete, delete, reschedule, move, rename or sort tasks, not just add them.
* **Project names with spaces** work in quick add and the assistant (`#"Home Renovation"`).
* **Right-click menus** show above the sidebar drawer in narrow windows.

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows).
