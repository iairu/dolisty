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

/// The longest step a rule takes: a century of hours. A larger number, in a
/// damaged file or typed by accident, would leave the calendar's range.
const MAX_INTERVAL: u32 = 100 * 366 * 24;

/// `d` and `by` together, or `d` when that is past the last date there is.
pub(crate) fn later(d: NaiveDateTime, by: Duration) -> NaiveDateTime {
    d.checked_add_signed(by).unwrap_or(d)
}

/// The same for a day.
pub(crate) fn days_later(d: NaiveDate, by: Duration) -> NaiveDate {
    d.checked_add_signed(by).unwrap_or(d)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default();
    let next = first
        .checked_add_months(Months::new(1))
        .unwrap_or(first + Duration::days(31));
    (next - first).num_days() as u32
}

/// Whether the rule picks a day inside each month: "the 15th", "the 2nd
/// Tuesday", "the last workday".
pub fn is_monthly_pattern(rule: &RecurrenceRule) -> bool {
    let monthly = rule.frequency == Frequency::Monthly
        || (rule.frequency == Frequency::Custom && rule.custom_unit == Some(Unit::Months));
    monthly
        && (rule.workday_of_month.is_some()
            || (rule.week_of_month.is_some() && !rule.days_of_week.is_empty())
            || rule.day_of_month.is_some())
}

/// The day the rule picks in one month, if that month has it.
fn day_in_month(rule: &RecurrenceRule, year: i32, month: u32) -> Option<NaiveDate> {
    let len = days_in_month(year, month);
    let date = |d: u32| NaiveDate::from_ymd_opt(year, month, d);
    if let Some(n) = rule.workday_of_month {
        let workdays: Vec<NaiveDate> = (1..=len)
            .filter_map(date)
            .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
            .collect();
        return if n < 0 {
            workdays.last().copied()
        } else {
            workdays.get((n.max(1) - 1) as usize).copied()
        };
    }
    if let (Some(n), Some(&wd)) = (rule.week_of_month, rule.days_of_week.first()) {
        let matching: Vec<NaiveDate> = (1..=len)
            .filter_map(date)
            .filter(|d| dow(*d) == wd)
            .collect();
        return if n < 0 {
            matching.last().copied()
        } else {
            matching.get((n.max(1) - 1) as usize).copied()
        };
    }
    // The 31st in a shorter month is its last day.
    date((rule.day_of_month.unwrap_or(1).max(1) as u32).min(len))
}

/// The first day the monthly pattern picks after `from`, `n` months apart.
fn next_in_months(rule: &RecurrenceRule, from: NaiveDateTime, n: u32) -> NaiveDateTime {
    let start = from.date().with_day(1).unwrap_or(from.date());
    // This month first, if its day is still ahead; then every n months.
    if let Some(d) = day_in_month(rule, start.year(), start.month()).filter(|d| *d > from.date()) {
        return d.and_time(from.time());
    }
    let mut month = start;
    for _ in 0..48 {
        month = month.checked_add_months(Months::new(n)).unwrap_or(month);
        if let Some(d) = day_in_month(rule, month.year(), month.month()) {
            return d.and_time(from.time());
        }
    }
    add_months(from, n)
}

/// The next moment the rule fires after `from`, or `None` past its end date.
pub fn next_after(rule: &RecurrenceRule, from: NaiveDateTime) -> Option<NaiveDateTime> {
    let n = rule.interval.unwrap_or(1).clamp(1, MAX_INTERVAL);
    let next = match rule.frequency {
        _ if is_monthly_pattern(rule) => next_in_months(rule, from, n),
        Frequency::Hourly => later(from, Duration::hours(n as i64)),
        Frequency::Daily => later(from, Duration::days(n as i64)),
        Frequency::Weekly => {
            if rule.days_of_week.is_empty() {
                later(from, Duration::weeks(n as i64))
            } else {
                let today = dow(from.date()) as i64;
                let add = rule
                    .days_of_week
                    .iter()
                    .map(|&d| (d as i64 - today - 1).rem_euclid(7) + 1)
                    .min()
                    .unwrap_or(7);
                later(from, Duration::days(add))
            }
        }
        Frequency::Monthly => add_months(from, n),
        Frequency::Yearly => add_months(from, 12 * n),
        Frequency::Weekdays => {
            let day = Duration::days(1);
            let mut d = later(from, day);
            while matches!(d.weekday(), Weekday::Sat | Weekday::Sun) && later(d, day) > d {
                d = later(d, day);
            }
            d
        }
        Frequency::Custom => match rule.custom_unit {
            Some(Unit::Hours) => later(from, Duration::hours(n as i64)),
            Some(Unit::Days) => later(from, Duration::days(n as i64)),
            Some(Unit::Weeks) => later(from, Duration::weeks(n as i64)),
            Some(Unit::Months) => add_months(from, n),
            Some(Unit::Years) => add_months(from, 12 * n),
            None => later(from, Duration::days(n as i64)),
        },
    };
    match rule.end_date {
        Some(end) if next.date() > end => None,
        _ => Some(next),
    }
}

/// The first day on or after `from` that the rule lands on: where a new
/// repeating task starts ("every 2nd Tuesday" typed on a Monday).
pub fn first_on_or_after(rule: &RecurrenceRule, from: NaiveDate) -> NaiveDate {
    let start = days_later(from, Duration::days(-1))
        .and_hms_opt(12, 0, 0)
        .unwrap_or_default();
    if is_monthly_pattern(rule) {
        return next_after(rule, start).map(|d| d.date()).unwrap_or(from);
    }
    from
}

/// The due date and time of a task as one moment; noon when it has no time.
fn due_moment(task: &Task) -> Option<NaiveDateTime> {
    let due = task.due_date?;
    let time = task
        .due_time
        .as_deref()
        .and_then(|t| chrono::NaiveTime::parse_from_str(t, "%H:%M").ok())
        .unwrap_or_else(|| chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default());
    Some(due.and_time(time))
}

pub fn is_hourly(rule: &RecurrenceRule) -> bool {
    rule.frequency == Frequency::Hourly
        || (rule.frequency == Frequency::Custom && rule.custom_unit == Some(Unit::Hours))
}

/// When a repeating task comes back after it is ticked off at `now`. It
/// counts from the moment of completion, or, for a fixed schedule
/// (`from_due_date`), from the old due date: the first date after it that is
/// not already past.
pub fn next_date(task: &Task, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let rule = task
        .recurrence_rule
        .as_ref()
        .filter(|_| task.is_recurring)?;
    match due_moment(task).filter(|_| rule.from_due_date) {
        Some(due) => {
            let mut next = next_after(rule, due)?;
            let floor = if is_hourly(rule) {
                now
            } else {
                now.date().and_hms_opt(0, 0, 0)?
            };
            for _ in 0..10_000 {
                if next >= floor {
                    break;
                }
                next = next_after(rule, next)?;
            }
            Some(next)
        }
        None => next_after(rule, now),
    }
}

/// Move a repeating task on to its next date without ticking it off: skip
/// this one. The deadline keeps its distance. Returns the new date, or
/// `None` when the task does not repeat or the rule has ended.
pub fn skip(task: &mut Task) -> Option<NaiveDate> {
    let rule = task.recurrence_rule.clone().filter(|_| task.is_recurring)?;
    let due = due_moment(task)?;
    let next = next_after(&rule, due)?;
    if let (Some(deadline), Some(old)) = (task.deadline, task.due_date) {
        task.deadline = Some(next.date() + (deadline - old));
    }
    if let (Some(start), Some(old)) = (task.start_date, task.due_date) {
        task.start_date = Some(next.date() - (old - start));
    }
    task.due_date = Some(next.date());
    if is_hourly(&rule) {
        task.due_time = Some(next.format("%H:%M").to_string());
    }
    Some(next.date())
}

/// The copy of a repeating task that replaces it once it is ticked off. See
/// [`next_date`] for when it comes back.
pub fn next_occurrence(task: &Task, now: NaiveDateTime) -> Option<Task> {
    let rule = task
        .recurrence_rule
        .as_ref()
        .filter(|_| task.is_recurring)?;
    let next = next_date(task, now)?;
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
        // So does a start date: it hides the next copy until as many days
        // before its due date.
        start_date: match (task.start_date, task.due_date) {
            (Some(start), Some(due)) => Some(next.date() - (due - start)),
            _ => None,
        },
        cancelled: false,
        someday: false,
        original_task_id: Some(task.id.clone()),
        parent_id: None,
        comments: Vec::new(),
        time_spent: 0,
        timer_started: None,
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
            Some(_) => match current.succ_opt() {
                Some(next) => current = next,
                None => break,
            },
            None => break,
        }
    }
    out
}

static EVERY_N: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^every\s+(\d+)\s+(hour|day|week|month|year)s?$").unwrap());

/// Reads "daily", "every 3 days", "every monday and friday", "weekdays" …
pub fn parse_recurrence(input: &str) -> Option<RecurrenceRule> {
    parse_english(input).or_else(|| {
        // Or the whole text in the interface language: "každý pondelok".
        let text = input.trim();
        super::datewords::find_repeat(text, crate::i18n::current().code)
            .filter(|(range, _)| range.start == 0 && range.end == text.len())
            .map(|(_, rule)| rule)
    })
}

fn parse_english(input: &str) -> Option<RecurrenceRule> {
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
    if let Some(rule) = parse_monthly(&s) {
        return Some(rule);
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

/// "every 2nd tuesday", "every last friday of the month", "every last
/// workday", "every 15th", "monthly on the 15th", "every last day".
static MONTHLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:every|monthly(?:\s+on)?|each)\s+(?:(?:the\s+)?(first|second|third|fourth|fifth|last|1st|2nd|3rd|4th|5th|\d{1,2}(?:st|nd|rd|th))\s*)?(workday|weekday|business day|day|mon|tues|wednes|thurs|fri|satur|sun)?(?:day)?(\s+of\s+(?:the|each|every)\s+month)?$",
    )
    .unwrap()
});

fn ordinal(word: &str) -> Option<i8> {
    Some(match word {
        "first" | "1st" => 1,
        "second" | "2nd" => 2,
        "third" | "3rd" => 3,
        "fourth" | "4th" => 4,
        "fifth" | "5th" => 5,
        "last" => -1,
        _ => word
            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
            .parse()
            .ok()?,
    })
}

fn parse_monthly(s: &str) -> Option<RecurrenceRule> {
    let s = s
        .replace("every month on the ", "monthly ")
        .replace("every month on ", "monthly ")
        .replace(" on the ", " the ");
    let c = MONTHLY.captures(&s)?;
    let n = ordinal(c.get(1)?.as_str())?;
    let monthly = RecurrenceRule {
        frequency: Frequency::Monthly,
        interval: Some(1),
        ..Default::default()
    };
    match c.get(2).map(|m| m.as_str()) {
        // "every 2nd day" is every other day.
        Some("day") if n > 0 && c.get(3).is_none() && !s.starts_with("monthly") => {
            Some(RecurrenceRule {
                frequency: Frequency::Custom,
                interval: Some(n as u32),
                custom_unit: Some(Unit::Days),
                ..Default::default()
            })
        }
        // "every 15th", "every last day".
        None | Some("day") => {
            let day = if n < 0 { 31 } else { n };
            (1..=31).contains(&day).then_some(RecurrenceRule {
                day_of_month: Some(day as u8),
                ..monthly
            })
        }
        Some("workday" | "weekday" | "business day") => {
            ((-1..=23).contains(&n) && n != 0).then_some(RecurrenceRule {
                workday_of_month: Some(n),
                ..monthly
            })
        }
        Some(day) => {
            let index = DAY_NAMES.iter().position(|d| d.starts_with(day))? as u8;
            ((-1..=5).contains(&n) && n != 0).then(|| RecurrenceRule {
                week_of_month: Some(n),
                days_of_week: vec![index],
                ..monthly
            })
        }
    }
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

const DAY_FULL: [&str; 7] = [
    mark("Sunday"),
    mark("Monday"),
    mark("Tuesday"),
    mark("Wednesday"),
    mark("Thursday"),
    mark("Friday"),
    mark("Saturday"),
];

/// "2nd Tuesday", "last workday", "day 15".
fn describe_day_in_month(rule: &RecurrenceRule) -> String {
    if let Some(n) = rule.workday_of_month {
        return if n < 0 {
            t("last workday").to_string()
        } else {
            tf!("workday {n}", n = n)
        };
    }
    if let (Some(n), Some(&d)) = (rule.week_of_month, rule.days_of_week.first()) {
        let mut day = DAY_FULL
            .get(d as usize)
            .map(|s| t(s))
            .unwrap_or("")
            .to_string();
        // Weekday names are written small inside a sentence in these.
        if matches!(
            crate::i18n::current().code,
            "sk" | "cs"
                | "pl"
                | "ru"
                | "uk"
                | "es"
                | "fr"
                | "it"
                | "pt-BR"
                | "ro"
                | "hu"
                | "tr"
                | "nl"
                | "sv"
        ) {
            day = day.to_lowercase();
        }
        return match n {
            1 => tf!("1st {day}", day = day),
            2 => tf!("2nd {day}", day = day),
            3 => tf!("3rd {day}", day = day),
            4 => tf!("4th {day}", day = day),
            5 => tf!("5th {day}", day = day),
            _ => tf!("last {day}", day = day),
        };
    }
    match rule.day_of_month.unwrap_or(1) {
        31 => t("last day").to_string(),
        n => tf!("day {n}", n = n),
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
        _ if is_monthly_pattern(rule) => {
            let when = describe_day_in_month(rule);
            if n > 1 {
                format!("{}: {when}", tn!("Every {n} month", "Every {n} months", n))
            } else {
                tf!("Monthly: {when}", when = when)
            }
        }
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
    fn days_inside_the_month() {
        let second_tue = rule("every 2nd tuesday");
        assert_eq!(second_tue.week_of_month, Some(2));
        assert_eq!(second_tue.days_of_week, vec![2]);
        // 8 Dec 2026 is the 2nd Tuesday; from it, the next is 12 Jan 2027.
        assert_eq!(
            next_after(&second_tue, noon(2026, 12, 7)).unwrap().date(),
            day(2026, 12, 8)
        );
        assert_eq!(
            next_after(&second_tue, noon(2026, 12, 8)).unwrap().date(),
            day(2027, 1, 12)
        );
        let last_fri = rule("every last friday of the month");
        assert_eq!(
            next_after(&last_fri, noon(2026, 12, 7)).unwrap().date(),
            day(2026, 12, 25)
        );
        let last_workday = rule("every last workday");
        assert_eq!(last_workday.workday_of_month, Some(-1));
        // 31 Jan 2027 is a Sunday: the last workday is Friday the 29th.
        assert_eq!(
            next_after(&last_workday, noon(2027, 1, 2)).unwrap().date(),
            day(2027, 1, 29)
        );
        let first_workday = rule("every first workday");
        // 1 May 2027 is a Saturday: Monday the 3rd.
        assert_eq!(
            next_after(&first_workday, noon(2027, 4, 20))
                .unwrap()
                .date(),
            day(2027, 5, 3)
        );
        let fifteenth = rule("monthly on the 15th");
        assert_eq!(fifteenth.day_of_month, Some(15));
        assert_eq!(
            next_after(&fifteenth, noon(2026, 12, 20)).unwrap().date(),
            day(2027, 1, 15)
        );
        let last_day = rule("every last day of the month");
        assert_eq!(
            next_after(&last_day, noon(2027, 2, 1)).unwrap().date(),
            day(2027, 2, 28)
        );
        assert_eq!(rule("every month on the 3rd").day_of_month, Some(3));
        // Every other day, not a day of the month.
        assert_eq!(rule("every 2nd day").custom_unit, Some(Unit::Days));
        assert_eq!(rule("every weekday").frequency, Frequency::Weekdays);
        assert!(parse_recurrence("every 6th tuesday").is_none_or(|r| r.week_of_month.is_none()));
        // A fifth Tuesday only some months have.
        let fifth = rule("every 5th tuesday");
        assert_eq!(
            next_after(&fifth, noon(2026, 12, 7)).unwrap().date(),
            day(2026, 12, 29)
        );
        assert_eq!(
            next_after(&fifth, noon(2026, 12, 29)).unwrap().date(),
            day(2027, 3, 30)
        );
        assert_eq!(describe(&second_tue), "Monthly: 2nd Tuesday");
        assert_eq!(describe(&last_workday), "Monthly: last workday");
        assert_eq!(describe(&fifteenth), "Monthly: day 15");
        assert_eq!(
            first_on_or_after(&second_tue, day(2026, 12, 8)),
            day(2026, 12, 8)
        );
        assert_eq!(
            first_on_or_after(&second_tue, day(2026, 12, 9)),
            day(2027, 1, 12)
        );
    }

    #[test]
    fn fixed_schedules_count_from_the_due_date() {
        let mut t = Task::new("Pay rent");
        t.is_recurring = true;
        t.recurrence_rule = Some(rule("monthly"));
        t.due_date = Some(day(2026, 12, 1));
        // Ticked off late: after completion, a month from then.
        assert_eq!(
            next_date(&t, noon(2026, 12, 5)).unwrap().date(),
            day(2027, 1, 5)
        );
        t.recurrence_rule.as_mut().unwrap().from_due_date = true;
        // Fixed: a month from the due date.
        assert_eq!(
            next_date(&t, noon(2026, 12, 5)).unwrap().date(),
            day(2027, 1, 1)
        );
        // Months behind: the first date that is not already past.
        assert_eq!(
            next_date(&t, noon(2027, 3, 10)).unwrap().date(),
            day(2027, 4, 1)
        );
        // Done early: the schedule holds.
        let mut d = Task::new("Daily");
        d.is_recurring = true;
        d.recurrence_rule = Some(RecurrenceRule {
            from_due_date: true,
            ..rule("daily")
        });
        d.due_date = Some(day(2026, 12, 9));
        assert_eq!(
            next_date(&d, noon(2026, 12, 7)).unwrap().date(),
            day(2026, 12, 10)
        );
        // Overdue since yesterday: today's is still to do.
        assert_eq!(
            next_date(&d, noon(2026, 12, 10)).unwrap().date(),
            day(2026, 12, 10)
        );
    }

    #[test]
    fn skipping_one_occurrence() {
        let mut t = Task::new("Standup");
        t.is_recurring = true;
        t.recurrence_rule = Some(rule("weekdays"));
        t.due_date = Some(day(2026, 12, 11));
        t.deadline = Some(day(2026, 12, 12));
        assert_eq!(skip(&mut t), Some(day(2026, 12, 14)));
        assert_eq!(t.due_date, Some(day(2026, 12, 14)));
        assert_eq!(t.deadline, Some(day(2026, 12, 15)));
        assert!(!t.is_checked);
        t.recurrence_rule.as_mut().unwrap().end_date = Some(day(2026, 12, 14));
        assert_eq!(skip(&mut t), None);
        assert_eq!(t.due_date, Some(day(2026, 12, 14)));
        t.is_recurring = false;
        assert_eq!(skip(&mut t), None);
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
