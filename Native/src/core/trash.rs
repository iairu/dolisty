//! The trash: deleted tasks are kept here for [`KEEP_DAYS`] days, in the data
//! file, so they can be brought back after the app was closed. Undo only
//! reaches back within one session.
//!
//! The trash is not synced. A deleted task is still buried (see
//! `AppData::bury`), so other devices delete it too; restoring it stamps it
//! anew, and the newer copy wins over the tombstone when they merge.

use super::model::{AppData, Task};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// How long a deleted task stays in the trash.
pub const KEEP_DAYS: i64 = 30;

/// One deletion: a task with everything that was nested under it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Trashed {
    /// The id of the task that was deleted (the first of `tasks`).
    pub id: String,
    #[serde(deserialize_with = "super::model::flex_time")]
    pub deleted_at: DateTime<Utc>,
    /// The task first, then its subtasks.
    pub tasks: Vec<Task>,
}

impl Default for Trashed {
    fn default() -> Self {
        Trashed {
            id: String::new(),
            deleted_at: Utc::now(),
            tasks: Vec::new(),
        }
    }
}

impl Trashed {
    pub fn title(&self) -> &str {
        self.tasks.first().map(|t| t.display_title()).unwrap_or("")
    }
    /// The day it leaves the trash for good.
    pub fn expires(&self) -> DateTime<Utc> {
        self.deleted_at + Duration::days(KEEP_DAYS)
    }
    /// Whole days left before it goes, at least 0.
    pub fn days_left(&self, now: DateTime<Utc>) -> i64 {
        ((self.expires() - now).num_hours() as f64 / 24.0).ceil().max(0.0) as i64
    }
}

impl AppData {
    /// Put a deleted task and its subtasks in the trash.
    pub(crate) fn to_trash(&mut self, root: Task, mut nested: Vec<Task>) {
        let mut tasks = vec![root];
        tasks.append(&mut nested);
        let id = tasks[0].id.clone();
        self.trash.retain(|t| t.id != id);
        self.trash.insert(
            0,
            Trashed {
                id,
                deleted_at: Utc::now(),
                tasks,
            },
        );
        self.empty_old_trash(Utc::now());
    }

    /// Bring a deleted task (and its subtasks) back. Returns how many came
    /// back: 0 when it is not in the trash.
    pub fn restore(&mut self, id: &str) -> usize {
        let Some(pos) = self.trash.iter().position(|t| t.id == id) else {
            return 0;
        };
        let entry = self.trash.remove(pos);
        let now = Utc::now();
        let have: HashSet<String> = self.tasks.iter().map(|t| t.id.clone()).collect();
        let back: HashSet<String> = entry.tasks.iter().map(|t| t.id.clone()).collect();
        let mut count = 0;
        for mut t in entry.tasks {
            if have.contains(&t.id) {
                continue;
            }
            t.updated_at = now;
            // Its parent, project or section may have gone since.
            if t
                .parent_id
                .as_ref()
                .is_some_and(|p| !have.contains(p) && !back.contains(p))
            {
                t.parent_id = None;
            }
            if t
                .project_id
                .as_ref()
                .is_some_and(|p| self.project(p).is_none())
            {
                t.project_id = None;
                t.section_id = None;
            }
            if t
                .section_id
                .as_ref()
                .is_some_and(|s| !self.sections.iter().any(|x| x.id == *s))
            {
                t.section_id = None;
            }
            self.tombstones.retain(|g| g.id != t.id);
            if count == 0 {
                self.log("restored", Some(&t), "");
            }
            self.tasks.push(t);
            count += 1;
        }
        count
    }

    /// Delete one entry of the trash for good.
    pub fn delete_forever(&mut self, id: &str) -> bool {
        let before = self.trash.len();
        self.trash.retain(|t| t.id != id);
        self.trash.len() != before
    }

    /// Empty the whole trash. Returns how many entries went.
    pub fn empty_trash(&mut self) -> usize {
        std::mem::take(&mut self.trash).len()
    }

    /// Drop what has been in the trash for longer than [`KEEP_DAYS`].
    pub fn empty_old_trash(&mut self, now: DateTime<Utc>) -> bool {
        let before = self.trash.len();
        self.trash.retain(|t| t.expires() > now);
        self.trash.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Task;

    fn data() -> AppData {
        let mut d = AppData::default();
        let mut a = Task::new("Parent");
        a.id = "a".into();
        let mut b = Task::new("Child");
        b.id = "b".into();
        b.parent_id = Some("a".into());
        let mut c = Task::new("Other");
        c.id = "c".into();
        d.tasks = vec![a, b, c];
        d
    }

    #[test]
    fn a_deleted_task_and_its_subtasks_go_to_the_trash_and_come_back() {
        let mut d = data();
        assert_eq!(d.delete_task("a"), 2);
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(d.trash.len(), 1);
        assert_eq!(d.trash[0].title(), "Parent");
        assert_eq!(d.trash[0].tasks.len(), 2);
        assert!(d.tombstones.iter().any(|t| t.id == "a"));
        assert_eq!(d.restore("a"), 2);
        assert!(d.trash.is_empty());
        assert_eq!(d.task("b").unwrap().parent_id.as_deref(), Some("a"));
        assert!(!d.tombstones.iter().any(|t| t.id == "a" || t.id == "b"));
        assert!(d.action_logs.iter().any(|l| l.action_type == "restored"));
    }

    #[test]
    fn the_trash_survives_saving_and_loading() {
        let mut d = data();
        d.delete_task("c");
        let json = serde_json::to_string(&d).unwrap();
        let back: AppData = serde_json::from_str(&json).unwrap();
        assert_eq!(back.trash.len(), 1);
        assert_eq!(back.trash[0].id, "c");
        // Data without a trash reads as an empty one, and writes none.
        let none = serde_json::to_string(&AppData::default()).unwrap();
        assert!(!none.contains("\"trash\""));
    }

    #[test]
    fn a_subtask_whose_parent_is_gone_comes_back_on_its_own() {
        let mut d = data();
        d.delete_task("b");
        d.delete_task("a");
        d.delete_forever("a");
        assert_eq!(d.restore("b"), 1);
        assert_eq!(d.task("b").unwrap().parent_id, None);
    }

    #[test]
    fn old_entries_leave_after_thirty_days() {
        let mut d = data();
        d.delete_task("c");
        let now = Utc::now();
        assert_eq!(d.trash[0].days_left(now), KEEP_DAYS);
        assert!(!d.empty_old_trash(now + Duration::days(29)));
        assert!(d.empty_old_trash(now + Duration::days(31)));
        assert!(d.trash.is_empty());
    }
}
