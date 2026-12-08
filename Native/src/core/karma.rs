//! Game mode: karma points, levels, streaks and achievements, all worked out
//! from the "completed" entries in the action log.

use super::model::{ActionLog, AppData};
use crate::i18n::mark;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Timelike, Utc, Weekday};
use std::collections::BTreeSet;

pub const POINTS_PER_TASK: u32 = 10;
/// Karma for each finished focus period and each habit ticked off.
pub const POINTS_PER_FOCUS: u32 = 5;
pub const POINTS_PER_HABIT: u32 = 2;
pub const DAILY_GOAL: u32 = 5;
pub const WEEKLY_GOAL: u32 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Level {
    pub level: u32,
    /// Points at which this level started and the next one starts.
    pub floor: u32,
    pub next: u32,
}

/// Level 2 at 100 points, level 3 at 250, level 4 at 450: each level needs
/// 50 more than the one before.
pub fn level_for(points: u32) -> Level {
    let (mut level, mut floor, mut next) = (1u32, 0u32, 100u32);
    while points >= next {
        level += 1;
        floor = next;
        next = 100 * level + 50 * level * (level - 1) / 2;
    }
    Level { level, floor, next }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Achievement {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub target: u32,
}

pub const ACHIEVEMENTS: [Achievement; 12] = [
    Achievement {
        id: "first_task",
        title: mark("First Step"),
        description: mark("Complete your first task"),
        category: mark("Milestone"),
        target: 1,
    },
    Achievement {
        id: "ten_tasks",
        title: mark("Getting Things Done"),
        description: mark("Complete 10 tasks"),
        category: mark("Milestone"),
        target: 10,
    },
    Achievement {
        id: "fifty_tasks",
        title: mark("Productivity Pro"),
        description: mark("Complete 50 tasks"),
        category: mark("Milestone"),
        target: 50,
    },
    Achievement {
        id: "hundred_tasks",
        title: mark("Master Achiever"),
        description: mark("Complete 100 tasks"),
        category: mark("Milestone"),
        target: 100,
    },
    Achievement {
        id: "first_streak",
        title: mark("On Fire"),
        description: mark("Keep a 3-day streak"),
        category: mark("Streak"),
        target: 3,
    },
    Achievement {
        id: "week_streak",
        title: mark("Week Warrior"),
        description: mark("Keep a 7-day streak"),
        category: mark("Streak"),
        target: 7,
    },
    Achievement {
        id: "month_streak",
        title: mark("Unstoppable"),
        description: mark("Keep a 30-day streak"),
        category: mark("Streak"),
        target: 30,
    },
    Achievement {
        id: "daily_goal",
        title: mark("Daily Champion"),
        description: mark("Complete 5 tasks in one day"),
        category: mark("Productivity"),
        target: 5,
    },
    Achievement {
        id: "weekly_goal",
        title: mark("Weekly Winner"),
        description: mark("Complete 25 tasks in seven days"),
        category: mark("Productivity"),
        target: 25,
    },
    Achievement {
        id: "early_bird",
        title: mark("Early Bird"),
        description: mark("Complete a task before 7 AM"),
        category: mark("Special"),
        target: 1,
    },
    Achievement {
        id: "night_owl",
        title: mark("Night Owl"),
        description: mark("Complete a task after 11 PM"),
        category: mark("Special"),
        target: 1,
    },
    Achievement {
        id: "weekend_warrior",
        title: mark("Weekend Warrior"),
        description: mark("Complete 5 tasks on weekends"),
        category: mark("Special"),
        target: 5,
    },
];

#[derive(Debug, Clone, PartialEq)]
pub struct Karma {
    pub completed: u32,
    pub points: u32,
    pub level: Level,
    pub streak: u32,
    pub today: u32,
    pub week: u32,
    /// Completed tasks per day for the last seven days, oldest first.
    pub last_days: Vec<(NaiveDate, u32)>,
}

fn local(t: DateTime<Utc>) -> chrono::NaiveDateTime {
    t.with_timezone(&Local).naive_local()
}

fn completed(logs: &[ActionLog]) -> impl Iterator<Item = chrono::NaiveDateTime> + '_ {
    logs.iter()
        .filter(|l| l.action_type == "completed")
        .map(|l| local(l.timestamp))
}

/// Days in a row with at least one completed task, ending today, or
/// yesterday when nothing is done yet today.
pub fn streak(logs: &[ActionLog], today: NaiveDate) -> u32 {
    let days: BTreeSet<NaiveDate> = completed(logs).map(|t| t.date()).collect();
    let mut day = if days.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut count = 0;
    while days.contains(&day) {
        count += 1;
        day -= Duration::days(1);
    }
    count
}

pub fn karma(data: &AppData, today: NaiveDate) -> Karma {
    let times: Vec<chrono::NaiveDateTime> = completed(&data.action_logs).collect();
    let on = |d: NaiveDate| times.iter().filter(|t| t.date() == d).count() as u32;
    let habit_days: usize = data.habits.iter().map(|h| h.done.len()).sum();
    let points = times.len() as u32 * POINTS_PER_TASK
        + data.focus_sessions.len() as u32 * POINTS_PER_FOCUS
        + habit_days as u32 * POINTS_PER_HABIT;
    Karma {
        completed: times.len() as u32,
        points,
        level: level_for(points),
        streak: streak(&data.action_logs, today),
        today: on(today),
        week: times
            .iter()
            .filter(|t| t.date() > today - Duration::days(7) && t.date() <= today)
            .count() as u32,
        last_days: (0..7)
            .rev()
            .map(|i| today - Duration::days(i))
            .map(|d| (d, on(d)))
            .collect(),
    }
}

/// How far along each achievement is.
pub fn progress(data: &AppData, today: NaiveDate) -> Vec<(Achievement, u32, bool)> {
    let k = karma(data, today);
    let times: Vec<chrono::NaiveDateTime> = completed(&data.action_logs).collect();
    let best_day = {
        let mut days: std::collections::BTreeMap<NaiveDate, u32> = Default::default();
        for t in &times {
            *days.entry(t.date()).or_default() += 1;
        }
        days.values().copied().max().unwrap_or(0)
    };
    ACHIEVEMENTS
        .iter()
        .map(|a| {
            let value = match a.id {
                "first_task" | "ten_tasks" | "fifty_tasks" | "hundred_tasks" => k.completed,
                "first_streak" | "week_streak" | "month_streak" => k.streak,
                "daily_goal" => best_day.max(k.today),
                "weekly_goal" => k.week,
                "early_bird" => u32::from(times.iter().any(|t| t.hour() < 7)),
                "night_owl" => u32::from(times.iter().any(|t| t.hour() >= 23)),
                _ => times
                    .iter()
                    .filter(|t| matches!(t.weekday(), Weekday::Sat | Weekday::Sun))
                    .count() as u32,
            };
            let unlocked = data.unlocked_achievements.iter().any(|u| u == a.id);
            (
                *a,
                if unlocked { value.max(a.target) } else { value },
                unlocked,
            )
        })
        .collect()
}

/// Record achievements reached since the last look. Once unlocked, an
/// achievement stays unlocked. Returns the new ones.
pub fn unlock_new(data: &mut AppData, today: NaiveDate) -> Vec<Achievement> {
    let fresh: Vec<Achievement> = progress(data, today)
        .into_iter()
        .filter(|(a, value, unlocked)| !unlocked && *value >= a.target)
        .map(|(a, _, _)| a)
        .collect();
    data.unlocked_achievements
        .extend(fresh.iter().map(|a| a.id.to_string()));
    fresh
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn done_at(d: &mut AppData, y: i32, m: u32, day: u32, h: u32) {
        let t = Local
            .with_ymd_and_hms(y, m, day, h, 0, 0)
            .unwrap()
            .with_timezone(&Utc);
        d.action_logs.push(ActionLog {
            action_type: "completed".into(),
            timestamp: t,
            ..Default::default()
        });
    }
    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn levels() {
        assert_eq!(
            level_for(0),
            Level {
                level: 1,
                floor: 0,
                next: 100
            }
        );
        assert_eq!(level_for(99).level, 1);
        assert_eq!(
            level_for(100),
            Level {
                level: 2,
                floor: 100,
                next: 250
            }
        );
        assert_eq!(
            level_for(250),
            Level {
                level: 3,
                floor: 250,
                next: 450
            }
        );
        assert_eq!(level_for(449).level, 3);
    }

    #[test]
    fn streaks_count_back_from_today_or_yesterday() {
        let mut d = AppData::default();
        assert_eq!(streak(&d.action_logs, day(7)), 0);
        for n in [4, 5, 6] {
            done_at(&mut d, 2026, 12, n, 12);
        }
        assert_eq!(streak(&d.action_logs, day(7)), 3, "today is still open");
        assert_eq!(streak(&d.action_logs, day(8)), 0, "a missed day breaks it");
        done_at(&mut d, 2026, 12, 7, 9);
        assert_eq!(streak(&d.action_logs, day(7)), 4);
    }

    #[test]
    fn points_and_week() {
        let mut d = AppData::default();
        done_at(&mut d, 2026, 11, 20, 12);
        done_at(&mut d, 2026, 12, 6, 12);
        done_at(&mut d, 2026, 12, 7, 12);
        let k = karma(&d, day(7));
        assert_eq!((k.completed, k.points, k.today, k.week), (3, 30, 1, 2));
        assert_eq!(k.last_days.len(), 7);
        assert_eq!(k.last_days[6], (day(7), 1));
    }

    #[test]
    fn achievements_unlock_once_and_stay() {
        let mut d = AppData::default();
        done_at(&mut d, 2026, 12, 5, 6); // Saturday, before 7
        let fresh = unlock_new(&mut d, day(7));
        let ids: Vec<&str> = fresh.iter().map(|a| a.id).collect();
        assert_eq!(ids, vec!["first_task", "early_bird"]);
        assert!(unlock_new(&mut d, day(7)).is_empty());
        d.action_logs.clear();
        let all = progress(&d, day(7));
        assert!(
            all.iter().find(|(a, _, _)| a.id == "first_task").unwrap().2,
            "still unlocked after the tick is undone"
        );
    }
}
