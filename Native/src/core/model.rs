//! The data Dolisty keeps: tasks, projects, groups, sections, the action log
//! and the settings. Field names follow the JSON the Svelte app exported, so
//! an old `todolist_backup_*.json` imports without conversion.

use chrono::{DateTime, Local, NaiveDate, Utc};
use serde::{Deserialize, Deserializer, Serialize};

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// `null` in old exports means "not set".
fn null_default<'de, D: Deserializer<'de>, T: Default + Deserialize<'de>>(
    d: D,
) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// A calendar day. Old exports hold a full JavaScript timestamp (local
/// midnight written in UTC); new files hold `YYYY-MM-DD`.
pub fn parse_day(s: &str) -> Option<NaiveDate> {
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Some(d);
    }
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|t| t.with_timezone(&Local).date_naive())
}

fn flex_day<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NaiveDate>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(match v {
        Some(serde_json::Value::String(s)) => parse_day(&s),
        Some(serde_json::Value::Number(n)) => n
            .as_i64()
            .and_then(DateTime::<Utc>::from_timestamp_millis)
            .map(|t| t.with_timezone(&Local).date_naive()),
        _ => None,
    })
}

pub(crate) fn flex_time<'de, D: Deserializer<'de>>(d: D) -> Result<DateTime<Utc>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(match v {
        Some(serde_json::Value::String(s)) => DateTime::parse_from_rfc3339(&s)
            .map(|t| t.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now()),
        Some(serde_json::Value::Number(n)) => n
            .as_i64()
            .and_then(DateTime::<Utc>::from_timestamp_millis)
            .unwrap_or_else(Utc::now),
        _ => Utc::now(),
    })
}

fn flex_time_opt<'de, D: Deserializer<'de>>(d: D) -> Result<Option<DateTime<Utc>>, D::Error> {
    let v = Option::<serde_json::Value>::deserialize(d)?;
    Ok(match v {
        Some(serde_json::Value::String(s)) => DateTime::parse_from_rfc3339(&s)
            .ok()
            .map(|t| t.with_timezone(&Utc)),
        Some(serde_json::Value::Number(n)) => {
            n.as_i64().and_then(DateTime::<Utc>::from_timestamp_millis)
        }
        _ => None,
    })
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    Hourly,
    #[default]
    Daily,
    Weekly,
    Monthly,
    Yearly,
    Weekdays,
    Custom,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Hours,
    Days,
    Weeks,
    Months,
    Years,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RecurrenceRule {
    pub frequency: Frequency,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_unit: Option<Unit>,
    /// 0 = Sunday … 6 = Saturday.
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub days_of_week: Vec<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_of_month: Option<u8>,
    #[serde(deserialize_with = "flex_day", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<NaiveDate>,
    /// `HH:MM`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Monthly, with one day in `days_of_week`: which of that weekday in the
    /// month, 1 to 5, or -1 for the last ("2nd Tuesday", "last Friday").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_of_month: Option<i8>,
    /// Monthly: the nth workday (Monday to Friday) of the month, 1 to 23, or
    /// -1 for the last ("last workday").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workday_of_month: Option<i8>,
    /// Count the next date from the due date, a fixed schedule, rather than
    /// from the day the task is ticked off.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub from_due_date: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Comment {
    pub id: String,
    pub text: String,
    #[serde(deserialize_with = "flex_time")]
    pub created_at: DateTime<Utc>,
    pub author: String,
}

impl Default for Comment {
    fn default() -> Self {
        Comment {
            id: new_id(),
            text: String::new(),
            created_at: Utc::now(),
            author: "User".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct NodeData {
    pub id: String,
    pub title: String,
    pub content: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_main: bool,
    pub color: String,
    /// Set on nodes that mirror a subtask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_task_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct NodeConnection {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct NodeLayout {
    pub nodes: Vec<NodeData>,
    pub connections: Vec<NodeConnection>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub notes: String,
    pub is_checked: bool,
    /// 1 (highest) to 4 (none).
    pub priority: u8,
    pub is_recurring: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_rule: Option<RecurrenceRule>,
    #[serde(deserialize_with = "flex_day", skip_serializing_if = "Option::is_none")]
    pub due_date: Option<NaiveDate>,
    /// `HH:MM`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_time: Option<String>,
    pub kanban_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub created_date: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub tags: Vec<String>,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub attachments: Vec<String>,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub comments: Vec<Comment>,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_task_id: Option<String>,
    #[serde(rename = "_nodeLayout", skip_serializing_if = "Option::is_none")]
    pub node_layout: Option<NodeLayout>,
    #[serde(
        deserialize_with = "flex_time_opt",
        skip_serializing_if = "Option::is_none"
    )]
    pub completed_at: Option<DateTime<Utc>>,
    /// Subtasks hidden in the list.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub collapsed: bool,
    /// The day it must be done by, apart from the day it is planned for.
    #[serde(deserialize_with = "flex_day", skip_serializing_if = "Option::is_none")]
    pub deadline: Option<NaiveDate>,
    /// How long it takes, in minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u32>,
    /// Reminders, in minutes before the due time (0 is at the due time).
    /// Empty means the default: at the due time.
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub reminders: Vec<i32>,
    /// Parked for some day: kept out of the Inbox until it is planned.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub someday: bool,
    /// Remind on arriving at, or leaving, a place. Set on a phone; the
    /// desktop keeps it and shows it, but cannot tell where you are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<LocationReminder>,
    /// Who it is for, by name, in a shared project (typed as `+Anna`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// The day it starts: until then it stays out of the lists (typed as
    /// `start:monday`).
    #[serde(deserialize_with = "flex_day", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<NaiveDate>,
    /// Tasks that must be done first, by id.
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub blocked_by: Vec<String>,
    /// Closed without doing it ("won't do"). A cancelled task is also
    /// ticked off, so it leaves the lists, but it earns no karma and does
    /// not count as completed in Statistics.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
    /// Minutes logged on it by hand or with its timer (focus sessions for
    /// it count on top, see `core::timer`).
    #[serde(skip_serializing_if = "is_zero")]
    pub time_spent: u32,
    /// When its timer was started, while it runs.
    #[serde(
        deserialize_with = "flex_time_opt",
        skip_serializing_if = "Option::is_none"
    )]
    pub timer_started: Option<DateTime<Utc>>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A place a task reminds you at.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LocationReminder {
    /// What the place is called, such as "Home" or an address.
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    /// How close counts as there, in metres.
    pub radius: f64,
    /// Remind on leaving instead of on arriving.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub on_leave: bool,
}

impl Default for LocationReminder {
    fn default() -> Self {
        LocationReminder {
            name: String::new(),
            latitude: 0.0,
            longitude: 0.0,
            radius: 150.0,
            on_leave: false,
        }
    }
}

impl LocationReminder {
    /// Metres from here to a point, along the Earth's surface.
    pub fn distance_to(&self, latitude: f64, longitude: f64) -> f64 {
        let r = 6_371_000.0;
        let (p1, p2) = (self.latitude.to_radians(), latitude.to_radians());
        let dp = p2 - p1;
        let dl = (longitude - self.longitude).to_radians();
        let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
        2.0 * r * a.sqrt().asin()
    }

    /// "Arriving at Home", "Leaving Work".
    pub fn describe(&self) -> String {
        let place = if self.name.trim().is_empty() {
            format!("{:.4}, {:.4}", self.latitude, self.longitude)
        } else {
            self.name.trim().to_string()
        };
        if self.on_leave {
            crate::tf!("Leaving {place}", place = place)
        } else {
            crate::tf!("Arriving at {place}", place = place)
        }
    }
}

impl Default for Task {
    fn default() -> Self {
        let now = Utc::now();
        Task {
            id: new_id(),
            title: String::new(),
            notes: String::new(),
            is_checked: false,
            priority: 4,
            is_recurring: false,
            recurrence_rule: None,
            due_date: None,
            due_time: None,
            kanban_order: now.timestamp_millis() as f64,
            created_date: now,
            project_id: None,
            section_id: None,
            parent_id: None,
            tags: Vec::new(),
            attachments: Vec::new(),
            comments: Vec::new(),
            updated_at: now,
            original_task_id: None,
            node_layout: None,
            completed_at: None,
            collapsed: false,
            deadline: None,
            duration: None,
            reminders: Vec::new(),
            someday: false,
            location: None,
            assignee: None,
            start_date: None,
            blocked_by: Vec::new(),
            cancelled: false,
            time_spent: 0,
            timer_started: None,
        }
    }
}

impl Task {
    pub fn new(title: &str) -> Task {
        Task {
            title: title.to_string(),
            ..Task::default()
        }
    }
    /// A title that starts with `!` is a note: plain text without a checkbox.
    pub fn is_note(&self) -> bool {
        self.title.starts_with('!')
    }
    pub fn display_title(&self) -> &str {
        self.title
            .strip_prefix('!')
            .map(str::trim_start)
            .unwrap_or(&self.title)
    }
    /// Whether its start date is still ahead, so the lists leave it out.
    pub fn not_started(&self, today: NaiveDate) -> bool {
        !self.is_checked && self.start_date.is_some_and(|d| d > today)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub color: String,
    /// `list` or `board`.
    pub view_style: String,
    pub is_favorite: bool,
    /// The project group this project sits in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    pub sort_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
    /// The people who share it, by name (see `core::share`). Empty for a
    /// project only you use.
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub members: Vec<String>,
    /// Put away when finished: out of the sidebar and of every list but
    /// its own, and its tasks no longer remind.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
}

impl Default for Project {
    fn default() -> Self {
        let now = Utc::now();
        Project {
            id: new_id(),
            name: String::new(),
            color: "#6B6163".into(),
            view_style: "list".into(),
            is_favorite: false,
            parent_id: None,
            sort_order: now.timestamp_millis() as f64,
            updated_at: now,
            members: Vec::new(),
            archived: false,
        }
    }
}

pub const DEFAULT_GROUP: &str = "default";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectGroup {
    pub id: String,
    pub name: String,
    pub is_collapsed: bool,
    pub sort_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for ProjectGroup {
    fn default() -> Self {
        let now = Utc::now();
        ProjectGroup {
            id: new_id(),
            name: String::new(),
            is_collapsed: false,
            sort_order: now.timestamp_millis() as f64,
            updated_at: now,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Section {
    pub id: String,
    pub name: String,
    pub project_id: String,
    pub sort_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for Section {
    fn default() -> Self {
        let now = Utc::now();
        Section {
            id: new_id(),
            name: String::new(),
            project_id: String::new(),
            sort_order: now.timestamp_millis() as f64,
            updated_at: now,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ActionLog {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    /// created, completed, uncompleted, deleted, restored, updated, renamed,
    /// moved, undo, redo.
    pub action_type: String,
    #[serde(deserialize_with = "flex_time")]
    pub timestamp: DateTime<Utc>,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub task_name: String,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub project_name: String,
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "String::is_empty"
    )]
    pub field_changed: String,
}

impl Default for ActionLog {
    fn default() -> Self {
        ActionLog {
            id: new_id(),
            task_id: None,
            project_id: None,
            action_type: String::new(),
            timestamp: Utc::now(),
            task_name: String::new(),
            project_name: String::new(),
            field_changed: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AutoExport {
    pub enabled: bool,
    pub interval_minutes: u32,
    pub folder: String,
    pub on_exit: bool,
    /// Days with a backup that are kept.
    pub keep: u32,
    /// Encrypt them. Then nothing is written without the password, also
    /// when it got lost.
    pub encrypt: bool,
    pub password: String,
}

impl Default for AutoExport {
    fn default() -> Self {
        AutoExport {
            enabled: false,
            interval_minutes: 30,
            folder: String::new(),
            on_exit: false,
            keep: 5,
            encrypt: false,
            password: String::new(),
        }
    }
}

/// The colours a project can take, in rows of five: warm, green, blue,
/// purple and pink, then earthy and neutral.
pub const PROJECT_COLOURS: [&str; 20] = [
    "#E8321F", "#E07B00", "#F2B705", "#7CB518", "#1E9E6A", //
    "#0F8B8D", "#2BB3C0", "#5B8DEF", "#2468D8", "#1F3A93", //
    "#6D4AE8", "#9B59B6", "#C2378A", "#E85D8A", "#F28B82", //
    "#8D5524", "#B08968", "#6B6163", "#95A5A6", "#2F3640",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The interface language: `system`, or a code from `i18n::LANGS`.
    pub language: String,
    /// `system`, or a theme id from `ui::theme`.
    pub theme: String,
    /// The light and dark theme picked last: the light/dark switch and
    /// `system` move between these two.
    pub last_light_theme: String,
    pub last_dark_theme: String,
    /// A picture behind the pages: its stored name (see
    /// `Store::keep_background`). Empty: none. Kept on this device.
    pub background: String,
    /// How strongly the picture shows, in percent.
    pub background_strength: u8,
    /// `small`, `medium`, `large`: the text size of the phone apps, and of
    /// the desktop up to 0.9.1 (see `interface_zoom`).
    pub font_size: String,
    /// The size of everything in the desktop and web app, in percent (50 to
    /// 300). 0: not picked yet, as `font_size` had it.
    pub interface_zoom: u32,
    /// An installed font for the interface on the desktop. Empty: Dolisty's
    /// own fonts.
    pub interface_font: String,
    /// The fonts picked last, newest first.
    pub recent_fonts: Vec<String>,
    /// Smooth letters: `system`, `on` (stems on whole pixels) or `off` (no
    /// grey edges).
    pub smooth_font: String,
    pub compact_mode: bool,
    pub keyboard_hints: bool,
    pub game_mode: bool,
    pub sparkles: bool,
    /// Off stops everything that moves. On follows the system's own
    /// setting, unless `animations_always` is set too.
    pub animations: bool,
    pub animations_always: bool,
    pub confirm_delete: bool,
    pub notifications: bool,
    /// How a reminder window closes: `timeout` (after 8 seconds) or `manual`.
    pub notification_mode: String,
    /// Play a tone when a reminder appears.
    pub notification_sound: bool,
    /// Leave out the reminders of tasks completed before their time: they
    /// do not come, and ones already handed to the system are taken back.
    /// Off: a task reminds at its time even when it was done already.
    pub skip_done_reminders: bool,
    /// Windows: reminders as Windows notifications, handed to Windows ahead
    /// of time so they come with Dolisty closed, instead of Dolisty's own
    /// window. Linux: as notifications of the desktop, while Dolisty runs.
    pub system_notifications: bool,
    /// Play a short tone when a task is completed.
    pub completion_sound: bool,
    /// `list`, `board` or `calendar`.
    pub default_view: String,
    /// `default`, `date`, `project`, `section`, `priority`, `name`: the
    /// order of pages that have not picked their own (see `view_prefs`).
    pub default_sort: String,
    /// `date`, `project`, `section`, `priority`, `name`, `none`.
    pub default_group_by: String,
    /// 0 = Sunday, 1 = Monday.
    pub first_day_of_week: u8,
    /// Minutes a task snaps to when it is moved or stretched in the
    /// calendar's week view: 5, 10, 15, 30 or 60.
    pub calendar_snap_minutes: u32,
    /// What colours tasks in the list, board, calendar, matrix and
    /// timeline: `project` or `priority`. (Named for the calendar, where
    /// the switch started.)
    pub calendar_colour: String,
    pub show_completed: bool,
    pub sidebar_open: bool,
    pub auto_export: AutoExport,
    /// `HH:MM`: when tasks with a date but no time remind. Empty is off.
    pub default_reminder_time: String,
    /// Focus timer lengths, in minutes.
    pub focus_minutes: u32,
    pub break_minutes: u32,
    /// The global quick-add shortcut, such as `Ctrl+Alt+Space`. Empty is off.
    pub global_hotkey: String,
    /// Changed keyboard shortcuts by command (see `ui::commands`), such as
    /// `"today": "Ctrl+1"`; empty text is no shortcut.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub shortcuts: std::collections::BTreeMap<String, String>,
    /// Closing the window keeps Dolisty running in the tray.
    pub close_to_tray: bool,
    /// Keep an .ics copy of dated tasks in this file. Empty is off.
    pub ics_export: String,
    /// .ics files whose events show in the calendar.
    pub calendar_files: Vec<String>,
    /// Offer "Plan my day" on the first start of each day.
    pub plan_day_prompt: bool,
    /// The day "Plan my day" was last offered.
    pub plan_day_last: String,
    /// The weekly review's day: 0 = Sunday … 6 = Saturday.
    pub review_day: u8,
    /// `YYYY-MM-DD`: when the weekly review was last finished. Empty: never.
    pub last_review: String,
    /// App lock: minutes away (the window hidden or left alone, the phone
    /// app in the background) before the passcode is asked for again.
    /// 0 is at once. Kept on this device.
    pub lock_after_minutes: u32,
    pub sync: SyncSettings,
    pub assistant: AssistantSettings,
    pub cloud: CloudSettings,
    /// Your name, as the people you share projects with see it: on tasks
    /// assigned to you and on your comments. Empty: not set yet.
    pub your_name: String,
    /// Projects shared through a folder on a WebDAV server (see
    /// `core::share`). The sign-ins stay on this device.
    pub shares: Vec<ShareSettings>,
    /// Claude's access through `dolisty mcp` (see `crate::mcp`).
    pub mcp: McpSettings,
    /// Calendar views kept in step with a calendar, both ways: on a CalDAV
    /// server (iCloud, Google, Fastmail, Nextcloud…) or in a live .ics file
    /// (see `core::caldav`). One entry per calendar.
    pub calendar_syncs: Vec<CalDavSettings>,
    /// Events in synced calendars become tasks, and every dated task is an
    /// event (all-day when it has no time). Off: other apps' events show
    /// beside the tasks, greyed.
    pub calendar_events_as_tasks: bool,
    /// Calendar sync with a server (Google, CalDAV) keeps only the tasks
    /// and events from this many days back…
    pub calendar_days_back: u32,
    /// …to this many days ahead in step; the rest of the calendar is left
    /// as it is.
    pub calendar_days_ahead: u32,
    /// Edits wait this many seconds (counted from the last edit) before
    /// they go to the calendar server, so a burst of edits is sent once.
    /// Whatever waits is sent when Dolisty closes.
    pub calendar_send_delay: u32,
    /// The web app: a relay that passes calendar requests on to servers
    /// that do not let web pages reach them (CORS), such as the Cloudflare
    /// Worker in `Native/web/calendar-relay/`. The target address is
    /// appended to it. Empty: calendars are reached directly.
    pub calendar_relay: String,
    /// When the settings were last changed here, or taken from another
    /// device through cloud sync (see `core::sync::SharedSettings`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
    /// Addresses told about task changes made on this device (see
    /// `core::webhook`). Kept on this device, like the other settings.
    pub webhooks: Vec<crate::core::webhook::Webhook>,
    /// Sort, grouping, completed tasks and colours each page keeps for
    /// itself, by the page's `View::sync_id` (`search` for every search).
    /// A page without its own choice uses `default_sort`,
    /// `default_group_by`, `show_completed` and `calendar_colour`.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub view_prefs: std::collections::BTreeMap<String, ViewPrefs>,
    /// Email to task: new mail in a folder of the person's mailbox becomes
    /// tasks in the Inbox (see `cloud::imap`). Kept on this device, so one
    /// computer reads the folder.
    pub mail_inbox: MailInboxSettings,
    /// Ask GitHub once a day whether a newer Dolisty is out (the desktop
    /// app, see `crate::update`). Kept on this device.
    pub check_updates: bool,
    /// Named sets of the settings above, once there is more than one (see
    /// `core::profiles`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<super::profiles::Profile>,
    /// The id of the profile in use on this device. Empty: the default one.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub profile: String,
}

/// A mail folder read over IMAP whose new messages become tasks.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct MailInboxSettings {
    pub enabled: bool,
    /// The IMAP server: `imap.gmail.com`, or `host:port` (993 when left out).
    pub server: String,
    pub user: String,
    /// Best an app password, not the account's own.
    pub password: String,
    /// The folder (a Gmail label) whose new mail becomes tasks.
    pub folder: String,
    /// Minutes between looks at the folder.
    pub every_minutes: u32,
    /// Mark the messages read once they are tasks.
    pub mark_read: bool,
    /// Read dates, #project, @tag and p1–p4 in the subject, as quick add does.
    pub read_subject: bool,
    /// The folder's UIDVALIDITY and the highest message UID taken from it:
    /// no message becomes a task twice.
    pub uid_validity: u32,
    pub last_uid: u32,
}

impl Default for MailInboxSettings {
    fn default() -> Self {
        MailInboxSettings {
            enabled: false,
            server: String::new(),
            user: String::new(),
            password: String::new(),
            folder: "Dolisty".into(),
            every_minutes: 5,
            mark_read: true,
            read_subject: true,
            uid_validity: 0,
            last_uid: 0,
        }
    }
}

/// One page's own view options; what is unset follows the defaults.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ViewPrefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_completed: Option<bool>,
    /// `project` or `priority`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
}

impl Settings {
    /// The key a page's view options are kept under.
    pub fn view_key(sync_id: &str) -> &str {
        if sync_id.starts_with("search:") {
            "search"
        } else {
            sync_id
        }
    }
    pub fn view_prefs(&self, sync_id: &str) -> ViewPrefs {
        self.view_prefs
            .get(Self::view_key(sync_id))
            .cloned()
            .unwrap_or_default()
    }
    pub fn view_prefs_mut(&mut self, sync_id: &str) -> &mut ViewPrefs {
        let key = Self::view_key(sync_id).to_string();
        self.view_prefs.entry(key).or_default()
    }
    pub fn sort_for(&self, sync_id: &str) -> String {
        self.view_prefs(sync_id)
            .sort
            .unwrap_or_else(|| self.default_sort.clone())
    }
    pub fn group_for(&self, sync_id: &str) -> String {
        self.view_prefs(sync_id)
            .group_by
            .unwrap_or_else(|| self.default_group_by.clone())
    }
    pub fn show_completed_for(&self, sync_id: &str) -> bool {
        self.view_prefs(sync_id)
            .show_completed
            .unwrap_or(self.show_completed)
    }
    pub fn colour_for(&self, sync_id: &str) -> String {
        self.view_prefs(sync_id)
            .colour
            .unwrap_or_else(|| self.calendar_colour.clone())
    }
}

/// Calendar sync's window, by default: a day back and two weeks ahead.
pub const CALENDAR_DAYS_BACK: u32 = 1;
pub const CALENDAR_DAYS_AHEAD: u32 = 14;
/// Seconds an edit waits before it goes to the calendar server.
pub const CALENDAR_SEND_DELAY: u32 = 10;

/// Two-way sync of a calendar view with a calendar on a CalDAV server
/// (iCloud, Google, Fastmail, Nextcloud and others) or with a live .ics
/// file. Tasks go to the calendar as events or to-dos, and changes made
/// there come back. With cloud sync on, the syncs (sign-ins included, in
/// the encrypted file) go to your other devices; which task is which item
/// (`links`) stays on each device.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct CalDavSettings {
    /// Tells the syncs apart.
    pub id: String,
    pub enabled: bool,
    /// `google` for Google Calendar, `file` for a live .ics file, empty for
    /// any other CalDAV server.
    pub service: String,
    /// The address the person typed: the server (`https://caldav.icloud.com`)
    /// or a calendar's own address.
    pub server: String,
    pub user: String,
    /// Best an app password, not the account's own.
    pub password: String,
    /// Google, signed in with Google (the CalDAV API): the OAuth client
    /// (empty: the one built into Dolisty) and the refresh token. Empty
    /// token: an app password at Google's legacy address.
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_refresh_token: String,
    /// The calendar collection the tasks go to; for a live file, its path.
    pub calendar_url: String,
    pub calendar_name: String,
    /// `event`: tasks show as events in the calendar. `todo`: as to-dos,
    /// with their tick, for Reminders and tasks apps.
    pub kind: String,
    /// The calendar view whose tasks go to the calendar, by its id
    /// (`View::sync_id`): `today`, `upcoming`, `project:<id>`, `tag:<name>`,
    /// `filter:<id>`… Empty: every task.
    pub view: String,
    /// Only tasks with a date (always so for events).
    pub only_dated: bool,
    /// Which task is which item in the calendar, as last synced.
    pub links: Vec<CalDavLink>,
    /// The optional properties (`PRIORITY`, `CATEGORIES`, `RELATED-TO`)
    /// this calendar has been seen to keep. Until one is seen, an item
    /// without it says nothing about the task: Google Calendar drops
    /// priorities and tags, and the task keeps its own.
    pub carries: Vec<String>,
}

impl Default for CalDavSettings {
    fn default() -> Self {
        CalDavSettings {
            id: String::new(),
            enabled: false,
            service: String::new(),
            server: String::new(),
            user: String::new(),
            password: String::new(),
            google_client_id: String::new(),
            google_client_secret: String::new(),
            google_refresh_token: String::new(),
            calendar_url: String::new(),
            calendar_name: String::new(),
            kind: "event".into(),
            view: String::new(),
            only_dated: true,
            links: Vec::new(),
            carries: Vec::new(),
        }
    }
}

/// A task and the calendar item it is kept in step with.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CalDavLink {
    pub task_id: String,
    /// The item's UID.
    pub uid: String,
    /// The item's full address.
    pub href: String,
    /// The item's ETag when last synced. Empty: read it again.
    pub etag: String,
    /// What the task looked like when last synced (`core::caldav::fingerprint`).
    pub hash: String,
}

/// Let Claude (Claude Desktop, Claude Code) read and manage tasks through
/// the MCP server in `dolisty mcp`. Off until turned on in Settings.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct McpSettings {
    pub enabled: bool,
    /// Claude can look but not change anything.
    pub read_only: bool,
}

/// Sync through the person's own cloud storage (see `crate::cloud`). The
/// sign-in and the passphrase stay on this device: settings are never
/// synced or exported.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CloudSettings {
    pub enabled: bool,
    /// `dropbox` or `webdav`.
    pub provider: String,
    /// Encrypts the file in the cloud; the same on every device.
    pub passphrase: String,
    /// Dropbox's long-lived refresh token. Empty: not signed in.
    pub dropbox_token: String,
    /// The App key of the person's own Dropbox app, for when Dolisty's app
    /// cannot take more people. Empty: Dolisty's app. Kept after signing out.
    pub dropbox_app_key: String,
    /// The WebDAV folder (`https://cloud.example.com/remote.php/dav/files/me/Dolisty`).
    pub webdav_url: String,
    pub webdav_user: String,
    /// Best an app password, not the account's own.
    pub webdav_password: String,
    /// Keep a calendar feed of dated tasks in the storage, shared by a
    /// public link calendar apps can subscribe to (see `cloud::feed`).
    pub feed: bool,
    /// The feed's public address, once the storage gave one.
    pub feed_url: String,
}

/// A project shared with other people through one encrypted file in a
/// WebDAV folder they can all reach (a shared Nextcloud or ownCloud
/// folder, a NAS share).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ShareSettings {
    pub project_id: String,
    /// The shared folder (`https://cloud.example.com/remote.php/dav/files/me/Shared/Groceries`).
    pub webdav_url: String,
    pub webdav_user: String,
    pub webdav_password: String,
    /// Encrypts the shared file; everyone in the project types the same one.
    pub passphrase: String,
}

/// The assistant pane, answered by a local Ollama server.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AssistantSettings {
    /// The pane is open.
    pub open: bool,
    /// Where Ollama is (`host`, `host:port` or `http://host:port`). Empty
    /// looks on this computer, in WSL and at `OLLAMA_HOST`.
    pub url: String,
    /// The model picked last; empty takes the first one installed.
    pub model: String,
    /// Tell the model about open tasks, so it can plan with them.
    pub share_tasks: bool,
    /// Make the changes the assistant proposes (complete, delete, move…)
    /// as soon as its answer is in, instead of waiting for Apply.
    pub auto_apply: bool,
    /// The pane's width, in points.
    pub width: f32,
}

impl Default for AssistantSettings {
    fn default() -> Self {
        AssistantSettings {
            open: false,
            url: String::new(),
            model: String::new(),
            share_tasks: true,
            auto_apply: false,
            width: 360.0,
        }
    }
}

/// Sync with other computers on the same network.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncSettings {
    pub enabled: bool,
    /// The shared code: computers with the same code sync, and it is the
    /// key that encrypts what they send.
    pub code: String,
    /// This computer, as other computers see it.
    pub device_id: String,
    pub device_name: String,
    /// Computers to reach directly (`host` or `host:port`), for networks
    /// that block discovery.
    pub peers: Vec<String>,
}

impl Default for SyncSettings {
    fn default() -> Self {
        SyncSettings {
            enabled: false,
            code: String::new(),
            device_id: new_id(),
            device_name: std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .unwrap_or_else(|_| "This computer".into()),
            peers: Vec::new(),
        }
    }
}

/// How strongly a new background picture shows, in percent: well visible,
/// with the text on it still easy to read in every theme.
pub const BACKGROUND_STRENGTH: u8 = 15;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            language: "system".into(),
            theme: "system".into(),
            last_light_theme: "light".into(),
            last_dark_theme: "dark".into(),
            background: String::new(),
            background_strength: BACKGROUND_STRENGTH,
            font_size: "medium".into(),
            interface_zoom: 0,
            interface_font: String::new(),
            recent_fonts: Vec::new(),
            smooth_font: "system".into(),
            compact_mode: true,
            keyboard_hints: true,
            game_mode: true,
            sparkles: true,
            animations: true,
            animations_always: false,
            confirm_delete: true,
            notifications: true,
            notification_mode: "timeout".into(),
            notification_sound: true,
            skip_done_reminders: true,
            system_notifications: true,
            completion_sound: false,
            default_view: "list".into(),
            default_sort: "default".into(),
            default_group_by: "date".into(),
            first_day_of_week: 1,
            calendar_snap_minutes: 15,
            calendar_colour: "project".into(),
            show_completed: false,
            sidebar_open: true,
            auto_export: AutoExport::default(),
            default_reminder_time: String::new(),
            focus_minutes: 25,
            break_minutes: 5,
            global_hotkey: "Ctrl+Alt+Space".into(),
            shortcuts: Default::default(),
            close_to_tray: false,
            ics_export: String::new(),
            calendar_files: Vec::new(),
            plan_day_prompt: false,
            plan_day_last: String::new(),
            review_day: 5,
            last_review: String::new(),
            lock_after_minutes: 5,
            sync: SyncSettings::default(),
            cloud: CloudSettings::default(),
            your_name: String::new(),
            shares: Vec::new(),
            assistant: AssistantSettings::default(),
            mcp: McpSettings::default(),
            webhooks: Vec::new(),
            calendar_syncs: Vec::new(),
            calendar_events_as_tasks: false,
            calendar_days_back: CALENDAR_DAYS_BACK,
            calendar_days_ahead: CALENDAR_DAYS_AHEAD,
            calendar_send_delay: CALENDAR_SEND_DELAY,
            calendar_relay: String::new(),
            updated_at: None,
            view_prefs: Default::default(),
            mail_inbox: MailInboxSettings::default(),
            check_updates: true,
            profiles: Vec::new(),
            profile: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct AppData {
    pub version: u32,
    pub tasks: Vec<Task>,
    pub projects: Vec<Project>,
    pub project_groups: Vec<ProjectGroup>,
    pub sections: Vec<Section>,
    pub action_logs: Vec<ActionLog>,
    pub unlocked_achievements: Vec<String>,
    pub settings: Settings,
    /// Smart lists built from a query.
    pub filters: Vec<SavedFilter>,
    pub habits: Vec<Habit>,
    pub focus_sessions: Vec<FocusSession>,
    pub templates: Vec<Template>,
    /// Events read from the calendar files in Settings (not saved or synced).
    #[serde(skip)]
    pub calendar_events: Vec<CalendarEvent>,
    /// Settings from another device, while copies are merged (cloud sync).
    #[serde(skip)]
    pub shared_settings: Option<super::sync::SharedSettings>,
    /// Records deleted here, so sync can delete them elsewhere too.
    pub tombstones: Vec<Tombstone>,
    /// Deleted tasks, kept for 30 days on this device (see `core::trash`).
    /// Not synced: each device keeps what was deleted on it.
    #[serde(
        deserialize_with = "null_default",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub trash: Vec<super::trash::Trashed>,
    /// The sign-ins, encrypted, while they are not in the settings: in the
    /// saved file, and until the key is there (see `core::secrets`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sealed_secrets: Option<String>,
}

impl Default for AppData {
    fn default() -> Self {
        AppData {
            version: 2,
            tasks: Vec::new(),
            projects: Vec::new(),
            project_groups: vec![ProjectGroup {
                id: DEFAULT_GROUP.into(),
                name: "Default".into(),
                sort_order: 0.0,
                ..ProjectGroup::default()
            }],
            sections: Vec::new(),
            action_logs: Vec::new(),
            unlocked_achievements: Vec::new(),
            settings: Settings::default(),
            filters: Vec::new(),
            habits: Vec::new(),
            focus_sessions: Vec::new(),
            templates: Vec::new(),
            calendar_events: Vec::new(),
            shared_settings: None,
            tombstones: Vec::new(),
            trash: Vec::new(),
            sealed_secrets: None,
        }
    }
}

/// A saved filter: a name and a query (see `core::filter`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SavedFilter {
    pub id: String,
    pub name: String,
    pub query: String,
    pub color: String,
    pub sort_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for SavedFilter {
    fn default() -> Self {
        SavedFilter {
            id: new_id(),
            name: String::new(),
            query: String::new(),
            color: "#2468D8".into(),
            sort_order: Utc::now().timestamp_millis() as f64,
            updated_at: Utc::now(),
        }
    }
}

/// A habit and the days it was done.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Habit {
    pub id: String,
    pub name: String,
    pub color: String,
    /// The weekdays it is meant for, 0 = Sunday … 6 = Saturday. Empty is every day.
    pub days_of_week: Vec<u8>,
    /// Days it was done, oldest first.
    pub done: Vec<NaiveDate>,
    pub archived: bool,
    pub sort_order: f64,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for Habit {
    fn default() -> Self {
        Habit {
            id: new_id(),
            name: String::new(),
            color: "#1E9E6A".into(),
            days_of_week: Vec::new(),
            done: Vec::new(),
            archived: false,
            sort_order: Utc::now().timestamp_millis() as f64,
            updated_at: Utc::now(),
        }
    }
}

/// One finished focus period.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct FocusSession {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    pub task_name: String,
    #[serde(deserialize_with = "flex_time")]
    pub started_at: DateTime<Utc>,
    pub minutes: u32,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for FocusSession {
    fn default() -> Self {
        FocusSession {
            id: new_id(),
            task_id: None,
            task_name: String::new(),
            started_at: Utc::now(),
            minutes: 0,
            updated_at: Utc::now(),
        }
    }
}

/// A task with its subtasks, or a project with its sections and tasks,
/// kept to be copied again.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Template {
    pub id: String,
    pub name: String,
    /// `task` or `project`.
    pub kind: String,
    pub sections: Vec<String>,
    pub tasks: Vec<TemplateTask>,
    #[serde(deserialize_with = "flex_time")]
    pub updated_at: DateTime<Utc>,
}

impl Default for Template {
    fn default() -> Self {
        Template {
            id: new_id(),
            name: String::new(),
            kind: "task".into(),
            sections: Vec::new(),
            tasks: Vec::new(),
            updated_at: Utc::now(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TemplateTask {
    pub title: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
    pub priority: u8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Days after the day the template is used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_rule: Option<RecurrenceRule>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TemplateTask>,
}

impl Default for TemplateTask {
    fn default() -> Self {
        TemplateTask {
            title: String::new(),
            notes: String::new(),
            priority: 4,
            tags: Vec::new(),
            day_offset: None,
            time: None,
            duration: None,
            section: None,
            recurrence_rule: None,
            children: Vec::new(),
        }
    }
}

/// An event from a calendar file, shown in the calendar next to tasks.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub start: Option<chrono::NaiveDateTime>,
    pub end: Option<chrono::NaiveDateTime>,
    pub all_day: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub location: String,
    /// The file it came from.
    pub source: String,
}

/// A record that was deleted, and when.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Tombstone {
    pub id: String,
    #[serde(deserialize_with = "flex_time")]
    pub deleted_at: DateTime<Utc>,
}

impl Default for Tombstone {
    fn default() -> Self {
        Tombstone {
            id: String::new(),
            deleted_at: Utc::now(),
        }
    }
}

impl AppData {
    /// Remember that these records were deleted.
    pub fn bury<I: IntoIterator<Item = String>>(&mut self, ids: I) {
        let now = Utc::now();
        for id in ids {
            match self.tombstones.iter_mut().find(|t| t.id == id) {
                Some(t) => t.deleted_at = now,
                None => self.tombstones.push(Tombstone {
                    id,
                    deleted_at: now,
                }),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_task_from_the_svelte_export() {
        let json = r##"{"id":"a1","title":"Buy milk","isChecked":false,"priority":1,"isRecurring":true,
            "recurrenceRule":{"frequency":"custom","interval":2,"customUnit":"weeks","time":"07:00"},
            "dueDate":"2026-03-12T12:00:00.000Z","dueTime":"10:30","kanbanOrder":1773300000000,
            "createdDate":"2026-03-01T08:00:00.000Z","tags":["home"],"attachments":[],"comments":[{"id":"c1","text":"hi","createdAt":"2026-03-02T08:00:00.000Z","author":"User"}],
            "history":[{"x":1}],"customFields":null,"notes":null,"updatedAt":"2026-03-02T08:00:00.000Z",
            "_nodeLayout":{"nodes":[{"id":"n","title":"t","content":"","x":1,"y":2,"width":200,"height":80,"isMain":true,"color":"#fff"}],"connections":[]}}"##;
        let t: Task = serde_json::from_str(json).unwrap();
        assert_eq!(t.title, "Buy milk");
        assert_eq!(t.priority, 1);
        assert_eq!(t.due_date, NaiveDate::from_ymd_opt(2026, 3, 12));
        assert_eq!(t.due_time.as_deref(), Some("10:30"));
        let rule = t.recurrence_rule.unwrap();
        assert_eq!(
            (rule.frequency, rule.interval, rule.custom_unit),
            (Frequency::Custom, Some(2), Some(Unit::Weeks))
        );
        assert_eq!(t.comments.len(), 1);
        assert!(t.node_layout.unwrap().nodes[0].is_main);
    }

    #[test]
    fn a_saved_task_reads_back_the_same() {
        let mut t = Task::new("!just a note");
        t.due_date = NaiveDate::from_ymd_opt(2026, 12, 7);
        t.tags = vec!["a".into()];
        let back: Task = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back.due_date, t.due_date);
        assert_eq!(back.tags, t.tags);
        assert!(back.is_note());
        assert_eq!(back.display_title(), "just a note");
    }

    #[test]
    fn a_location_reminder_reads_back_and_is_left_out_when_unset() {
        let mut t = Task::new("Buy bread");
        assert!(!serde_json::to_string(&t).unwrap().contains("location"));
        t.location = Some(LocationReminder {
            name: "Bakery".into(),
            latitude: 48.1486,
            longitude: 17.1077,
            on_leave: true,
            ..LocationReminder::default()
        });
        let json = serde_json::to_string(&t).unwrap();
        assert!(json.contains("\"onLeave\":true"));
        let back: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(back.location, t.location);
        let place = back.location.unwrap();
        assert_eq!(place.describe(), "Leaving Bakery");
        assert!(place.distance_to(48.1486, 17.1077) < 0.01);
        // About 111 m north.
        assert!((place.distance_to(48.1496, 17.1077) - 111.2).abs() < 1.0);
    }

    #[test]
    fn fresh_data_has_the_default_group() {
        let d = AppData::default();
        assert_eq!(d.project_groups[0].id, DEFAULT_GROUP);
    }
}
