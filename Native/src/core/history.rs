//! Undo and redo. Each step keeps a copy of the data as it was before a
//! change; settings are not part of it.

use super::model::*;

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    label: String,
    tasks: Vec<Task>,
    projects: Vec<Project>,
    groups: Vec<ProjectGroup>,
    sections: Vec<Section>,
    logs: Vec<ActionLog>,
    filters: Vec<SavedFilter>,
    habits: Vec<Habit>,
    focus: Vec<FocusSession>,
    templates: Vec<Template>,
    trash: Vec<super::trash::Trashed>,
}

impl Snapshot {
    fn take(label: &str, d: &AppData) -> Snapshot {
        Snapshot {
            label: label.into(),
            tasks: d.tasks.clone(),
            projects: d.projects.clone(),
            groups: d.project_groups.clone(),
            sections: d.sections.clone(),
            logs: d.action_logs.clone(),
            filters: d.filters.clone(),
            habits: d.habits.clone(),
            focus: d.focus_sessions.clone(),
            templates: d.templates.clone(),
            trash: d.trash.clone(),
        }
    }
    fn put(self, d: &mut AppData) {
        d.tasks = self.tasks;
        d.projects = self.projects;
        d.project_groups = self.groups;
        d.sections = self.sections;
        d.action_logs = self.logs;
        d.filters = self.filters;
        d.habits = self.habits;
        d.focus_sessions = self.focus;
        d.templates = self.templates;
        d.trash = self.trash;
    }
}

impl AppData {
    /// Take the tasks and all that an undo step holds from older data. The
    /// settings, and what sync knows to be deleted, stay.
    pub fn go_back(&mut self, older: AppData) {
        Snapshot::take("", &older).put(self);
        super::store::normalise(self);
    }
}

const LIMIT: usize = 50;

#[derive(Default)]
pub struct History {
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
}

impl History {
    /// Call before a change, with a few words saying what is about to happen.
    pub fn checkpoint(&mut self, label: &str, data: &AppData) {
        self.undo.push(Snapshot::take(label, data));
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }
    /// Drop the last checkpoint when the change it guarded did not happen.
    pub fn discard(&mut self) {
        self.undo.pop();
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    /// Returns what was undone.
    pub fn undo(&mut self, data: &mut AppData) -> Option<String> {
        let step = self.undo.pop()?;
        let label = step.label.clone();
        self.redo.push(Snapshot::take(&label, data));
        step.put(data);
        data.action_logs.push(ActionLog {
            action_type: "undo".into(),
            task_name: label.clone(),
            ..Default::default()
        });
        Some(label)
    }
    pub fn redo(&mut self, data: &mut AppData) -> Option<String> {
        let step = self.redo.pop()?;
        let label = step.label.clone();
        self.undo.push(Snapshot::take(&label, data));
        step.put(data);
        data.action_logs.push(ActionLog {
            action_type: "redo".into(),
            task_name: label.clone(),
            ..Default::default()
        });
        Some(label)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_then_redo_restores_both_ways() {
        let mut d = AppData::default();
        let mut h = History::default();
        assert!(h.undo(&mut d).is_none());
        h.checkpoint("Add task", &d);
        d.tasks.push(Task::new("one"));
        h.checkpoint("Delete task", &d);
        d.tasks.clear();
        assert_eq!(h.undo(&mut d).as_deref(), Some("Delete task"));
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(h.undo(&mut d).as_deref(), Some("Add task"));
        assert!(d.tasks.is_empty());
        assert_eq!(h.redo(&mut d).as_deref(), Some("Add task"));
        assert_eq!(d.tasks.len(), 1);
        // A new change forgets what could have been redone.
        h.checkpoint("Rename", &d);
        assert!(!h.can_redo());
    }

    #[test]
    fn keeps_the_last_fifty_steps() {
        let mut d = AppData::default();
        let mut h = History::default();
        for i in 0..60 {
            h.checkpoint(&format!("step {i}"), &d);
            d.tasks.push(Task::new("x"));
        }
        let mut n = 0;
        while h.undo(&mut d).is_some() {
            n += 1;
        }
        assert_eq!(n, LIMIT);
    }
}
