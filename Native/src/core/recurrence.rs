//! Repeating tasks: working out the next date, reading "every 2 weeks" style
//! phrases, and describing a rule in words.

use super::model::{Frequency, RecurrenceRule, Task, Unit};
use crate::i18n::LocalFormat;
use crate::i18n::{mark, t, tf, tn};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Weekday};
use regex::Regex;
use std::sync::LazyLock;

const DAY_NAMES: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];
const DAY_SHORT: [&str; 7] = [
    mark("Sun"),
    mark("Mon"),
    mark("Tue"),
    mark("Wed"),
    mark("Thu"),
    mark("Fri"),
    mark("Sat"),
];

/// 0 = Sunday … 6 = Saturday, the numbering the stored rules use.
pub fn dow(d: NaiveDate) -> u8 {
    d.weekday().num_days_from_sunday() as u8
}

fn add_months(d: NaiveDateTime, n: u32) -> NaiveDateTime {
    d.checked_add_months(Months::new(n)).unwrap_or(d)
}

/// The next moment the rule fires after `from`, or `None` past its end date.
pub fn next_after(rule: &RecurrenceRule, from: NaiveDateTime) -> Option<NaiveDateTime> {
    let n = rule.interval.unwrap_or(1).max(1);
    let next = match rule.frequency {
        Frequency::Hourly => from + Duration::hours(n as i64),
        Frequency::Daily => from + Duration::days(n as i64),
        Frequency::Weekly => {
            if rule.days_of_week.is_empty() {
                from + Duration::weeks(n as i64)
            } else {
                let today = dow(from.date()) as i64;
                let add = rule
                    .days_of_week
                    .iter()
                    .map(|&d| (d as i64 - today - 1).rem_euclid(7) + 1)
                    .min()
                    .unwrap_or(7);
                from + Duration::days(add)
            }
        }
        Frequency::Monthly => add_months(from, n),
        Frequency::Yearly => add_months(from, 12 * n),
        Frequency::Weekdays => {
            let mut d = from + Duration::days(1);
            while matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
                d += Duration::days(1);
            }
            d
        }
        Frequency::Custom => match rule.custom_unit {
            Some(Unit::Hours) => from + Duration::hours(n as i64),
            Some(Unit::Days) => from + Duration::days(n as i64),
            Some(Unit::Weeks) => from + Duration::weeks(n as i64),
            Some(Unit::Months) => add_months(from, n),
            Some(Unit::Years) => add_months(from, 12 * n),
            None => from + Duration::days(n as i64),
        },
    };
    match rule.end_date {
        Some(end) if next.date() > end => None,
        _ => Some(next),
    }
}

pub fn is_hourly(rule: &RecurrenceRule) -> bool {
    rule.frequency == Frequency::Hourly
        || (rule.frequency == Frequency::Custom && rule.custom_unit == Some(Unit::Hours))
}

/// The copy of a repeating task that replaces it once it is ticked off. The
/// next date counts from the moment of completion, not from the old due date.
pub fn next_occurrence(task: &Task, now: NaiveDateTime) -> Option<Task> {
    let rule = task
        .recurrence_rule
        .as_ref()
        .filter(|_| task.is_recurring)?;
    let next = next_after(rule, now)?;
    let mut clone = Task {
        id: super::model::new_id(),
        is_checked: false,
        completed_at: None,
        due_date: Some(next.date()),
        // A deadline keeps its distance from the due date.
        deadline: match (task.deadline, task.due_date) {
            (Some(deadline), Some(due)) => Some(next.date() + (deadline - due)),
            (deadline, _) => deadline,
        },
        someday: false,
        original_task_id: Some(task.id.clone()),
        parent_id: None,
        comments: Vec::new(),
        ..task.clone()
    };
    let stamp = chrono::Utc::now();
    clone.created_date = stamp;
    clone.updated_at = stamp;
    clone.kanban_order = stamp.timestamp_millis() as f64;
    if is_hourly(rule) {
        clone.due_time = Some(next.format("%H:%M").to_string());
    }
    Some(clone)
}

/// Future dates a repeating task will land on between `start` and `end`
/// (inclusive), not counting its current due date. Used by the calendar.
pub fn occurrences(task: &Task, start: NaiveDate, end: NaiveDate) -> Vec<NaiveDate> {
    let (Some(rule), Some(due)) = (
        task.recurrence_rule.as_ref().filter(|_| task.is_recurring),
        task.due_date,
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut current = due;
    for _ in 0..1000 {
        if current > end {
            break;
        }
        if current >= start && current > due {
            out.push(current);
        }
        let from = current.and_hms_opt(12, 0, 0).unwrap_or_default();
        match next_after(rule, from).map(|n| n.date()) {
            Some(next) if next > current => current = next,
            // Hourly rules do not move the date: show them once a day.
            Some(_) => current += Duration::days(1),
            None => break,
        }
    }
    out
}

static EVERY_N: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^every\s+(\d+)\s+(hour|day|week|month|year)s?$").unwrap());

/// Reads "daily", "every 3 days", "every monday and friday", "weekdays" …
pub fn parse_recurrence(input: &str) -> Option<RecurrenceRule> {
    let s = input.trim().to_lowercase();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let simple = |frequency| {
        Some(RecurrenceRule {
            frequency,
            interval: Some(1),
            ..Default::default()
        })
    };
    match s.as_str() {
        "hourly" | "every hour" => return simple(Frequency::Hourly),
        "daily" | "every day" => return simple(Frequency::Daily),
        "weekly" | "every week" | "once a week" => return simple(Frequency::Weekly),
        "monthly" | "every month" | "once a month" => return simple(Frequency::Monthly),
        "yearly" | "annually" | "every year" => return simple(Frequency::Yearly),
        "weekdays" | "every weekday" | "every weekdays" => {
            return Some(RecurrenceRule {
                frequency: Frequency::Weekdays,
                ..Default::default()
            })
        }
        _ => {}
    }
    if let Some(c) = EVERY_N.captures(&s) {
        let interval: u32 = c[1].parse().ok().filter(|n| *n > 0)?;
        let unit = match &c[2] {
            "hour" => Unit::Hours,
            "day" => Unit::Days,
            "week" => Unit::Weeks,
            "month" => Unit::Months,
            _ => Unit::Years,
        };
        return Some(RecurrenceRule {
            frequency: Frequency::Custom,
            interval: Some(interval),
            custom_unit: Some(unit),
            ..Default::default()
        });
    }
    if s.starts_with("every ") {
        let days: Vec<u8> = (0..7u8)
            .filter(|&i| s.contains(DAY_NAMES[i as usize]))
            .collect();
        if !days.is_empty() {
            return Some(RecurrenceRule {
                frequency: Frequency::Weekly,
                days_of_week: days,
                ..Default::default()
            });
        }
    }
    None
}

static TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(\d{1,2})(?::(\d{2}))?\s*(am|pm)?$").unwrap());

/// "9am" → "09:00", "2:30pm" → "14:30", "17:05" → "17:05".
pub fn parse_time(input: &str) -> Option<String> {
    let c = TIME.captures(input.trim())?;
    let mut hours: u32 = c[1].parse().ok()?;
    let minutes: u32 = c
        .get(2)
        .map(|m| m.as_str().parse().unwrap_or(99))
        .unwrap_or(0);
    if minutes > 59 {
        return None;
    }
    match c.get(3).map(|m| m.as_str().to_lowercase()) {
        Some(ampm) => {
            if !(1..=12).contains(&hours) {
                return None;
            }
            if ampm == "pm" && hours != 12 {
                hours += 12;
            } else if ampm == "am" && hours == 12 {
                hours = 0;
            }
        }
        None if hours > 23 => return None,
        None => {}
    }
    Some(format!("{hours:02}:{minutes:02}"))
}

/// "09:00" → "9 AM", "14:30" → "2:30 PM".
pub fn format_time(time: &str) -> String {
    let mut parts = time.split(':').map(|p| p.parse::<u32>().unwrap_or(0));
    let (h, m) = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
    if crate::i18n::current().code != "en" {
        return format!("{h}:{m:02}");
    }
    let ampm = if h >= 12 { "PM" } else { "AM" };
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    if m == 0 {
        format!("{h12} {ampm}")
    } else {
        format!("{h12}:{m:02} {ampm}")
    }
}

pub fn describe(rule: &RecurrenceRule) -> String {
    let n = rule.interval.unwrap_or(1);
    let every = |one: &'static str, one_n: &'static str, many: &'static str| {
        if n > 1 {
            tn!(one_n, many, n)
        } else {
            t(one).to_string()
        }
    };
    let mut out = match rule.frequency {
        Frequency::Hourly => every("Hourly", "Every {n} hour", "Every {n} hours"),
        Frequency::Daily => every("Daily", "Every {n} day", "Every {n} days"),
        Frequency::Weekly if !rule.days_of_week.is_empty() => {
            let days: Vec<&str> = rule
                .days_of_week
                .iter()
                .filter_map(|&d| DAY_SHORT.get(d as usize).map(|s| t(s)))
                .collect();
            tf!("Every {days}", days = days.join(", "))
        }
        Frequency::Weekly => every("Weekly", "Every {n} week", "Every {n} weeks"),
        Frequency::Monthly => every("Monthly", "Every {n} month", "Every {n} months"),
        Frequency::Yearly => every("Yearly", "Every {n} year", "Every {n} years"),
        Frequency::Weekdays => t("Every weekday (Mon-Fri)").to_string(),
        Frequency::Custom => match rule.custom_unit {
            Some(unit) => match unit {
                Unit::Hours => tn!("Every {n} hour", "Every {n} hours", n),
                Unit::Days => tn!("Every {n} day", "Every {n} days", n),
                Unit::Weeks => tn!("Every {n} week", "Every {n} weeks", n),
                Unit::Months => tn!("Every {n} month", "Every {n} months", n),
                Unit::Years => tn!("Every {n} year", "Every {n} years", n),
            },
            None => t("Custom").to_string(),
        },
    };
    if let Some(time) = &rule.time {
        out += &tf!(" at {time}", time = format_time(time));
    }
    if let Some(end) = rule.end_date {
        out += &tf!(" until {date}", date = end.lformat(t("%b %-d, %Y")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }
    fn noon(y: i32, m: u32, d: u32) -> NaiveDateTime {
        day(y, m, d).and_hms_opt(12, 0, 0).unwrap()
    }
    fn rule(s: &str) -> RecurrenceRule {
        parse_recurrence(s).unwrap_or_else(|| panic!("{s} did not parse"))
    }

    #[test]
    fn reads_the_phrases_the_quick_add_accepts() {
        assert_eq!(rule("daily").frequency, Frequency::Daily);
        assert_eq!(rule("Every Day").frequency, Frequency::Daily);
        assert_eq!(rule("every 3 days").custom_unit, Some(Unit::Days));
        assert_eq!(rule("every 2 weeks").interval, Some(2));
        assert_eq!(rule("weekdays").frequency, Frequency::Weekdays);
        assert_eq!(rule("every weekday").frequency, Frequency::Weekdays);
        assert_eq!(rule("every monday and friday").days_of_week, vec![1, 5]);
        assert_eq!(rule("annually").frequency, Frequency::Yearly);
        assert_eq!(rule("once a month").frequency, Frequency::Monthly);
        assert!(parse_recurrence("every so often").is_none());
        assert!(parse_recurrence("every 0 days").is_none());
    }

    #[test]
    fn next_dates() {
        assert_eq!(
            next_after(&rule("daily"), noon(2026, 12, 7))
                .unwrap()
                .date(),
            day(2026, 12, 8)
        );
        assert_eq!(
            next_after(&rule("weekly"), noon(2026, 12, 7))
                .unwrap()
                .date(),
            day(2026, 12, 14)
        );
        assert_eq!(
            next_after(&rule("every 2 weeks"), noon(2026, 12, 7))
                .unwrap()
                .date(),
            day(2026, 12, 21)
        );
        // Friday → Monday.
        assert_eq!(
            next_after(&rule("weekdays"), noon(2026, 12, 11))
                .unwrap()
                .date(),
            day(2026, 12, 14)
        );
        // 31 January → the last day of February.
        assert_eq!(
            next_after(&rule("monthly"), noon(2026, 1, 31))
                .unwrap()
                .date(),
            day(2026, 2, 28)
        );
        assert_eq!(
            next_after(&rule("yearly"), noon(2024, 2, 29))
                .unwrap()
                .date(),
            day(2025, 2, 28)
        );
        // Monday 7 Dec 2026, rule Mon+Fri → Friday; from Friday → next Monday.
        let mf = rule("every monday and friday");
        assert_eq!(
            next_after(&mf, noon(2026, 12, 7)).unwrap().date(),
            day(2026, 12, 11)
        );
        assert_eq!(
            next_after(&mf, noon(2026, 12, 11)).unwrap().date(),
            day(2026, 12, 14)
        );
        assert_eq!(
            next_after(&rule("every 3 hours"), noon(2026, 12, 7)).unwrap(),
            day(2026, 12, 7).and_hms_opt(15, 0, 0).unwrap()
        );
    }

    #[test]
    fn stops_at_the_end_date() {
        let mut r = rule("daily");
        r.end_date = Some(day(2026, 12, 8));
        assert!(next_after(&r, noon(2026, 12, 7)).is_some());
        assert!(next_after(&r, noon(2026, 12, 8)).is_none());
    }

    #[test]
    fn completing_a_repeating_task_makes_the_next_one() {
        let mut t = Task::new("Water plants");
        t.is_recurring = true;
        t.recurrence_rule = Some(rule("every 3 days"));
        t.due_date = Some(day(2026, 12, 1));
        t.due_time = Some("07:00".into());
        t.is_checked = true;
        let next = next_occurrence(&t, noon(2026, 12, 7)).unwrap();
        assert_ne!(next.id, t.id);
        assert!(!next.is_checked);
        assert_eq!(next.due_date, Some(day(2026, 12, 10)));
        assert_eq!(next.due_time.as_deref(), Some("07:00"));
        assert_eq!(next.original_task_id.as_deref(), Some(t.id.as_str()));
        t.is_recurring = false;
        assert!(next_occurrence(&t, noon(2026, 12, 7)).is_none());
    }

    #[test]
    fn calendar_occurrences() {
        let mut t = Task::new("Standup");
        t.is_recurring = true;
        t.recurrence_rule = Some(rule("weekdays"));
        t.due_date = Some(day(2026, 12, 7));
        let got = occurrences(&t, day(2026, 12, 7), day(2026, 12, 14));
        assert_eq!(
            got,
            vec![
                day(2026, 12, 8),
                day(2026, 12, 9),
                day(2026, 12, 10),
                day(2026, 12, 11),
                day(2026, 12, 14)
            ]
        );
    }

    #[test]
    fn times() {
        assert_eq!(parse_time("9am").as_deref(), Some("09:00"));
        assert_eq!(parse_time("2:30pm").as_deref(), Some("14:30"));
        assert_eq!(parse_time("12am").as_deref(), Some("00:00"));
        assert_eq!(parse_time("12 PM").as_deref(), Some("12:00"));
        assert_eq!(parse_time("17:05").as_deref(), Some("17:05"));
        assert_eq!(parse_time("13pm"), None);
        assert_eq!(parse_time("25:00"), None);
        assert_eq!(format_time("09:00"), "9 AM");
        assert_eq!(format_time("14:30"), "2:30 PM");
        assert_eq!(format_time("00:05"), "12:05 AM");
    }

    #[test]
    fn descriptions() {
        assert_eq!(describe(&rule("daily")), "Daily");
        assert_eq!(describe(&rule("every 2 weeks")), "Every 2 weeks");
        assert_eq!(describe(&rule("every monday and friday")), "Every Mon, Fri");
        let mut r = rule("weekdays");
        r.time = Some("10:30".into());
        assert_eq!(describe(&r), "Every weekday (Mon-Fri) at 10:30 AM");
    }
}
