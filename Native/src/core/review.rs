//! The weekly review: a guided walk through everything once a week, as in
//! Getting Things Done. Empty the Inbox, look back at what got done, catch
//! up on what is overdue, look at the coming two weeks, check that every
//! project has a next step, go through Someday, and mark the week reviewed.
//!
//! Each app draws the steps its own way; the steps and what is in them come
//! from here, so they are the same everywhere.

use super::model::{AppData, Task};
use super::ops::View;
use crate::i18n::mark;
use chrono::{Datelike, Duration, Local, NaiveDate};
use std::collections::HashSet;

/// The days ahead the "coming up" step looks at.
pub const AHEAD_DAYS: i64 = 14;
/// The days back the "look back" step looks at.
pub const BACK_DAYS: i64 = 7;

/// What a step is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Inbox,
    Done,
    Overdue,
    Upcoming,
    Projects,
    Someday,
    Finish,
}

pub const KINDS: [Kind; 7] = [
    Kind::Inbox,
    Kind::Done,
    Kind::Overdue,
    Kind::Upcoming,
    Kind::Projects,
    Kind::Someday,
    Kind::Finish,
];

impl Kind {
    /// The step's id, as the phone apps get it.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Inbox => "inbox",
            Kind::Done => "done",
            Kind::Overdue => "overdue",
            Kind::Upcoming => "upcoming",
            Kind::Projects => "projects",
            Kind::Someday => "someday",
            Kind::Finish => "finish",
        }
    }

    /// The step's heading (English; show it with `t`).
    pub fn title(self) -> &'static str {
        match self {
            Kind::Inbox => mark("Empty your Inbox"),
            Kind::Done => mark("Look back at the week"),
            Kind::Overdue => mark("Catch up on overdue tasks"),
            Kind::Upcoming => mark("Look at the next two weeks"),
            Kind::Projects => mark("Check each project"),
            Kind::Someday => mark("Go through Someday"),
            Kind::Finish => mark("Week reviewed"),
        }
    }

    /// What to do in the step (English; show it with `t`).
    pub fn hint(self) -> &'static str {
        match self {
            Kind::Inbox => mark("Give each task a project or a date, do it, or delete it."),
            Kind::Done => mark("What you finished in the last 7 days."),
            Kind::Overdue => mark("Do them, give them a new date, or let them go."),
            Kind::Upcoming => mark("Due in the next 14 days. Is anything missing?"),
            Kind::Projects => mark("Every project needs a next step. Add one where it is missing."),
            Kind::Someday => mark("Is any of these ready to start? Give it a date or move it to a project."),
            Kind::Finish => mark("Finish the review to mark this week as done."),
        }
    }

    /// What the step shows when it holds nothing (English).
    pub fn empty(self) -> &'static str {
        match self {
            Kind::Inbox => mark("Your Inbox is empty."),
            Kind::Done => mark("Nothing finished this week yet."),
            Kind::Overdue => mark("Nothing is overdue."),
            Kind::Upcoming => mark("Nothing is due in the next two weeks."),
            Kind::Projects => mark("No projects yet."),
            Kind::Someday => mark("Nothing is waiting for some day."),
            Kind::Finish => mark("Week reviewed"),
        }
    }
}

/// A project as the projects step shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectCheck {
    pub id: String,
    pub name: String,
    pub color: String,
    /// Open tasks in it.
    pub open: usize,
    pub overdue: usize,
    /// The first open task: the next step. `None`: the project has none.
    pub next: Option<String>,
}

/// One step and what is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub kind: Kind,
    /// Task ids, top-level in the step (subtasks show under their task).
    pub tasks: Vec<String>,
    /// The projects step only.
    pub projects: Vec<ProjectCheck>,
}

impl Step {
    pub fn count(&self) -> usize {
        self.tasks.len() + self.projects.len()
    }
}

/// Leave out tasks whose parent is in the list too.
fn top_level(tasks: Vec<&Task>) -> Vec<String> {
    let ids: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
    tasks
        .iter()
        .filter(|t| t.parent_id.as_deref().is_none_or(|p| !ids.contains(p)))
        .map(|t| t.id.clone())
        .collect()
}

fn open(t: &Task) -> bool {
    !t.is_checked && !t.is_note()
}

/// What one step holds today.
pub fn step(data: &AppData, kind: Kind, today: NaiveDate) -> Step {
    let mut tasks: Vec<&Task> = Vec::new();
    let mut projects = Vec::new();
    match kind {
        Kind::Inbox => {
            let inbox = data.in_view(&View::Inbox, today);
            tasks = data.tasks.iter().filter(|t| open(t) && inbox(t)).collect();
            tasks.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        }
        Kind::Done => {
            let since = today - Duration::days(BACK_DAYS);
            tasks = data
                .tasks
                .iter()
                .filter(|t| {
                    t.is_checked
                        && t.completed_at
                            .is_some_and(|at| at.with_timezone(&Local).date_naive() > since)
                })
                .collect();
            tasks.sort_by_key(|t| std::cmp::Reverse(t.completed_at));
        }
        Kind::Overdue => {
            tasks = data
                .tasks
                .iter()
                .filter(|t| {
                    open(t)
                        && (t.due_date.is_some_and(|d| d < today)
                            || t.deadline.is_some_and(|d| d < today))
                })
                .collect();
            tasks.sort_by_key(|t| (t.due_date.or(t.deadline), t.due_time.clone()));
        }
        Kind::Upcoming => {
            let until = today + Duration::days(AHEAD_DAYS);
            let soon = |d: Option<NaiveDate>| d.is_some_and(|d| d >= today && d <= until);
            tasks = data
                .tasks
                .iter()
                .filter(|t| open(t) && (soon(t.due_date) || soon(t.deadline)))
                .collect();
            tasks.sort_by_key(|t| (t.due_date.or(t.deadline), t.due_time.clone()));
        }
        Kind::Projects => {
            let mut list: Vec<_> = data.projects.iter().collect();
            list.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
            for p in list {
                let mut mine: Vec<&Task> = data
                    .tasks
                    .iter()
                    .filter(|t| t.project_id.as_deref() == Some(p.id.as_str()) && open(t))
                    .collect();
                mine.sort_by(|a, b| {
                    let key = |t: &Task| (t.due_date.is_none(), t.due_date, t.priority);
                    key(a).cmp(&key(b)).then(a.kanban_order.total_cmp(&b.kanban_order))
                });
                let overdue = mine
                    .iter()
                    .filter(|t| t.due_date.is_some_and(|d| d < today))
                    .count();
                projects.push(ProjectCheck {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    color: p.color.clone(),
                    open: mine.len(),
                    overdue,
                    next: mine
                        .iter()
                        .find(|t| !t.someday)
                        .map(|t| t.display_title().to_string()),
                });
            }
            // Projects with no next step first: they need a look.
            projects.sort_by_key(|p: &ProjectCheck| p.next.is_some());
        }
        Kind::Someday => {
            tasks = data.tasks.iter().filter(|t| open(t) && t.someday).collect();
            tasks.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        }
        Kind::Finish => {}
    }
    Step {
        kind,
        tasks: top_level(tasks),
        projects,
    }
}

/// Every step, in order.
pub fn steps(data: &AppData, today: NaiveDate) -> Vec<Step> {
    KINDS.iter().map(|&k| step(data, k, today)).collect()
}

/// The last day the review was finished on.
pub fn last(data: &AppData) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(&data.settings.last_review, "%Y-%m-%d").ok()
}

/// The review's day this week (or the last one, when it is still ahead).
pub fn last_review_day(data: &AppData, today: NaiveDate) -> NaiveDate {
    let want = i64::from(data.settings.review_day.min(6));
    let now = i64::from(today.weekday().num_days_from_sunday());
    today - Duration::days((now - want).rem_euclid(7))
}

/// The weekly review is due: its day has come and it was not finished
/// since.
pub fn due(data: &AppData, today: NaiveDate) -> bool {
    let day = last_review_day(data, today);
    last(data).is_none_or(|done| done < day)
}

/// Mark the week reviewed.
pub fn finish(data: &mut AppData, today: NaiveDate) {
    data.settings.last_review = today.format("%Y-%m-%d").to_string();
    data.settings.updated_at = Some(chrono::Utc::now());
}

/// The review's day names, Sunday first (English; show them with `t`).
pub const DAYS: [&str; 7] = [
    mark("Sunday"),
    mark("Monday"),
    mark("Tuesday"),
    mark("Wednesday"),
    mark("Thursday"),
    mark("Friday"),
    mark("Saturday"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Project;

    fn day(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn steps_hold_the_right_tasks() {
        let today = day("2026-12-18");
        let mut data = AppData::default();
        data.projects.push(Project {
            id: "p1".into(),
            name: "Garden".into(),
            sort_order: 1.0,
            ..Default::default()
        });
        data.projects.push(Project {
            id: "p2".into(),
            name: "Old".into(),
            sort_order: 2.0,
            ..Default::default()
        });
        let mut inbox = Task::new("Call Anna");
        inbox.id = "a".into();
        let mut sub = Task::new("Find number");
        sub.id = "a1".into();
        sub.parent_id = Some("a".into());
        let mut late = Task::new("Pay bill");
        late.id = "b".into();
        late.project_id = Some("p1".into());
        late.due_date = Some(day("2026-12-10"));
        let mut soon = Task::new("Plant bulbs");
        soon.id = "c".into();
        soon.project_id = Some("p1".into());
        soon.due_date = Some(day("2026-12-24"));
        let mut far = Task::new("Taxes");
        far.id = "d".into();
        far.project_id = Some("p1".into());
        far.due_date = Some(day("2027-03-01"));
        let mut done = Task::new("Shopping");
        done.id = "e".into();
        done.project_id = Some("p1".into());
        done.is_checked = true;
        done.completed_at = Some(chrono::Utc::now());
        let mut some = Task::new("Learn piano");
        some.id = "f".into();
        some.someday = true;
        data.tasks = vec![inbox, sub, late, soon, far, done, some];

        let s = steps(&data, today);
        assert_eq!(s[0].kind, Kind::Inbox);
        assert_eq!(s[0].tasks, vec!["a"]);
        assert_eq!(s[1].tasks, vec!["e"]);
        assert_eq!(s[2].tasks, vec!["b"]);
        assert_eq!(s[3].tasks, vec!["c"]);
        assert_eq!(s[4].projects.len(), 2);
        assert_eq!(s[4].projects[0].name, "Old");
        assert_eq!(s[4].projects[0].next, None);
        assert_eq!(s[4].projects[1].open, 3);
        assert_eq!(s[4].projects[1].overdue, 1);
        assert_eq!(s[4].projects[1].next.as_deref(), Some("Pay bill"));
        assert_eq!(s[5].tasks, vec!["f"]);
        assert_eq!(s[6].count(), 0);
    }

    #[test]
    fn due_once_a_week_on_its_day() {
        let mut data = AppData::default();
        data.settings.review_day = 5; // Friday
        let thursday = day("2026-12-17");
        let friday = day("2026-12-18");
        // Never reviewed: due since last Friday.
        assert!(due(&data, thursday));
        finish(&mut data, thursday);
        assert!(!due(&data, thursday));
        assert!(due(&data, friday));
        finish(&mut data, friday);
        assert!(!due(&data, friday));
        assert!(!due(&data, day("2026-12-24")));
        assert!(due(&data, day("2026-12-25")));
        assert_eq!(last_review_day(&data, day("2026-12-20")), friday);
    }
}
