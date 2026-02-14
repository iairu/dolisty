placeholder for RESEARCH.md prompt for Google Gemini Pro Deep Learning

---

rename project from animenews to todolist, remap file hierarchy to new file hierarchy in FILE_HIERARCHY.md to reflect RESEARCH.md, more specifically these features must be present for a "macOS 12 + iOS 16" swiftUI setup: nested tasks, projects and nested lists, quick add, attachments, blue/orange/red priority, recurring tasks and smart recurrence setting syntax, calendar view, seamless switch between list and kanban view, search, themes

---

create FEATURE_PLAN.md based on FILE_HIERARCHY.md and RESEARCH.md: suggest feature needs for one alpha, one beta (more complex) and release (final complexity) version with short explanation for what to put into each file in a xcodeproj project that reflects the entirety of this research. map out all components, navigation and toolbar contents for both platforms, settings options, all static app text and where dynamic fields are located and from which source they're populated, more specifically these features must be present for a "macOS 12 + iOS 16" swiftUI setup: nested tasks, projects and nested lists, quick add, attachments, blue/orange/red priority, recurring tasks and smart recurrence setting syntax, calendar view, seamless switch between list and kanban view, search, themes

---

improve svelte implementation to include all of these todoist features in same design: nested tasks, projects and nested lists, quick add, attachments, blue/orange/red priority, recurring tasks and smart recurrence setting syntax, calendar view, seamless switch between list and kanban view, search, themes

---

...

---

keep improving, make all components css work well together, introduce a compact view, add comment section to every task in expanded view, ticking tasks away should play a sound, right click on tasks (or hold over them) should show menu for setting different date, priority and task list, make sure inbox task list exists by default, add change history view, add week view, make sure tasks show up properly in week view, today view and calendar view, sort today view by sections, add "group by" button

---

keep improving, make all components css work even better together, improve the compact view and all views, make sure cloud sync over localStorage db works even with comment section handling conflicts by timestamps, right click on tasks (or hold over them) shows a more advanced menu with priority for setting different date, priority and task list, make sure inbox task list always exists, improve change history view, improve week view, make sure relevant tasks from all projects and task lists show up properly in week view, today view and calendar view, sort today view by task list name, improve "group by" button and "sort by" buttons present in all views, improve search functionality by supporting optional regex filter, search works over all tasks in all projects, make sure right click menu is always handled by the app regardless of where the user right clicks, add drag area to top toolbar on desktop (macos build) without disabling functionality underneath (like search)

---

launch the xcode built app directly, add script to launch macos ios and web versions to scripts

---

relaxing image does not exist remove it from code, clicking inbox/today/upcoming in sidebar does nothing, adding a task by add button and by enter both seem to not always add it to active list (inbox in this case), inbox in sidebar is showing number "4" but there are no tasks in it, calendar view button in top bar does nothing, top bar board view button gets highlighted on click but doesnt show a real board view out of existing tasks, clicking tiny plus button next to projects does not add a new project nor task list, clicking list view in top bar after clicking board view does not move the highlight from board view to list view button, no right click menu shows up when right clicking existing tasks, group by and sort by does not properly visualize the grouping/sorting, after playing with controls in top bar the icon for theme change in top bar stops changing but button still works, similarly search in sidebar stops working after using the app for a while, update: the board and list view switch eventually happened but there was a massive delay that froze rest of interface (app likely waiting for some additional mouse click trigger)