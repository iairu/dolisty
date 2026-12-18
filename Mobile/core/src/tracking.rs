//! Links between tasks, the trash, printing a list and time tracking, for
//! the phone apps. The rules live in `Native/src/core` (`tasklinks`,
//! `trash`, `print`, `timer`); this is their phone interface.

use super::*;
use chrono::Utc;
use dolisty::core::print;

/// A `[[link]]` in a task's notes, or a task whose notes link to it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct NoteLink {
    /// The title as written (or, for a backlink, the linking task's title).
    pub title: String,
    /// The task it names; `None` when no task has that title yet.
    pub id: Option<String>,
    pub checked: bool,
}

/// One deletion in the trash.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TrashItem {
    /// The deleted task's id: pass it to `restore` or `delete_forever`.
    pub id: String,
    pub title: String,
    /// How many subtasks went with it.
    pub subtasks: u32,
    /// "Today", "Yesterday", "Mon 14 Dec".
    pub deleted_label: String,
    pub days_left: u32,
}

impl State {
    pub(crate) fn links_of(&self, id: &str) -> Vec<NoteLink> {
        self.data
            .links_of(id)
            .into_iter()
            .map(|l| NoteLink {
                checked: l
                    .id
                    .as_deref()
                    .and_then(|i| self.data.task(i))
                    .is_some_and(|t| t.is_checked),
                title: l.title,
                id: l.id,
            })
            .collect()
    }

    pub(crate) fn backlinks_of(&self, id: &str) -> Vec<NoteLink> {
        self.data
            .backlinks(id)
            .into_iter()
            .map(|t| NoteLink {
                title: t.display_title().to_string(),
                id: Some(t.id.clone()),
                checked: t.is_checked,
            })
            .collect()
    }
}

#[uniffi::export]
impl Dolisty {
    // -- Links ------------------------------------------------------------------

    /// Titles to finish a `[[` typed at the end of `text` with. Empty when
    /// the text does not end in an open `[[`.
    pub fn link_suggestions(&self, text: String, except_id: String) -> Vec<String> {
        let Some(typed) = dolisty::core::tasklinks::open_link(&text) else {
            return Vec::new();
        };
        self.lock().data.link_suggestions(typed, &except_id, 6)
    }

    /// Make the task a `[[link]]` names, next to the linking task. Returns
    /// its id.
    pub fn create_linked(&self, from_id: String, title: String) -> Option<String> {
        let title = title.trim().to_string();
        if title.is_empty() {
            return None;
        }
        let mut s = self.lock();
        let (project, section) = {
            let from = s.data.task(&from_id)?;
            (from.project_id.clone(), from.section_id.clone())
        };
        s.checkpoint(text("Add task"));
        let mut task = Task::new(&title);
        task.project_id = project;
        task.section_id = section;
        task.kanban_order = Utc::now().timestamp_millis() as f64;
        let id = task.id.clone();
        s.data.log("created", Some(&task), "");
        s.data.tasks.push(task);
        s.commit();
        Some(id)
    }

    // -- Trash ------------------------------------------------------------------

    /// Deleted tasks, newest first. They stay for 30 days.
    pub fn trash(&self) -> Vec<TrashItem> {
        let s = self.lock();
        let today = ops::today();
        let now = Utc::now();
        s.data
            .trash
            .iter()
            .map(|e| TrashItem {
                id: e.id.clone(),
                title: e.title().to_string(),
                subtasks: e.tasks.len().saturating_sub(1) as u32,
                deleted_label: ops::day_label(
                    e.deleted_at.with_timezone(&Local).date_naive(),
                    today,
                ),
                days_left: e.days_left(now) as u32,
            })
            .collect()
    }

    /// Bring a deleted task back. Returns how many tasks came back.
    pub fn restore(&self, id: String) -> u32 {
        let mut s = self.lock();
        s.checkpoint(text("Restore task"));
        let n = s.data.restore(&id);
        if n > 0 {
            s.commit();
        } else {
            s.history.discard();
        }
        n as u32
    }

    pub fn delete_forever(&self, id: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(text("Delete for good"));
        let gone = s.data.delete_forever(&id);
        if gone {
            s.commit();
        } else {
            s.history.discard();
        }
        gone
    }

    pub fn empty_trash(&self) -> u32 {
        let mut s = self.lock();
        s.checkpoint(text("Empty trash"));
        let n = s.data.empty_trash();
        s.commit();
        n as u32
    }

    // -- Print ------------------------------------------------------------------

    /// A list as a printable HTML page, for the system's print dialog
    /// (which can also save a PDF). `title` heads the page.
    pub fn print_html(&self, list_id: String, show_completed: bool, title: String) -> String {
        let s = self.lock();
        let sections = s.tasks(&list_id, show_completed);
        let printed: Vec<print::Section> = sections
            .iter()
            .map(|sec| print::Section {
                title: sec.title.clone(),
                tasks: sec
                    .tasks
                    .iter()
                    .filter_map(|r| s.data.task(&r.id).map(|t| (r.depth, t)))
                    .collect(),
            })
            .collect();
        print::html(&s.data, &title, &printed, false)
    }

    // -- Time -------------------------------------------------------------------

    /// Start the task's timer (stopping any other).
    pub fn start_timer(&self, id: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(text("Start timer"));
        if s.data.start_timer(&id) {
            s.commit();
            true
        } else {
            s.history.discard();
            false
        }
    }

    /// Stop the task's timer. Returns the minutes it added, or `None` when
    /// it was not running.
    pub fn stop_timer(&self, id: String) -> Option<u32> {
        let mut s = self.lock();
        s.checkpoint(text("Stop timer"));
        match s.data.stop_timer(&id) {
            Some(minutes) => {
                s.commit();
                Some(minutes)
            }
            None => {
                s.history.discard();
                None
            }
        }
    }

    /// The id of the task whose timer runs, if any.
    pub fn running_timer(&self) -> Option<String> {
        self.lock().data.running_timer().map(|t| t.id.clone())
    }

    /// Add minutes spent on a task by hand.
    pub fn log_time(&self, id: String, minutes: u32) -> bool {
        if minutes == 0 {
            return false;
        }
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        s.checkpoint(text("Log time"));
        s.data.add_time_spent(&id, minutes);
        s.commit();
        true
    }

    /// Forget the minutes logged by hand or by the timer (focus sessions
    /// for the task still count).
    pub fn clear_logged_time(&self, id: String) -> bool {
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        s.checkpoint(text("Log time"));
        s.data.set_time_spent(&id, 0);
        s.commit();
        true
    }
}
