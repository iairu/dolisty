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

---

clean FILE_HIERARCHY.md up from built/release files to keep code files and add comments to each code file about what its main intent is and how to guarantee robust code for it, what features specifically those files could contain, make sure to not leave out any code file, make sure to not leave out any potential feature 

---

convert FILE_HIERARCHY.md into FEATURE_PLAN.md feature plan of individual LLM prompts by copying all file hierarchy contents and extending them with what exactly needs to be done/added including DOM tests by running within LLM itself until fixed

---

... make compact mode default any only option, make compact mode more compact, remove unnecessary padding from most of the app to increase productivity, add keybindings to each feature, improve css, improve responsivity, improve task addition, add subtle animations, add quick add popup from Todoist into macOS app specifically, remove unnecessary margins, improve right click menu, add smart features that actually work, improve search functionality

---

make the app more robust based on @RESEARCH.md 

keep improving the @FEATURE_PLAN.md based on @RESEARCH.md 

once more keep improving the @FEATURE_PLAN.md based on @RESEARCH.md 

---

start work on FEATURE_PLAN.md

---

do complete implementation for all of these: adding project does not do anything, adding section and task both in kanban view does not do anything, grouping and sorting works really well, there is no point having compact mode toggle anymore in settings now that it is the default mode, dragging tasks around manually for manual sort does not work, clicking edit task in right click menu does not do anything, creating subtasks and adding attachments is missing

---

adding task through kanban view, or adding project only shows popup but the ui doesnt react, even after refreshing the newly added task and newly added project do not appear, also make the task addition inline in kanban and same for adding new project make it work inline, right click menu on tasks no longer works

---

instead add and turn components and frontend features into robust detail oriented todo list application, make long lengthy plans for features, feature testing and feature precision, make as close to todoist as possible, then execute

---

when running using solely npm run dev (which should work):
- adding task doesnt add task in all existing views
- clicking buttons in sidebar does nothing
- adding new project does nothing
- adding section does nothing
- etc

---

adding tasks and projects still does not work in web (npm run dev) view, add unit tests for this as well, also adding tasks in kanban view causes following error:
Uncaught (in promise) ReferenceError: HLC is not defined
    handleAddTaskFromKanban App.svelte:330
    createEventDispatcher index-client.js:178
    __keydown KanbanView.svelte:133
    handle_event_propagation events.js:261
    event_handle render.js:194
    _mount render.js:203
    mount render.js:68
    <anonymous> main.ts:12

same for adding a project
make sure that if using web-only view all additions and changes are reflected in localStorage only (different from using Swift view, where the changes should be reflected over iCloud)

---

Uncaught TypeError: $$props.oncreateSubtask is not a function
    addSubtask TaskDetailModal.svelte:150
    handle_event_propagation events.js:261
    event_handle render.js:194
    _mount render.js:203
    mount render.js:68
    <anonymous> main.ts:12

x, cancel and save on expanded task modal does nothing, also:
Uncaught TypeError: $$props.onsave is not a function
    save TaskDetailModal.svelte:144
    handle_event_propagation events.js:261
    event_handle render.js:194
    _mount render.js:203
    mount render.js:68
    <anonymous> main.ts:12

adding tasks works only in kanban view, but not on normal view

inbox is showed twice in projects dropdown

remove calendar button from sidebar as it is redundant and does not work properly (the other calendar button next to kanban view button works well)

---

added sections should not be global over all projects, but only for the specific project, also support adding sections to index and do not show index as a project in sidebar (but keep showing it as a project in projects dropdown)

---

group by no longer works (default is now group by date but that is not shown) also add group by section and allow drag and drop of subtasks between tasks including turning task into subtask and subtask into task on drag and drop

---

add support for esc on expanded task modal to close it, also add support for esc on task input to close it, when clicking on project name in task title jump to the project, adding new section should only add it and show it for the given project (sections should not be global)

---

implement project groups, add circular progress to each section and task group and project group, add option to choose date and time using a calendar in right click menu just like todoist, add ability to move tasks within task list not just between sections

---

drag and dropping a task onto project in sidebar will move it to that project, add support for tags, add support for karma and achievements, add activity log to sidebar, add more options into settings

---

add animated skeleton on app load, proper drag handle, different color schemes into settings, make sure that the app is robust and does not crash, add unit tests for all features, make css responsive for mobile view

---

make task addition more like todoist plus button on right bottom on mobile view only, add keyboard shortcuts for all features alongside keyboard shortcut cheatsheet button, add support for natural language input for task creation, add support for quick add popup from todoist into macOS app specifically

---

group by does nothing, context menu pick date button does nothing, add project group does nothing, karma and activity page does not count completed tasks at all and shows unrelated buttons on top and heading on top, add button to show completed tasks in task list with state saved per project, show overdue tasks in today view as well

---

force search to show non-empty sections from all projects, make sure tasks in task list view are always full-width, clicking buttons after clicking "add due date" in modal does nothing, subtasks shown in modal sometimes show subtasks of another task as well, ticking of subtasks in modal does not work, hamburger menu button is improperly overlaying existing elements - clear space for it on smaller views

---

every button, modal button, and interactive element should have a unique keyboard shortcut with hint shown in the element itself (like in todoist)

---

add ability to drag and drop projects between project groups, show project progress in sidebar, add project group progress in sidebar, activity log total completed tasks is still not updating on task completion

---

finish work on settings, make sure that all buttons and interactive elements have unique keyboard shortcuts with hints shown in the elements themselves, add more options into settings, make sure that the app is robust and does not crash, add unit tests for all features, make css responsive for mobile view

---

make the macos window fully resizeable, adjust css so that buttons have a highlight animation when hovered over and liquid glass like border

---

adjust glass border and highlight animation to be more subtle, make sure that keyboard hints are always visible by adjusting the color on primary buttons to be more contrasted against the background of the button, make sure tasks in task list view are full width always, make it more clear projects can be dropped onto project groups and add default group (project always has to belong to a group from now on), karma is still not being counted on task completion and has useless header leftover from last opened view

---

add xcode compilation test and adjust .github pipeline to work with latest versions of the app targeting macos 12 and ios 15, make the app buildable on ios, improve icloud sync and data persistence, add support for tags, .task-item needs to have width: 100%, some buttons are missing the glass effect, .drag-icon no longer works in task list (.list-view) for dragging, board view shows some tasks not visible in list view, in board view .column-content improperly resizes height of tasks when they do not fit on screen instead make the column(s) scrollable

pick date from calendar is still broken:
Uncaught TypeError: can't access property "task", $.get(...) is null
    get task App.svelte:1607
    action ContextMenu.svelte:46
    onselect ContextMenu.svelte:55
    selectDate DatePicker.svelte:106
    __click DatePicker.svelte:157

opening settings improperly resets theme to default (e.g. if dark theme was toggled using .theme-btn settings turns it back to light theme)

---

add ability to remove project group (move existing projects to default group when this happens), add ability to remove project with confirmation, dragging tasks in list view still only works when group by is set to none (for reordering), when group by none is set i am unable to open the task modal in list view, make sure that every clickable element has the liquid glass effect and also adjust borders to not be rounded for all elements anymore

---

remove all mentions of todoist, use 2dolisty instead (real app name), also in sidebar use assets/logo.png instead of "my todoist clone"

---

add due date is still broken (all clicks do nothing after the context menu opens after clicking add due date in modal)

in macos app: add section does nothing (make the section addition always inline input field instead of using window)

---

default project group in projects is not supposed to be called projects but default

logo in sidebar is not showing in macos app specifically

---

data does not persist app quit and relaunch in macos app specifically (likely ios as well)

add task context menu calendar date assignment test and make sure it passes

make sure all input fields have reasonable padding and background color, no text shadow nor box shadow

---

right click menu does not register left clicks properly within it (priority P1 P2 P3 no longer shows it actually being set for any task, clicking today, tomorrow, next week and any date in calendar does not do anything for right click context menu, same for clicking edit task and duplicate), but due date menu in modal works properly

macos app karma page is stuck on "Loading your productivity data..."

clicking save in modal does not close the modal anymore after saving

completely remove header from karma page

data persistence still does not work for macos and ios app specifically, make sure localstorage is always saved (cloned into icloud) and repopulated when app is opened (read from icloud)

---

update the app with the following css adjustments:

set .user-profile to have display: none in all themes

li.active.s-XLdS5vaubRah (active sidebar item in windows 98 theme) should be:
  background: linear-gradient(90deg, #000080, #1084d0); with white color .shortcut-hint and .count and a windows 98 button style border
all windows 98 theme elements should have border-radius set to 0
all windows 98 modal input and textarea elements should have inset border
all windows 98 buttons and anchors in .view-actions that are not active should have windows 98 button styling
in windows 98 theme .search-box>input should have inset border

in facebook theme .group-select should have transparent bg
in facebook theme .icon-btn>.shortcut-hint should have white colors, same for windows xp theme

in default light theme .icon-btn.active should have white colors for .shortcut-hint

make sure every sidebar element has at least a transparent border so that the hover border does not have to force rescaling

---

have the ability to rename a group and project group (add context menu for both)

group renaming does not rename the group

karma page does not show if kanban view is active in any project or inbox

switching from karma page back to index breaks the theme selection and defaults to default theme

the problem is still happening, make sure to also add and run a unit test for:
1. set theme to windows 98
2. go to karma page from inbox
3. go back to inbox from karma page
4. check if identical theme is set
5. when switching to karma page it does not get highlighted in sidebar the same as other pages (e.g. inbox or upcoming) and the highlight stays on the previous page in sidebar, make sure to unhighlight the previous page when switching to karma page

---

1. windows 98 theme does not properly show task priority in checkbox color, similar issue may be happening with other themes

2. completed tasks do not properly appear as checked off in windows 98 theme, similar issue may be happening with other themes

3. add a single unit test for both of these which checks this in all themes

4. run all unit tests

5. windows 98 theme (and likely other themes) breaks when i navigate away from inbox into settings then refresh the page, add a new unit test for this too

6. make the checkbox color also a background color of the checkbox itself in lighter color

---

add a unit test for complex task and subtask addition into custom projects, inbox, with custom dates and descriptions for each task and subtask, then check if they're properly displayed and ordered in both list view and kanban view by different group by and sort by combinations even if some parent tasks are checked off, then run the test

add unit test for data persistence and sync in icloud that includes refreshing the page and also reopening the app

---

when running through "npm run dev" and browser the following works without issues: adding tasks, remembering tasks past refresh in localStorage only, seeing karma and achievement progress, seeing history log entries get created, removing project groups, removing projects, seeing tasks almost instantly on opening of the browser page

none of those work in the macos app likely due to persistence issues (although the macos app did remember the theme, but no tasks were remembered), game mode required app restart to take effect, karma calculation is broken, project and project group removal is broken etc., settings only flash on the screen and disappear almost immediately requiring multiclicking on the settings button

i am running macos 12 which means safari 15.6 limitation

---

on web in safari 15.6: settings still disappears almost immediately after opening despite being left open, there is just a brief flash at the beginning and thats it, game mode still required full window refresh for karma page to work

the settings modal still only briefly flashes and disappears despite sidebar entry staying active (meaning that it should be visible but isn't) there is nothing in console related to this meaning its likely an animation issue 

make css adjustments:
:root[data-compact="true"] .header add margin-bottom: 10px;
:root[data-compact="true"] .header .search-box input add padding: 4px;

.nested-zone should have min-height 0 and padding 0, .node-content should have no gap and padding 0

.input-container for tasks should always stick to the bottom of page even if task list is scrollable so that it is always there for user to see

the container happens to be fixed on the right instead of bottom as of right now

it is still not on bottom, put it back into main, make it position absolute + bottom 0, then add padding under tasks so the scroll will show all of them

nevermind, put the task input to the top of the task list and have it be sticky so it sticks to the page header

it should be position fixed instead + right:0, make sure to add top padding to task list equivalent of entire task input container height due to this

it seems your position:fixed is not respected, are you adding css to the correct file?

remove padding from .task-input-container, set .input-container padding to be "3px 12px", remove padding from .groups-container, adjust .task-list margin-top to be 48px from now on

remove padding from .upcoming-view as well

group by none and group by date in inbox does not show subtasks like group by section

make sure sidebar is not resizeable due to .task-input-container css and also every theme has same height of top page border due to the same css

skeleton animation is still taking a long time on macos app, make sure only localStorage is used and no other connection made

the skeleton animation is still taking eternity on macos app, remove it completely and make sure data (tasks) are loaded instantly from localstorage

the tasks still do not persist past macos app quit, but selected theme does, so use that logic for the tasks and everything else that should persist, also make the sidebar fixed to default width everywhere

do not ever use coredata, only localstorage for everything, swift app is just a shell for web app

i keep getting segfault for Apple project, its supposed to be a simple swift wrapper for Web, instead clear the Apple directory, download, build and run Tauri in a Tauri directory, adjust pipeline for Tauri build targetting macOS 12 and Windows 10 all-in-one

---

pipeline issues:

build macos intel is getting 
This job was cancelled

web build should also be part of release

remove simple release as release.yml already contains all of it

macos and windows pipeline errors remain:
  Compiling two-dolisty v0.1.0 (/Users/runner/work/2dolisty/2dolisty/Tauri/src-tauri)
error: OUT_DIR env var is not set, do you have a build script?
  --> src/lib.rs:13:10
   |
13 |     .run(tauri::generate_context!())
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this error originates in the macro `tauri::generate_context` (in Nightly builds, run with -Z macro-backtrace for more info)
error: could not compile `two-dolisty` (lib) due to 1 previous error
       Error failed to build app: failed to build app
Error: Process completed with exit code 1.

---

build macos (intel) job is still getting "This job was cancelled"

build macos (apple silicon) and windows are still getting the same error:

    Compiling two-dolisty v0.1.0 (/Users/runner/work/2dolisty/2dolisty/Tauri/src-tauri)
error: OUT_DIR env var is not set, do you have a build script?
  --> src/lib.rs:13:10
   |
13 |     .run(tauri::generate_context!())
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: this error originates in the macro `tauri::generate_context` (in Nightly builds, run with -Z macro-backtrace for more info)

error: could not compile `two-dolisty` (lib) due to 1 previous error
       Error failed to build app: failed to build app
Error: Process completed with exit code 1.

---

Web: keyboard shortcuts that are defined by keyboard hints do not do anything, tasks and projects and project groups do not persist past page reload (possible reason: Uncaught (in promise) TypeError: CloudStorage.syncKey is not a function App App.svelte:255)

undo/redo dont work in general in the embedded web view, so lets try adding a secondary keybind to them (cmd+shift+z, cmd+shift+y) which will be working alongside primary keybinds (cmd+z, cmd+y) with keyboard shortcut hint in settings and in "?" cheatsheet

have the ability to move tasks between projects (including inbox) by dragging and dropping them into the sidebar entry

add cmd+r to reload tauri window

add support in tauri for cmd+q to quit the app

quit has been added to the menu and works in the menu, but keyboard shortcut does not do anything, possibly because it is overtaken by svelte

recurring task support (once a week, once per weekday, once every n days, once a month, etc.), recurring task will auto-schedule its clone when the previous instance is checked off

it seems the calculation for daily tasks is only done from today to tomorrow, but something like an overdue task getting checked off turning into a today task, then tomorrow task, and also a tomorrow task being checked off ahead of time turning into two days from now task, and so on into the future, logic should be added

add a stop date for reoccurence option

instead of every 2 days add every n days, instead of every 2 weeks add every n weeks

add support for every mon/tue/wed/thu/fri/sat/sun (checkbox for each weekday)

also add specific time of day support (e.g. at 9am, every n hours), time stored separately from date, recurring task will auto-schedule its clone when the previous instance is checked off

task recurrence should automatically set due date if not set already

add ability to remove due time if already set

something broke: amodal is once again not properly interactable with most buttons not doing anything

with safari 15.6 limitation: support dragging projects around to reorder them, support dragging project groups to reorder them, support dragging a project onto a differect project group, support dragging any task onto any project to move it

dragging within safari 15.6 still does nothing, dragging within firefox at least shows item being dragged and shows drop zone properly but after dropping nothing happens for both projects being dragged onto a project group and tasks being dragged onto a project

dragging tasks onto projects now works in firefox, dragging projects onto project groups still does nothing on drop, neither task drag nor project drag works in safari

dragging projects onto project group still does nothing, dragging task onto project group should not be possible

perfect, now add move to group into the existing project menu and move to project into existing task menu

add support for tag pages (click on tag in a task will open tag page with all tasks tagged with that tag)

add support for tag filtering (click on a tag in the sidebar to filter tasks by that tag in all views, clicking again will clear the filter, clicking multiple tags will filter by all selected tags simultaneously)

add complex unit tests for task reoccurence and unit tests for tags, make sure the tests are complex with custom task reoccurence and with multiple tags filtering and tag page showing results

do not modify the tests anymore, but modify the actual codebase so they pass

show tags in sidebar as highlighted when they're active

---

tags in sidebar seem to be showing count one higher than real number of tasks

add count to projects and project groups in sidebar

add unit test for all counts

make sure that wheel of completion is aligned between all projects and project groups in sidebar

only show task names and checkboxes in kanban view as nothing else fits properly, add proper scroll support by limiting min-height of each task in kanban view

add "add section" button under tasks if grouped by section

i am not seeing the add section button in list view when grouped by section

you added the new "add section" button into kanban view but it is supposed to be in list view

---

support multi-select of tasks for bulk actions, add bulk action buttons once at least one task is selected, also add unit tests for this

support custom fields for tasks (custom fields will become permanently visible in modal after added but only in the given project and will have a delete button to remove them), also add unit tests for this

add a ponyhoof theme (light) but with different name, also add a matrix theme (dark) with animated matrix background

fix undo/redo to work with bulk actions as well as task addition, project addition, project group addition, task movement between projects, project assignment between project groups

move to group in context menu opens sub-menu too high to reach

history state (undo/redo) does not take into account moving task into a different project properly

add section button should be visible under "no section" group and should trigger an input menu on click in list view

the BulkActionBar .dropdown-menu was ok, i restored it, the issue is with right click context menu over project in sidebar

move to group context submenu needs to be overlaying context menu on the left to be reachable 

if i move new task "a" from project "School" into project "Art", then hit cmd+z nothing happens, but it should move it back from "Art" to "School", make unit test for this

some "achievement unlocked" notifications appear when refreshing "karma" page, not just when they're earned, fix this and add unit tests

instead of sub-context menu for "move to group" being only shown on hover make it stick on click

total project group task count is incorrectly summed up, it should sum up task count from ALL projects under the given project group, add unit test

---

allow tauri window to be as small as a vertical mobile screen (for a simple todolist pinned on screen and simultaneously to verify @media screen css), add pin button with keybind to keep window always on top

naturally, Web version can't be pinned on top, only Web version embedded in Tauri can, so have a conditional pin button that only appears when running in Tauri

main panicked again: Failed to setup app: error encountered during setup hook: Unable to register hotkey: RegisterEventHotKey failed for KeyQ

Failed to setup app: error encountered during setup hook: Unable to register hotkey: RegisterEventHotKey failed for KeyP

---

small window Svelte fixes: sidebar should have higher z-index than add task, same for the background shade + hamburger menu button currently overlaps search field when active and covers page name when sidebar is hidden, add space before page name and before search field only on mobile screens where hamburger menu button is visible

small window Svelte fixes again: have proper wrap around in task row (both compact and non-compact mode) when screen too small to show recurrence, tags, project name, date and time in task row

hamburger menu icon should have higher zindex than sidebar

do not auto-open the sidebar when on smaller screen (auto-close it instead e.g. when resizing to the smaller screen)

in sidebar's search field on smaller screens: when hitting enter or clicking the missing search button, auto-close the sidebar, also auto-close when clicking any button inside the sidebar that causes navigation (except tags)

put the group by and sort by buttons inside the sidebar on smaller screens

the new group by and sort by from sidebar do not do anything to the task list as they should, the ones in header work properly as they used to

add section button in list view properly shows the input, but does not add the section on enter

make the bulk actions properly wrap on smaller screens, same for karma view and history log

make sure the state of groupBy and sortBy is synced between the header and sidebar components, as they now work properly, but the values are not synced initially nor on window resize

the settings modal and task edit modal should have higher z-index than both sidebar and hamburger menu button

when grouped by section in list view show empty sections as well, so that tasks can be dragged into them, also show the delete button for all sections except the default "no section"

bulk actions checkbox is only shown on group by none and group by date, it is missing from group by priority, project, and section

add section button in list view should only show in group by section and not in group by priority, project, date or none

group by section changed into in inbox by user from header now breaks something and no buttons work anymore (both clicking in sidebar and on tasks)

bulk actions should have higher z-index than sidebar and hamburger menu button and quick add task button on small screens, but smaller than settings modal and task modal

in bulk actions, the "move to" dropdown should only open on clicking "move to" and close on clicking outside or selecting a section or clicking "move to" again

the delete button for sections in list view should be similar to the one in kanban view: a small trash icon in right corner of the section header with modal confirmation

group by none should not group by section, and currently it also breaks context menu and checking off tasks etc. as other group by all work correctly already

bulk actions z-index is correctly higher than sidebar, but on mobile screens it should be lower than sidebar and hamburger menu button, but higher than quick add task button

when grouped by section also show add task button under each section and add section button only under the last section

the delete button for sections in list view currently does not do anything, the delete button in kanban view works properly by showing a modal confirmation

bulk actions z-index is correctly higher than sidebar, but on mobile screens it should be lower than sidebar and hamburger menu button AND sidebar shade, but higher than quick add task button

group by section does nothing and makes all clicks do nothing, but other group by options work correctly

when grouped by section: all delete buttons work properly, all add task buttons work except the one in no section, the add section button is missing from beneath the last section

add section underneath the last "No Section" section improperly spawns two add-section-input-container, it should only spawn one under the last "No Section" section

only show the add section button in list view when group by section is active

add confirmation modal to bulk delete action

add some more cool themes

add section button in list view is adding the section into the wrong project, guarantee it is always added to the correct (currently opened) project

when bulk delete confirmed in the modal by user make sure to close the modal

---

add slight gradient and noise backgrounds to the "facebook" theme (so that it has the classic 2012 look instead of the modern flat design)

rename "windows" and "facebook" themes to a more neutral nonbranded wording (e.g. retro and 2012)

2012 theme should have blue checkmarks instead of white

make theme switch in top right corner automatically remember last dark and light theme used so that it switches between those two themes, adjust settings to have separate theme options for dark and light mode

the theme toggle does not properly remember dark theme, remove .hint from settings as elements no longer fit into a row, also 2012 theme should have blue checkmarks instead of white

dark theme set in settings still gets reset when using the toggle, window refresh was neccessary for it to remember the last selected dark theme

make font size customization work in settings currently it does nothing, add a unit test for font size customization

make animations work in settings currently it does nothing, add a unit test for animations

add more animations to the app

make compact mode work in settings currently it does nothing (move date and description into same row as task title), add a unit test for compact mode

make .title-row and .meta-row in the same row during compact mode

add toggle to settings to enable/disable keyboard hints

---

default view and default sort in settings are not respected and default group by is missing

compact mode and keyboard hints are not respected on window refresh, only got restored after settings opened

first day of the week in settings is not respected in calendar (sunday doesnt change the calendar view properly), also add the ability to view calendar in week view

the mon - sun headers remain unchanged when first day of the week is sunday, this should be corrected

the mon - sun change should not require window refresh

task completion sound in settings is not respected (and sound missing all together)

adding a task within today view and upcoming view should assign it to the current day, add unit test

disable project group renaming and removal for default project group, add unit test

section delete button does nothing, add unit test

inbox, today and section counters are wrong likely due to parent task being checked off but subtasks not, automatically check off subtasks if parent task is checked off

remove animation from task counters

implement cmd+z cmd+y for undo/redo, add unit test for all keyboard shortcuts

cmd+z and cmd+y do nothing in browser when it comes to task creation, keyboard shortcuts triggered by ? instead of the ones in settings do not show the new keyboard shortcut combinations

show a small undo/redo notification banner overlay for a second when that action is triggered

add "no task to delete" and "no task to restore" notifications as well

make the tab keybind autofocus task creation input (or creation inputs per section if sections are visible)

when in kanban view quick add gets improperly triggered on top of proper task creation focus within "no section" column

implement karma notifications and achievement gallery, add unit test for karma page numbers verification and notification display

implement proper counting of achievement progress for all current achievements

add sparkles when task is checked off in every theme with an option to disable this in settings and a unit test for both enabled and disabled states, run all unit tests

completion sparkles only show up when completed tasks are unhidden, make the sparkles spawn around the checkbox and last longer than the instantenous task completion

sparkles are supposed to happen around the checkbox and last past task completion for a second more, fix

sparkles are still in checkbox, they're supposed to be AROUND the checkbox, use absolute positioning for them relative to the checkbox e.g. by using ::before or ::after

you're still putting the sparkles container into button.checkbox which is wrong and cant work

perfect, now make the animation last a second at most and retain itself for that second despite completed task disappearing

fix Uncaught (in promise) TypeError: (intermediate value).getInstance is not a function
    toggleTask App.svelte:925
    createEventDispatcher index-client.js:178
    toggle GroupedListView.svelte:97
    createEventDispatcher index-client.js:178
    handleToggle TaskNode.svelte:25
    createEventDispatcher index-client.js:178
    toggle TaskItem.svelte:55
    
    when checkin a task
    
Uncaught (in promise) TypeError: (intermediate value).getInstance is not a function
    toggleTask App.svelte:928
    createEventDispatcher index-client.js:178
    toggle GroupedListView.svelte:97
    createEventDispatcher index-client.js:178
    handleToggle TaskNode.svelte:25
    createEventDispatcher index-client.js:178
    toggle TaskItem.svelte:55
    
    happens when checking off a task, when sparkles should appear immediately as the task disappears and fly away to the top of screen while fading as well

the previous issue is unrelated to both HLC and sparkles, ignore it for now, handle this: sparkles do not appear because the task immediately disappears after being checked off, the task disappearance is ok but the sparkles should still appear around where the checkbox was and fly away to the top alongside fading

i have adjusted sparkles for compact mode:
[@TaskItem.svelte (34:35)](file:///Users/iairu/Desktop/todolist/Web/src/components/Task/TaskItem.svelte#L34:35) 
if compact mode is not on make centerY +55 instead of current +35

make the sparkles spawn with center underneath cursor position instead

SoundService.getInstance().playSound('complete'); this is the issue because there is no sound provided and sound service is likely not running
    
add exp bar for karma, add game mode in settings that enables karma, achievements, karma notifications and exp bar

karma page is showing game mode as disabled despite me just enabling it, requiring a window refresh, i also currently have -100/500 exp to level 2 for some reason, also today in karma page is showing 0/5 tasks despite me checking off some as complete

i am not receiving any xp and task completion increase despite checking off multiple tasks even newly created ones in inbox and in a project

i have:
0. verified 0/5 tasks complete and 0/100 exp in karma view
1. opened inbox
2. added tasks called a, b, c, d, e to inbox
3. checked off a
4. looked at karma page
5. checked off b and c
6. looked at karma page
7. karma page had 0 exp and 0/5 tasks complete which is wrong
make a unit test that does the same thing and run it properly

karma is now properly working, add non-obtrusive notification banner in any current page such as when first task gets done in a day, when an achievement gets reached, when level up happens and when daily streak gets done

add history log page with a unit test for all possible history log entries including undo/redo, project group creation and renaming deletion, project creation renaming deletion, task creation renaming deletion adjusting etc.

clicking history log in sidebar does nothing

there is add task input in history log including the unnecessary header from previously opened task list, highlight in sidebar is also simultaneously on history log and previous page, fix this

history log is filled with "task: unknown entries" despite me freshly completing some tasks all remain listed as unknown

in history log show the most recently completed actions on top and not bottom, limit to last 5 entries with a button to show more

in history log the projects and groups are completely empty despite me having created some, same for undo and redo

use assets/icon.png as both the macos app icon and ios app icon, adjust necessary github pipeline as well

run the script as a part of pipeline

---

add facebook 2012 style theme

add windows xp style theme

add windows 98 style theme

none of the color schemes except dark and default light do anything (all other seem to just trigger default light)

for facebook and windows themes make sure to adjust all button shapes and borders and icons, not just colors

make sure that all buttons, button highlights, padding, margins, borders and gradients are correctly set for both windows themes and the facebook theme

add a button to remove a section (move existing tasks to no section)

make sure no project group is shown more times than once in the sidebar

---

quick task add (Q button) does not automatically focus input

newly added project should be assigned to default group on addition

subtasks are not shown as subtasks when grouped by project or section

dragging tasks no longer works when grouped by project or section

subtasks should move to the same section as parent task when it is moved, adjust kanban view so subtasks are shown as subtasks

change keyboard shortcut for comment addition because it conflicts with save button

adding comments in modal no longer works

removing a project group no longer works due to confirmation dialog not showing in macos app specifically

---

the initial loading animation takes a long time in macos app specifically

---

test export and import of complex data extensively using multiple unit tests

if running as tauri app, auto-export data on app exit if enabled by user and periodically while running if enabled by user in settings to predefined location shown in settings

---

show the task modal comments on the right side, make the left (bigger) side look like a markdown editor with title (basically like a onenote page with a right sidebar for metadata) (make task modal title and description look like a onenote page while keeping those fields separate)

add support for draggable onenote-style containers within the task modal description itself, make the main description area scrollable and the sidebar separately scrollable

if task title is prepended with "!" treat it as a note instead of a task which only means hiding the task completion checkbox completely for the given task

due date in modal no longer shows context menu as it should, recurrence works properly

it is a dropdown menu similar to a context menu in TaskModal for due date in commit 4b32fbf

perfect, now fix the tags near the due date as they used to be orange colored with "@" symbol instead of "#" which is used for projects elsewhere

subtasks in modal have a different style than the proper ones in task list, they also do not show the sparkle effect, fix both

onenote description format should allow creating a "flying paragraph" style text block with custom formatting anywhere in the description, support markdown within "flying paragraph" blocks, one main "flying paragraph" block gets created automatically for each description and is displayed at the top of the description area right below task title with placeholder text and is undeletable and immovable, "flying paragraph" blocks can be dragged around freely within the description area, "flying paragraph" blocks can be resized horizontally and vertically, but resize automatically to fit content width and height when possible, "flying paragraph" blocks can be deleted by deleting entirety of their contents leaving only a blinking cursor or by never filling them, extensive complex work should be done for "flying paragraph" blocks to be "flying" within the description area and be the only source of text for that description

when adding a flying paragraph, automatically add it with no content and a blinking cursor within it; main description area should also be resizeable and draggable like a flying paragraph, but undeleteable; remember positions and sizes and overlap of all flying paragraphs on save; only show main description content within list view of tasks, other flying paragraph contents are not meant to be visible in list view

the add flying paragraph button should not ask for text or confirmation but simply add a new paragraph with a blinking cursor

contents of flying paragraphs should not be scrollable but should increase paragraph height, make minimal paragraph height be around 18px and also add a node-like connection points so the paragraphs can be connected into a mind map by the user if they wish to do so

make the flying paragraphs robust, properly draggable and connectable into a mind map

show the mind map connections behind paragraphs not above them

add full markdown support to paragraphs e.g. heading markdown automatically changing size of the line and with bold, italic, and other markdown formatting supported

the node connections seem to bug out on reopening of the modal, remember exact x and y coordinates of both the beginning and end of the connection between any two paragraphs

make the main description area of paragraphs resizeable and draggable like a flying paragraph, but undeleteable (show that it is the main area by bolder border)

move the plus button from description header to bottom right corner of the area with highest z-index, make the description area infinitely scrollable and zoomable with mouse wheel and pinch-to-zoom, on opening: always center to the main paragraph

make the task detail modal task name bigger like its a heading, add toggle button next to it (between turn into note/turn into task) that just adds/removes the exclamation mark prefix

within the main area of task modal add tabs header right underneath the task title for subtasks and comments, this header alongside the task title will be sticky, it will contain the task title, task note switch button as is and under them button "markdown" which just shows the description main as regular markdown editor, "mindmap" which shows the current description area implementation scrollable but without scrollbars (that's why we are implementing tabs) and a subtasks view, the chosen view will be remembered per task

move the comments into a separate task modal tab as well, .canvas-content is not properly filling the .canvas-container (it has unnecessary and wrong transform), markdown content should be saved separately into the task alongside mindmap getting saved as it already is and comments and subtasks getting saved as they already are, main flying paragraph in mindmap will no longer act as main task description, but markdown will

the description area and mindmap should not be 100% height but fit to bottom 0 like a precise puzzle piece, the description will have an internal scrollbar if its content overflows, there will be no other scrollbar within the task modal's main area (task modal sidebar will still have a scrollbar)

add comment and add subtask should stick to the bottom of the task modal so it is always visible, mindmap draggable and zoomable like a proper node map

the subtask input improperly overlays the scrollable subtask list

within the task modal: replace the mindmap implementation with a proper node system that is fully draggable and scrollable and zoomable (just like the one in Blender), with a main node that is undeleteable

i have implemented NodeSystem.svelte, replace the existing mindmap implementation with it in TaskDetailModal.svelte, make sure all changes get saved when the task modal is closed using the Save button

in node system: make it match colors of the current theme (for all themes included in css), hide the help underneath a "?" button in top right next to zoom reset button, when clicking zoom reset button make the main node centered, make all nodes smaller, make the background grid infinite

make the nodes properly draggable around, improve the connection points so they sync on node movement as well as during initial connection

move the "main node" information into the node's title, make sure node title drag area works properly, when adding a new node just add it with placeholder text, do not ask for title and content in a dialog

80% should be the new default zoom for mindmaps, also the connecting points do not work at all right now (they do not create a connection path), do not show or use node title for mindmaps except showing "main" in the main node, allow inline markdown in mindmaps, allow inline markdown in description tab in task modal as well

within the task modal: make the subtask input stick to the top of the subtask list just underneath the tabs similar to the the main task input sticking to the top, use similar css, make sure subtask indicators show up just like in the main task list and have same css including the sparkles on click

make the add comment input stick to the top of the task modal similar to the subtask input sticking to the top, sort by having the latest comment appear at the top, add inline search functionality near the comment input

make the draggable area for nodes in mindmaps more intuitive, the whole node should be draggable, so that the node title area does not have to exist at all, and the connecting points are always visible, keep the "main" text in the main node

make all the drag handle colors be the same except the main node, make the whole node properly draggable

do not require two clicks on a node to edit it, one click should be enough

connection points between nodes still dont work, implement node connection by user properly

remove box shadow from nodes, add slight border to them instead

make the border a bit darker on light theme and lighter on dark theme, make the mindmap toolbar buttons smaller, search comments icon is overlaying the search comments placeholder fix it, when dragging empty area in mindmap make it move the mindmap, when scrolling over a node in mindmap make the node scroll instead of zoom which should only zoom if cursor is in empty area

search comments icon is overlaying the search comments placeholder fix it, the border is gone for some reason, put the border back to nodes in mindmap


add the ability to delete comments

add the ability to scroll a mindmap node on hover even when it is not focused (show the scrollbar as well), but when a node the cursor is hovering over has no overflow, scroll the mindmap instead

when unchecking a previously checked task or subtask, remove karma previously awarded

add tauri app icon by copying it from Assets/icon.png, when the app is loading and web view is not ready, show the icon (breathing effect) instead of just a blank screen

now make the desktop icon of the compiled tauri app the same png file

implement desktop notifications in tauri for scheduled tasks (including the reoccuring ones)

warning: unused import: `tauri_plugin_notification::NotificationExt`
 --> src/lib.rs:4:5
  |
4 | use tauri_plugin_notification::NotificationExt;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: `two-dolisty` (lib) generated 1 warning (run `cargo fix --lib -p two-dolisty` to apply 1 suggestion)

add "test notification" button into settings

the send test button does not respect theme colors and does nothing on click

the send test button now appears correctly themed, but does nothing on click

the notification only asks for permission once, but does not show any notifications, i have selected accept for notifications already in macos

the notification is still not working, make sure to send notification data to tauri rust backend first then fire the notification from there

the notification still does not fire, neither from frontend nor from the help menu

create a custom rust window for notifications that behaves just like the native macos notification window with equivalent size and positioning, use it instead of native notifications for better control, include a snooze button in the custom notification banner

the custom notification should be in a new window without window controls that is always on top, not in the existing main Svelte window

---

the notification window works but it is completely blank, missing a snooze button, text related to the notification and missing a close control that should show on hover, its also a bit large, make it smaller. both settings and help menu send test buttons work correctly now. it also ends up stuck on being completely white and with no timeout despite not hovering over it. make sure that timeout gets reset and paused when hovering over it then unpaused once focus is lost.

now the app no longer launches proper window when ran using ./Scrips/launch_tauri.sh, it gets stuck on "Running target/debug/two-dolisty"

the app is working now, the notification window works but it is STILL completely blank, missing a snooze button, text related to the notification and missing a close control that should show on hover, its also a bit large, make it smaller. both settings and help menu send test buttons work correctly now. it also ends up stuck on being completely white and with no timeout despite not hovering over it. make sure that timeout gets reset and paused when hovering over it then unpaused once focus is lost.

[manually copied console errors from inspect element]

the first test notification window almost immediately disappeared while staying blank, however the subsequent notification tests all showed up properly and disappeared with proper timing

first "send test" notification still blank and very short (it likely errors out), only subsequent ones properly show up and have correct timeout, have all console errors from notification window send themselves over to tauri console log as vite is not showing them or reconfigure vite so all console errors from notification window are shown in terminal as well

the first notification was never received as it was too late into the process, but second one was, the window however remains blank due to recent changes, perhaps spawning and hiding the window during intial app load makes more sense

notification: using the close button throws undefined as hide destination, first window still blank and improper theme received (light despite app being dark), subsequent windows received correct theme (dark) and notification content, snooze button does nothing and shows something on hover that doesnt fit into the window and is cut off, make notifications more robust

the first notification still never shows within the spawned window with only this in console:
[Log] [NotificationWindow] App mounted (notification.ts, line 6)
[Log] [NotificationWindow] Mounted, time: – 4 – "ms" (notification.svelte, line 63)
[Log] [NotificationWindow] Initial theme: – "dark" (notification.svelte, line 68)
[Log] [NotificationWindow] Ready to receive notifications (notification.svelte, line 109)
which means that it never receives it, maybe try spawning the window with notification sent through URI parameters?

the first notification now works properly, the second notification shows this error: "asset not found: notification.html"

the notifications are now sent correctly, make sure the notification follows the same theme as the main window, make sure the notification css is present for all themes, add support for all existing themes, remove the unnecessary box-shadow and utilize the entirety of the notification window, make sure the "snooze" button actually works and makes the notification disappear, add a close button that makes the notification disappear when clicked, the timeout progress bar should be reset on notification window hover which it still isn't, all buttons should react without having to focus the window first

notification window is cut off on the right side (making it impossible to press the close button), remove the progress bar entirely, move the "10min, 30min, 1hour" snooze options into the notification window itself as buttons, make the background behind properly themed notification (the background of the window itself) transparent with no shadow or border and non-resizeable

add a setting to control whether notifications are shown or not (dropdown: disabled, enabled with 8 second timeout (default), enabled with manual close (no timeout))

add clean cache scripts: ./Scripts/clean_tauri_cache.sh ./Scripts/clean_svelte_cache.sh

notification mode "enabled (manual close)" is not respected, remove the forwarded notification console logs from svelte to tauri, as they're no longer needed

make the whole notification window take up the background color related to the current theme, that means html, body and #app together

make sure the background of notification window is the same as the current theme background for all themes, similarly adjust font color and other visual elements to match the current theme

---

task modal issue: clicking away from mindmap tab to another tab causes mindmap to lose all data, also make sure when adding a new node to create connection from currently selected node and not from main node, make sure main node is uneditable and contains the task title, make sure a node is present for every subtask, but without any connection added, make subtask nodes also uneditable and show a little "SUB" indicator (just like the original main node indicator), make the connections stand out a bit more

subtasks should be added into the mindmap with "SUB" instead of "MAIN" and be deletable but uneditable (their content is synced to subtask title), when a button in mindmap toolbar is clicked, add that button, its just saying "New Subtask", but instead the button should add all existing subtasks already bound to the given (MAIN) task

the button doesnt do anything despite me having two subtasks

(i am not seeing the subtasks in any new mindmaps yet)

the add all subtasks button expects subtasks to be given as props, but that implementation is missing, you need to adjust the Task Modal to gather the subtasks from it and push into the NodeSystem as props, however make sure there is a one-way sync so when new subtasks arrive, the mindmap on which at least one "SUB" exists will automatically show missing "SUB"s

make sure clicking on a connection path in mindmap removes the connection

i can only see the connections on hover as their css is not correct, fix please

make sure that new nodes are not automatically connected to the MAIN node and that i can connect any node (MAIN, SUB or default) to any other node (MAIN, SUB or default)

upload, save and preview attachments (macos finder style preview) in the task modal, saving and showing the attachments should be handled using a tauri api

the export in auto export settings also does nothing on click, with finder selection not opening and with the test export button not doing anything

add fullscreen button for the mindmap

improve week view in calendar to show hours

fix css in week view calendar and month view calendar to properly show events within the calendar table (make it a table as current implementation incorrectly positiones some elements)

week view still looks incorrect, make sure to only modify the week view from now on, so that the existing month view remains unchanged, implement any way necessary for properly timed tasks within week view by hours

do not delete any css, restore monthly calendar css without removing weekly calendar css

continue improving the week view

week view is still not showing tasks, pin all day tasks on top and add tasks with specified time to the appropriate hour slot in week view

scheduled tasks still do not appear in the week view, but they do correctly appear in the month view

---

when the window asks "are you sure you want to delete this attachment", remove that prompt entirely, as save button also has to be pressed to confirm deletion (write little info next to the delete button that save button must be pressed to confirm deletion)

support for "7am" time input when creating tasks

remove the "print/pdf" button from settings

svelte+tauri app has incorrect assumption that it is outside tauri environment when within tauri window:
[Debug] [vite] connecting... (client, line 733)
[Debug] [vite] connected. (client, line 827)
[Log] [Adapter] Environment detection: (Adapter.ts, line 495)
[Log] [Adapter] window.webkit: – "object" (Adapter.ts, line 496)
[Log] [Adapter] window.webkit.messageHandlers: – UserMessageHandlersNamespace (Adapter.ts, line 497)
UserMessageHandlersNamespace
[Log] [Adapter] window.webkit.messageHandlers.nativeApp: – undefined (Adapter.ts, line 498)
[Log] [Adapter] Using WebAdapter (localStorage only) (Adapter.ts, line 499)
[Log] [App] Loading data from localStorage... (App.svelte, line 665)
[Log] [App] Data loaded instantly: 67 tasks, 6 projects (App.svelte, line 695)
[Log] [NotificationService] init called, isDesktop: – false (NotificationService.ts, line 16)
[Log] [NotificationService] Not running in Tauri, skipping notification init (NotificationService.ts, line 18)
[Log] [SettingsView] handleExportJSON called (SettingsView.svelte, line 506)
[Log] [DataService] exportJSON called (DataService.ts, line 15)
[Log] [DataService] saveFile called: – "todolist_backup_2026-03-12.json" – "application/json" (DataService.ts, line 68)
[Log] [DataService] Tauri environment: – false (DataService.ts, line 69)
[Log] [DataService] Using browser download (DataService.ts, line 96)
[Log] [DataService] exportJSON completed (DataService.ts, line 34)
[Log] [SettingsView] exportJSON succeeded (SettingsView.svelte, line 510)
please fix for both services

export json and export csv buttons in settings ONCE AGAIN do nothing, make sure they trigger save dialog

make sure export json and auto-export contain all data including attachments when "include attachments in export" is toggled in settings

on json import merge existing tasks with the same id into a single task, put a little info that tasks will be merged and to use "delete all data" if user wants to start fresh

the "are you sure you want to delete all data" box is bugged, use html modal for confirmation just like when deleting projects, same for the "data imported successfully, reloading" box

mindmap connections CONTINUE TO not show on safari 15.6, add compatibility layer

the connections now show, but their transform is incorrectly calculated, make sure the connection endings properly recalculate for every node point
improve notifications: work on a complex notification queue system that will register/deregister planned notifications on app launch, any task change related to reoccurence/time/date, add checkmark for every queued task in both today and upcoming views, make sure every notification includes task title, project name, date and time set in the task, priority and a quick checkbox button with sparkle effect (just like other checkbox buttons have sparkle effect)

when on smaller screens than width of 900px, turn the sidebar within task modal into a tab, properly adjust css for that @media screen size, so that there is no wasted space in modal and everything fits well together

on smaller sized screens make sure task modal description takes up height all the way to the bottom of the modal, mindmap tab is not displayed, "settings & activity" contents also take up height all the way to the bottom of the modal, make sure compact mode is always enabled on smaller screens (show the compact mode toggle in settings as disabled on these screen sizes and show info that on small screens compact mode is always enabled), similarly do not show keyboard shortcut hints on small screens and show info in settings that keyboard shortcuts are not available on small screens

make the task modal sidebar content more compact vertically on all screen sizes when compact mode is on, make compact mode on by default

properly show reoccuring tasks in calendar as reoccuring events

attachments now work well, make sure the filename is displayed instead of "Attachment ...", also add the ability to rename attachments

add "may require app restart" to notification "disabled/enabled 8 seconds/enabled manual close" settings, fix them so they do not require app restart to take effect

compile the app and fix any errors

