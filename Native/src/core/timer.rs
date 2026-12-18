//! Time spent on a task, next to how long it was meant to take (its
//! `duration`, the estimate).
//!
//! Time comes from three places: minutes logged by hand or with the task's
//! start/stop timer (`Task::time_spent`), focus sessions run for the task,
//! and the timer while it runs. One timer runs at a time: starting one stops
//! the others, and completing or deleting a task stops its own.

use super::model::{AppData, Task};
use super::parser::format_duration;
use chrono::{DateTime, Utc};

/// Whole minutes the timer of `t` has run so far (0 when it is stopped).
pub fn running_minutes(t: &Task, now: DateTime<Utc>) -> u32 {
    t.timer_started
        .map(|start| ((now - start).num_seconds().max(0) / 60) as u32)
        .unwrap_or(0)
}

/// Seconds the timer of `t` has run, for a ticking clock.
pub fn running_seconds(t: &Task, now: DateTime<Utc>) -> Option<i64> {
    t.timer_started
        .map(|start| (now - start).num_seconds().max(0))
}

/// Stop the timer of `t`, if it runs, adding its time. Returns the minutes
/// added. Does not stamp the task.
pub fn settle(t: &mut Task, now: DateTime<Utc>) -> u32 {
    if t.timer_started.is_none() {
        return 0;
    }
    let minutes = running_minutes(t, now);
    t.time_spent = t.time_spent.saturating_add(minutes);
    t.timer_started = None;
    minutes
}

/// `12:05` or `1:02:05`, for a running timer.
pub fn clock(seconds: i64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

impl AppData {
    /// All the minutes spent on a task, its running timer included.
    pub fn spent_minutes(&self, t: &Task, now: DateTime<Utc>) -> u32 {
        let focus: u32 = self
            .focus_sessions
            .iter()
            .filter(|s| s.task_id.as_deref() == Some(t.id.as_str()))
            .map(|s| s.minutes)
            .sum();
        t.time_spent + focus + running_minutes(t, now)
    }

    /// "1h 10m" or, with an estimate, "1h 10m of 2h". `None` when no time
    /// was spent and the timer is not running.
    pub fn spent_label(&self, t: &Task, now: DateTime<Utc>) -> Option<String> {
        let spent = self.spent_minutes(t, now);
        if spent == 0 && t.timer_started.is_none() {
            return None;
        }
        let done = if spent == 0 {
            "0m".to_string()
        } else {
            format_duration(spent)
        };
        Some(match t.duration {
            Some(estimate) if estimate > 0 => crate::tf!(
                "{spent} of {estimate}",
                spent = done,
                estimate = format_duration(estimate)
            ),
            _ => done,
        })
    }

    /// Whether more time went into a task than its estimate.
    pub fn over_estimate(&self, t: &Task, now: DateTime<Utc>) -> bool {
        t.duration
            .is_some_and(|e| e > 0 && self.spent_minutes(t, now) > e)
    }

    /// The task whose timer runs, if any.
    pub fn running_timer(&self) -> Option<&Task> {
        self.tasks.iter().find(|t| t.timer_started.is_some())
    }

    /// Start the timer of a task, stopping any other. Returns false when
    /// the task is not there or its timer already runs.
    pub fn start_timer(&mut self, id: &str) -> bool {
        let now = Utc::now();
        if self.task(id).is_none_or(|t| t.timer_started.is_some()) {
            return false;
        }
        let others: Vec<String> = self
            .tasks
            .iter()
            .filter(|t| t.timer_started.is_some())
            .map(|t| t.id.clone())
            .collect();
        for other in others {
            self.edit(&other, "time", |t| {
                settle(t, now);
            });
        }
        self.edit(id, "time", |t| t.timer_started = Some(now));
        true
    }

    /// Stop the timer of a task. Returns the minutes it added, or `None`
    /// when it was not running.
    pub fn stop_timer(&mut self, id: &str) -> Option<u32> {
        let now = Utc::now();
        self.task(id)?.timer_started?;
        let mut added = 0;
        self.edit(id, "time", |t| added = settle(t, now));
        Some(added)
    }

    /// Set the minutes logged by hand (focus sessions still count on top).
    pub fn set_time_spent(&mut self, id: &str, minutes: u32) {
        self.edit(id, "time", |t| t.time_spent = minutes);
    }

    /// Add minutes by hand, such as "+15m".
    pub fn add_time_spent(&mut self, id: &str, minutes: u32) {
        self.edit(id, "time", |t| {
            t.time_spent = t.time_spent.saturating_add(minutes)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::FocusSession;
    use chrono::Duration;

    #[test]
    fn spent_time_adds_logged_focus_and_running_minutes() {
        let mut d = AppData::default();
        let mut t = Task::new("Write report");
        t.duration = Some(120);
        t.time_spent = 30;
        let id = t.id.clone();
        d.tasks.push(t);
        d.focus_sessions.push(FocusSession {
            task_id: Some(id.clone()),
            minutes: 25,
            ..FocusSession::default()
        });
        let now = Utc::now();
        assert_eq!(d.spent_minutes(d.task(&id).unwrap(), now), 55);
        d.task_mut(&id).unwrap().timer_started = Some(now - Duration::minutes(10));
        assert_eq!(d.spent_minutes(d.task(&id).unwrap(), now), 65);
        assert_eq!(
            d.spent_label(d.task(&id).unwrap(), now).as_deref(),
            Some("1h 5m of 2h")
        );
        assert!(!d.over_estimate(d.task(&id).unwrap(), now));
        assert!(d.over_estimate(d.task(&id).unwrap(), now + Duration::minutes(60)));
    }

    #[test]
    fn one_timer_runs_at_a_time_and_stopping_keeps_the_time() {
        let mut d = AppData::default();
        let a = Task::new("A");
        let b = Task::new("B");
        let (ia, ib) = (a.id.clone(), b.id.clone());
        d.tasks = vec![a, b];
        assert!(d.start_timer(&ia));
        assert!(!d.start_timer(&ia));
        d.task_mut(&ia).unwrap().timer_started = Some(Utc::now() - Duration::minutes(7));
        assert!(d.start_timer(&ib));
        assert_eq!(d.task(&ia).unwrap().time_spent, 7);
        assert!(d.task(&ia).unwrap().timer_started.is_none());
        assert_eq!(d.running_timer().unwrap().id, ib);
        assert_eq!(d.stop_timer(&ib), Some(0));
        assert_eq!(d.stop_timer(&ib), None);
        assert!(d.running_timer().is_none());
    }

    #[test]
    fn completing_a_task_stops_its_timer() {
        let mut d = AppData::default();
        let mut t = Task::new("A");
        t.timer_started = Some(Utc::now() - Duration::minutes(3));
        let id = t.id.clone();
        d.tasks.push(t);
        d.toggle(&id, chrono::Local::now().naive_local());
        let t = d.task(&id).unwrap();
        assert!(t.timer_started.is_none());
        assert_eq!(t.time_spent, 3);
    }

    #[test]
    fn a_clock_reads_minutes_and_seconds() {
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(3725), "1:02:05");
    }
}
