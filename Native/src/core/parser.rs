//! Quick add: turns "Buy milk tmrw p1 #Personal @errand 9am every week" into
//! a title plus priority, project, tags, date, time and repeat rule.

use super::datewords;
use super::model::{Frequency, RecurrenceRule};
use super::recurrence::{
    dow, first_on_or_after, is_hourly, is_monthly_pattern, parse_recurrence, parse_time,
};
use chrono::{Datelike, Duration, Months, NaiveDate, NaiveDateTime, Timelike, Weekday};
use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Parsed {
    pub title: String,
    pub priority: Option<u8>,
    /// The project name as typed after `#`.
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub due_date: Option<NaiveDate>,
    pub due_time: Option<String>,
    pub rule: Option<RecurrenceRule>,
    /// `{friday}`: the day it must be done by.
    pub deadline: Option<NaiveDate>,
    /// `for 45m`, `for 1h30m`: how long it takes, in minutes.
    pub duration: Option<u32>,
    /// `+Anna`: who the task is for in a shared project.
    pub assignee: Option<String>,
    /// `start:monday`: the day it shows up in the lists.
    pub start_date: Option<NaiveDate>,
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("pattern")
}

static PRIORITY: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bp([1-4])\b"));
static PROJECT: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|\s)#([\p{L}\p{N}_\-]+)"));
/// A project name with spaces: `#"Two words"`, `#[Two words]` or `#“Two words”`.
static PROJECT_QUOTED: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|\s)#(?:"([^"]+)"|\[([^\]]+)\]|“([^”]+)”)"#));
static TAG: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|\s)@([\p{L}\p{N}_\-]+)"));
/// `+Anna`: a name starting with a letter, so "+1" and "C++" stay in the title.
static ASSIGNEE: LazyLock<Regex> = LazyLock::new(|| re(r"(?:^|\s)\+(\p{L}[\p{L}\p{N}_\-.]*)"));
static TIME_AT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\bat\s+(\d{1,2}(?::\d{2})?\s*(?:am|pm)?)\b"));
static TIME_AMPM: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(\d{1,2}(?::\d{2})?\s*(?:am|pm))\b"));
static TIME_24: LazyLock<Regex> = LazyLock::new(|| re(r"\b((?:[01]?\d|2[0-3]):[0-5]\d)\b"));
static RECUR: LazyLock<Regex> = LazyLock::new(|| {
    let day = "(?:mon|tues|wednes|thurs|fri|satur|sun)days?";
    re(&format!(
        r"(?i)\b(?:(?:every|monthly\s+on)\s+(?:the\s+)?(?:first|second|third|fourth|fifth|last|1st|2nd|3rd|4th|5th|\d{{1,2}}(?:st|nd|rd|th))(?:\s+(?:workday|weekday|business day|day|{day}))?(?:\s+of\s+(?:the|each|every)\s+month)?|every\s+month\s+on\s+the\s+\d{{1,2}}(?:st|nd|rd|th)|every\s+(?:\d+\s+)?(?:hours?|days?|weeks?|months?|years?|weekdays?|{day}(?:\s+and\s+{day})*))\b"
    ))
});
/// Single words that mean a repeat; only used when no `every …` phrase is
/// there, so "Weekly review every friday" keeps "Weekly" in its title.
static RECUR_WORD: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:daily|weekly|monthly|yearly|weekdays|once a (?:week|month)|annually|hourly)\b")
});

static DEADLINE: LazyLock<Regex> = LazyLock::new(|| re(r"\{([^{}]+)\}"));
/// `start:friday`, `start:2027-01-04`, `start:next-week` (a dash or an
/// underscore stands for a space).
static START: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)(?:^|\s)starts?:(\S+)"));
static DURATION: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\bfor\s+(?:(\d+(?:[.,]\d+)?)\s*(?:h|hr|hrs|hours?))?\s*(?:(\d+)\s*(?:m|min|mins|minutes?))?\b",
    )
});

/// Minutes in "1h30m", "90 min", "1.5 hours".
pub fn parse_duration(text: &str) -> Option<u32> {
    // Whole days, as the timeline sets them: "3d", "2 days".
    if let Some(c) = DAYS.captures(text.trim()) {
        let days: u32 = c[1].parse().ok()?;
        return (1..=366).contains(&days).then_some(days * 1440);
    }
    let text = format!("for {}", text.trim());
    let c = DURATION.captures(&text)?;
    let hours: f32 = c
        .get(1)
        .map(|m| m.as_str().replace(',', ".").parse().unwrap_or(0.0))
        .unwrap_or(0.0);
    let minutes: u32 = c
        .get(2)
        .map(|m| m.as_str().parse().unwrap_or(0))
        .unwrap_or(0);
    let total = ((hours * 60.0).round() as u32).saturating_add(minutes);
    (total > 0 && total <= 24 * 60).then_some(total)
}

static DAYS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)^(\d+)\s*(?:d|days?)$"));

/// "1h 30m", "45m", and whole days as "3d".
pub fn format_duration(minutes: u32) -> String {
    if minutes >= 1440 && minutes.is_multiple_of(1440) {
        return format!("{}d", minutes / 1440);
    }
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

static ISO: LazyLock<Regex> = LazyLock::new(|| re(r"\b(\d{4})-(\d{2})-(\d{2})\b"));
static EURO: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(\d{1,2})\.\s?(\d{1,2})\.(?:\s?(\d{4})\b)?"));
static WORD: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(today|tod|tonight|tomorrow|tmrw|tmr|tom|yesterday)\b"));
static NEXT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bnext\s+(week|month|year)\b"));
static IN_N: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bin\s+(\d+)\s+(day|week|month)s?\b"));
static WEEKDAY: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:(next|this|on)\s+)?(mon(?:day)?|tue(?:s|sday)?|wed(?:nesday)?|thu(?:r|rs|rsday)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?)\b",
    )
});
const MONTHS: &str = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|jul(?:y)?|aug(?:ust)?|sep(?:t|tember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
static MONTH_DAY: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\b({MONTHS})\.?\s+(\d{{1,2}})(?:st|nd|rd|th)?(?:,?\s+(\d{{4}}))?\b"
    ))
});
static DAY_MONTH: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?i)\b(\d{{1,2}})(?:st|nd|rd|th)?\s+({MONTHS})\b\.?(?:\s+(\d{{4}})\b)?"
    ))
});

fn month_number(name: &str) -> u32 {
    let key = name.to_lowercase();
    [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ]
    .iter()
    .position(|m| key.starts_with(m))
    .map(|i| i as u32 + 1)
    .unwrap_or(1)
}

/// A day and month without a year means the next time that date comes round.
fn forward(today: NaiveDate, month: u32, day: u32, year: Option<i32>) -> Option<NaiveDate> {
    match year {
        Some(y) => NaiveDate::from_ymd_opt(y, month, day),
        None => {
            let this = NaiveDate::from_ymd_opt(today.year(), month, day)?;
            if this >= today {
                Some(this)
            } else {
                NaiveDate::from_ymd_opt(today.year() + 1, month, day)
            }
        }
    }
}

fn next_weekday(today: NaiveDate, target: Weekday, skip_today: bool) -> NaiveDate {
    let mut add = (target.num_days_from_monday() as i64
        - today.weekday().num_days_from_monday() as i64)
        .rem_euclid(7);
    if add == 0 && skip_today {
        add = 7;
    }
    today + Duration::days(add)
}

/// The first date phrase in `text`, in English or the interface language:
/// where it is and the day it means.
pub fn find_date(text: &str, today: NaiveDate) -> Option<(std::ops::Range<usize>, NaiveDate)> {
    find_date_in(text, today, crate::i18n::current().code)
}

/// [`find_date`] with the words of the language `code` besides English.
pub fn find_date_in(
    text: &str,
    today: NaiveDate,
    code: &str,
) -> Option<(std::ops::Range<usize>, NaiveDate)> {
    let english = find_english_date(text, today);
    let local = datewords::find_date(text, today, code);
    match (english, local) {
        (Some(e), Some(l)) => Some(if l.0.start < e.0.start { l } else { e }),
        (e, l) => e.or(l),
    }
}

fn find_english_date(text: &str, today: NaiveDate) -> Option<(std::ops::Range<usize>, NaiveDate)> {
    if let Some(c) = ISO.captures(text) {
        if let Some(d) =
            NaiveDate::from_ymd_opt(c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?)
        {
            return Some((c.get(0)?.range(), d));
        }
    }
    if let Some(c) = EURO.captures(text) {
        let year = c.get(3).and_then(|y| y.as_str().parse().ok());
        if let Some(d) = forward(today, c[2].parse().ok()?, c[1].parse().ok()?, year) {
            return Some((c.get(0)?.range(), d));
        }
    }
    if let Some(c) = WORD.captures(text) {
        let d = match c[1].to_lowercase().as_str() {
            "today" | "tod" | "tonight" => today,
            "yesterday" => today - Duration::days(1),
            _ => today + Duration::days(1),
        };
        return Some((c.get(0)?.range(), d));
    }
    if let Some(c) = NEXT.captures(text) {
        let d = match c[1].to_lowercase().as_str() {
            "week" => today + Duration::days(7),
            "month" => today.checked_add_months(Months::new(1))?,
            _ => today.checked_add_months(Months::new(12))?,
        };
        return Some((c.get(0)?.range(), d));
    }
    if let Some(c) = IN_N.captures(text) {
        let n: u32 = c[1].parse().ok()?;
        let d = match c[2].to_lowercase().as_str() {
            "day" => today.checked_add_signed(Duration::days(n as i64))?,
            "week" => today.checked_add_signed(Duration::weeks(n as i64))?,
            _ => today.checked_add_months(Months::new(n))?,
        };
        return Some((c.get(0)?.range(), d));
    }
    if let Some(c) = MONTH_DAY.captures(text) {
        let year = c.get(3).and_then(|y| y.as_str().parse().ok());
        if let Some(d) = forward(today, month_number(&c[1]), c[2].parse().ok()?, year) {
            return Some((c.get(0)?.range(), d));
        }
    }
    if let Some(c) = DAY_MONTH.captures(text) {
        let year = c.get(3).and_then(|y| y.as_str().parse().ok());
        if let Some(d) = forward(today, month_number(&c[2]), c[1].parse().ok()?, year) {
            return Some((c.get(0)?.range(), d));
        }
    }
    if let Some(c) = WEEKDAY.captures(text) {
        let target = match &c[2].to_lowercase()[..3] {
            "mon" => Weekday::Mon,
            "tue" => Weekday::Tue,
            "wed" => Weekday::Wed,
            "thu" => Weekday::Thu,
            "fri" => Weekday::Fri,
            "sat" => Weekday::Sat,
            _ => Weekday::Sun,
        };
        let next = c
            .get(1)
            .is_some_and(|m| m.as_str().eq_ignore_ascii_case("next"));
        return Some((c.get(0)?.range(), next_weekday(today, target, next)));
    }
    None
}

fn cut(title: &mut String, range: std::ops::Range<usize>) {
    title.replace_range(range, " ");
}

pub fn parse(input: &str, now: NaiveDateTime) -> Parsed {
    parse_in(input, now, &[])
}

/// The longest of `projects` named right after a `#` in `title`: where it
/// starts (at the `#`, or the space before it) and ends, and the name.
fn known_project(title: &str, projects: &[String]) -> Option<(std::ops::Range<usize>, String)> {
    let mut best: Option<(std::ops::Range<usize>, String)> = None;
    for (at, _) in title.match_indices('#') {
        if at > 0 && !title[..at].ends_with(char::is_whitespace) {
            continue;
        }
        let rest = &title[at + 1..];
        for name in projects {
            let n = name.trim();
            if !n.contains(char::is_whitespace) {
                continue;
            }
            let Some(head) = rest.get(..n.len()) else {
                continue;
            };
            let after = &rest[n.len()..];
            if head.to_lowercase() != n.to_lowercase()
                || !(after.is_empty() || after.starts_with(char::is_whitespace))
            {
                continue;
            }
            if best.as_ref().is_none_or(|(r, _)| n.len() + 1 > r.len()) {
                best = Some((at..at + 1 + n.len(), n.to_string()));
            }
        }
    }
    best
}

/// Like [`parse`], also matching project names with spaces typed after `#`
/// when the project exists (`#Home Renovation`).
pub fn parse_in(input: &str, now: NaiveDateTime, projects: &[String]) -> Parsed {
    parse_lang(input, now, projects, crate::i18n::current().code)
}

/// [`parse_in`] reading the date and repeat words of the language `code`
/// besides English.
pub fn parse_lang(input: &str, now: NaiveDateTime, projects: &[String], code: &str) -> Parsed {
    let today = now.date();
    let mut title = input.to_string();
    let mut out = Parsed::default();

    if let Some(c) = PROJECT_QUOTED.captures(&title) {
        let name = c
            .get(1)
            .or_else(|| c.get(2))
            .or_else(|| c.get(3))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        if !name.is_empty() {
            out.project = Some(name);
        }
        let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
        cut(&mut title, range);
    } else if let Some((range, name)) = known_project(&title, projects) {
        out.project = Some(name);
        cut(&mut title, range);
    }

    if let Some(c) = PRIORITY.captures(&title) {
        out.priority = c[1].parse().ok();
        let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
        cut(&mut title, range);
    }
    if out.project.is_some() {
        // Taken above.
    } else if let Some(c) = PROJECT.captures(&title) {
        out.project = Some(c[1].to_string());
        let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
        cut(&mut title, range);
    }
    out.tags = TAG
        .captures_iter(&title)
        .map(|c| c[1].to_string())
        .collect();
    out.tags.dedup();
    title = TAG.replace_all(&title, " ").into_owned();
    if let Some(c) = ASSIGNEE.captures(&title) {
        out.assignee = Some(c[1].trim_end_matches('.').to_string());
        let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
        cut(&mut title, range);
    }

    if let Some(c) = DEADLINE.captures(&title) {
        if let Some((_, date)) = find_date_in(&c[1], today, code) {
            out.deadline = Some(date);
            let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
            cut(&mut title, range);
        }
    }
    if let Some(c) = START.captures(&title) {
        let phrase = c[1].replace(['-', '_'], " ");
        let date = NaiveDate::parse_from_str(&c[1], "%Y-%m-%d")
            .ok()
            .or_else(|| find_date(&phrase, today).map(|(_, d)| d));
        if let Some(date) = date {
            out.start_date = Some(date);
            let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
            cut(&mut title, range);
        }
    }
    for c in DURATION.captures_iter(&title.clone()) {
        if c.get(1).is_none() && c.get(2).is_none() {
            continue;
        }
        if let Some(minutes) = parse_duration(&c[0][3..]) {
            out.duration = Some(minutes);
            let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
            cut(&mut title, range);
            break;
        }
    }

    // The repeat phrase goes first so "every 2 days" is not read as a date.
    let english = RECUR
        .find(&title)
        .or_else(|| RECUR_WORD.find(&title))
        .and_then(|m| Some((m.range(), parse_recurrence(m.as_str())?)));
    let local = datewords::find_repeat(&title, code);
    let repeat = match (english, local) {
        (Some(e), Some(l)) => Some(if l.0.start < e.0.start { l } else { e }),
        (e, l) => e.or(l),
    };
    if let Some((range, rule)) = repeat {
        {
            out.due_date = Some(match rule.frequency {
                _ if is_monthly_pattern(&rule) => first_on_or_after(&rule, today),
                Frequency::Weekdays => match today.weekday() {
                    Weekday::Sat => today + Duration::days(2),
                    Weekday::Sun => today + Duration::days(1),
                    _ => today,
                },
                Frequency::Weekly if !rule.days_of_week.is_empty() => (0..7)
                    .map(|i| today + Duration::days(i))
                    .find(|d| rule.days_of_week.contains(&dow(*d)))
                    .unwrap_or(today),
                _ => today,
            });
            if is_hourly(&rule) {
                let hours = Duration::hours(rule.interval.unwrap_or(1) as i64);
                let next = super::recurrence::later(now, hours);
                out.due_date = Some(next.date());
                out.due_time = Some(format!("{:02}:00", next.hour()));
            }
            out.rule = Some(rule);
            cut(&mut title, range);
        }
    }

    for pattern in [&*TIME_AT, &*TIME_AMPM, &*TIME_24] {
        if let Some(c) = pattern.captures(&title) {
            if let Some(time) = parse_time(&c[1]) {
                out.due_time = Some(time);
                let range = c.get(0).map(|m| m.range()).unwrap_or(0..0);
                cut(&mut title, range);
                break;
            }
        }
    }

    if let Some((range, date)) = find_date_in(&title, today, code) {
        out.due_date = Some(date);
        cut(&mut title, range);
    }
    if let (Some(rule), Some(time)) = (out.rule.as_mut(), out.due_time.as_ref()) {
        if !is_hourly(rule) {
            rule.time = Some(time.clone());
        }
    }
    // A time on its own means today.
    if out.due_time.is_some() && out.due_date.is_none() {
        out.due_date = Some(today);
    }
    out.title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Monday 7 December 2026, 10:15.
    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(10, 15, 0)
            .unwrap()
    }
    fn day(m: u32, d: u32) -> Option<NaiveDate> {
        NaiveDate::from_ymd_opt(2026, m, d)
    }
    fn p(s: &str) -> Parsed {
        parse(s, now())
    }

    #[test]
    fn start_date_after_start_colon() {
        let got = p("File taxes start:friday {2026-12-31} #Home");
        assert_eq!(got.start_date, day(12, 11));
        assert_eq!(got.deadline, day(12, 31));
        assert_eq!(got.title, "File taxes");
        assert_eq!(
            p("Plan start:2027-01-04").start_date,
            NaiveDate::from_ymd_opt(2027, 1, 4)
        );
        assert_eq!(p("Plan start:next-week").start_date, day(12, 14));
        assert_eq!(p("Plan the start: of it").start_date, None);
    }

    #[test]
    fn assignee_after_plus() {
        let got = p("Book the venue +Anna tomorrow #Party");
        assert_eq!(got.assignee.as_deref(), Some("Anna"));
        assert_eq!(got.title, "Book the venue");
        assert_eq!(got.project.as_deref(), Some("Party"));
        assert_eq!(p("Ask for review +Jo.").assignee.as_deref(), Some("Jo"));
        let plain = p("Learn C++ and vote +1");
        assert_eq!(plain.assignee, None);
        assert_eq!(plain.title, "Learn C++ and vote +1");
    }

    #[test]
    fn project_names_with_spaces() {
        let got = p(r#"Plan the tiles tomorrow #"Home Renovation" p2"#);
        assert_eq!(got.project.as_deref(), Some("Home Renovation"));
        assert_eq!(got.title, "Plan the tiles");
        assert_eq!(got.priority, Some(2));
        assert!(got.due_date.is_some());
        assert_eq!(
            p("Draft it #[Demo Pôvodné Funkcie]").project.as_deref(),
            Some("Demo Pôvodné Funkcie")
        );
        // An existing project is found without quotes, the longest name first.
        let known = vec![
            "Demo".to_string(),
            "Demo Pôvodné Funkcie".to_string(),
            "Demo Pôvodné".to_string(),
        ];
        let got = parse_in(
            "Vytvorenie úlohy #demo pôvodné funkcie @test",
            now(),
            &known,
        );
        assert_eq!(got.project.as_deref(), Some("Demo Pôvodné Funkcie"));
        assert_eq!(got.title, "Vytvorenie úlohy");
        assert_eq!(got.tags, vec!["test"]);
        // A one-word project still reads only the word after #.
        let got = parse_in("Buy milk #Demo tomorrow", now(), &known);
        assert_eq!(got.project.as_deref(), Some("Demo"));
        assert!(got.due_date.is_some());
    }

    #[test]
    fn the_example_from_the_input_placeholder() {
        let got = p("Buy milk tmrw p1 #Personal");
        assert_eq!(got.title, "Buy milk");
        assert_eq!(got.priority, Some(1));
        assert_eq!(got.project.as_deref(), Some("Personal"));
        assert_eq!(got.due_date, day(12, 8));
    }

    #[test]
    fn deadlines_and_durations() {
        let got = p("Write report {friday} for 1h30m tomorrow");
        assert_eq!(got.title, "Write report");
        assert_eq!(got.deadline, day(12, 11));
        assert_eq!(got.duration, Some(90));
        assert_eq!(got.due_date, day(12, 8));
        assert_eq!(p("Call mum for 45 min").duration, Some(45));
        assert_eq!(p("Run for 2 hours").duration, Some(120));
        assert_eq!(p("Vote for the plan").title, "Vote for the plan");
        assert_eq!(parse_duration("1.5h"), Some(90));
        assert_eq!(format_duration(90), "1h 30m");
        assert_eq!(format_duration(3 * 1440), "3d");
        assert_eq!(parse_duration("3d"), Some(3 * 1440));
        assert_eq!(parse_duration("2 days"), Some(2 * 1440));
        assert_eq!(parse_duration("24h"), Some(1440));
    }

    #[test]
    fn plain_text_stays_plain() {
        let got = p("Call the plumber about the sink");
        assert_eq!(
            got,
            Parsed {
                title: "Call the plumber about the sink".into(),
                ..Default::default()
            }
        );
    }

    #[test]
    fn tags_and_priority() {
        let got = p("@work Review PR P2 @urgent");
        assert_eq!(got.title, "Review PR");
        assert_eq!(got.tags, vec!["work", "urgent"]);
        assert_eq!(got.priority, Some(2));
        // An e-mail address is not a tag, and "p5" is not a priority.
        let got = p("Mail bob@example.com about p5");
        assert_eq!(got.title, "Mail bob@example.com about p5");
        assert!(got.tags.is_empty());
    }

    #[test]
    fn times() {
        assert_eq!(p("Standup at 9am").due_time.as_deref(), Some("09:00"));
        assert_eq!(p("Standup at 9am").due_date, day(12, 7));
        assert_eq!(
            p("Dentist 2:30pm friday").due_time.as_deref(),
            Some("14:30")
        );
        assert_eq!(p("Dentist 2:30pm friday").due_date, day(12, 11));
        assert_eq!(p("Call 17:45 tomorrow").due_time.as_deref(), Some("17:45"));
        assert_eq!(p("Call 17:45 tomorrow").title, "Call");
    }

    #[test]
    fn dates() {
        assert_eq!(p("x today").due_date, day(12, 7));
        assert_eq!(p("x tomorrow").due_date, day(12, 8));
        assert_eq!(p("x next week").due_date, day(12, 14));
        assert_eq!(p("x in 3 days").due_date, day(12, 10));
        assert_eq!(p("x monday").due_date, day(12, 7));
        assert_eq!(p("x next monday").due_date, day(12, 14));
        assert_eq!(p("x wed").due_date, day(12, 9));
        assert_eq!(p("x 12.12.").due_date, day(12, 12));
        assert_eq!(
            p("x 24. 12. 2027").due_date,
            NaiveDate::from_ymd_opt(2027, 12, 24)
        );
        assert_eq!(p("x 3.3.").due_date, NaiveDate::from_ymd_opt(2027, 3, 3));
        assert_eq!(
            p("x 2027-01-05").due_date,
            NaiveDate::from_ymd_opt(2027, 1, 5)
        );
        assert_eq!(p("x dec 24").due_date, day(12, 24));
        assert_eq!(p("x 24th december").due_date, day(12, 24));
        assert_eq!(p("x March 3").due_date, NaiveDate::from_ymd_opt(2027, 3, 3));
        assert_eq!(p("Pay rent dec 24").title, "Pay rent");
        // Not dates.
        assert_eq!(p("Read chapter 3.2 of the book").due_date, None);
        assert_eq!(p("Maybe buy a market stall").due_date, None);
    }

    #[test]
    fn repeats() {
        let got = p("Water plants every 3 days");
        assert_eq!(got.title, "Water plants");
        assert_eq!(got.rule.as_ref().and_then(|r| r.interval), Some(3));
        assert_eq!(got.due_date, day(12, 7));

        let got = p("Standup every weekday at 10:30am");
        assert_eq!(got.title, "Standup");
        let rule = got.rule.unwrap();
        assert_eq!(rule.frequency, Frequency::Weekdays);
        assert_eq!(rule.time.as_deref(), Some("10:30"));
        assert_eq!(got.due_time.as_deref(), Some("10:30"));

        let got = p("Gym every friday");
        assert_eq!(got.rule.unwrap().days_of_week, vec![5]);
        assert_eq!(got.due_date, day(12, 11));

        let got = p("Stretch hourly");
        assert_eq!(got.due_time.as_deref(), Some("11:00"));

        let got = p("Review weekly friday");
        assert_eq!(got.due_date, day(12, 11));
        assert_eq!(got.title, "Review");
    }

    #[test]
    fn days_inside_the_month() {
        let got = p("Team retro every 2nd tuesday");
        assert_eq!(got.title, "Team retro");
        let rule = got.rule.unwrap();
        assert_eq!((rule.week_of_month, rule.days_of_week), (Some(2), vec![2]));
        assert_eq!(got.due_date, day(12, 8));
        let got = p("Invoices every last workday 9am");
        assert_eq!(got.title, "Invoices");
        assert_eq!(got.rule.unwrap().workday_of_month, Some(-1));
        assert_eq!(got.due_date, day(12, 31));
        assert_eq!(got.due_time.as_deref(), Some("09:00"));
        let got = p("Rent monthly on the 15th");
        assert_eq!(got.title, "Rent");
        assert_eq!(got.due_date, day(12, 15));
    }

    #[test]
    fn in_the_interface_language() {
        let sk = |s: &str| parse_lang(s, now(), &[], "sk");
        let got = sk("Kúpiť mlieko zajtra p1 #Domov");
        assert_eq!(got.title, "Kúpiť mlieko");
        assert_eq!(got.due_date, day(12, 8));
        assert_eq!(got.priority, Some(1));
        let got = sk("Porada každý piatok 10:00");
        assert_eq!(got.title, "Porada");
        assert_eq!(got.rule.as_ref().unwrap().days_of_week, vec![5]);
        assert_eq!(got.due_date, day(12, 11));
        assert_eq!(got.due_time.as_deref(), Some("10:00"));
        assert_eq!(sk("Zaplatiť nájom {pozajtra}").deadline, day(12, 9));
        let de = parse_lang("Steuer machen übermorgen", now(), &[], "de");
        assert_eq!(
            (de.title.as_str(), de.due_date),
            ("Steuer machen", day(12, 9))
        );
        let ja = parse_lang("明日 牛乳を買う", now(), &[], "ja");
        assert_eq!((ja.title.as_str(), ja.due_date), ("牛乳を買う", day(12, 8)));
        // English keeps working in every language.
        assert_eq!(sk("Call mum tomorrow").due_date, day(12, 8));
        // And other languages' words stay plain text.
        assert_eq!(p("Kúpiť mlieko zajtra").due_date, None);
    }

    #[test]
    fn an_every_phrase_wins_over_a_word_in_the_title() {
        let p = p("Weekly review every friday 16:00");
        assert_eq!(p.title, "Weekly review");
        assert_eq!(p.due_time.as_deref(), Some("16:00"));
        assert!(p.rule.is_some());
    }
}
