//! iCalendar (.ics) files: dated tasks out, so any calendar app can show
//! them; events in, so the week view can show what else is on; and to-dos
//! in, to bring tasks over from apps that export them as .ics.

use super::model::*;
use super::recurrence;
use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};

pub(crate) fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\r', "")
        .replace('\n', "\\n")
}

pub(crate) fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Lines longer than 75 bytes are folded, as the standard asks.
pub(crate) fn fold(line: &str, out: &mut String) {
    let mut count = 0;
    for c in line.chars() {
        if count + c.len_utf8() > 74 {
            out.push_str("\r\n ");
            count = 1;
        }
        out.push(c);
        count += c.len_utf8();
    }
    out.push_str("\r\n");
}

pub(crate) fn utc_stamp(t: DateTime<Utc>) -> String {
    t.format("%Y%m%dT%H%M%SZ").to_string()
}

pub fn rrule(rule: &RecurrenceRule) -> Option<String> {
    let (freq, interval) = match rule.frequency {
        Frequency::Hourly => ("HOURLY", rule.interval.unwrap_or(1)),
        Frequency::Daily => ("DAILY", rule.interval.unwrap_or(1)),
        Frequency::Weekly => ("WEEKLY", rule.interval.unwrap_or(1)),
        Frequency::Monthly => ("MONTHLY", rule.interval.unwrap_or(1)),
        Frequency::Yearly => ("YEARLY", rule.interval.unwrap_or(1)),
        Frequency::Weekdays => return Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".into()),
        Frequency::Custom => match rule.custom_unit? {
            Unit::Hours => ("HOURLY", rule.interval.unwrap_or(1)),
            Unit::Days => ("DAILY", rule.interval.unwrap_or(1)),
            Unit::Weeks => ("WEEKLY", rule.interval.unwrap_or(1)),
            Unit::Months => ("MONTHLY", rule.interval.unwrap_or(1)),
            Unit::Years => ("YEARLY", rule.interval.unwrap_or(1)),
        },
    };
    let mut out = format!("FREQ={freq};INTERVAL={interval}");
    if super::recurrence::is_monthly_pattern(rule) {
        let names = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
        if let Some(n) = rule.workday_of_month {
            out += &format!(";BYDAY=MO,TU,WE,TH,FR;BYSETPOS={n}");
        } else if let (Some(n), Some(d)) = (
            rule.week_of_month,
            rule.days_of_week
                .first()
                .and_then(|d| names.get(*d as usize)),
        ) {
            out += &format!(";BYDAY={n}{d}");
        } else if let Some(n) = rule.day_of_month {
            let n = if n >= 31 { -1 } else { n as i32 };
            out += &format!(";BYMONTHDAY={n}");
        }
    } else if !rule.days_of_week.is_empty() {
        let names = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
        let days: Vec<&str> = rule
            .days_of_week
            .iter()
            .filter_map(|d| names.get(*d as usize).copied())
            .collect();
        out += &format!(";BYDAY={}", days.join(","));
    }
    if let Some(end) = rule.end_date {
        out += &format!(";UNTIL={}", end.format("%Y%m%d"));
    }
    Some(out)
}

/// Every open task with a date, as calendar events.
pub fn export(data: &AppData) -> String {
    let mut out = String::new();
    for line in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Dolisty//Dolisty//EN",
        "CALSCALE:GREGORIAN",
        "X-WR-CALNAME:Dolisty",
    ] {
        fold(line, &mut out);
    }
    let stamp = utc_stamp(Utc::now());
    for t in data.tasks.iter().filter(|t| !t.is_checked && !t.is_note()) {
        let Some(date) = t.due_date else {
            continue;
        };
        fold("BEGIN:VEVENT", &mut out);
        fold(&format!("UID:{}@dolisty", t.id), &mut out);
        fold(&format!("DTSTAMP:{stamp}"), &mut out);
        fold(
            &format!("LAST-MODIFIED:{}", utc_stamp(t.updated_at)),
            &mut out,
        );
        let start_time = t
            .due_time
            .as_deref()
            .and_then(|x| NaiveTime::parse_from_str(x, "%H:%M").ok());
        match start_time {
            Some(time) => {
                let start = date.and_time(time);
                let length = Duration::minutes(t.duration.unwrap_or(30) as i64);
                let end = recurrence::later(start, length);
                // Local times without a zone: the calendar shows them as
                // the same clock time wherever it is.
                fold(
                    &format!("DTSTART:{}", start.format("%Y%m%dT%H%M%S")),
                    &mut out,
                );
                fold(&format!("DTEND:{}", end.format("%Y%m%dT%H%M%S")), &mut out);
            }
            None => {
                fold(
                    &format!("DTSTART;VALUE=DATE:{}", date.format("%Y%m%d")),
                    &mut out,
                );
                fold(
                    &format!(
                        "DTEND;VALUE=DATE:{}",
                        (date + Duration::days(1)).format("%Y%m%d")
                    ),
                    &mut out,
                );
            }
        }
        fold(&format!("SUMMARY:{}", escape(t.display_title())), &mut out);
        let mut description = t.notes.clone();
        if let Some(deadline) = t.deadline {
            description = format!("Deadline {deadline}\n{description}");
        }
        if !description.trim().is_empty() {
            fold(
                &format!("DESCRIPTION:{}", escape(description.trim())),
                &mut out,
            );
        }
        let project = data.project_name(t.project_id.as_deref());
        let mut categories = vec![escape(&project)];
        categories.extend(t.tags.iter().map(|x| escape(x)));
        fold(&format!("CATEGORIES:{}", categories.join(",")), &mut out);
        if t.priority < 4 {
            fold(
                &format!("PRIORITY:{}", [1, 5, 9][t.priority as usize - 1]),
                &mut out,
            );
        }
        if let Some(rule) = t.recurrence_rule.as_ref().filter(|_| t.is_recurring) {
            if let Some(r) = rrule(rule) {
                fold(&format!("RRULE:{r}"), &mut out);
            }
        }
        if start_time.is_some() {
            let offsets: Vec<i32> = if t.reminders.is_empty() {
                vec![0]
            } else {
                t.reminders.clone()
            };
            for before in offsets {
                fold("BEGIN:VALARM", &mut out);
                fold("ACTION:DISPLAY", &mut out);
                fold(
                    &format!("DESCRIPTION:{}", escape(t.display_title())),
                    &mut out,
                );
                fold(&format!("TRIGGER:-PT{before}M"), &mut out);
                fold("END:VALARM", &mut out);
            }
        }
        fold("END:VEVENT", &mut out);
    }
    fold("END:VCALENDAR", &mut out);
    out
}

/// One property line: name, parameters, value.
pub(crate) struct Prop {
    pub(crate) name: String,
    pub(crate) params: Vec<(String, String)>,
    pub(crate) value: String,
}

pub(crate) fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.strip_suffix('\r').unwrap_or(raw);
        if let Some(rest) = raw.strip_prefix(' ').or_else(|| raw.strip_prefix('\t')) {
            if let Some(last) = lines.last_mut() {
                last.push_str(rest);
                continue;
            }
        }
        lines.push(raw.to_string());
    }
    lines
}

pub(crate) fn prop(line: &str) -> Option<Prop> {
    // The value starts after the first colon that is not inside quotes.
    let mut quoted = false;
    let mut split = None;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                split = Some(i);
                break;
            }
            _ => {}
        }
    }
    let split = split?;
    let (head, value) = (&line[..split], &line[split + 1..]);
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_uppercase(), v.trim_matches('"').to_string()))
        .collect();
    Some(Prop {
        name,
        params,
        value: value.to_string(),
    })
}

/// A date or date-time value, in local time. `None` for the date when the
/// value is a whole day.
pub(crate) fn when(p: &Prop) -> Option<(NaiveDate, Option<NaiveTime>)> {
    let v = p.value.trim();
    if p.params.iter().any(|(k, v)| k == "VALUE" && v == "DATE") || v.len() == 8 {
        return NaiveDate::parse_from_str(v, "%Y%m%d")
            .ok()
            .map(|d| (d, None));
    }
    if let Some(utc) = v.strip_suffix('Z') {
        let t = NaiveDateTime::parse_from_str(utc, "%Y%m%dT%H%M%S").ok()?;
        let local = Utc
            .from_utc_datetime(&t)
            .with_timezone(&Local)
            .naive_local();
        return Some((local.date(), Some(local.time())));
    }
    // A time in a named zone is read as local time: close enough for
    // calendars kept in the zone the computer is in.
    let t = NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S")
        .or_else(|_| NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M"))
        .ok()?;
    Some((t.date(), Some(t.time())))
}

/// The longest length read from a file, in seconds: a century.
const MAX_SECONDS: i64 = 100 * 366 * 86_400;

/// A length such as `PT1H30M`. One no event has (over a century, from a
/// damaged file) is cut short, so that a date it is added to stays one.
pub(crate) fn duration_of(text: &str) -> Option<Duration> {
    // PT1H30M, P1D, -PT15M
    let t = text.trim().trim_start_matches(['-', '+']);
    let t = t.strip_prefix('P')?;
    let (days, time) = match t.split_once('T') {
        Some((d, t)) => (d, t),
        None => (t, ""),
    };
    let mut total = 0i64;
    let mut num = String::new();
    for c in days.chars().chain(['|']).chain(time.chars()) {
        if c.is_ascii_digit() {
            num.push(c);
            continue;
        }
        let n: i64 = num.parse().unwrap_or(0);
        num.clear();
        let seconds = match c {
            'W' => 7 * 86_400,
            'D' => 86_400,
            'H' => 3600,
            'M' => 60,
            'S' => 1,
            _ => 0,
        };
        total = total
            .saturating_add(n.saturating_mul(seconds))
            .min(MAX_SECONDS);
    }
    Some(Duration::seconds(total))
}

/// What an .ics file holds.
#[derive(Debug, Default)]
pub struct Parsed {
    pub events: Vec<CalendarEvent>,
    pub todos: Vec<Task>,
    /// The calendar's own name, if it has one.
    pub name: Option<String>,
}

pub fn rule_from(rrule: &str) -> Option<RecurrenceRule> {
    let mut freq = "";
    let mut interval = 1u32;
    let mut days = Vec::new();
    let mut until = None;
    let mut week_of_month = None;
    let mut set_pos = None;
    let mut month_day = None;
    for part in rrule.split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        match k.to_uppercase().as_str() {
            "FREQ" => freq = v,
            "INTERVAL" => interval = v.parse().unwrap_or(1),
            "BYDAY" => {
                for d in v.split(',') {
                    let digits = d.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                    if let Ok(n) = digits.trim_start_matches('+').parse::<i8>() {
                        week_of_month = Some(n);
                    }
                    let d =
                        d.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '+');
                    if let Some(i) = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"]
                        .iter()
                        .position(|x| x.eq_ignore_ascii_case(d))
                    {
                        days.push(i as u8);
                    }
                }
            }
            "BYSETPOS" => set_pos = v.split(',').next().and_then(|n| n.parse::<i8>().ok()),
            "BYMONTHDAY" => month_day = v.split(',').next().and_then(|n| n.parse::<i8>().ok()),
            "UNTIL" => until = NaiveDate::parse_from_str(&v[..v.len().min(8)], "%Y%m%d").ok(),
            _ => {}
        }
    }
    let unit = match freq.to_uppercase().as_str() {
        "HOURLY" => Unit::Hours,
        "DAILY" => Unit::Days,
        "WEEKLY" => Unit::Weeks,
        "MONTHLY" => Unit::Months,
        "YEARLY" => Unit::Years,
        _ => return None,
    };
    let weekdays = days.len() == 5 && (1..=5).all(|d| days.contains(&d));
    // A day inside the month: "2nd Tuesday", "last workday", "the 15th".
    if unit == Unit::Months {
        let pattern = if weekdays && set_pos.is_some_and(|n| n == -1 || (1..=23).contains(&n)) {
            Some(RecurrenceRule {
                workday_of_month: set_pos,
                ..RecurrenceRule::default()
            })
        } else if let (1, Some(n)) = (days.len(), week_of_month.or(set_pos)) {
            (n == -1 || (1..=5).contains(&n)).then(|| RecurrenceRule {
                week_of_month: Some(n),
                days_of_week: days.clone(),
                ..RecurrenceRule::default()
            })
        } else {
            month_day
                .filter(|n| *n == -1 || (1..=31).contains(n))
                .map(|n| RecurrenceRule {
                    day_of_month: Some(if n < 0 { 31 } else { n as u8 }),
                    ..RecurrenceRule::default()
                })
        };
        if let Some(rule) = pattern {
            let custom = interval > 1;
            return Some(RecurrenceRule {
                frequency: if custom {
                    Frequency::Custom
                } else {
                    Frequency::Monthly
                },
                interval: Some(interval),
                custom_unit: custom.then_some(Unit::Months),
                end_date: until,
                ..rule
            });
        }
    }
    let frequency = if weekdays {
        Frequency::Weekdays
    } else {
        match (unit, interval) {
            (Unit::Days, 1) => Frequency::Daily,
            (Unit::Weeks, 1) => Frequency::Weekly,
            (Unit::Months, 1) => Frequency::Monthly,
            (Unit::Years, 1) => Frequency::Yearly,
            _ => Frequency::Custom,
        }
    };
    Some(RecurrenceRule {
        frequency,
        interval: (frequency == Frequency::Custom).then_some(interval),
        custom_unit: (frequency == Frequency::Custom).then_some(unit),
        days_of_week: if weekdays { Vec::new() } else { days },
        end_date: until,
        ..RecurrenceRule::default()
    })
}

pub fn parse(text: &str, source: &str) -> Parsed {
    let mut out = Parsed::default();
    let mut props: Vec<Prop> = Vec::new();
    let mut kind: Option<String> = None;
    let mut depth_alarm = false;
    for line in unfold(text) {
        let Some(p) = prop(&line) else {
            continue;
        };
        match (p.name.as_str(), p.value.trim().to_uppercase().as_str()) {
            ("BEGIN", "VEVENT") | ("BEGIN", "VTODO") => {
                kind = Some(p.value.trim().to_uppercase());
                props.clear();
            }
            ("BEGIN", "VALARM") => depth_alarm = true,
            ("END", "VALARM") => depth_alarm = false,
            ("END", "VEVENT") | ("END", "VTODO") => {
                match kind.take().as_deref() {
                    Some("VEVENT") => out.events.extend(event(&props, source)),
                    Some("VTODO") => out.todos.extend(todo(&props)),
                    _ => {}
                }
                props.clear();
            }
            ("X-WR-CALNAME", _) if kind.is_none() => out.name = Some(unescape(&p.value)),
            _ if kind.is_some() && !depth_alarm => props.push(p),
            _ => {}
        }
    }
    out
}

fn get<'a>(props: &'a [Prop], name: &str) -> Option<&'a Prop> {
    props.iter().find(|p| p.name == name)
}

fn event(props: &[Prop], source: &str) -> Vec<CalendarEvent> {
    let Some((date, time)) = get(props, "DTSTART").and_then(when) else {
        return Vec::new();
    };
    let start = date.and_time(time.unwrap_or_default());
    let end = match get(props, "DTEND").and_then(when) {
        Some((d, t)) => d.and_time(t.unwrap_or_default()),
        None => match get(props, "DURATION").and_then(|p| duration_of(&p.value)) {
            Some(d) => recurrence::later(start, d),
            None if time.is_none() => recurrence::later(start, Duration::days(1)),
            None => recurrence::later(start, Duration::hours(1)),
        },
    };
    let uid = get(props, "UID")
        .map(|p| p.value.clone())
        .unwrap_or_default();
    let base = CalendarEvent {
        id: format!("{uid}#{}", start.format("%Y%m%dT%H%M")),
        title: get(props, "SUMMARY")
            .map(|p| unescape(&p.value))
            .unwrap_or_else(|| "(no title)".into()),
        start: Some(start),
        end: Some(end),
        all_day: time.is_none(),
        location: get(props, "LOCATION")
            .map(|p| unescape(&p.value))
            .unwrap_or_default(),
        source: source.to_string(),
    };
    // Repeating events: lay them out for a year around today.
    let Some(rule) = get(props, "RRULE").and_then(|p| rule_from(&p.value)) else {
        return vec![base];
    };
    let count_limit: Option<usize> = get(props, "RRULE").and_then(|p| {
        p.value
            .split(';')
            .find_map(|x| x.strip_prefix("COUNT="))
            .and_then(|n| n.parse().ok())
    });
    let length = end - start;
    let today = Local::now().date_naive();
    let window = (today - Duration::days(60), today + Duration::days(366));
    let mut fake = Task::new("event");
    fake.is_recurring = true;
    fake.recurrence_rule = Some(rule);
    fake.due_date = Some(date);
    let mut out = vec![base.clone()];
    for day in recurrence::occurrences(&fake, date, window.1)
        .into_iter()
        .take(
            count_limit
                .map(|n| n.saturating_sub(1))
                .unwrap_or(usize::MAX),
        )
    {
        if day < window.0 {
            continue;
        }
        let s = day.and_time(start.time());
        out.push(CalendarEvent {
            id: format!("{uid}#{}", s.format("%Y%m%dT%H%M")),
            start: Some(s),
            end: Some(recurrence::later(s, length)),
            ..base.clone()
        });
    }
    out
}

fn todo(props: &[Prop]) -> Option<Task> {
    let title = get(props, "SUMMARY").map(|p| unescape(&p.value))?;
    let mut t = Task::new(title.trim());
    if let Some(p) = get(props, "DESCRIPTION") {
        t.notes = unescape(&p.value);
    }
    if let Some((d, time)) = get(props, "DUE")
        .or_else(|| get(props, "DTSTART"))
        .and_then(when)
    {
        t.due_date = Some(d);
        t.due_time = time
            .filter(|tm| *tm != NaiveTime::MIN)
            .map(|tm| tm.format("%H:%M").to_string());
    }
    if let Some(p) = get(props, "PRIORITY") {
        t.priority = match p.value.trim().parse::<u8>().unwrap_or(0) {
            1..=4 => 1,
            5 => 2,
            6..=9 => 3,
            _ => 4,
        };
    }
    if let Some(p) = get(props, "CATEGORIES") {
        t.tags = p
            .value
            .split(',')
            .map(|x| unescape(x).trim().replace(' ', "-"))
            .filter(|x| !x.is_empty())
            .collect();
    }
    let done = get(props, "STATUS")
        .is_some_and(|p| p.value.trim().eq_ignore_ascii_case("COMPLETED"))
        || get(props, "COMPLETED").is_some();
    if done {
        t.is_checked = true;
        t.completed_at = Some(Utc::now());
    }
    if let Some(rule) = get(props, "RRULE").and_then(|p| rule_from(&p.value)) {
        t.is_recurring = true;
        t.recurrence_rule = Some(rule);
    }
    if let Some(uid) = get(props, "UID") {
        // The same file imported twice updates the same tasks.
        t.id = format!("ics-{}", uid.value.trim());
    }
    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_inside_the_month_round_trip() {
        use crate::core::recurrence::parse_recurrence;
        for (phrase, rrule_text) in [
            ("every 2nd tuesday", "FREQ=MONTHLY;INTERVAL=1;BYDAY=2TU"),
            ("every last friday", "FREQ=MONTHLY;INTERVAL=1;BYDAY=-1FR"),
            (
                "every last workday",
                "FREQ=MONTHLY;INTERVAL=1;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1",
            ),
            (
                "monthly on the 15th",
                "FREQ=MONTHLY;INTERVAL=1;BYMONTHDAY=15",
            ),
            ("every last day", "FREQ=MONTHLY;INTERVAL=1;BYMONTHDAY=-1"),
        ] {
            let rule = parse_recurrence(phrase).unwrap();
            assert_eq!(rrule(&rule).as_deref(), Some(rrule_text), "{phrase}");
            assert_eq!(rule_from(rrule_text), Some(rule), "{phrase}");
        }
        let fourth = rule_from("FREQ=MONTHLY;BYDAY=TH;BYSETPOS=4").unwrap();
        assert_eq!(
            (fourth.week_of_month, fourth.days_of_week),
            (Some(4), vec![4])
        );
    }

    const SAMPLE: &str = "BEGIN:VCALENDAR\r\nX-WR-CALNAME:Work\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20261208T090000\r\nDTEND:20261208T103000\r\nSUMMARY:Stand-up\\, team\r\nLOCATION:Room 2\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:e2\r\nDTSTART;VALUE=DATE:20261224\r\nSUMMARY:Christmas Eve\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:e3\r\nDTSTART;TZID=Europe/Bratislava:20261207T180000\r\nDURATION:PT1H\r\nRRULE:FREQ=WEEKLY;COUNT=3\r\nSUMMARY:Choir\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nUID:t1\r\nSUMMARY:Pay invoice\r\nDUE;VALUE=DATE:20261210\r\nPRIORITY:1\r\nCATEGORIES:money,work\r\nDESCRIPTION:Line one\\nline two\r\nBEGIN:VALARM\r\nTRIGGER:-PT15M\r\nDESCRIPTION:ignored\r\nEND:VALARM\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

    #[test]
    fn reads_events_and_todos() {
        let got = parse(SAMPLE, "work.ics");
        assert_eq!(got.name.as_deref(), Some("Work"));
        let standup = &got.events[0];
        assert_eq!(standup.title, "Stand-up, team");
        assert_eq!(standup.location, "Room 2");
        assert_eq!(
            standup.end.unwrap() - standup.start.unwrap(),
            Duration::minutes(90)
        );
        assert!(got
            .events
            .iter()
            .any(|e| e.title == "Christmas Eve" && e.all_day));
        assert_eq!(got.events.iter().filter(|e| e.title == "Choir").count(), 3);
        let todo = &got.todos[0];
        assert_eq!(todo.title, "Pay invoice");
        assert_eq!(todo.priority, 1);
        assert_eq!(todo.tags, vec!["money", "work"]);
        assert_eq!(todo.notes, "Line one\nline two");
        assert_eq!(todo.due_date, NaiveDate::from_ymd_opt(2026, 12, 10));
        assert_eq!(todo.id, "ics-t1");
    }

    #[test]
    fn writes_tasks_a_calendar_can_read_back() {
        let mut d = AppData::default();
        let id = d
            .add_parsed(
                crate::core::parser::parse(
                    "Dentist, then lunch tomorrow at 9am for 1h every 2 weeks",
                    NaiveDate::from_ymd_opt(2026, 12, 7)
                        .unwrap()
                        .and_hms_opt(8, 0, 0)
                        .unwrap(),
                ),
                &Default::default(),
            )
            .unwrap();
        d.task_mut(&id).unwrap().reminders = vec![30];
        d.tasks.push(Task::new("No date, not exported"));
        let text = export(&d);
        assert!(text.contains("SUMMARY:Dentist\\, then lunch"));
        assert!(text.contains("RRULE:FREQ=WEEKLY;INTERVAL=2"));
        assert!(text.contains("TRIGGER:-PT30M"));
        assert!(text.lines().all(|l| l.len() <= 76));
        let back = parse(&text, "x");
        assert!(back.events.len() > 1);
        let first = &back.events[0];
        assert_eq!(
            first.end.unwrap() - first.start.unwrap(),
            Duration::hours(1)
        );
    }
}
