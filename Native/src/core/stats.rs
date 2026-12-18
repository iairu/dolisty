//! Numbers for the Statistics page, worked out from the action log, the
//! tasks and the focus sessions.

use super::model::AppData;
use chrono::{Duration, Local, NaiveDate};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    /// Completed tasks per day, oldest first.
    pub per_day: Vec<(NaiveDate, u32)>,
    /// Focus minutes per day, same days.
    pub focus_per_day: Vec<(NaiveDate, u32)>,
    /// Completed tasks per project over the period, most first.
    pub per_project: Vec<(String, u32)>,
    pub completed: u32,
    /// Closed as "won't do" over the period; not counted as completed.
    pub cancelled: u32,
    pub created: u32,
    /// Completed on or before their due date, of those that had one.
    pub on_time: (u32, u32),
    pub open: u32,
    pub overdue: u32,
    pub focus_minutes: u32,
    /// The weekday with the most completed tasks, 0 = Sunday.
    pub best_weekday: Option<u32>,
}

pub fn stats(data: &AppData, today: NaiveDate, days: i64) -> Stats {
    let from = today - Duration::days(days - 1);
    let local = |t: chrono::DateTime<chrono::Utc>| t.with_timezone(&Local).date_naive();
    let mut per_day: BTreeMap<NaiveDate, u32> =
        (0..days).map(|i| (from + Duration::days(i), 0)).collect();
    let mut focus: BTreeMap<NaiveDate, u32> = per_day.clone();
    let mut per_project: BTreeMap<String, u32> = BTreeMap::new();
    let mut weekdays = [0u32; 7];
    let mut created = 0;
    let mut cancelled = 0;
    for log in &data.action_logs {
        let day = local(log.timestamp);
        if day < from || day > today {
            continue;
        }
        match log.action_type.as_str() {
            "completed" => {
                *per_day.entry(day).or_default() += 1;
                let project = if log.project_name.is_empty() {
                    crate::i18n::t("Inbox").to_string()
                } else {
                    log.project_name.clone()
                };
                *per_project.entry(project).or_default() += 1;
                use chrono::Datelike;
                weekdays[day.weekday().num_days_from_sunday() as usize] += 1;
            }
            "created" if log.task_id.is_some() => created += 1,
            "cancelled" => cancelled += 1,
            _ => {}
        }
    }
    for s in &data.focus_sessions {
        let day = local(s.started_at);
        if day >= from && day <= today {
            *focus.entry(day).or_default() += s.minutes;
        }
    }
    let mut on_time = (0, 0);
    for t in data.tasks.iter().filter(|t| t.is_checked && !t.cancelled) {
        let (Some(done), Some(due)) = (t.completed_at, t.due_date) else {
            continue;
        };
        let done = local(done);
        if done < from || done > today {
            continue;
        }
        on_time.1 += 1;
        if done <= t.deadline.unwrap_or(due).max(due) {
            on_time.0 += 1;
        }
    }
    let open_tasks = data.tasks.iter().filter(|t| !t.is_checked && !t.is_note());
    let (mut open, mut overdue) = (0, 0);
    for t in open_tasks {
        open += 1;
        if t.due_date.is_some_and(|d| d < today) {
            overdue += 1;
        }
    }
    let mut per_project: Vec<(String, u32)> = per_project.into_iter().collect();
    per_project.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let completed = per_day.values().sum();
    let focus_minutes = focus.values().sum();
    Stats {
        per_day: per_day.into_iter().collect(),
        focus_per_day: focus.into_iter().collect(),
        per_project,
        completed,
        cancelled,
        created,
        on_time,
        open,
        overdue,
        focus_minutes,
        best_weekday: (completed > 0)
            .then(|| (0..7u32).max_by_key(|i| weekdays[*i as usize]))
            .flatten(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::FocusSession;
    use crate::core::ops::AddContext;

    #[test]
    fn counts_what_was_done() {
        let mut d = AppData::default();
        let now = Local::now().naive_local();
        let a = d
            .add_parsed(
                crate::core::parser::parse("One today #Work", now),
                &AddContext::default(),
            )
            .unwrap();
        d.add_parsed(
            crate::core::parser::parse("Two", now),
            &AddContext::default(),
        );
        d.toggle(&a, now);
        let c = d
            .add_parsed(
                crate::core::parser::parse("Three today", now),
                &AddContext::default(),
            )
            .unwrap();
        d.cancel(&c, now);
        d.focus_sessions.push(FocusSession {
            minutes: 25,
            ..FocusSession::default()
        });
        let s = stats(&d, now.date(), 14);
        assert_eq!(s.per_day.len(), 14);
        assert_eq!(s.completed, 1);
        assert_eq!(s.created, 3);
        assert_eq!(s.cancelled, 1);
        assert_eq!(s.per_project, vec![("Work".to_string(), 1)]);
        assert_eq!(s.on_time, (1, 1));
        assert_eq!(s.open, 1);
        assert_eq!(s.focus_minutes, 25);
        assert!(s.best_weekday.is_some());
    }
}
