//! The planning views of the desktop app for the phone and Mac apps: the
//! Eisenhower matrix, the five-week timeline, the calendar's tasks and
//! "Plan my day", with the same rules as Native/src/ui/planning.rs.

use super::*;
use chrono::{Datelike, Duration};

/// A task as a bar on the timeline.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct TimelineBar {
    pub id: String,
    pub title: String,
    pub project: String,
    pub color: String,
    /// `YYYY-MM-DD`, both days included.
    pub from: String,
    pub to: String,
    pub has_deadline: bool,
    pub priority: u8,
}

/// The days a task covers on the timeline: from its date (or deadline) to
/// its deadline, or as many days as its duration runs.
fn timeline_span(t: &Task) -> Option<(NaiveDate, NaiveDate)> {
    let from = t.due_date.or(t.deadline)?;
    let mut to = t.deadline.unwrap_or(from).max(from);
    if let Some(minutes) = t.duration {
        to = to.max(from + Duration::days(((minutes as i64) - 1).max(0) / 1440));
    }
    Some((from, to))
}

fn fit_duration(t: &mut Task, to: NaiveDate) {
    let Some(from) = t.due_date.or(t.deadline) else {
        return;
    };
    let days = (to - from).num_days().max(0) + 1;
    let by_deadline = t.deadline.unwrap_or(from).max(from);
    let minutes = t.duration.unwrap_or(0) as i64;
    if by_deadline == to {
        if minutes > 1440 && minutes > days * 1440 {
            t.duration = Some((days * 1440) as u32);
        }
    } else if days == 1 {
        if minutes > 1440 {
            t.duration = Some(1440);
        }
    } else {
        t.duration = Some((days * 1440) as u32);
    }
}

fn resize_start(t: &mut Task, days: i64) {
    let Some((from, to)) = timeline_span(t) else {
        return;
    };
    t.due_date = Some((from + Duration::days(days)).min(to));
    fit_duration(t, to);
}

fn resize_end(t: &mut Task, days: i64) {
    let Some((from, to)) = timeline_span(t) else {
        return;
    };
    let new_to = (to + Duration::days(days)).max(from);
    if let (Some(due), Some(deadline)) = (t.due_date, t.deadline) {
        if deadline > due {
            t.deadline = Some(new_to);
        }
    }
    fit_duration(t, new_to);
}

fn urgent(t: &Task, today: NaiveDate) -> bool {
    t.due_date.is_some_and(|d| d <= today + Duration::days(1))
        || t.deadline.is_some_and(|d| d <= today + Duration::days(3))
}

fn important(t: &Task) -> bool {
    t.priority <= 2
}

fn plan_candidates(data: &AppData, today: NaiveDate) -> Vec<String> {
    let open = || {
        data.tasks
            .iter()
            .filter(|t| !t.is_checked && !t.is_note() && t.parent_id.is_none())
    };
    let mut out: Vec<String> = Vec::new();
    let mut push = |id: &str| {
        if !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
    };
    let mut late: Vec<&Task> = open()
        .filter(|t| t.due_date.is_some_and(|d| d < today))
        .collect();
    late.sort_by_key(|t| (t.due_date, t.priority));
    late.iter().for_each(|t| push(&t.id));
    let mut now: Vec<&Task> = open().filter(|t| t.due_date == Some(today)).collect();
    now.sort_by_key(|t| (t.priority, t.due_time.clone()));
    now.iter().for_each(|t| push(&t.id));
    open()
        .filter(|t| t.deadline.is_some_and(|d| d <= today + Duration::days(3)))
        .for_each(|t| push(&t.id));
    open()
        .filter(|t| t.due_date.is_none() && !t.someday && t.priority <= 2)
        .for_each(|t| push(&t.id));
    open()
        .filter(|t| t.due_date.is_none() && !t.someday && t.project_id.is_none())
        .take(15)
        .for_each(|t| push(&t.id));
    out.truncate(40);
    out
}

/// The first day of the week holding `day` (0 = Sunday, 1 = Monday).
pub(crate) fn week_start(day: NaiveDate, first_dow: u8) -> NaiveDate {
    let from_sunday = day.weekday().num_days_from_sunday() as i64;
    let back = (from_sunday - first_dow as i64).rem_euclid(7);
    day - Duration::days(back)
}

#[uniffi::export]
impl Dolisty {
    /// The Eisenhower matrix of a list: four columns (do first, schedule,
    /// fit in, later). Their targets are `matrix:<important>:<urgent>`.
    pub fn matrix(&self, list_id: String) -> Vec<Column> {
        let s = self.lock();
        let today = ops::today();
        let Some(view) = view_of(&list_id) else {
            return Vec::new();
        };
        let mut tasks: Vec<&Task> = s
            .data
            .view_tasks(&view, today, false)
            .into_iter()
            .filter(|t| !t.is_note())
            .collect();
        s.data.sort_tasks(&mut tasks, ops::SortBy::Date);
        let titles = [
            (text("Do first"), text("Important and urgent"), "matrix:1:1"),
            (
                text("Schedule"),
                text("Important, not urgent"),
                "matrix:1:0",
            ),
            (text("Fit in"), text("Urgent, less important"), "matrix:0:1"),
            (text("Later"), text("Neither"), "matrix:0:0"),
        ];
        let mut out: Vec<Column> = titles
            .iter()
            .enumerate()
            .map(|(i, (title, sub, target))| Column {
                key: format!("{i}|{sub}"),
                title: title.to_string(),
                overdue: i == 0,
                target: target.to_string(),
                tasks: Vec::new(),
            })
            .collect();
        for t in tasks {
            let i = match (important(t), urgent(t, today)) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };
            out[i].tasks.push(s.row(t, 0, None, today));
        }
        out
    }

    /// A task dropped in a box of the matrix: priority 2 or 3 for
    /// important, today or in a week for urgent.
    pub fn matrix_drop(&self, id: String, want_important: bool, want_urgent: bool) -> bool {
        let today = ops::today();
        let mut s = self.lock();
        let Some(t) = s.data.task(&id).cloned() else {
            return false;
        };
        s.checkpoint(text("Move in matrix"));
        s.data.edit(&id, "priority", |task| {
            if want_important && !important(&t) {
                task.priority = 2;
            } else if !want_important && important(&t) {
                task.priority = 3;
            }
            if want_urgent && !urgent(&t, today) {
                task.due_date = Some(today);
                task.someday = false;
            } else if !want_urgent && urgent(&t, today) {
                task.due_date = Some(today + Duration::days(7));
            }
        });
        s.commit();
        true
    }

    /// The bars of a list's dated tasks over `days` days from `start`.
    pub fn timeline(&self, list_id: String, start: String, days: u32) -> Vec<TimelineBar> {
        let s = self.lock();
        let today = ops::today();
        let Some(view) = view_of(&list_id) else {
            return Vec::new();
        };
        let Some(start) = parse_day(&start) else {
            return Vec::new();
        };
        let end = start + Duration::days(days.max(1) as i64 - 1);
        let mut out: Vec<TimelineBar> = s
            .data
            .view_tasks(&view, today, false)
            .into_iter()
            .filter(|t| !t.is_note())
            .filter_map(|t| {
                let (from, to) = timeline_span(t)?;
                let project = t.project_id.as_deref().and_then(|id| s.data.project(id));
                (to >= start && from <= end).then(|| TimelineBar {
                    id: t.id.clone(),
                    title: t.display_title().to_string(),
                    project: project.map(|p| p.name.clone()).unwrap_or_default(),
                    color: project
                        .map(|p| p.color.clone())
                        .unwrap_or_else(|| "#6B6163".into()),
                    from: from.format("%Y-%m-%d").to_string(),
                    to: to.format("%Y-%m-%d").to_string(),
                    has_deadline: t.deadline.is_some(),
                    priority: t.priority.clamp(1, 4),
                })
            })
            .collect();
        out.sort_by(|a, b| a.from.cmp(&b.from).then(a.to.cmp(&b.to)));
        out
    }

    /// Drag a timeline bar `days` days: `move` shifts date and deadline,
    /// `start` and `end` stretch it.
    pub fn timeline_drag(&self, id: String, part: String, days: i32) -> bool {
        if days == 0 {
            return false;
        }
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        let days = days as i64;
        s.checkpoint(if part == "move" {
            text("Move on timeline")
        } else {
            text("Resize on timeline")
        });
        s.data.edit(&id, "dueDate", |task| match part.as_str() {
            "start" => resize_start(task, days),
            "end" => resize_end(task, days),
            _ => {
                task.due_date = task.due_date.map(|d| d + Duration::days(days));
                task.deadline = task.deadline.map(|d| d + Duration::days(days));
            }
        });
        s.commit();
        true
    }

    /// A list's tasks dated from `from` to `to` (both included), for the
    /// calendar. Completed ones are in when `show_completed`.
    pub fn calendar(
        &self,
        list_id: String,
        from: String,
        to: String,
        show_completed: bool,
    ) -> Vec<TaskRow> {
        let s = self.lock();
        let today = ops::today();
        let (Some(from), Some(to)) = (parse_day(&from), parse_day(&to)) else {
            return Vec::new();
        };
        let view = view_of(&list_id).unwrap_or(View::Search(String::new()));
        let tasks: Vec<&Task> = if list_id == "today"
            || list_id == "upcoming"
            || list_id == "inbox"
            || list_id.is_empty()
        {
            // Every dated task: the calendar of the whole data.
            s.data
                .tasks
                .iter()
                .filter(|t| show_completed || !t.is_checked)
                .collect()
        } else {
            s.data.view_tasks(&view, today, show_completed)
        };
        let mut out: Vec<TaskRow> = tasks
            .into_iter()
            .filter(|t| !t.is_note() && t.due_date.is_some_and(|d| d >= from && d <= to))
            .map(|t| s.row(t, 0, None, today))
            .collect();
        out.sort_by(|a, b| {
            (
                a.due_date.clone(),
                a.due_time.clone().unwrap_or_else(|| "99".into()),
                a.priority,
            )
                .cmp(&(
                    b.due_date.clone(),
                    b.due_time.clone().unwrap_or_else(|| "99".into()),
                    b.priority,
                ))
        });
        out
    }

    /// The first day of the week holding `day`, by the first day of week setting.
    pub fn week_start(&self, day: String) -> String {
        let first = self.lock().data.settings.first_day_of_week;
        parse_day(&day)
            .map(|d| week_start(d, first).format("%Y-%m-%d").to_string())
            .unwrap_or(day)
    }

    /// What "Plan my day" goes through: late, due today, deadlines close
    /// by, then undated important tasks and the Inbox.
    pub fn plan_day(&self) -> Vec<TaskRow> {
        let s = self.lock();
        let today = ops::today();
        plan_candidates(&s.data, today)
            .iter()
            .filter_map(|id| s.data.task(id))
            .map(|t| s.row(t, 0, None, today))
            .collect()
    }

    /// One step of "Plan my day": today, tomorrow, next week, someday or done.
    pub fn plan_step(&self, id: String, what: String) -> bool {
        let today = ops::today();
        let day = match what.as_str() {
            "today" => Some(today),
            "tomorrow" => Some(today + Duration::days(1)),
            "next week" => {
                Some(today + Duration::days(7 - today.weekday().num_days_from_monday() as i64))
            }
            _ => None,
        };
        if let Some(day) = day {
            let time = self.lock().data.task(&id).and_then(|t| t.due_time.clone());
            return self.set_due(id, Some(day.format("%Y-%m-%d").to_string()), time);
        }
        match what.as_str() {
            "someday" => self.bulk(vec![id], "someday".into()) > 0,
            "done" => self.toggle(id).completed,
            _ => false,
        }
    }

    /// Whether "Plan my day" should open by itself now (once a day, when
    /// the setting asks for it and there is something to plan). Marks the
    /// day as offered.
    pub fn plan_day_due(&self) -> bool {
        let mut s = self.lock();
        let today = ops::today();
        if !s.data.settings.plan_day_prompt || s.data.settings.plan_day_last == today.to_string() {
            return false;
        }
        s.data.settings.plan_day_last = today.to_string();
        s.commit();
        !plan_candidates(&s.data, today).is_empty()
    }
}
