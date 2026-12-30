//! The Rust core of the Dolisty phone apps.
//!
//! The phone apps draw their own native screens (Jetpack Compose on Android,
//! SwiftUI on iOS) and ask this crate for everything else: the same data
//! file, quick-add parser, repeat rules, reminders and Wi-Fi sync as the
//! desktop app, from `Native/` itself. UniFFI writes the Kotlin and Swift
//! bindings from the `#[uniffi::export]` items below.
//!
//! One [`Dolisty`] is opened per app. Each change is stamped (so sync knows
//! which copy is newer), saved at once and handed to sync.

use chrono::{Duration, Local, NaiveDate, NaiveDateTime, TimeZone};
use dolisty::cloud::shares::Shares;
use dolisty::core::files::Files;
use dolisty::cloud::{self, Backend, Pkce};
use dolisty::core::history::History;
use dolisty::core::model::CloudSettings;
use dolisty::core::model::{AppData, LocationReminder, Task};
use dolisty::core::ops::{self, AddContext, GroupBy, SortBy, View};
use dolisty::core::store::Store;
use dolisty::core::sync::{self, Tracker};
use dolisty::core::{karma, parser, recurrence};
use dolisty::i18n::t as text;
use dolisty::net;
use dolisty::tf;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

mod calendar;
pub use calendar::*;
mod more;
mod share;
pub use share::*;
mod assistant;
mod plan;
pub use assistant::*;
pub use plan::*;
mod organize;
pub use organize::*;
mod theme;
pub use theme::*;
mod voice;
mod privacy;
pub use privacy::*;
mod tracking;
pub use tracking::*;
pub use more::*;
pub use voice::normalise_spoken;

uniffi::setup_scaffolding!();

// ---------------------------------------------------------------------------
// What the screens get
// ---------------------------------------------------------------------------

/// An entry in the list drawer: a smart list, project, saved filter or tag.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ListItem {
    /// `inbox`, `today`, `upcoming`, `someday`, `logbook`, `project:<id>`,
    /// `filter:<id>` or `tag:<name>`.
    pub id: String,
    pub name: String,
    /// `smart`, `project`, `archived` (an archived project), `filter` or
    /// `tag`.
    pub kind: String,
    /// `#RRGGBB`, empty for smart lists.
    pub color: String,
    /// Open tasks in it.
    pub count: u32,
}

/// One row of a task list.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TaskRow {
    pub id: String,
    /// Without the `!` that makes a note.
    pub title: String,
    pub is_note: bool,
    pub checked: bool,
    /// 1 (highest) to 4 (none).
    pub priority: u8,
    /// "Today 9:00 AM", "Tomorrow", "Friday".
    pub due_label: Option<String>,
    pub overdue: bool,
    pub deadline_label: Option<String>,
    /// Empty in the project's own list and for Inbox tasks.
    pub project_name: String,
    pub project_color: String,
    pub tags: Vec<String>,
    /// Who it is for in a shared project.
    pub assignee: Option<String>,
    /// 0 for a top-level task, 1 for its subtasks, and so on.
    pub depth: u32,
    pub subtasks_done: u32,
    pub subtasks_total: u32,
    pub collapsed: bool,
    pub has_location: bool,
    pub recurring: bool,
    pub has_notes: bool,
    pub has_reminder: bool,
    /// `YYYY-MM-DD` and `HH:MM`, for calendars and timelines.
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub deadline: Option<String>,
    /// Minutes.
    pub duration: Option<u32>,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_id: Option<String>,
    /// Closed as "won't do".
    pub cancelled: bool,
    /// "Waits on: Get the quote", while an open task blocks it.
    pub blocked_label: Option<String>,
    /// "Starts Friday", while its start date is ahead.
    pub start_label: Option<String>,
    /// Time spent, "40m" or "40m of 1h" against the estimate.
    pub spent_label: Option<String>,
    /// More time spent than estimated.
    pub over_estimate: bool,
    pub timer_running: bool,
}

/// Another task named on a task's screen: one it waits on, or one that
/// waits on it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TaskLink {
    pub id: String,
    pub title: String,
    pub done: bool,
}

/// A headed part of a list ("Overdue", "Today", a section).
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TaskSection {
    /// Empty when the list has no headings.
    pub title: String,
    pub overdue: bool,
    pub tasks: Vec<TaskRow>,
}

/// A place a task reminds you at.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    /// Metres.
    pub radius: f64,
    pub on_leave: bool,
}

impl From<&LocationReminder> for Place {
    fn from(l: &LocationReminder) -> Place {
        Place {
            name: l.name.clone(),
            latitude: l.latitude,
            longitude: l.longitude,
            radius: l.radius,
            on_leave: l.on_leave,
        }
    }
}

impl From<Place> for LocationReminder {
    fn from(p: Place) -> LocationReminder {
        LocationReminder {
            name: p.name.trim().to_string(),
            latitude: p.latitude,
            longitude: p.longitude,
            radius: if p.radius.is_finite() {
                p.radius.clamp(50.0, 5000.0)
            } else {
                150.0
            },
            on_leave: p.on_leave,
        }
    }
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ReminderItem {
    /// Minutes before the due time.
    pub minutes: i32,
    pub label: String,
}

/// Everything the task screen shows.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TaskDetail {
    pub id: String,
    /// As typed, with a leading `!` for notes.
    pub title: String,
    pub notes: String,
    pub checked: bool,
    pub priority: u8,
    /// `YYYY-MM-DD`.
    pub due_date: Option<String>,
    /// `HH:MM`.
    pub due_time: Option<String>,
    pub due_label: Option<String>,
    pub deadline: Option<String>,
    pub duration_label: Option<String>,
    pub project_id: Option<String>,
    pub project_name: String,
    pub tags: Vec<String>,
    /// Who it is for in a shared project.
    pub assignee: Option<String>,
    pub reminders: Vec<ReminderItem>,
    /// "Every week", "Every Monday and Friday".
    pub repeat: Option<String>,
    /// The repeat counts from the due date (a fixed schedule), not from
    /// when it is ticked off.
    pub repeat_from_due: bool,
    pub location: Option<Place>,
    pub location_label: Option<String>,
    pub someday: bool,
    pub parent_id: Option<String>,
    pub subtasks: Vec<TaskRow>,
    /// Closed as "won't do".
    pub cancelled: bool,
    /// `YYYY-MM-DD`: hidden from the lists until then.
    pub start_date: Option<String>,
    pub start_label: Option<String>,
    /// The tasks it waits on.
    pub blocked_by: Vec<TaskLink>,
    /// The tasks that wait on it.
    pub blocking: Vec<TaskLink>,
    /// Its project is archived.
    pub archived_project: bool,
    /// The tasks its `[[links]]` name, and the tasks linking to it.
    pub links: Vec<NoteLink>,
    pub backlinks: Vec<NoteLink>,
    /// Time spent, "40m" or "40m of 1h" against the estimate.
    pub spent_label: Option<String>,
    pub over_estimate: bool,
    /// Minutes logged by hand or by the timer (without focus sessions).
    pub logged_minutes: u32,
    /// When its timer started (Unix seconds), while it runs.
    pub timer_started: Option<i64>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ProjectItem {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Toggled {
    pub completed: bool,
    /// When a repeating task comes back: "Tomorrow", "Monday".
    pub next_due: Option<String>,
}

/// A reminder for the system to deliver at a time, even with the app closed.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Alarm {
    /// Names this one reminder; stays the same while the task does.
    pub key: String,
    pub task_id: String,
    pub title: String,
    pub body: String,
    /// Seconds since 1970 (UTC).
    pub at_epoch: i64,
}

/// A place to watch for a task with a location reminder.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Geofence {
    pub task_id: String,
    pub title: String,
    pub body: String,
    pub place: Place,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct SyncPeer {
    pub name: String,
    pub address: String,
    /// "Synced 10:42", or `None` before the first sync.
    pub last_sync: Option<String>,
    pub error: Option<String>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct SyncInfo {
    pub enabled: bool,
    pub code: String,
    /// The code is long enough to be safe.
    pub code_ok: bool,
    pub device_name: String,
    /// Computers typed in by hand, `host` or `host:port`.
    pub peers: Vec<String>,
    pub running: bool,
    pub port: Option<u16>,
    /// This phone's address on the Wi-Fi.
    pub address: Option<String>,
    pub devices: Vec<SyncPeer>,
    pub error: Option<String>,
}

/// Cloud sync through the person's own Dropbox or WebDAV storage.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CloudInfo {
    /// Signed in and switched on.
    pub enabled: bool,
    /// `dropbox`, `webdav`, or empty before the first sign-in.
    pub provider: String,
    pub webdav_url: String,
    pub webdav_user: String,
    /// Sync is running now (it runs only while the app is on screen).
    pub running: bool,
    pub busy: bool,
    /// "Last synced at 10:42:05."
    pub last_sync: Option<String>,
    pub error: Option<String>,
    /// The passphrase does not open the file already in the storage.
    pub wrong_passphrase: bool,
    /// The sign-in stopped working: sign in again.
    pub signed_out: bool,
    /// The App key of the person's own Dropbox app, or empty for
    /// Dolisty's (see [`Dolisty::set_dropbox_app_key`]).
    pub dropbox_app_key: String,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct KarmaInfo {
    pub level: u32,
    pub points: u32,
    /// 0 to 1, towards the next level.
    pub progress: f32,
    pub streak: u32,
    pub today: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Preferences {
    pub notifications: bool,
    /// Leave out the reminders of tasks completed before their time.
    pub skip_done_reminders: bool,
    /// `HH:MM`, empty for off: when dated tasks without a time remind.
    pub default_reminder_time: String,
    pub show_completed: bool,
    pub game_mode: bool,
    /// 0 = Sunday, 1 = Monday.
    pub first_day_of_week: u8,
}

// ---------------------------------------------------------------------------
// The app's data
// ---------------------------------------------------------------------------

/// Bigger files in the cloud wait until they are opened, to spare the
/// phone's data and room.
const FETCH_LIMIT: u64 = if cfg!(target_os = "macos") {
    u64::MAX
} else {
    25 << 20
};

struct State {
    data: AppData,
    store: Store,
    /// The attached files on their way to and from other devices.
    files: Files,
    tracker: Tracker,
    sync: Option<net::Sync>,
    cloud: Option<cloud::Sync>,
    /// Calendar sync (Google Calendar, CalDAV), while the app is on screen.
    calendar: cloud::calsync::Syncs,
    /// Shared projects, while the app is on screen.
    shares: Shares,
    /// A Dropbox sign-in waiting for the code Dropbox shows.
    pkce: Option<Pkce>,
    /// Undo and redo (this session only, like the desktop).
    history: History,
    /// Broadcast and listen for computers (Android; iOS needs an Apple
    /// entitlement for broadcasts, so it reaches computers by address).
    discovery: bool,
    /// The app is on screen. Sync only runs then.
    active: bool,
    note: Option<String>,
    /// The assistant's short task references (`t3` is the third).
    assistant_refs: Vec<String>,
}

impl State {
    /// The data file could not be read when it was opened (an iPhone that
    /// is locked keeps files closed): try again, and put what was added in
    /// the meantime into it. Returns whether it was read now.
    fn read_again(&mut self) -> bool {
        if !self.store.unreadable() {
            return false;
        }
        let (data, note) = self.store.load();
        if self.store.unreadable() || self.store.needs_passcode() {
            return false;
        }
        self.tracker.stamp(&mut self.data);
        let made = std::mem::replace(&mut self.data, data);
        dolisty::core::sync::carry_over(&mut self.data, made);
        self.tracker.reset(&self.data);
        self.history = History::default();
        self.note = note;
        if let Err(e) = self.store.save(&self.data) {
            self.note = Some(tf!("Could not save: {error}", error = e));
        }
        true
    }

    /// After every change: stamp it, save it, and hand it to sync.
    fn commit(&mut self) {
        self.read_again();
        self.tracker.stamp(&mut self.data);
        if let Some(sync) = &mut self.sync {
            sync.publish(&self.data);
        }
        if let Some(cloud) = &mut self.cloud {
            cloud.publish(&self.data);
        }
        self.shares.publish(&self.data);
        self.calendar.publish(&self.data, Local::now().date_naive());
        if let Err(e) = self.store.save(&self.data) {
            self.note = Some(tf!("Could not save: {error}", error = e));
        }
    }

    /// The cloud sync settings as the sync needs them, or `None` when off
    /// (or off screen). The same rules as the desktop's Settings.
    fn wanted_cloud(&self) -> Option<cloud::Config> {
        let c = &self.data.settings.cloud;
        if !self.active || !c.enabled || c.passphrase.trim().is_empty() {
            return None;
        }
        let backend = match c.provider.as_str() {
            "dropbox" if !c.dropbox_token.is_empty() => Backend::Dropbox {
                refresh_token: c.dropbox_token.clone(),
                app_key: c.dropbox_app_key.clone(),
            },
            "webdav" if !c.webdav_url.trim().is_empty() => Backend::WebDav {
                folder: c.webdav_url.clone(),
                user: c.webdav_user.clone(),
                password: c.webdav_password.clone(),
            },
            _ => return None,
        };
        Some(cloud::Config::own(backend, c.passphrase.clone()))
    }

    fn wanted_sync(&self) -> Option<net::Config> {
        let s = &self.data.settings.sync;
        (self.active && s.enabled && code_ok(&s.code)).then(|| net::Config {
            code: s.code.clone(),
            device_id: s.device_id.clone(),
            device_name: s.device_name.clone(),
            peers: s
                .peers
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect(),
            port: 0,
            discovery: self.discovery,
        })
    }

    /// Start or stop sync as Settings and the app's state want, and take in
    /// what arrived. Returns whether the data changed.
    fn tick(&mut self) -> bool {
        let read = self.read_again();
        let want = self.wanted_sync();
        if want.as_ref() != self.sync.as_ref().map(|s| &s.config) {
            self.sync = None;
            if let Some(config) = want {
                self.tracker.stamp(&mut self.data);
                self.sync = Some(net::Sync::start_with_files(
                    config,
                    &self.data,
                    Some(self.files.clone()),
                    || {},
                ));
            }
        }
        let want = self.wanted_cloud();
        if want.as_ref() != self.cloud.as_ref().map(|s| &s.config) {
            self.cloud = None;
            if let Some(config) = want {
                self.tracker.stamp(&mut self.data);
                self.cloud = Some(cloud::Sync::start_with_files(
                    config,
                    &self.data,
                    Some(self.files.clone()),
                    || {},
                ));
            }
        }
        let mut docs = self.sync.as_ref().map(|s| s.received()).unwrap_or_default();
        docs.extend(
            self.cloud
                .as_ref()
                .map(|s| s.received())
                .unwrap_or_default(),
        );
        let mut changed = false;
        for doc in docs {
            self.tracker.stamp(&mut self.data);
            if sync::merge(&mut self.data, doc).any() {
                self.tracker.reset(&self.data);
                changed = true;
            }
        }
        // Shared projects run only while the app is on screen, like sync.
        if !self.active {
            self.shares = Shares::default();
        } else if !self.data.settings.shares.is_empty() || !self.shares.is_empty() {
            let tracker = &mut self.tracker;
            let took = self.shares.tick(&mut self.data, Arc::new(|| {}), &mut |d| {
                tracker.stamp(d);
            });
            if took.data {
                self.tracker.stamp(&mut self.data);
                self.tracker.reset(&self.data);
            }
            changed |= took.data || took.settings;
        }
        if changed {
            if let Some(sync) = &mut self.sync {
                sync.publish(&self.data);
            }
            if let Some(cloud) = &mut self.cloud {
                cloud.publish(&self.data);
            }
            self.shares.publish(&self.data);
            self.calendar.publish(&self.data, Local::now().date_naive());
            if let Err(e) = self.store.save(&self.data) {
                self.note = Some(tf!("Could not save: {error}", error = e));
            }
        }
        // A file that came in: the screen shows it.
        let arrived = !self.files.take_arrived().is_empty();
        read | changed | arrived | self.calendar_tick()
    }

    fn row(&self, t: &Task, depth: u32, list_project: Option<&str>, today: NaiveDate) -> TaskRow {
        let d = &self.data;
        let (done, total) = d.subtask_progress(&t.id);
        let project = t.project_id.as_deref().and_then(|id| d.project(id));
        let show_project = project.is_some() && t.project_id.as_deref() != list_project;
        TaskRow {
            id: t.id.clone(),
            title: t.display_title().to_string(),
            is_note: t.is_note(),
            checked: t.is_checked,
            priority: t.priority.clamp(1, 4),
            due_label: due_label(t, today),
            overdue: !t.is_checked && t.due_date.is_some_and(|due| due < today),
            deadline_label: t.deadline.map(|day| ops::day_label(day, today)),
            project_name: if show_project {
                project.map(|p| p.name.clone()).unwrap_or_default()
            } else {
                String::new()
            },
            project_color: project.map(|p| p.color.clone()).unwrap_or_default(),
            tags: t.tags.clone(),
            assignee: t.assignee.clone(),
            depth,
            subtasks_done: done as u32,
            subtasks_total: total as u32,
            collapsed: t.collapsed,
            has_location: t.location.is_some(),
            recurring: t.is_recurring && t.recurrence_rule.is_some(),
            has_notes: !t.notes.trim().is_empty(),
            has_reminder: t.due_time.is_some() || !t.reminders.is_empty(),
            due_date: t.due_date.map(|d| d.format("%Y-%m-%d").to_string()),
            due_time: t.due_time.clone(),
            deadline: t.deadline.map(|d| d.format("%Y-%m-%d").to_string()),
            duration: t.duration,
            project_id: t.project_id.clone(),
            section_id: t.section_id.clone(),
            parent_id: t.parent_id.clone(),
            cancelled: t.cancelled,
            blocked_label: {
                let blockers: Vec<&str> = d.blockers(t).iter().map(|b| b.display_title()).collect();
                (!blockers.is_empty())
                    .then(|| tf!("Waits on: {tasks}", tasks = blockers.join(", ")))
            },
            start_label: t
                .start_date
                .filter(|_| t.not_started(today))
                .map(|day| tf!("Starts {day}", day = ops::day_label(day, today).to_lowercase())),
            spent_label: d.spent_label(t, chrono::Utc::now()),
            over_estimate: d.over_estimate(t, chrono::Utc::now()),
            timer_running: t.timer_started.is_some(),
        }
    }

    /// A task and, unless it is folded, its subtasks under it.
    fn rows_with_children(
        &self,
        t: &Task,
        depth: u32,
        list_project: Option<&str>,
        today: NaiveDate,
        show_completed: bool,
        out: &mut Vec<TaskRow>,
        seen: &mut HashSet<String>,
    ) {
        if !seen.insert(t.id.clone()) {
            return;
        }
        out.push(self.row(t, depth, list_project, today));
        if t.collapsed || depth > 8 {
            return;
        }
        let mut kids: Vec<&Task> = self
            .data
            .children(&t.id)
            .into_iter()
            .filter(|c| show_completed || !c.is_checked)
            .collect();
        kids.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        for kid in kids {
            self.rows_with_children(
                kid,
                depth + 1,
                list_project,
                today,
                show_completed,
                out,
                seen,
            );
        }
    }

    fn lists(&self) -> Vec<ListItem> {
        let d = &self.data;
        let today = ops::today();
        let smart = |id: &str, name: &str, view: View| ListItem {
            id: id.into(),
            name: name.into(),
            kind: "smart".into(),
            color: String::new(),
            count: d.count(&view, today) as u32,
        };
        let mut out = vec![
            smart("inbox", text("Inbox"), View::Inbox),
            smart("today", text("Today"), View::Today),
            smart("upcoming", text("Upcoming"), View::Upcoming),
            smart("someday", text("Someday"), View::Someday),
            ListItem {
                id: "logbook".into(),
                name: text("Logbook").into(),
                kind: "smart".into(),
                color: String::new(),
                count: 0,
            },
        ];
        for group in d.groups_sorted() {
            for p in d.projects_in(&group.id) {
                out.push(ListItem {
                    id: format!("project:{}", p.id),
                    name: p.name.clone(),
                    kind: "project".into(),
                    color: p.color.clone(),
                    count: d.count(&View::Project(p.id.clone()), today) as u32,
                });
            }
        }
        // Projects whose group is gone still show.
        let listed: HashSet<String> = out.iter().map(|l| l.id.clone()).collect();
        let mut loose: Vec<_> = d
            .projects
            .iter()
            .filter(|p| !p.archived && !listed.contains(&format!("project:{}", p.id)))
            .collect();
        loose.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
        for p in loose {
            out.push(ListItem {
                id: format!("project:{}", p.id),
                name: p.name.clone(),
                kind: "project".into(),
                color: p.color.clone(),
                count: d.count(&View::Project(p.id.clone()), today) as u32,
            });
        }
        // Archived projects come last, apart from the others.
        for p in d.archived_projects() {
            out.push(ListItem {
                id: format!("project:{}", p.id),
                name: p.name.clone(),
                kind: "archived".into(),
                color: p.color.clone(),
                count: 0,
            });
        }
        let mut filters: Vec<_> = d.filters.iter().collect();
        filters.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
        for f in filters {
            out.push(ListItem {
                id: format!("filter:{}", f.id),
                name: f.name.clone(),
                kind: "filter".into(),
                color: f.color.clone(),
                count: d.count(&View::Filter(f.id.clone()), today) as u32,
            });
        }
        for (tag, count) in d.tags() {
            out.push(ListItem {
                id: format!("tag:{tag}"),
                name: tag.clone(),
                kind: "tag".into(),
                color: String::new(),
                count: count as u32,
            });
        }
        out
    }

    fn tasks(&self, list_id: &str, show_completed: bool) -> Vec<TaskSection> {
        let today = ops::today();
        if list_id == "logbook" {
            return self.logbook(today);
        }
        let Some(view) = view_of(list_id) else {
            return Vec::new();
        };
        let (group, sort) = match &view {
            View::Inbox | View::Someday => (GroupBy::None, SortBy::Default),
            View::Project(_) => (GroupBy::Section, SortBy::Default),
            _ => (GroupBy::Date, SortBy::Default),
        };
        let list_project = match &view {
            View::Project(id) => Some(id.as_str()),
            _ => None,
        };
        let mut seen = HashSet::new();
        let groups = self.data.grouped(&view, group, sort, today, show_completed);
        let mut out = Vec::new();
        for g in groups {
            let mut rows = Vec::new();
            for id in &g.task_ids {
                if let Some(t) = self.data.task(id) {
                    self.rows_with_children(
                        t,
                        0,
                        list_project,
                        today,
                        show_completed,
                        &mut rows,
                        &mut seen,
                    );
                }
            }
            // Empty sections only matter on a desktop board.
            if rows.is_empty() {
                continue;
            }
            out.push(TaskSection {
                title: g.label,
                overdue: g.overdue,
                tasks: rows,
            });
        }
        out
    }

    /// Finished tasks, newest first, by the day they were finished.
    fn logbook(&self, today: NaiveDate) -> Vec<TaskSection> {
        let mut done: Vec<&Task> = self.data.tasks.iter().filter(|t| t.is_checked).collect();
        done.sort_by(|a, b| b.completed_at.cmp(&a.completed_at));
        let mut out: Vec<TaskSection> = Vec::new();
        for t in done.into_iter().take(300) {
            let day = t
                .completed_at
                .map(|at| at.with_timezone(&Local).date_naive());
            let title = day
                .map(|day| ops::day_label(day, today))
                .unwrap_or_else(|| text("Earlier").into());
            let row = self.row(t, 0, None, today);
            match out.last_mut() {
                Some(g) if g.title == title => g.tasks.push(row),
                _ => out.push(TaskSection {
                    title,
                    overdue: false,
                    tasks: vec![row],
                }),
            }
        }
        out
    }

    fn detail(&self, id: &str) -> Option<TaskDetail> {
        let d = &self.data;
        let t = d.task(id)?;
        let today = ops::today();
        let mut subtasks = Vec::new();
        let mut seen = HashSet::from([t.id.clone()]);
        let mut kids = d.children(&t.id);
        kids.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        for kid in kids {
            self.rows_with_children(
                kid,
                0,
                t.project_id.as_deref(),
                today,
                true,
                &mut subtasks,
                &mut seen,
            );
        }
        let reminders = if t.due_date.is_some() {
            let list: Vec<i32> = if t.reminders.is_empty() {
                vec![0]
            } else {
                t.reminders.clone()
            };
            list.into_iter()
                .map(|m| ReminderItem {
                    minutes: m,
                    label: ops::describe_reminder(m),
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(TaskDetail {
            id: t.id.clone(),
            title: t.title.clone(),
            notes: t.notes.clone(),
            checked: t.is_checked,
            priority: t.priority.clamp(1, 4),
            due_date: t.due_date.map(|day| day.format("%Y-%m-%d").to_string()),
            due_time: t.due_time.clone(),
            due_label: due_label(t, today),
            deadline: t.deadline.map(|day| day.format("%Y-%m-%d").to_string()),
            duration_label: t.duration.map(parser::format_duration),
            project_id: t.project_id.clone(),
            project_name: d.project_name(t.project_id.as_deref()),
            tags: t.tags.clone(),
            assignee: t.assignee.clone(),
            reminders,
            repeat: t
                .recurrence_rule
                .as_ref()
                .filter(|_| t.is_recurring)
                .map(recurrence::describe),
            repeat_from_due: t
                .recurrence_rule
                .as_ref()
                .is_some_and(|r| t.is_recurring && r.from_due_date),
            location: t.location.as_ref().map(Place::from),
            location_label: t.location.as_ref().map(|l| l.describe()),
            someday: t.someday,
            parent_id: t.parent_id.clone(),
            subtasks,
            cancelled: t.cancelled,
            start_date: t.start_date.map(|day| day.format("%Y-%m-%d").to_string()),
            start_label: t.start_date.map(|day| ops::day_label(day, today)),
            blocked_by: t
                .blocked_by
                .iter()
                .filter_map(|id| d.task(id))
                .map(link)
                .collect(),
            blocking: d.blocking(&t.id).into_iter().map(link).collect(),
            archived_project: d.is_archived(t.project_id.as_deref()),
            links: self.links_of(&t.id),
            backlinks: self.backlinks_of(&t.id),
            spent_label: d.spent_label(t, chrono::Utc::now()),
            over_estimate: d.over_estimate(t, chrono::Utc::now()),
            logged_minutes: t.time_spent,
            timer_started: t.timer_started.map(|at| at.timestamp()),
        })
    }
}

fn link(t: &Task) -> TaskLink {
    TaskLink {
        id: t.id.clone(),
        title: t.display_title().to_string(),
        done: t.is_checked,
    }
}

/// Cloud passphrases are at least 8 characters, as on the desktop.
fn passphrase_problem(passphrase: &str) -> Option<String> {
    (passphrase.trim().chars().count() < 8)
        .then(|| text("Use a passphrase of at least 8 characters.").to_string())
}

fn code_ok(code: &str) -> bool {
    net::normalise_code(code).len() >= 8
}

fn view_of(list_id: &str) -> Option<View> {
    Some(match list_id {
        "inbox" => View::Inbox,
        "today" => View::Today,
        "upcoming" => View::Upcoming,
        "someday" => View::Someday,
        _ => {
            let (kind, rest) = list_id.split_once(':')?;
            match kind {
                "project" => View::Project(rest.to_string()),
                "filter" => View::Filter(rest.to_string()),
                "tag" => View::Tag(rest.to_string()),
                "search" => View::Search(rest.to_string()),
                _ => return None,
            }
        }
    })
}

fn due_label(t: &Task, today: NaiveDate) -> Option<String> {
    let day = t.due_date?;
    let mut label = ops::day_label(day, today);
    if let Some(time) = &t.due_time {
        label.push(' ');
        label.push_str(&recurrence::format_time(time));
    }
    Some(label)
}

fn parse_day(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

fn epoch(at: NaiveDateTime) -> Option<i64> {
    Local
        .from_local_datetime(&at)
        .earliest()
        .map(|t| t.timestamp())
}

// ---------------------------------------------------------------------------
// The interface
// ---------------------------------------------------------------------------

/// The open data, shared by every screen of the app.
#[derive(uniffi::Object)]
pub struct Dolisty {
    state: Mutex<State>,
}

impl Dolisty {
    /// Open the data of a store (unlocked, when it is locked).
    pub(crate) fn open_store(store: Store, device_name: String, discovery: bool) -> Arc<Dolisty> {
        // The phone's language, when Dolisty has it (see `set_language`).
        dolisty::i18n::set("system");
        let (mut data, note) = store.load();

        let fresh = !store.unreadable() && !store.file().exists();
        if fresh || data.settings.sync.device_name == "This computer" {
            data.settings.sync.device_name = device_name;
        }
        // Phones show tasks compactly and remind at 9 by default.
        if fresh {
            data.settings.default_reminder_time = "09:00".into();
        }
        let tracker = Tracker::new(&data);
        let mut state = State {
            data,
            files: Files::with_limit(store.dir.clone(), FETCH_LIMIT),
            store,
            tracker,
            sync: None,
            cloud: None,
            calendar: Default::default(),
            shares: Shares::default(),
            pkce: None,
            history: History::default(),
            assistant_refs: Vec::new(),
            discovery,
            active: false,
            note,
        };
        if fresh {
            state.commit();
        }
        Arc::new(Dolisty {
            state: Mutex::new(state),
        })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // A panic in another call must not lock the app out of its data.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Change one task, then save. Returns whether the task was there.
    fn edit(&self, id: &str, field: &str, change: impl FnOnce(&mut Task)) -> bool {
        let mut s = self.lock();
        if s.data.task(id).is_none() {
            return false;
        }
        s.checkpoint(&tf!("Edit {field}", field = field));
        s.data.edit(id, field, change);
        s.commit();
        true
    }
}

#[uniffi::export]
impl Dolisty {
    /// Open (or start) the data in `dir`, the app's private files folder.
    /// `device_name` is how other computers see this phone; `discovery`
    /// turns on finding computers by broadcast.
    #[uniffi::constructor]
    pub fn open(dir: String, device_name: String, discovery: bool) -> Arc<Dolisty> {
        let store = Store::patient(PathBuf::from(dir), std::time::Duration::from_millis(500));
        Dolisty::open_store(store, device_name, discovery)
    }

    /// Use the language of `locale` ("sk-SK", "pt_BR", "system") for the
    /// text the core writes: dates, list names, repeat rules.
    pub fn set_language(&self, locale: String) {
        dolisty::i18n::set(&locale);
    }

    /// A message to show once, such as a data file that could not be read.
    pub fn take_note(&self) -> Option<String> {
        self.lock().note.take()
    }

    // -- Lists --------------------------------------------------------------

    pub fn lists(&self) -> Vec<ListItem> {
        self.lock().lists()
    }

    /// The tasks of a list (see [`ListItem::id`]; `search:<text>` searches).
    pub fn tasks(&self, list_id: String, show_completed: bool) -> Vec<TaskSection> {
        self.lock().tasks(&list_id, show_completed)
    }

    pub fn projects(&self) -> Vec<ProjectItem> {
        let s = self.lock();
        let mut out: Vec<ProjectItem> = s
            .data
            .projects
            .iter()
            .filter(|p| !p.archived)
            .map(|p| ProjectItem {
                id: p.id.clone(),
                name: p.name.clone(),
                color: p.color.clone(),
            })
            .collect();
        out.sort_by_key(|p| p.name.to_lowercase());
        out
    }

    pub fn add_project(&self, name: String) -> Option<String> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let mut s = self.lock();
        s.checkpoint(text("Add project"));
        let id = s
            .data
            .add_project(name, dolisty::core::model::DEFAULT_GROUP);
        s.commit();
        Some(id)
    }

    pub fn karma(&self) -> KarmaInfo {
        let s = self.lock();
        let k = karma::karma(&s.data, ops::today());
        let span = (k.level.next - k.level.floor).max(1) as f32;
        KarmaInfo {
            level: k.level.level,
            points: k.points,
            progress: ((k.points - k.level.floor) as f32 / span).clamp(0.0, 1.0),
            streak: k.streak,
            today: k.today,
        }
    }

    // -- Adding -------------------------------------------------------------

    /// What quick add reads in `text`, as short chips ("Tomorrow 9:00 AM",
    /// "P1", "#Work"), shown while typing or speaking.
    pub fn preview(&self, text: String) -> Vec<String> {
        let p = parser::parse(&text, ops::now());
        let today = ops::today();
        let mut chips = Vec::new();
        if let Some(day) = p.due_date {
            let mut label = ops::day_label(day, today);
            if let Some(time) = &p.due_time {
                label.push(' ');
                label.push_str(&recurrence::format_time(time));
            }
            chips.push(label);
        }
        if let Some(rule) = &p.rule {
            chips.push(recurrence::describe(rule));
        }
        if let Some(pr) = p.priority.filter(|p| *p < 4) {
            chips.push(format!("P{pr}"));
        }
        if let Some(project) = &p.project {
            chips.push(format!("#{project}"));
        }
        for tag in &p.tags {
            chips.push(format!("@{tag}"));
        }
        if let Some(day) = p.deadline {
            chips.push(tf!("Deadline {date}", date = ops::day_label(day, today)));
        }
        if let Some(minutes) = p.duration {
            chips.push(parser::format_duration(minutes));
        }
        if let Some(day) = p.start_date {
            chips.push(tf!("Starts {day}", day = ops::day_label(day, today).to_lowercase()));
        }
        chips
    }

    /// Add a task from quick-add text, in `list_id` (a project, Today, a tag
    /// …) unless the text says otherwise, or under `parent_id`.
    /// Returns the new task's id.
    pub fn add(&self, text: String, list_id: String, parent_id: Option<String>) -> Option<String> {
        let parsed = parser::parse(&text, ops::now());
        let mut ctx = AddContext {
            parent_id,
            ..AddContext::default()
        };
        match view_of(&list_id) {
            Some(View::Project(id)) => ctx.project_id = Some(id),
            Some(View::Today) => ctx.due_date = Some(ops::today()),
            Some(View::Tag(tag)) => ctx.tag = Some(tag),
            _ => {}
        }
        let mut s = self.lock();
        if ctx
            .project_id
            .as_deref()
            .is_some_and(|id| s.data.project(id).is_none())
        {
            ctx.project_id = None;
        }
        s.checkpoint(dolisty::i18n::t("Add task"));
        let Some(id) = s.data.add_parsed(parsed, &ctx) else {
            s.history.discard();
            return None;
        };
        if list_id == "someday" && ctx.parent_id.is_none() {
            if let Some(t) = s.data.task_mut(&id) {
                if t.due_date.is_none() {
                    t.someday = true;
                }
            }
        }
        s.commit();
        Some(id)
    }

    /// Text, a web page or an email shared from another app, added to the
    /// Inbox (see `dolisty::core::capture`). A subject or page title is the
    /// title as it is; without one the text's first line is read like quick
    /// add. The rest of the text and the link go to the notes.
    pub fn capture(
        &self,
        title: Option<String>,
        text: Option<String>,
        url: Option<String>,
    ) -> Option<String> {
        let c = dolisty::core::capture::Capture::from_parts(
            title.as_deref(),
            text.as_deref(),
            url.as_deref(),
        )?;
        let mut s = self.lock();
        s.checkpoint(dolisty::i18n::t("Save to Dolisty"));
        let Some(id) = c.add(&mut s.data, &AddContext::default(), ops::now()) else {
            s.history.discard();
            return None;
        };
        s.commit();
        Some(id)
    }

    // -- One task -----------------------------------------------------------

    pub fn task(&self, id: String) -> Option<TaskDetail> {
        self.lock().detail(&id)
    }

    pub fn toggle(&self, id: String) -> Toggled {
        let mut s = self.lock();
        s.checkpoint(text("Complete task"));
        let result = s.data.toggle(&id, ops::now());
        let today = ops::today();
        let next_due = result
            .next_id
            .as_deref()
            .and_then(|next| s.data.task(next))
            .and_then(|t| due_label(t, today));
        if result.completed {
            karma::unlock_new(&mut s.data, today);
        }
        s.commit();
        Toggled {
            completed: result.completed,
            next_due,
        }
    }

    /// Fold or unfold a task's subtasks in lists.
    pub fn toggle_collapsed(&self, id: String) {
        self.edit(&id, "collapsed", |t| t.collapsed = !t.collapsed);
    }

    /// Delete a task and its subtasks. Returns how many went.
    pub fn delete(&self, id: String) -> u32 {
        let mut s = self.lock();
        s.checkpoint(text("Delete task"));
        let n = s.data.delete_task(&id);
        if n > 0 {
            s.commit();
        } else {
            s.history.discard();
        }
        n as u32
    }

    pub fn duplicate(&self, id: String) -> Option<String> {
        let mut s = self.lock();
        s.checkpoint(text("Duplicate"));
        let Some(new) = s.data.duplicate_task(&id) else {
            s.history.discard();
            return None;
        };
        s.commit();
        Some(new)
    }

    pub fn set_title(&self, id: String, title: String) -> bool {
        let title = title.trim().to_string();
        if title.is_empty() {
            return false;
        }
        self.edit(&id, "title", |t| t.title = title)
    }

    pub fn set_notes(&self, id: String, notes: String) -> bool {
        self.edit(&id, "notes", |t| t.notes = notes)
    }

    pub fn set_priority(&self, id: String, priority: u8) -> bool {
        self.edit(&id, "priority", |t| t.priority = priority.clamp(1, 4))
    }

    /// `date` is `YYYY-MM-DD`, `time` is `HH:MM`; `None` clears them. A
    /// time without a date lands today.
    pub fn set_due(&self, id: String, date: Option<String>, time: Option<String>) -> bool {
        let date = date.as_deref().and_then(parse_day);
        let time = time.as_deref().and_then(recurrence::parse_time);
        let date = date.or(time.as_ref().map(|_| ops::today()));
        self.edit(&id, "dueDate", |t| {
            t.due_date = date;
            t.due_time = time;
            if date.is_some() {
                t.someday = false;
            }
        })
    }

    /// Read a typed date such as "tomorrow 9am" or "next friday". Returns
    /// whether it was understood.
    pub fn set_due_text(&self, id: String, text: String) -> bool {
        let p = parser::parse(&text, ops::now());
        if p.due_date.is_none() {
            return false;
        }
        self.edit(&id, "dueDate", |t| {
            t.due_date = p.due_date;
            t.due_time = p.due_time.clone();
            t.someday = false;
            if let Some(rule) = p.rule {
                t.is_recurring = true;
                t.recurrence_rule = Some(rule);
            }
        })
    }

    pub fn set_deadline(&self, id: String, date: Option<String>) -> bool {
        let date = date.as_deref().and_then(parse_day);
        self.edit(&id, "deadline", |t| t.deadline = date)
    }

    /// Move a repeating task on to its next date without ticking it off.
    /// Returns the new date in words ("Monday"), or `None` when it does not
    /// repeat or its repeat has ended.
    pub fn skip_occurrence(&self, id: String) -> Option<String> {
        let mut s = self.lock();
        let mut task = s.data.task(&id)?.clone();
        recurrence::skip(&mut task)?;
        s.checkpoint(&tf!("Edit {field}", field = "dueDate"));
        s.data.edit(&id, "dueDate", |t| {
            t.due_date = task.due_date;
            t.due_time = task.due_time.clone();
            t.deadline = task.deadline;
            t.start_date = task.start_date;
        });
        let label = s.data.task(&id).and_then(|t| due_label(t, ops::today()));
        s.commit();
        label
    }

    /// Whether the repeat counts from the due date (a fixed schedule, such
    /// as rent on the 1st) or from when the task is ticked off.
    pub fn set_repeat_from_due(&self, id: String, from_due: bool) -> bool {
        self.edit(&id, "recurrence", |t| {
            if let Some(rule) = t.recurrence_rule.as_mut() {
                rule.from_due_date = from_due;
            }
        })
    }

    /// The day the task starts (`YYYY-MM-DD`); until then the lists leave
    /// it out. `None` clears it.
    pub fn set_start(&self, id: String, date: Option<String>) -> bool {
        let date = date.as_deref().and_then(parse_day);
        self.edit(&id, "startDate", |t| t.start_date = date)
    }

    /// Close a task without doing it ("won't do"): it leaves the lists but
    /// earns no karma. Toggling it reopens it.
    pub fn cancel(&self, id: String) -> Toggled {
        let mut s = self.lock();
        s.checkpoint(text("Won't do"));
        let result = s.data.cancel(&id, ops::now());
        let today = ops::today();
        let next_due = result
            .next_id
            .as_deref()
            .and_then(|next| s.data.task(next))
            .and_then(|t| due_label(t, today));
        s.commit();
        Toggled {
            completed: false,
            next_due,
        }
    }

    /// Make `id` wait on `blocker`. Refuses itself and loops.
    pub fn add_blocker(&self, id: String, blocker: String) -> bool {
        let mut s = self.lock();
        if !s.data.can_block(&id, &blocker) {
            return false;
        }
        s.checkpoint(text("Blocked by"));
        if s.data.add_blocker(&id, &blocker) {
            s.commit();
            true
        } else {
            s.history.discard();
            false
        }
    }

    pub fn remove_blocker(&self, id: String, blocker: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(text("Blocked by"));
        if s.data.remove_blocker(&id, &blocker) {
            s.commit();
            true
        } else {
            s.history.discard();
            false
        }
    }

    /// Open tasks `id` could wait on, matching `query` (all when empty).
    pub fn blocker_candidates(&self, id: String, query: String) -> Vec<TaskLink> {
        let s = self.lock();
        s.data
            .blocker_candidates(&id, &query, 30)
            .into_iter()
            .map(link)
            .collect()
    }

    /// Put a finished project away (out of the drawer and the other lists,
    /// no reminders), or bring it back.
    pub fn archive_project(&self, id: String, archived: bool) -> bool {
        let mut s = self.lock();
        if s.data.project(&id).is_none_or(|p| p.archived == archived) {
            return false;
        }
        s.checkpoint(if archived {
            text("Archive project")
        } else {
            text("Unarchive project")
        });
        s.data.archive_project(&id, archived);
        s.commit();
        true
    }

    /// Whether a project is archived.
    pub fn project_archived(&self, id: String) -> bool {
        self.lock().data.is_archived(Some(&id))
    }

    /// "every week", "weekdays", "every monday and friday"; `None` or text
    /// that is not a repeat stops it repeating. Returns whether it repeats.
    pub fn set_repeat(&self, id: String, text: Option<String>) -> bool {
        let rule = text.as_deref().and_then(recurrence::parse_recurrence);
        let repeats = rule.is_some();
        let today = ops::today();
        self.edit(&id, "recurrence", |t| {
            t.is_recurring = repeats;
            if let (Some(rule), Some(time)) = (rule.clone(), t.due_time.clone()) {
                t.recurrence_rule = Some(dolisty::core::model::RecurrenceRule {
                    time: Some(time),
                    ..rule
                });
            } else {
                t.recurrence_rule = rule;
            }
            if let (true, None, Some(rule)) = (repeats, t.due_date, t.recurrence_rule.as_ref()) {
                t.due_date = Some(recurrence::first_on_or_after(rule, today));
            }
        }) && repeats
    }

    /// `None` moves it to the Inbox.
    pub fn set_project(&self, id: String, project_id: Option<String>) -> bool {
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        let project_id = project_id.filter(|p| s.data.project(p).is_some());
        s.checkpoint(text("Move task"));
        s.data.move_task(&id, project_id, None);
        s.commit();
        true
    }

    pub fn set_tags(&self, id: String, tags: Vec<String>) -> bool {
        let mut clean: Vec<String> = Vec::new();
        for tag in tags {
            let tag = tag.trim().trim_start_matches('@').trim().to_string();
            if !tag.is_empty() && !clean.contains(&tag) {
                clean.push(tag);
            }
        }
        self.edit(&id, "tags", |t| t.tags = clean)
    }

    pub fn set_someday(&self, id: String, someday: bool) -> bool {
        self.edit(&id, "someday", |t| t.someday = someday)
    }

    /// Add a reminder from "10m", "1h", "1 day", "0". Returns whether it was
    /// understood.
    pub fn add_reminder(&self, id: String, text: String) -> bool {
        let Some(before) = ops::parse_reminder(&text) else {
            return false;
        };
        self.add_reminder_minutes(id, before)
    }

    pub fn add_reminder_minutes(&self, id: String, minutes: i32) -> bool {
        let minutes = minutes.clamp(0, 60 * 24 * 30);
        self.edit(&id, "reminders", |t| {
            // The reminder at the due time was implied; keep it.
            if t.reminders.is_empty() && minutes != 0 {
                t.reminders.push(0);
            }
            if !t.reminders.contains(&minutes) {
                t.reminders.push(minutes);
                t.reminders.sort_unstable_by(|a, b| b.cmp(a));
            }
        })
    }

    pub fn remove_reminder(&self, id: String, minutes: i32) -> bool {
        self.edit(&id, "reminders", |t| {
            if t.reminders.is_empty() {
                t.reminders.push(0);
            }
            t.reminders.retain(|m| *m != minutes);
            // No reminders left at all: remind at no time, not the default.
            if t.reminders.is_empty() {
                t.due_time = None;
            }
        })
    }

    /// Set or clear the place a task reminds at.
    pub fn set_location(&self, id: String, place: Option<Place>) -> bool {
        let place = place.map(LocationReminder::from);
        self.edit(&id, "location", |t| t.location = place)
    }

    /// Whether any task other than `except_id` already has a location
    /// reminder: the apps ask for location access when the first one is set.
    pub fn has_location_reminders(&self, except_id: Option<String>) -> bool {
        let s = self.lock();
        s.data
            .tasks
            .iter()
            .any(|t| t.location.is_some() && Some(&t.id) != except_id.as_ref())
    }

    /// Places the user picked before, newest first, for picking again.
    pub fn recent_places(&self) -> Vec<Place> {
        let s = self.lock();
        let mut tasks: Vec<&Task> = s
            .data
            .tasks
            .iter()
            .filter(|t| t.location.is_some())
            .collect();
        tasks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let mut out: Vec<Place> = Vec::new();
        for t in tasks {
            let p = Place::from(t.location.as_ref().unwrap());
            let near = |q: &Place| {
                (q.latitude - p.latitude).abs() < 0.0005
                    && (q.longitude - p.longitude).abs() < 0.0005
            };
            if !out.iter().any(near) {
                out.push(p);
            }
            if out.len() >= 8 {
                break;
            }
        }
        out
    }

    // -- Reminders ------------------------------------------------------------

    /// Reminders from now to `hours` ahead, soonest first, at most `limit`
    /// (iOS keeps 64 pending notifications per app).
    pub fn alarms(&self, hours: u32, limit: u32) -> Vec<Alarm> {
        let s = self.lock();
        if !s.data.settings.notifications {
            return Vec::new();
        }
        let now = ops::now();
        let until = now + Duration::hours(hours as i64);
        s.data
            .reminder_times(now, until)
            .into_iter()
            .filter_map(|(task_id, key, at)| {
                let t = s.data.task(&task_id)?;
                // Said as on the day it shows ("Today 10:30"), not as
                // seen from the day it was scheduled.
                let mut body = due_label(t, at.date()).unwrap_or_default();
                let project = s.data.project_name(t.project_id.as_deref());
                if t.project_id.is_some() {
                    body = format!("{body} · {project}");
                }
                Some(Alarm {
                    key,
                    task_id,
                    title: t.display_title().to_string(),
                    body,
                    at_epoch: epoch(at)?,
                })
            })
            .take(limit as usize)
            .collect()
    }

    /// Open tasks with a location reminder.
    pub fn geofences(&self) -> Vec<Geofence> {
        let s = self.lock();
        s.data
            .tasks
            .iter()
            .filter(|t| !t.is_checked)
            .filter_map(|t| {
                let l = t.location.as_ref()?;
                Some(Geofence {
                    task_id: t.id.clone(),
                    title: t.display_title().to_string(),
                    body: l.describe(),
                    place: Place::from(l),
                })
            })
            .collect()
    }

    pub fn preferences(&self) -> Preferences {
        let s = self.lock();
        let st = &s.data.settings;
        Preferences {
            notifications: st.notifications,
            skip_done_reminders: st.skip_done_reminders,
            default_reminder_time: st.default_reminder_time.clone(),
            show_completed: st.show_completed,
            game_mode: st.game_mode,
            first_day_of_week: st.first_day_of_week,
        }
    }

    pub fn set_preferences(&self, prefs: Preferences) {
        let mut s = self.lock();
        let st = &mut s.data.settings;
        st.notifications = prefs.notifications;
        st.skip_done_reminders = prefs.skip_done_reminders;
        st.default_reminder_time =
            recurrence::parse_time(&prefs.default_reminder_time).unwrap_or_default();
        st.show_completed = prefs.show_completed;
        st.game_mode = prefs.game_mode;
        st.first_day_of_week = prefs.first_day_of_week.min(1);
        s.commit();
    }

    // -- Sync -----------------------------------------------------------------

    /// Call when the app comes on screen (`true`) or leaves it. Sync runs
    /// only while it is on screen.
    pub fn set_active(&self, active: bool) {
        let mut s = self.lock();
        s.active = active;
        s.tick();
    }

    /// Call every second or two while on screen: starts or stops sync as
    /// wanted and takes in what other computers sent. Returns whether the
    /// data changed, so the screen should reload.
    pub fn tick(&self) -> bool {
        self.lock().tick()
    }

    /// Restart sync, so it reaches every computer again now.
    pub fn sync_now(&self) {
        let mut s = self.lock();
        s.sync = None;
        s.tick();
    }

    pub fn sync_info(&self) -> SyncInfo {
        let s = self.lock();
        let st = &s.data.settings.sync;
        let status = s.sync.as_ref().map(|x| x.status());
        SyncInfo {
            enabled: st.enabled,
            code: st.code.clone(),
            code_ok: code_ok(&st.code),
            device_name: st.device_name.clone(),
            peers: st.peers.clone(),
            running: s.sync.is_some(),
            port: status.as_ref().and_then(|x| x.port),
            address: net::local_address().map(|ip| ip.to_string()),
            devices: status
                .as_ref()
                .map(|x| {
                    x.peers
                        .iter()
                        .map(|p| SyncPeer {
                            name: if p.name.is_empty() {
                                p.addr.clone()
                            } else {
                                p.name.clone()
                            },
                            address: p.addr.clone(),
                            last_sync: p
                                .last_sync
                                .map(|at| tf!("Synced {time}", time = at.format("%-H:%M"))),
                            error: p.error.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            error: status.and_then(|x| x.error),
        }
    }

    pub fn set_sync(&self, enabled: bool, code: String, device_name: String, peers: Vec<String>) {
        let mut s = self.lock();
        let st = &mut s.data.settings.sync;
        st.enabled = enabled;
        st.code = code.trim().to_string();
        if !device_name.trim().is_empty() {
            st.device_name = device_name.trim().to_string();
        }
        st.peers = peers
            .into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect();
        s.commit();
        s.tick();
    }

    /// A new, strong sync code to type on the other computers.
    pub fn new_sync_code(&self) -> String {
        net::new_code()
    }

    // -- Cloud sync -------------------------------------------------------------

    pub fn cloud_info(&self) -> CloudInfo {
        let s = self.lock();
        let c = &s.data.settings.cloud;
        let status = s.cloud.as_ref().map(|x| x.status()).unwrap_or_default();
        CloudInfo {
            enabled: c.enabled,
            provider: c.provider.clone(),
            webdav_url: c.webdav_url.clone(),
            webdav_user: c.webdav_user.clone(),
            running: s.cloud.is_some(),
            busy: status.busy,
            last_sync: status
                .last_sync
                .map(|at| tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))),
            error: status.error,
            wrong_passphrase: status.wrong_passphrase,
            signed_out: status.signed_out,
            dropbox_app_key: c.dropbox_app_key.clone(),
        }
    }

    /// Sign in to Dropbox through the person's own Dropbox app from now on
    /// (empty: Dolisty's), for when Dolisty's app cannot link more people.
    /// Only before signing in: a sign-in belongs to the app it was made
    /// with. Returns an error to show, or `None`.
    pub fn set_dropbox_app_key(&self, key: String) -> Option<String> {
        let key = key.trim().to_string();
        if !cloud::dropbox_key_ok(&key) {
            return Some(
                text("That does not look like an App key: it is letters and digits, like 1a2b3c4d5e6f7g8.")
                    .into(),
            );
        }
        let mut s = self.lock();
        let c = &s.data.settings.cloud;
        if c.enabled && !c.dropbox_token.is_empty() && c.dropbox_app_key != key {
            return Some(
                text("Turn cloud sync off first, then sign in with the other app.").into(),
            );
        }
        s.data.settings.cloud.dropbox_app_key = key;
        s.commit();
        None
    }

    /// The steps for making a Dropbox app of one's own, for the phone and
    /// Mac apps (they need no redirect address: Dropbox shows a code).
    pub fn own_dropbox_app_steps(&self) -> Vec<String> {
        [
            "1. In the Dropbox App Console, choose Create app, then Scoped access and App folder. Name it anything without the word Dropbox, for example \"Dolisty sync\" and your name.",
            "2. On the Permissions tab, tick files.content.read and files.content.write, then Submit.",
            "3. Leave Allow public clients on. This app needs no redirect address; the web app needs its own page's address under OAuth 2 Redirect URIs.",
            "4. Copy the App key from the Settings tab here (never the App secret). Use the same key on every device: each Dropbox app has its own folder, so devices on different apps do not see each other.",
        ]
        .into_iter()
        .map(|step| text(step).to_string())
        .collect()
    }

    /// The Dropbox page to open for signing in. Dropbox then shows a code
    /// to paste into [`Dolisty::dropbox_finish`].
    pub fn dropbox_sign_in_url(&self) -> String {
        let mut s = self.lock();
        let pkce = Pkce::with_key(&s.data.settings.cloud.dropbox_app_key);
        let url = pkce.dropbox_url(None);
        s.pkce = Some(pkce);
        url
    }

    /// Finish the Dropbox sign-in with the code Dropbox showed, and turn
    /// cloud sync on with `passphrase`. Talks to Dropbox: call it off the
    /// main thread. Returns an error to show, or `None` when it worked.
    pub fn dropbox_finish(&self, code: String, passphrase: String) -> Option<String> {
        if let Some(e) = passphrase_problem(&passphrase) {
            return Some(e);
        }
        let Some(pkce) = self.lock().pkce.clone() else {
            return Some(text("The Dropbox sign-in did not match; try again.").into());
        };
        let app_key = pkce.app_key.clone();
        match pollster::block_on(cloud::dropbox_sign_in(code, pkce, None)) {
            Ok(token) => {
                let mut s = self.lock();
                s.pkce = None;
                s.data.settings.cloud = CloudSettings {
                    enabled: true,
                    provider: "dropbox".into(),
                    passphrase: passphrase.trim().to_string(),
                    dropbox_token: token,
                    dropbox_app_key: app_key,
                    ..CloudSettings::default()
                };
                s.commit();
                s.tick();
                None
            }
            Err(e) => Some(e),
        }
    }

    /// Check the WebDAV folder and turn cloud sync on with it. Talks to the
    /// server: call it off the main thread. Returns an error, or `None`.
    pub fn webdav_connect(
        &self,
        url: String,
        user: String,
        password: String,
        passphrase: String,
    ) -> Option<String> {
        if let Some(e) = passphrase_problem(&passphrase) {
            return Some(e);
        }
        let url = url.trim().to_string();
        let user = user.trim().to_string();
        if let Err(e) = pollster::block_on(cloud::webdav_check(
            url.clone(),
            user.clone(),
            password.clone(),
        )) {
            return Some(e);
        }
        let mut s = self.lock();
        s.data.settings.cloud = CloudSettings {
            enabled: true,
            provider: "webdav".into(),
            passphrase: passphrase.trim().to_string(),
            webdav_url: url,
            webdav_user: user,
            webdav_password: password,
            dropbox_app_key: s.data.settings.cloud.dropbox_app_key.clone(),
            ..CloudSettings::default()
        };
        s.commit();
        s.tick();
        None
    }

    /// Use another passphrase (the one the other devices use).
    pub fn set_cloud_passphrase(&self, passphrase: String) -> Option<String> {
        if let Some(e) = passphrase_problem(&passphrase) {
            return Some(e);
        }
        let mut s = self.lock();
        s.data.settings.cloud.passphrase = passphrase.trim().to_string();
        s.commit();
        s.tick();
        None
    }

    /// Look for changes in the storage now.
    pub fn cloud_sync_now(&self) {
        let mut s = self.lock();
        s.tick();
        if let Some(c) = &s.cloud {
            c.poke();
        }
    }

    /// Turn cloud sync off, forget the sign-in, and let Dropbox know.
    pub fn cloud_sign_out(&self) {
        let token = {
            let mut s = self.lock();
            let c = std::mem::take(&mut s.data.settings.cloud);
            s.data.settings.cloud.provider = c.provider;
            s.data.settings.cloud.webdav_url = c.webdav_url;
            s.data.settings.cloud.webdav_user = c.webdav_user;
            s.data.settings.cloud.dropbox_app_key = c.dropbox_app_key.clone();
            s.cloud = None;
            s.commit();
            (c.dropbox_token, c.dropbox_app_key)
        };
        let (token, app_key) = token;
        if !token.is_empty() {
            cloud::spawn(cloud::dropbox_sign_out(token, app_key));
        }
    }

    // -- Backups ----------------------------------------------------------------

    pub fn export_json(&self) -> String {
        dolisty::core::store::export_json(&self.lock().data)
    }

    /// Bring in a Dolisty or old 2DoListy JSON backup. Returns what happened.
    pub fn import_json(&self, text: String) -> String {
        let mut s = self.lock();
        s.checkpoint(dolisty::i18n::t("Import"));
        match dolisty::core::store::import_json(&mut s.data, &text) {
            Ok(got) => {
                s.commit();
                format!("{got:?}")
            }
            Err(e) => e,
        }
    }
}

#[cfg(test)]
mod tests;
