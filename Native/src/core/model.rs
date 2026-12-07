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

fn flex_time<'de, D: Deserializer<'de>>(d: D) -> Result<DateTime<Utc>, D::Error> {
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
    /// created, completed, uncompleted, deleted, updated, renamed, moved, undo, redo.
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
}

impl Default for AutoExport {
    fn default() -> Self {
        AutoExport {
            enabled: false,
            interval_minutes: 30,
            folder: String::new(),
            on_exit: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `system`, or a theme id from `ui::theme`.
    pub theme: String,
    /// The light and dark theme picked last: the light/dark switch and
    /// `system` move between these two.
    pub last_light_theme: String,
    pub last_dark_theme: String,
    /// `small`, `medium`, `large`.
    pub font_size: String,
    pub compact_mode: bool,
    pub keyboard_hints: bool,
    pub game_mode: bool,
    pub sparkles: bool,
    pub animations: bool,
    pub confirm_delete: bool,
    pub notifications: bool,
    /// How a reminder window closes: `timeout` (after 8 seconds) or `manual`.
    pub notification_mode: String,
    /// Play a tone when a reminder appears.
    pub notification_sound: bool,
    /// Play a short tone when a task is completed.
    pub completion_sound: bool,
    /// `list`, `board` or `calendar`.
    pub default_view: String,
    /// `default`, `priority`, `date`, `name`.
    pub default_sort: String,
    /// `date`, `project`, `section`, `priority`, `none`.
    pub default_group_by: String,
    /// 0 = Sunday, 1 = Monday.
    pub first_day_of_week: u8,
    pub show_completed: bool,
    pub sidebar_open: bool,
    pub auto_export: AutoExport,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "system".into(),
            last_light_theme: "light".into(),
            last_dark_theme: "dark".into(),
            font_size: "medium".into(),
            compact_mode: true,
            keyboard_hints: true,
            game_mode: true,
            sparkles: true,
            animations: true,
            confirm_delete: true,
            notifications: true,
            notification_mode: "timeout".into(),
            notification_sound: true,
            completion_sound: false,
            default_view: "list".into(),
            default_sort: "default".into(),
            default_group_by: "date".into(),
            first_day_of_week: 1,
            show_completed: false,
            sidebar_open: true,
            auto_export: AutoExport::default(),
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
    fn fresh_data_has_the_default_group() {
        let d = AppData::default();
        assert_eq!(d.project_groups[0].id, DEFAULT_GROUP);
    }
}
