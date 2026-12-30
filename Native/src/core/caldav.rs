//! Two-way sync with a CalDAV calendar: what a task looks like as a
//! calendar item, and what to do with each task and item in a round.
//!
//! The network side is `crate::cloud::caldav`; this part has no network and
//! no clock of its own, so it can be tested on its own.
//!
//! Each task in the calendar is linked to its item (`CalDavLink`): the
//! item's address, its ETag and a fingerprint of the task when the two were
//! last the same. A round compares both sides with what they were then:
//!
//! - only the task changed: send it;
//! - only the item changed: take its changes into the task;
//! - both changed: the newer edit wins (the item's LAST-MODIFIED against the
//!   task's `updated_at`);
//! - the task was deleted: delete the item; the item was deleted: delete the
//!   task, unless it changed here since, then send it again;
//! - an item nobody linked yet: a to-do becomes a task; an event made by
//!   another app shows in the calendar views, like a followed calendar.
//!
//! When an item is rewritten, only the properties Dolisty knows are
//! replaced: alarms, attendees, locations and anything else another app put
//! there are kept.
//!
//! The other way round, a task keeps what the calendar can't hold: not every
//! server keeps every property (Google Calendar drops priorities and tags),
//! so an item without one leaves the task's own as it is, until the
//! calendar has been seen to keep that property (`CalDavSettings::carries`).
//! The project, reminders, subtasks of events and anything else that is not
//! in an `Item` is never touched.

use super::ics::{self, Prop};
use super::model::{AppData, CalDavLink, CalDavSettings, Task};
use super::ops::View;
use super::recurrence::{days_later, later};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Timelike, Utc};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// How tasks show in the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Kind {
    /// VEVENT: in the calendar itself (Apple, Google, Outlook calendars).
    Event,
    /// VTODO: to-dos with their tick (Nextcloud Tasks, Thunderbird, Tasks.org).
    Todo,
}

impl Kind {
    pub fn of(settings: &CalDavSettings) -> Kind {
        if settings.kind == "todo" {
            Kind::Todo
        } else {
            Kind::Event
        }
    }
    fn component(self) -> &'static str {
        match self {
            Kind::Event => "VEVENT",
            Kind::Todo => "VTODO",
        }
    }
}

/// What Dolisty keeps in step: a task, as the calendar sees it.
#[derive(Clone, Debug, PartialEq, Default, Serialize)]
pub struct Item {
    pub title: String,
    pub notes: String,
    pub date: Option<NaiveDate>,
    /// Minutes, no seconds.
    pub time: Option<NaiveTime>,
    /// An event's length in minutes (timed events only).
    pub minutes: Option<u32>,
    /// An all-day event's length in days, when it is more than one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,
    /// Dolisty's 1 (highest) to 4 (none).
    pub priority: u8,
    /// To-dos only: ticked off.
    pub done: bool,
    pub tags: Vec<String>,
    /// The repeat rule, as Dolisty writes it.
    pub rrule: Option<String>,
    /// To-dos only: the UID of the parent to-do.
    pub parent: Option<String>,
}

/// The length an event gets when the task has none.
pub const DEFAULT_MINUTES: u32 = 30;

/// The same repeat rule always reads the same.
fn canonical_rule(text: &str) -> Option<String> {
    ics::rule_from(text).as_ref().and_then(ics::rrule)
}

impl Item {
    /// The task as an item. `parent` is the parent task's UID, when the
    /// parent is in the calendar too.
    pub fn of(task: &Task, kind: Kind, parent: Option<String>) -> Item {
        let time = task
            .due_time
            .as_deref()
            .and_then(|t| NaiveTime::parse_from_str(t, "%H:%M").ok())
            .filter(|_| task.due_date.is_some());
        Item {
            title: task.title.clone(),
            notes: task.notes.clone(),
            date: task.due_date,
            time,
            minutes: (kind == Kind::Event && time.is_some())
                .then(|| task.duration.unwrap_or(DEFAULT_MINUTES).max(1)),
            days: if kind == Kind::Event && time.is_none() {
                task.due_date
                    .map(|from| (span_end(task, from) - from).num_days() + 1)
                    .filter(|d| *d > 1)
                    .map(|d| d.min(u32::MAX as i64) as u32)
            } else {
                None
            },
            priority: task.priority.clamp(1, 4),
            done: kind == Kind::Todo && task.is_checked,
            tags: task.tags.clone(),
            rrule: task
                .recurrence_rule
                .as_ref()
                .filter(|_| task.is_recurring)
                .and_then(ics::rrule)
                .and_then(|r| canonical_rule(&r)),
            parent: parent.filter(|_| kind == Kind::Todo),
        }
    }
}

/// The last day an all-day task covers, from `from` (its date): its
/// deadline, or as many days as its duration runs, as the timeline shows it.
pub fn span_end(task: &Task, from: NaiveDate) -> NaiveDate {
    let mut to = task.deadline.unwrap_or(from).max(from);
    if let Some(minutes) = task.duration {
        to = to.max(days_later(
            from,
            Duration::days(((minutes as i64) - 1).max(0) / 1440),
        ));
    }
    to
}

/// Make an all-day task cover `days` days from its date: through its
/// deadline when it has a later one, else through its duration.
fn set_days(task: &mut Task, days: u32) {
    let Some(from) = task.due_date else { return };
    let days = days.max(1) as i64;
    if task.deadline.is_some_and(|d| d > from) {
        task.deadline = Some(days_later(from, Duration::days(days - 1)));
        if task.duration.is_some_and(|m| m > 1440) {
            task.duration = None;
        }
    } else if days > 1 {
        task.duration = Some((days * 1440).min(u32::MAX as i64) as u32);
    } else if task.duration.is_some_and(|m| m > 1440) {
        task.duration = None;
    }
}

/// A short, stable summary of an item, to tell whether a task changed.
pub fn fingerprint(item: &Item) -> String {
    // FNV-1a: the same on every computer and in every build.
    let text = serde_json::to_string(item).unwrap_or_default();
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

/// The UID of a task's item, when Dolisty makes the item.
pub fn uid_for(task_id: &str) -> String {
    format!("{task_id}@dolisty")
}

/// The task an item belongs to: Dolisty's own items carry the task's id,
/// other apps' to-dos get one made from their UID, so reading them again
/// (after signing in again, say) finds the same task.
pub fn task_id_for(uid: &str) -> String {
    match uid.strip_suffix("@dolisty") {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => format!(
            "caldav-{}",
            uid.chars()
                .map(
                    |c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                        c
                    } else {
                        '_'
                    }
                )
                .collect::<String>()
        ),
    }
}

/// The address a new item gets in the calendar: named after its UID, as
/// Google Calendar wants it (other servers take any name).
pub fn href_for(calendar_url: &str, uid: &str) -> String {
    let name: String = uid
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
                (b as char).to_string()
            } else if b == b'@' {
                "@".to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("{}/{name}.ics", calendar_url.trim_end_matches('/'))
}

// ---------------------------------------------------------------- reading

/// An item as read from the calendar.
#[derive(Clone, Debug, PartialEq)]
pub struct Remote {
    pub uid: String,
    pub kind: Kind,
    pub item: Item,
    /// LAST-MODIFIED (or DTSTAMP).
    pub modified: Option<DateTime<Utc>>,
    /// The whole file, to rewrite it without losing what other apps keep.
    pub text: String,
    /// Which of the `OPTIONAL` properties the item has.
    pub has: Vec<String>,
}

/// Properties not every calendar keeps. When an item lacks one, it may be
/// that the server dropped it, not that someone cleared it.
pub const OPTIONAL: &[&str] = &["PRIORITY", "CATEGORIES", "RELATED-TO"];

/// The item as it should be taken into a task that is `mine` now: each
/// optional property the item lacks and the calendar isn't known to keep
/// (`carries`) stays as the task has it.
pub fn keeping(remote: &Remote, mine: &Item, carries: &[String]) -> Item {
    let mut item = remote.item.clone();
    let unknown =
        |name: &str| !remote.has.iter().any(|h| h == name) && !carries.iter().any(|c| c == name);
    if unknown("PRIORITY") {
        item.priority = mine.priority;
    }
    if unknown("CATEGORIES") {
        item.tags = mine.tags.clone();
    }
    if unknown("RELATED-TO") {
        item.parent = mine.parent.clone();
    }
    item
}

/// The lines of the main component (the one without a RECURRENCE-ID):
/// its kind and its properties, alarms left out.
fn master(text: &str) -> Option<(Kind, Vec<Prop>)> {
    let mut found: Option<(Kind, Vec<Prop>)> = None;
    let mut current: Option<(Kind, Vec<Prop>)> = None;
    let mut depth = 0usize;
    for line in ics::unfold(text) {
        let Some(p) = ics::prop(&line) else { continue };
        let value = p.value.trim().to_ascii_uppercase();
        match p.name.as_str() {
            "BEGIN" if current.is_none() && (value == "VEVENT" || value == "VTODO") => {
                let kind = if value == "VTODO" {
                    Kind::Todo
                } else {
                    Kind::Event
                };
                current = Some((kind, Vec::new()));
                depth = 0;
            }
            "BEGIN" if current.is_some() => depth += 1,
            "END" if current.is_some() && depth > 0 => depth -= 1,
            "END" if current.is_some() => {
                let done = current.take().unwrap();
                let overrides = done.1.iter().any(|p| p.name == "RECURRENCE-ID");
                if !overrides && found.is_none() {
                    found = Some(done);
                }
            }
            _ => {
                if let Some((_, props)) = current.as_mut().filter(|_| depth == 0) {
                    props.push(p);
                }
            }
        }
    }
    found
}

fn stamp(p: &Prop) -> Option<DateTime<Utc>> {
    let v = p.value.trim();
    let t = chrono::NaiveDateTime::parse_from_str(v.trim_end_matches('Z'), "%Y%m%dT%H%M%S").ok()?;
    Some(Utc.from_utc_datetime(&t))
}

fn minute(t: NaiveTime) -> NaiveTime {
    t.with_second(0)
        .and_then(|t| t.with_nanosecond(0))
        .unwrap_or(t)
}

/// Read an item. `None` for something that is neither an event nor a to-do.
pub fn parse(text: &str) -> Option<Remote> {
    let (kind, props) = master(text)?;
    let get = |name: &str| props.iter().find(|p| p.name == name);
    let uid = get("UID")
        .map(|p| p.value.trim().to_string())
        .unwrap_or_default();
    let mut item = Item {
        title: get("SUMMARY")
            .map(|p| ics::unescape(&p.value))
            .unwrap_or_default(),
        notes: get("DESCRIPTION")
            .map(|p| ics::unescape(&p.value))
            .unwrap_or_default(),
        priority: 4,
        ..Item::default()
    };
    let start = match kind {
        Kind::Todo => get("DUE").or_else(|| get("DTSTART")),
        Kind::Event => get("DTSTART"),
    };
    if let Some((date, time)) = start.and_then(ics::when) {
        item.date = Some(date);
        item.time = time.map(minute);
    }
    if let (Kind::Event, Some(date), Some(time)) = (kind, item.date, item.time) {
        let begin = date.and_time(time);
        let end = match get("DTEND").and_then(ics::when) {
            Some((d, t)) => Some(d.and_time(t.map(minute).unwrap_or_default())),
            None => get("DURATION")
                .and_then(|p| ics::duration_of(&p.value))
                .map(|d| begin + d),
        };
        item.minutes = Some(
            end.map(|e| (e - begin).num_minutes())
                .filter(|m| *m > 0)
                .map(|m| m.min(u32::MAX as i64) as u32)
                .unwrap_or(DEFAULT_MINUTES),
        );
    }
    if let (Kind::Event, Some(date), None) = (kind, item.date, item.time) {
        let end = get("DTEND")
            .and_then(ics::when)
            .map(|(d, _)| d)
            .or_else(|| {
                get("DURATION")
                    .and_then(|p| ics::duration_of(&p.value))
                    .map(|d| days_later(date, Duration::days(d.num_days())))
            });
        item.days = end
            .map(|e| (e - date).num_days())
            .filter(|d| *d > 1)
            .map(|d| d.min(u32::MAX as i64) as u32);
    }
    if let Some(p) = get("PRIORITY") {
        item.priority = match p.value.trim().parse::<u8>().unwrap_or(0) {
            1..=4 => 1,
            5 => 2,
            6..=9 => 3,
            _ => 4,
        };
    }
    item.tags = props
        .iter()
        .filter(|p| p.name == "CATEGORIES")
        .flat_map(|p| split_list(&p.value))
        .map(|x| x.trim().replace(' ', "-"))
        .filter(|x| !x.is_empty())
        .collect();
    if kind == Kind::Todo {
        item.done = get("STATUS").is_some_and(|p| p.value.trim().eq_ignore_ascii_case("COMPLETED"))
            || (get("STATUS").is_none() && get("COMPLETED").is_some());
        item.parent = props
            .iter()
            .filter(|p| p.name == "RELATED-TO")
            .find(|p| {
                p.params
                    .iter()
                    .find(|(k, _)| k == "RELTYPE")
                    .is_none_or(|(_, v)| v.eq_ignore_ascii_case("PARENT"))
            })
            .map(|p| p.value.trim().to_string())
            .filter(|v| !v.is_empty());
    }
    item.rrule = get("RRULE").and_then(|p| canonical_rule(&p.value));
    let modified = get("LAST-MODIFIED")
        .or_else(|| get("DTSTAMP"))
        .and_then(stamp);
    let has = OPTIONAL
        .iter()
        .filter(|name| props.iter().any(|p| p.name == **name))
        .map(|name| name.to_string())
        .collect();
    Some(Remote {
        uid,
        kind,
        item,
        modified,
        text: text.to_string(),
        has,
    })
}

/// `a,b\,c` → `a`, `b,c`.
fn split_list(value: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(n) = chars.next() {
                    out.last_mut().unwrap().push('\\');
                    out.last_mut().unwrap().push(n);
                }
            }
            ',' => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out.iter().map(|x| ics::unescape(x)).collect()
}

// ---------------------------------------------------------------- writing

/// The properties Dolisty writes, and so replaces in an existing item.
const MANAGED: &[&str] = &[
    "SUMMARY",
    "DESCRIPTION",
    "DUE",
    "DTSTART",
    "DTEND",
    "DURATION",
    "STATUS",
    "COMPLETED",
    "PERCENT-COMPLETE",
    "PRIORITY",
    "CATEGORIES",
    "RRULE",
    "RELATED-TO",
    "LAST-MODIFIED",
    "DTSTAMP",
];

fn date_prop(name: &str, date: NaiveDate, time: Option<NaiveTime>) -> String {
    match time {
        // Local time without a zone: the same clock time wherever it is.
        Some(t) => format!("{name}:{}", date.and_time(t).format("%Y%m%dT%H%M%S")),
        None => format!("{name};VALUE=DATE:{}", date.format("%Y%m%d")),
    }
}

fn props_of(item: &Item, kind: Kind, now: DateTime<Utc>) -> Vec<String> {
    let mut out = vec![
        format!("DTSTAMP:{}", ics::utc_stamp(now)),
        format!("LAST-MODIFIED:{}", ics::utc_stamp(now)),
        format!("SUMMARY:{}", ics::escape(&item.title)),
    ];
    if !item.notes.is_empty() {
        out.push(format!("DESCRIPTION:{}", ics::escape(&item.notes)));
    }
    match (kind, item.date) {
        (Kind::Todo, Some(date)) => out.push(date_prop("DUE", date, item.time)),
        (Kind::Event, Some(date)) => {
            out.push(date_prop("DTSTART", date, item.time));
            match item.time {
                Some(t) => {
                    let length =
                        Duration::minutes(item.minutes.unwrap_or(DEFAULT_MINUTES) as i64);
                    let end = later(date.and_time(t), length);
                    out.push(format!("DTEND:{}", end.format("%Y%m%dT%H%M%S")));
                }
                None => out.push(date_prop(
                    "DTEND",
                    days_later(date, Duration::days(item.days.unwrap_or(1).max(1) as i64)),
                    None,
                )),
            }
        }
        _ => {}
    }
    if kind == Kind::Todo {
        if item.done {
            out.push("STATUS:COMPLETED".into());
            out.push(format!("COMPLETED:{}", ics::utc_stamp(now)));
            out.push("PERCENT-COMPLETE:100".into());
        } else {
            out.push("STATUS:NEEDS-ACTION".into());
        }
    }
    if item.priority < 4 {
        out.push(format!(
            "PRIORITY:{}",
            [1, 5, 9][item.priority as usize - 1]
        ));
    }
    if !item.tags.is_empty() {
        let tags: Vec<String> = item.tags.iter().map(|t| ics::escape(t)).collect();
        out.push(format!("CATEGORIES:{}", tags.join(",")));
    }
    if let Some(rule) = &item.rrule {
        out.push(format!("RRULE:{rule}"));
    }
    if let Some(parent) = &item.parent {
        out.push(format!("RELATED-TO;RELTYPE=PARENT:{parent}"));
    }
    out
}

/// The file to send for a task. With `existing`, the item as read last:
/// only Dolisty's properties are replaced. Without it, a new item, with an
/// alarm for each of the task's reminders.
pub fn render(
    uid: &str,
    item: &Item,
    kind: Kind,
    reminders: &[i32],
    existing: Option<&str>,
    now: DateTime<Utc>,
) -> String {
    let mut out = String::new();
    let props = props_of(item, kind, now);
    if let Some(existing) = existing.filter(|e| master(e).is_some_and(|(k, _)| k == kind)) {
        // Copy the file, swapping the main component's own properties.
        // Lines of a component are held until its END: only then is it
        // known whether it is the main one or an exception to a repeating
        // item (RECURRENCE-ID), which keeps all its lines.
        let mut held: Option<Vec<(bool, String)>> = None;
        let mut done_master = false;
        let mut depth = 0usize;
        let mut is_override = false;
        for line in ics::unfold(existing) {
            if line.trim().is_empty() {
                continue;
            }
            let p = ics::prop(&line);
            let name = p.as_ref().map(|p| p.name.clone()).unwrap_or_default();
            let value = p
                .as_ref()
                .map(|p| p.value.trim().to_ascii_uppercase())
                .unwrap_or_default();
            let Some(lines) = held.as_mut() else {
                if !done_master && name == "BEGIN" && value == kind.component() {
                    held = Some(vec![(false, line)]);
                    depth = 0;
                    is_override = false;
                } else {
                    ics::fold(&line, &mut out);
                }
                continue;
            };
            match name.as_str() {
                "BEGIN" => depth += 1,
                "END" if depth > 0 => depth -= 1,
                "END" => {
                    for (managed, l) in held.take().unwrap() {
                        if is_override || !managed {
                            ics::fold(&l, &mut out);
                        }
                    }
                    if !is_override {
                        for l in &props {
                            ics::fold(l, &mut out);
                        }
                        done_master = true;
                    }
                    ics::fold(&line, &mut out);
                    continue;
                }
                "RECURRENCE-ID" if depth == 0 => is_override = true,
                _ => {}
            }
            let managed = depth == 0 && MANAGED.contains(&name.as_str());
            lines.push((managed, line));
        }
        return out;
    }
    for line in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Dolisty//Dolisty//EN",
        "CALSCALE:GREGORIAN",
    ] {
        ics::fold(line, &mut out);
    }
    ics::fold(&format!("BEGIN:{}", kind.component()), &mut out);
    ics::fold(&format!("UID:{uid}"), &mut out);
    for l in &props {
        ics::fold(l, &mut out);
    }
    if item.time.is_some() && !item.done {
        for before in reminders {
            ics::fold("BEGIN:VALARM", &mut out);
            ics::fold("ACTION:DISPLAY", &mut out);
            ics::fold(
                &format!("DESCRIPTION:{}", ics::escape(&item.title)),
                &mut out,
            );
            ics::fold(&format!("TRIGGER:-PT{}M", before.max(&0)), &mut out);
            ics::fold("END:VALARM", &mut out);
        }
    }
    ics::fold(&format!("END:{}", kind.component()), &mut out);
    ics::fold("END:VCALENDAR", &mut out);
    out
}

// ---------------------------------------------------------------- taking changes in

/// What is left for the app after `apply`: the tick and the parent go
/// through the usual operations (a repeating task makes its next one).
#[derive(Debug, Default, PartialEq)]
pub struct Applied {
    pub changed: bool,
    /// The tick should be set to this.
    pub done: Option<bool>,
    /// The parent should become the task with this UID (`Some(None)`: none).
    pub parent: Option<Option<String>>,
}

/// Bring the item's changes into the task: only what differs from the task
/// as it is (`now`, its own `Item`), so a round trip changes nothing.
pub fn apply(remote: &Item, now: &Item, kind: Kind, task: &mut Task) -> Applied {
    let mut out = Applied::default();
    if remote.title != now.title && !remote.title.trim().is_empty() {
        task.title = remote.title.clone();
        out.changed = true;
    }
    if remote.notes != now.notes {
        task.notes = remote.notes.clone();
        out.changed = true;
    }
    if remote.date != now.date || remote.time != now.time {
        task.due_date = remote.date;
        task.due_time = remote
            .time
            .filter(|_| remote.date.is_some())
            .map(|t| t.format("%H:%M").to_string());
        if remote.date.is_some() {
            task.someday = false;
        }
        out.changed = true;
    }
    if kind == Kind::Event && remote.minutes != now.minutes && remote.minutes.is_some() {
        task.duration = remote.minutes;
        out.changed = true;
    }
    if kind == Kind::Event
        && remote.time.is_none()
        && (remote.days != now.days || remote.date != now.date)
    {
        if let Some(from) = task.due_date {
            let want = remote.days.unwrap_or(1);
            if (span_end(task, from) - from).num_days() + 1 != want as i64 {
                set_days(task, want);
                out.changed = true;
            }
        }
    }
    if remote.priority != now.priority {
        task.priority = remote.priority;
        out.changed = true;
    }
    if remote.tags != now.tags {
        task.tags = remote.tags.clone();
        out.changed = true;
    }
    if remote.rrule != now.rrule {
        match remote.rrule.as_deref().and_then(ics::rule_from) {
            Some(rule) => {
                let time = task.recurrence_rule.as_ref().and_then(|r| r.time.clone());
                task.recurrence_rule = Some(super::model::RecurrenceRule { time, ..rule });
                task.is_recurring = true;
            }
            None => task.is_recurring = false,
        }
        out.changed = true;
    }
    if kind == Kind::Todo {
        if remote.done != now.done {
            out.done = Some(remote.done);
        }
        if remote.parent != now.parent {
            out.parent = Some(remote.parent.clone());
        }
    }
    out
}

// ---------------------------------------------------------------- a round

/// A task, as a round sees it (taken on the app's thread).
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    pub task_id: String,
    /// Should be in the calendar.
    pub wanted: bool,
    pub done: bool,
    pub item: Item,
    pub fingerprint: String,
    pub updated: DateTime<Utc>,
    pub reminders: Vec<i32>,
    /// Inside the sync window (always so without one). A task outside it is
    /// not sent, and its item is left alone unless the task is edited.
    pub in_window: bool,
}

/// The days a sync with a server keeps in step, both ends included; the
/// rest of the calendar is left as it is, so a round reads and sends only
/// what is near.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub from: NaiveDate,
    pub to: NaiveDate,
}

impl Window {
    /// From `back` days before `today` to `ahead` days after it.
    pub fn around(today: NaiveDate, back: u32, ahead: u32) -> Window {
        Window {
            from: today - Duration::days(back as i64),
            to: today + Duration::days(ahead as i64),
        }
    }

    /// Whether an item falls in the window: some of its days do, or it
    /// repeats and has started by the window's end. Undated items (to-dos)
    /// always do.
    pub fn holds(&self, item: &Item) -> bool {
        let Some(start) = item.date else {
            return true;
        };
        if item.rrule.is_some() {
            return start <= self.to;
        }
        let mut end = start;
        if let Some(days) = item.days {
            end = days_later(start, Duration::days(days.max(1) as i64 - 1));
        }
        if let (Some(time), Some(minutes)) = (item.time, item.minutes) {
            let at = later(start.and_time(time), Duration::minutes(minutes as i64));
            end = end.max(at.date());
        }
        start <= self.to && end >= self.from
    }
}

/// Whether an item is in the window, when there is one.
fn holds(window: Option<Window>, item: &Item) -> bool {
    window.is_none_or(|w| w.holds(item))
}

/// Everything a round needs from the app.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub calendar_url: String,
    pub kind: Option<Kind>,
    pub locals: Vec<Local>,
    pub links: Vec<CalDavLink>,
    /// Tasks deleted here.
    pub buried: HashSet<String>,
    /// Every event is a task: other apps' events become tasks too, and
    /// finished tasks stay in the calendar.
    pub adopt: bool,
    /// Only these days are kept in step (syncs with a server); `None`: all.
    pub window: Option<Window>,
}

impl Kind {
    fn or_default(k: Option<Kind>) -> Kind {
        k.unwrap_or(Kind::Event)
    }
}

/// Whether a task belongs in the calendar. `in_view`: it shows in the
/// synced view; `linked`: it is in the calendar already.
pub fn wanted(task: &Task, settings: &CalDavSettings, in_view: bool, linked: bool) -> bool {
    let kind = Kind::of(settings);
    // In Today and Upcoming tasks leave as the days pass: once in the
    // calendar, they stay there, so yesterday's events don't vanish.
    let by_date = View::from_sync_id(&settings.view).is_some_and(|v| v.by_date());
    !task.is_note()
        && !task.title.trim().is_empty()
        && !task.is_checked
        && (in_view || (linked && by_date && task.due_date.is_some()))
        && (task.due_date.is_some() || (kind == Kind::Todo && !settings.only_dated))
}

/// What a round works with: every task that is wanted or already linked.
pub fn snapshot(data: &AppData, s: &CalDavSettings, today: NaiveDate) -> Snapshot {
    let kind = Kind::of(s);
    let linked: HashMap<&str, &CalDavLink> =
        s.links.iter().map(|l| (l.task_id.as_str(), l)).collect();
    let view = View::from_sync_id(&s.view);
    let in_view: Box<dyn Fn(&Task) -> bool> = match &view {
        Some(v) => Box::new(data.in_view(v, today)),
        None => Box::new(|_| true),
    };
    let window = (s.service != "file").then(|| {
        Window::around(
            today,
            data.settings.calendar_days_back,
            data.settings.calendar_days_ahead,
        )
    });
    let wanted_ids: HashSet<&str> = data
        .tasks
        .iter()
        .filter(|t| wanted(t, s, in_view(t), linked.contains_key(t.id.as_str())))
        .map(|t| t.id.as_str())
        .collect();
    let uid_of = |id: &str| -> Option<String> {
        if let Some(l) = linked.get(id) {
            return Some(l.uid.clone());
        }
        wanted_ids.contains(id).then(|| uid_for(id))
    };
    let locals = data
        .tasks
        .iter()
        .filter(|t| wanted_ids.contains(t.id.as_str()) || linked.contains_key(t.id.as_str()))
        .filter_map(|t| {
            let parent = t.parent_id.as_deref().and_then(uid_of);
            let item = Item::of(t, kind, parent);
            let in_window = holds(window, &item);
            // Outside the window and not in the calendar: nothing to do.
            if !in_window && !linked.contains_key(t.id.as_str()) {
                return None;
            }
            Some(Local {
                in_window,
                task_id: t.id.clone(),
                wanted: wanted_ids.contains(t.id.as_str()),
                done: t.is_checked,
                fingerprint: fingerprint(&item),
                item,
                updated: t.updated_at,
                reminders: t.reminders.clone(),
            })
        })
        .collect();
    Snapshot {
        calendar_url: s.calendar_url.clone(),
        kind: Some(kind),
        locals,
        links: s.links.clone(),
        buried: data.tombstones.iter().map(|t| t.id.clone()).collect(),
        adopt: data.settings.calendar_events_as_tasks && kind == Kind::Event,
        window,
    }
}

/// Whether some task waits to be sent: in the calendar's scope but not
/// there yet, or changed since it was last sent.
pub fn pending(snap: &Snapshot) -> bool {
    let links: HashMap<&str, &CalDavLink> =
        snap.links.iter().map(|l| (l.task_id.as_str(), l)).collect();
    snap.locals
        .iter()
        .any(|l| match links.get(l.task_id.as_str()) {
            Some(link) => link.hash != l.fingerprint,
            None => l.wanted && l.in_window,
        })
        || {
            let here: HashSet<&str> = snap.locals.iter().map(|l| l.task_id.as_str()).collect();
            snap.links
                .iter()
                .any(|l| !here.contains(l.task_id.as_str()))
        }
}

/// The items to read: new ones, and ones whose ETag moved.
pub fn to_fetch(links: &[CalDavLink], listing: &HashMap<String, String>) -> Vec<String> {
    let known: HashMap<&str, &str> = links
        .iter()
        .map(|l| (l.href.as_str(), l.etag.as_str()))
        .collect();
    let mut out: Vec<String> = listing
        .iter()
        .filter(|(href, etag)| match known.get(href.as_str()) {
            Some(was) => was.is_empty() || *was != etag.as_str(),
            None => true,
        })
        .map(|(href, _)| href.clone())
        .collect();
    out.sort();
    out
}

/// One thing a round does.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Write the task to the calendar. `base`: the item as read, to keep
    /// what other apps put in it; `if_match`: its ETag, or `None` for a new
    /// item (which must not exist yet).
    Push {
        task_id: String,
        uid: String,
        href: String,
        if_match: Option<String>,
        base: Option<String>,
    },
    /// Delete the item and forget the link.
    Delete { task_id: String, href: String },
    /// Forget the link; both sides stay.
    Unlink { task_id: String },
    /// Take the item's changes into the task.
    Pull {
        task_id: String,
        href: String,
        etag: String,
        remote: Remote,
    },
    /// A new task from the item.
    Create {
        task_id: String,
        href: String,
        etag: String,
        remote: Remote,
    },
    /// The item was deleted there: delete the task.
    DeleteTask { task_id: String },
    /// Both sides already agree: remember the item's ETag.
    Relink {
        task_id: String,
        uid: String,
        href: String,
        etag: String,
        hash: String,
    },
}

/// What to do, given the calendar's listing (address → ETag) and the items
/// read (address → ETag and item).
pub fn plan(
    snap: &Snapshot,
    listing: &HashMap<String, String>,
    fetched: &HashMap<String, (String, Remote)>,
) -> Vec<Step> {
    let kind = Kind::or_default(snap.kind);
    let locals: HashMap<&str, &Local> = snap
        .locals
        .iter()
        .map(|l| (l.task_id.as_str(), l))
        .collect();
    let mut steps = Vec::new();
    let mut handled: HashSet<String> = HashSet::new();
    // An item the server keeps at another address than it was sent to
    // (Google names items after their UID): follow it there.
    let known: HashSet<&str> = snap.links.iter().map(|l| l.href.as_str()).collect();
    let moved: HashMap<&str, &String> = fetched
        .iter()
        .filter(|(h, _)| !known.contains(h.as_str()))
        .map(|(h, (_, r))| (r.uid.as_str(), h))
        .collect();
    let links: Vec<CalDavLink> = snap
        .links
        .iter()
        .map(|l| match moved.get(l.uid.as_str()) {
            Some(to) if !listing.contains_key(&l.href) && !l.uid.is_empty() => CalDavLink {
                href: (*to).clone(),
                etag: String::new(),
                ..l.clone()
            },
            _ => l.clone(),
        })
        .collect();
    let linked_hrefs: HashSet<&str> = links.iter().map(|l| l.href.as_str()).collect();

    for link in &links {
        handled.insert(link.task_id.clone());
        let local = locals.get(link.task_id.as_str()).copied();
        let remote_etag = listing.get(&link.href);
        let Some(local) = local else {
            // Deleted here (or gone some other way). With a window the
            // listing holds only what is near: delete it wherever it is.
            steps.push(match remote_etag {
                Some(_) => Step::Delete {
                    task_id: link.task_id.clone(),
                    href: link.href.clone(),
                },
                None if snap.window.is_some() => Step::Delete {
                    task_id: link.task_id.clone(),
                    href: link.href.clone(),
                },
                None => Step::Unlink {
                    task_id: link.task_id.clone(),
                },
            });
            continue;
        };
        let changed_here = local.fingerprint != link.hash;
        let push = |if_match: Option<String>, base: Option<String>| Step::Push {
            task_id: link.task_id.clone(),
            uid: link.uid.clone(),
            href: link.href.clone(),
            if_match,
            base,
        };
        // Done events leave the calendar; done to-dos stay, ticked.
        let leaving = !local.wanted && !((kind == Kind::Todo || snap.adopt) && local.done);
        let remote_near = fetched
            .get(&link.href)
            .is_some_and(|(_, r)| holds(snap.window, &r.item));
        if !local.in_window && !remote_near {
            // Outside the window on both sides: left alone, unless edited
            // here (moved out of the window, say), then the edit goes out.
            if changed_here {
                if leaving {
                    steps.push(Step::Delete {
                        task_id: link.task_id.clone(),
                        href: link.href.clone(),
                    });
                } else {
                    match fetched.get(&link.href) {
                        Some((e, r)) => steps.push(push(Some(e.clone()), Some(r.text.clone()))),
                        // Read first, so other apps' properties are kept.
                        None => steps.push(push(
                            Some(remote_etag.cloned().unwrap_or_else(|| link.etag.clone())),
                            None,
                        )),
                    }
                }
            }
            continue;
        }
        let Some(etag) = remote_etag else {
            // Deleted in the calendar.
            if local.done || !local.wanted {
                steps.push(Step::Unlink {
                    task_id: link.task_id.clone(),
                });
            } else if changed_here {
                steps.push(push(None, None));
            } else {
                steps.push(Step::DeleteTask {
                    task_id: link.task_id.clone(),
                });
            }
            continue;
        };
        let changed_there = link.etag.is_empty() || link.etag != *etag;
        if !changed_there {
            if leaving {
                steps.push(Step::Delete {
                    task_id: link.task_id.clone(),
                    href: link.href.clone(),
                });
            } else if changed_here {
                // Read first so other apps' properties are kept.
                match fetched.get(&link.href) {
                    Some((e, r)) => steps.push(push(Some(e.clone()), Some(r.text.clone()))),
                    None => steps.push(push(Some(etag.clone()), None)),
                }
            }
            continue;
        }
        let Some((etag, remote)) = fetched.get(&link.href) else {
            // Could not read it this time.
            continue;
        };
        if remote.item == local.item {
            steps.push(Step::Relink {
                task_id: link.task_id.clone(),
                uid: link.uid.clone(),
                href: link.href.clone(),
                etag: etag.clone(),
                hash: local.fingerprint.clone(),
            });
            continue;
        }
        let theirs_newer = remote.modified.is_some_and(|m| m > local.updated);
        if !changed_here || theirs_newer {
            steps.push(Step::Pull {
                task_id: link.task_id.clone(),
                href: link.href.clone(),
                etag: etag.clone(),
                remote: remote.clone(),
            });
        } else if leaving {
            steps.push(Step::Delete {
                task_id: link.task_id.clone(),
                href: link.href.clone(),
            });
        } else {
            steps.push(push(Some(etag.clone()), Some(remote.text.clone())));
        }
    }

    // Items nobody linked yet.
    let mut new_hrefs: Vec<&String> = listing
        .keys()
        .filter(|h| !linked_hrefs.contains(h.as_str()))
        .collect();
    new_hrefs.sort();
    for href in new_hrefs {
        let Some((etag, remote)) = fetched.get(href) else {
            continue;
        };
        if remote.kind != kind || remote.uid.is_empty() {
            continue;
        }
        let ours = remote.uid.ends_with("@dolisty");
        let task_id = task_id_for(&remote.uid);
        if handled.contains(&task_id) {
            continue;
        }
        if let Some(local) = locals.get(task_id.as_str()) {
            handled.insert(task_id.clone());
            if remote.item == local.item {
                steps.push(Step::Relink {
                    task_id,
                    uid: remote.uid.clone(),
                    href: href.clone(),
                    etag: etag.clone(),
                    hash: local.fingerprint.clone(),
                });
            } else if remote.modified.is_some_and(|m| m > local.updated) {
                steps.push(Step::Pull {
                    task_id,
                    href: href.clone(),
                    etag: etag.clone(),
                    remote: remote.clone(),
                });
            } else {
                steps.push(Step::Push {
                    task_id,
                    uid: remote.uid.clone(),
                    href: href.clone(),
                    if_match: Some(etag.clone()),
                    base: Some(remote.text.clone()),
                });
            }
            continue;
        }
        if snap.buried.contains(&task_id) {
            handled.insert(task_id.clone());
            steps.push(Step::Delete {
                task_id,
                href: href.clone(),
            });
            continue;
        }
        // Other apps' events only show in the calendar; their to-dos, and
        // Dolisty items from another device, become tasks. Finished to-dos
        // stay there: they would only fill the logbook.
        if (ours || kind == Kind::Todo || snap.adopt)
            && !remote.item.done
            && holds(snap.window, &remote.item)
        {
            handled.insert(task_id.clone());
            steps.push(Step::Create {
                task_id,
                href: href.clone(),
                etag: etag.clone(),
                remote: remote.clone(),
            });
        }
    }

    // Tasks not in the calendar yet.
    let taken: HashSet<&str> = listing.keys().map(|h| h.as_str()).collect();
    for local in &snap.locals {
        if !local.wanted || !local.in_window || handled.contains(&local.task_id) {
            continue;
        }
        let href = href_for(&snap.calendar_url, &uid_for(&local.task_id));
        if taken.contains(href.as_str()) {
            // Someone else's item at that address: leave it to the next round.
            continue;
        }
        steps.push(Step::Push {
            task_id: local.task_id.clone(),
            uid: uid_for(&local.task_id),
            href,
            if_match: None,
            base: None,
        });
    }
    steps
}

/// Take a round's changes into the tasks: `steps` are the Pull, Create and
/// DeleteTask steps, `links` the links after the round, `based_on` what the
/// round started from. A task edited here since is left for the next round.
/// Returns how many tasks changed.
pub fn take_in(
    data: &mut AppData,
    sync_id: &str,
    steps: Vec<Step>,
    mut links: Vec<CalDavLink>,
    based_on: &Snapshot,
    now: chrono::NaiveDateTime,
) -> usize {
    let kind = Kind::or_default(based_on.kind);
    let Some(settings) = data
        .settings
        .calendar_syncs
        .iter()
        .find(|s| s.id == sync_id)
        .cloned()
    else {
        return 0;
    };
    let today = now.date();
    let then: HashMap<&str, &str> = based_on
        .locals
        .iter()
        .map(|l| (l.task_id.as_str(), l.fingerprint.as_str()))
        .collect();
    let now_snap = snapshot(data, &settings, today);
    let fp_now: HashMap<&str, &str> = now_snap
        .locals
        .iter()
        .map(|l| (l.task_id.as_str(), l.fingerprint.as_str()))
        .collect();
    let edited_since =
        |id: &str| then.contains_key(id) && then.get(id).copied() != fp_now.get(id).copied();
    let uid_to_task: HashMap<String, String> = links
        .iter()
        .map(|l| (l.uid.clone(), l.task_id.clone()))
        .collect();
    // What the calendar keeps: what it was seen to keep before, and what
    // the items read this round have.
    let mut carries = settings.carries.clone();
    for step in &steps {
        if let Step::Pull { remote, .. } | Step::Create { remote, .. } = step {
            for name in &remote.has {
                if !carries.contains(name) {
                    carries.push(name.clone());
                }
            }
        }
    }
    carries.sort();
    let mut changed = 0usize;
    let mut parents: Vec<(String, Option<String>)> = Vec::new();
    let mut ticks: Vec<(String, bool)> = Vec::new();
    for step in steps {
        match step {
            Step::Pull {
                task_id, remote, ..
            } => {
                let Some(task) = data.task(&task_id) else {
                    links.retain(|l| l.task_id != task_id);
                    continue;
                };
                if edited_since(&task_id) {
                    // Edited here meanwhile: read it again next round.
                    if let Some(l) = links.iter_mut().find(|l| l.task_id == task_id) {
                        l.etag.clear();
                    }
                    continue;
                }
                let parent = now_snap
                    .locals
                    .iter()
                    .find(|l| l.task_id == task_id)
                    .and_then(|l| l.item.parent.clone());
                let mine = Item::of(task, kind, parent);
                // What the calendar can't hold stays as the task has it.
                let theirs = keeping(&remote, &mine, &carries);
                let mut copy = task.clone();
                let applied = apply(&theirs, &mine, kind, &mut copy);
                if applied.changed {
                    data.edit(&task_id, "calendar", |t| *t = copy);
                    changed += 1;
                }
                if let Some(done) = applied.done {
                    ticks.push((task_id.clone(), done));
                }
                if let Some(parent) = applied.parent {
                    parents.push((task_id, parent));
                }
            }
            Step::Create {
                task_id, remote, ..
            } => {
                if data.task(&task_id).is_some() {
                    continue;
                }
                let mut task = Task::new(remote.item.title.trim());
                task.id = task_id.clone();
                // Made in the calendar: it goes to the synced view.
                match View::from_sync_id(&settings.view) {
                    Some(View::Project(project)) if data.project(&project).is_some() => {
                        task.project_id = Some(project)
                    }
                    Some(View::Someday) => task.someday = true,
                    _ => {}
                }
                task.kanban_order = Utc::now().timestamp_millis() as f64;
                let blank = Item::of(&task, kind, None);
                let applied = apply(&remote.item, &blank, kind, &mut task);
                if let Some(View::Tag(tag)) = View::from_sync_id(&settings.view) {
                    if !task.tags.contains(&tag) {
                        task.tags.push(tag);
                    }
                }
                data.log("created", Some(&task), "");
                data.tasks.push(task);
                changed += 1;
                if let Some(Some(parent)) = applied.parent {
                    parents.push((task_id, Some(parent)));
                }
            }
            Step::DeleteTask { task_id } => {
                if edited_since(&task_id) {
                    // Changed here since: it goes back to the calendar.
                    continue;
                }
                if data.task(&task_id).is_some_and(|t| !t.is_checked) {
                    data.delete_task(&task_id);
                    changed += 1;
                }
            }
            _ => {}
        }
    }
    for (id, parent_uid) in parents {
        let parent = parent_uid.and_then(|uid| {
            uid_to_task
                .get(&uid)
                .cloned()
                .or_else(|| Some(task_id_for(&uid)))
                .filter(|p| data.task(p).is_some())
        });
        let current = data.task(&id).and_then(|t| t.parent_id.clone());
        if current != parent && data.set_parent(&id, parent.as_deref()) {
            changed += 1;
        }
    }
    for (id, done) in ticks {
        if data.task(&id).is_some_and(|t| t.is_checked != done) {
            data.toggle(&id, now);
            changed += 1;
        }
    }
    // Remember the pulled and new tasks as they are now.
    let Some(at) = data
        .settings
        .calendar_syncs
        .iter()
        .position(|s| s.id == sync_id)
    else {
        return changed;
    };
    data.settings.calendar_syncs[at].links = links;
    if data.settings.calendar_syncs[at].carries != carries {
        data.settings.calendar_syncs[at].carries = carries;
    }
    let settings = data.settings.calendar_syncs[at].clone();
    let snap = snapshot(data, &settings, today);
    let fps: HashMap<String, String> = snap
        .locals
        .into_iter()
        .map(|l| (l.task_id, l.fingerprint))
        .collect();
    for l in data.settings.calendar_syncs[at].links.iter_mut() {
        if l.hash.is_empty() {
            if let Some(fp) = fps.get(&l.task_id) {
                l.hash = fp.clone();
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{Frequency, RecurrenceRule};

    fn task(title: &str) -> Task {
        let mut t = Task::new(title);
        t.id = format!("id-{}", title.replace(' ', "-"));
        t.due_date = NaiveDate::from_ymd_opt(2026, 12, 14);
        t
    }

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 11, 9, 0, 0).unwrap()
    }

    #[test]
    fn a_task_reads_back_the_same_as_an_event_and_a_todo() {
        let mut t = task("Dentist, then lunch; bring card");
        t.due_time = Some("09:30".into());
        t.duration = Some(45);
        t.notes = "Line one\nline two, with a comma".into();
        t.priority = 2;
        t.tags = vec!["health".into(), "errands".into()];
        t.is_recurring = true;
        t.recurrence_rule = Some(RecurrenceRule {
            frequency: Frequency::Weekly,
            ..RecurrenceRule::default()
        });
        for kind in [Kind::Event, Kind::Todo] {
            let item = Item::of(&t, kind, Some("parent@dolisty".into()));
            let text = render(&uid_for(&t.id), &item, kind, &[15], None, now());
            assert!(text.lines().all(|l| l.len() <= 76), "{text}");
            let back = parse(&text).unwrap();
            assert_eq!(back.kind, kind);
            assert_eq!(back.uid, "id-Dentist,-then-lunch;-bring-card@dolisty");
            assert_eq!(back.item, item, "{kind:?}\n{text}");
            assert_eq!(back.modified, Some(now()));
            assert!(text.contains("TRIGGER:-PT15M"));
        }
        let event = Item::of(&t, Kind::Event, None);
        assert_eq!(event.minutes, Some(45));
        let text = render("u", &event, Kind::Event, &[], None, now());
        assert!(text.contains("DTSTART:20261214T093000"));
        assert!(text.contains("DTEND:20261214T101500"));
    }

    #[test]
    fn all_day_and_undated() {
        let t = task("Pay rent");
        let item = Item::of(&t, Kind::Event, None);
        let text = render("u", &item, Kind::Event, &[], None, now());
        assert!(text.contains("DTSTART;VALUE=DATE:20261214"));
        assert!(text.contains("DTEND;VALUE=DATE:20261215"));
        assert_eq!(parse(&text).unwrap().item, item);
        let mut undated = Task::new("Someday");
        undated.id = "x".into();
        let item = Item::of(&undated, Kind::Todo, None);
        let text = render("u", &item, Kind::Todo, &[], None, now());
        assert!(!text.contains("DUE"));
        assert_eq!(parse(&text).unwrap().item, item);
    }

    #[test]
    fn rewriting_keeps_what_other_apps_added() {
        let theirs = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Apple Inc.//iOS 18//EN\r\nBEGIN:VTIMEZONE\r\nTZID:Europe/Bratislava\r\nEND:VTIMEZONE\r\nBEGIN:VEVENT\r\nUID:abc@dolisty\r\nDTSTART;TZID=Europe/Bratislava:20261214T090000\r\nDTEND;TZID=Europe/Bratislava:20261214T100000\r\nSUMMARY:Old title\r\nLOCATION:Room 2\r\nX-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC\r\nBEGIN:VALARM\r\nTRIGGER:-PT10M\r\nACTION:DISPLAY\r\nDESCRIPTION:Old title\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:abc@dolisty\r\nRECURRENCE-ID:20261221T090000\r\nDTSTART:20261221T110000\r\nSUMMARY:Moved once\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let mut t = task("New title");
        t.due_time = Some("11:00".into());
        let item = Item::of(&t, Kind::Event, None);
        let text = render("abc@dolisty", &item, Kind::Event, &[], Some(theirs), now());
        assert!(text.contains("LOCATION:Room 2"), "{text}");
        assert!(text.contains("X-APPLE-TRAVEL-ADVISORY-BEHAVIOR:AUTOMATIC"));
        assert!(text.contains("TRIGGER:-PT10M"));
        assert!(text.contains("BEGIN:VTIMEZONE"));
        assert!(!text.contains("Old title\r\nLOCATION"));
        assert!(text.contains("SUMMARY:New title"));
        assert!(text.contains("DTSTART:20261214T110000"));
        assert_eq!(text.matches("SUMMARY:").count(), 2, "{text}");
        assert!(text.contains("SUMMARY:Moved once"));
        assert!(text.contains("RECURRENCE-ID:20261221T090000"));
        assert!(!text.contains('\u{0}'));
        let back = parse(&text).unwrap();
        assert_eq!(back.item, item);
        assert_eq!(back.uid, "abc@dolisty");
    }

    #[test]
    fn reads_todos_from_other_apps() {
        let text = "BEGIN:VCALENDAR\r\nBEGIN:VTODO\r\nUID:nc-123\r\nSUMMARY:Water plants\r\nDUE;TZID=Europe/Berlin:20261215T180000\r\nPRIORITY:9\r\nCATEGORIES:home,garden\r\nSTATUS:COMPLETED\r\nRELATED-TO:nc-100\r\nLAST-MODIFIED:20261210T080000Z\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
        let r = parse(text).unwrap();
        assert_eq!(r.kind, Kind::Todo);
        assert_eq!(r.item.title, "Water plants");
        assert_eq!(r.item.time, NaiveTime::from_hms_opt(18, 0, 0));
        assert_eq!(r.item.priority, 3);
        assert_eq!(r.item.tags, vec!["home", "garden"]);
        assert!(r.item.done);
        assert_eq!(r.item.parent.as_deref(), Some("nc-100"));
        assert_eq!(task_id_for(&r.uid), "caldav-nc-123");
        assert_eq!(task_id_for("abc@dolisty"), "abc");
    }

    #[test]
    fn applying_changes_only_what_differs() {
        let mut t = task("Call mum");
        t.due_time = Some("10:00".into());
        t.duration = None;
        let mine = Item::of(&t, Kind::Event, None);
        // The same event read back changes nothing, the default length included.
        let mut copy = t.clone();
        assert!(!apply(&mine, &mine, Kind::Event, &mut copy).changed);
        assert_eq!(copy, t);
        let mut theirs = mine.clone();
        theirs.title = "Call mum and dad".into();
        theirs.date = NaiveDate::from_ymd_opt(2026, 12, 15);
        theirs.minutes = Some(60);
        let got = apply(&theirs, &mine, Kind::Event, &mut copy);
        assert!(got.changed);
        assert_eq!(copy.title, "Call mum and dad");
        assert_eq!(copy.due_date, NaiveDate::from_ymd_opt(2026, 12, 15));
        assert_eq!(copy.duration, Some(60));
        assert_eq!(
            fingerprint(&Item::of(&copy, Kind::Event, None)),
            fingerprint(&theirs)
        );
        let todo = Item::of(&t, Kind::Todo, None);
        let mut ticked = todo.clone();
        ticked.done = true;
        assert_eq!(
            apply(&ticked, &todo, Kind::Todo, &mut copy).done,
            Some(true)
        );
    }

    fn snap(locals: Vec<Local>, links: Vec<CalDavLink>) -> Snapshot {
        Snapshot {
            calendar_url: "https://dav.example/cal/".into(),
            kind: Some(Kind::Event),
            locals,
            links,
            buried: HashSet::new(),
            adopt: false,
            window: None,
        }
    }

    fn local(t: &Task) -> Local {
        let item = Item::of(t, Kind::Event, None);
        Local {
            task_id: t.id.clone(),
            wanted: !t.is_checked && t.due_date.is_some(),
            done: t.is_checked,
            fingerprint: fingerprint(&item),
            item,
            updated: t.updated_at,
            reminders: Vec::new(),
            in_window: true,
        }
    }

    fn link(l: &Local, etag: &str) -> CalDavLink {
        CalDavLink {
            task_id: l.task_id.clone(),
            uid: uid_for(&l.task_id),
            href: href_for("https://dav.example/cal", &uid_for(&l.task_id)),
            etag: etag.into(),
            hash: l.fingerprint.clone(),
        }
    }

    fn remote_of(l: &Local, title: &str, modified: DateTime<Utc>) -> Remote {
        let mut item = l.item.clone();
        item.title = title.into();
        let text = render(
            &uid_for(&l.task_id),
            &item,
            Kind::Event,
            &[],
            None,
            modified,
        );
        parse(&text).unwrap()
    }

    #[test]
    fn plans_each_case() {
        let a = local(&task("new here"));
        let b = local(&task("same"));
        let c = local(&task("edited here"));
        let d = local(&task("edited there"));
        let e = local(&task("deleted there"));
        let f_link = link(&local(&task("deleted here")), "f1");
        let mut done = task("done");
        done.is_checked = true;
        let g = local(&done);
        let links = vec![
            link(&b, "b1"),
            CalDavLink {
                hash: "old".into(),
                ..link(&c, "c1")
            },
            link(&d, "d1"),
            link(&e, "e1"),
            f_link.clone(),
            link(&g, "g1"),
        ];
        let s = snap(
            vec![
                a.clone(),
                b.clone(),
                c.clone(),
                d.clone(),
                e.clone(),
                g.clone(),
            ],
            links.clone(),
        );
        let mut listing: HashMap<String, String> = HashMap::new();
        for l in &links {
            if l.task_id != e.task_id {
                listing.insert(
                    l.href.clone(),
                    if l.task_id == d.task_id {
                        "d2".into()
                    } else {
                        l.etag.clone()
                    },
                );
            }
        }
        listing.insert("https://dav.example/cal/meeting.ics".into(), "m1".into());
        let fetch = to_fetch(&links, &listing);
        assert_eq!(fetch.len(), 2);
        let mut fetched = HashMap::new();
        fetched.insert(
            link(&d, "").href,
            ("d2".to_string(), remote_of(&d, "edited there!", now())),
        );
        let meeting = parse("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:m@google\r\nDTSTART:20261214T120000\r\nSUMMARY:Meeting\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").unwrap();
        fetched.insert(
            "https://dav.example/cal/meeting.ics".into(),
            ("m1".to_string(), meeting),
        );
        let steps = plan(&s, &listing, &fetched);
        let find = |id: &str| {
            steps
                .iter()
                .filter(|s| format!("{s:?}").contains(&format!("task_id: \"{id}\"")))
                .cloned()
                .collect::<Vec<_>>()
        };
        assert!(matches!(
            &find(&a.task_id)[..],
            [Step::Push { if_match: None, .. }]
        ));
        assert!(find(&b.task_id).is_empty());
        assert!(
            matches!(&find(&c.task_id)[..], [Step::Push { if_match: Some(e), .. }] if e == "c1")
        );
        assert!(
            matches!(&find(&d.task_id)[..], [Step::Pull { remote, .. }] if remote.item.title == "edited there!")
        );
        assert!(matches!(&find(&e.task_id)[..], [Step::DeleteTask { .. }]));
        assert!(matches!(&find(&f_link.task_id)[..], [Step::Delete { .. }]));
        // A finished event leaves the calendar.
        assert!(matches!(&find(&g.task_id)[..], [Step::Delete { .. }]));
        // Another app's event is not made into a task.
        assert!(!steps.iter().any(|s| matches!(s, Step::Create { .. })));
    }

    #[test]
    fn both_edited_the_newer_wins() {
        let mut t = task("both");
        t.updated_at = now();
        let l = local(&t);
        let mut lk = link(&l, "1");
        lk.hash = "old".into();
        let s = snap(vec![l.clone()], vec![lk.clone()]);
        let listing: HashMap<String, String> = [(lk.href.clone(), "2".to_string())].into();
        let older: HashMap<_, _> = [(
            lk.href.clone(),
            (
                "2".to_string(),
                remote_of(&l, "theirs", now() - Duration::hours(1)),
            ),
        )]
        .into();
        assert!(matches!(
            &plan(&s, &listing, &older)[..],
            [Step::Push { .. }]
        ));
        let newer: HashMap<_, _> = [(
            lk.href.clone(),
            (
                "2".to_string(),
                remote_of(&l, "theirs", now() + Duration::hours(1)),
            ),
        )]
        .into();
        assert!(matches!(
            &plan(&s, &listing, &newer)[..],
            [Step::Pull { .. }]
        ));
    }

    #[test]
    fn items_from_another_device_and_deleted_tasks() {
        let l = local(&task("from elsewhere"));
        let href = href_for("https://dav.example/cal", &uid_for(&l.task_id));
        let remote = remote_of(&l, "from elsewhere", now());
        let listing: HashMap<String, String> = [(href.clone(), "1".to_string())].into();
        let fetched: HashMap<_, _> = [(href.clone(), ("1".to_string(), remote))].into();
        // Not here: it becomes a task.
        let s = snap(vec![], vec![]);
        assert!(matches!(
            &plan(&s, &listing, &fetched)[..],
            [Step::Create { .. }]
        ));
        // Here and the same: linked, nothing sent.
        let s = snap(vec![l.clone()], vec![]);
        assert!(matches!(
            &plan(&s, &listing, &fetched)[..],
            [Step::Relink { .. }]
        ));
        // Deleted here: deleted there.
        let mut s = snap(vec![], vec![]);
        s.buried.insert(l.task_id.clone());
        assert!(matches!(
            &plan(&s, &listing, &fetched)[..],
            [Step::Delete { .. }]
        ));
    }

    #[test]
    fn wanted_follows_the_settings() {
        let mut s = CalDavSettings::default();
        let mut t = task("a");
        assert!(wanted(&t, &s, true, false));
        t.due_date = None;
        assert!(!wanted(&t, &s, true, false));
        s.kind = "todo".into();
        s.only_dated = false;
        assert!(wanted(&t, &s, true, false));
        assert!(!wanted(&t, &s, false, false), "out of the view");
        t.title = "!a note".into();
        assert!(!wanted(&t, &s, true, false));
        // Today and Upcoming keep what is in the calendar as days pass.
        let mut t = task("b");
        s.view = "upcoming".into();
        assert!(!wanted(&t, &s, false, false));
        assert!(wanted(&t, &s, false, true));
        s.view = "project:work".into();
        assert!(
            !wanted(&t, &s, false, true),
            "moved out of the project: it leaves"
        );
        t.is_checked = true;
        assert!(!wanted(&t, &s, true, true));
    }

    #[test]
    fn the_window_scopes_the_tasks() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let w = Window::around(today, 1, 14);
        let day = |d: i64| Some(today + Duration::days(d));
        let item = |date, days, rrule: Option<&str>| Item {
            date,
            days,
            rrule: rrule.map(String::from),
            ..Item::default()
        };
        assert!(w.holds(&item(day(0), None, None)));
        assert!(w.holds(&item(day(-1), None, None)));
        assert!(!w.holds(&item(day(-2), None, None)));
        assert!(w.holds(&item(day(14), None, None)));
        assert!(!w.holds(&item(day(15), None, None)));
        assert!(w.holds(&item(None, None, None)), "undated to-dos");
        assert!(w.holds(&item(day(-5), Some(5), None)), "ends in the window");
        assert!(
            w.holds(&item(day(-60), None, Some("FREQ=WEEKLY"))),
            "repeats"
        );
        assert!(!w.holds(&item(day(20), None, Some("FREQ=WEEKLY"))));
        let mut late = item(day(-2), None, None);
        late.time = NaiveTime::from_hms_opt(23, 30, 0);
        late.minutes = Some(24 * 60);
        assert!(w.holds(&late), "runs into the window");

        // Only tasks in the window are sent; settings move it.
        let mut d = AppData::default();
        let mut near = task("near");
        near.due_date = day(3);
        let mut far = task("far");
        far.due_date = day(40);
        d.tasks = vec![near, far];
        let s = CalDavSettings::default();
        let ids = |d: &AppData| -> Vec<String> {
            let mut v: Vec<String> = snapshot(d, &s, today)
                .locals
                .into_iter()
                .map(|l| l.task_id)
                .collect();
            v.sort();
            v
        };
        assert_eq!(ids(&d), vec!["id-near"]);
        d.settings.calendar_days_ahead = 60;
        assert_eq!(ids(&d), vec!["id-far", "id-near"]);
        // A live file has no window.
        d.settings.calendar_days_ahead = 14;
        let file = CalDavSettings {
            service: "file".into(),
            ..CalDavSettings::default()
        };
        assert_eq!(snapshot(&d, &file, today).locals.len(), 2);
    }

    #[test]
    fn outside_the_window_items_are_left_alone() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let mut t = task("far");
        t.due_date = Some(today + Duration::days(40));
        let mut l = local(&t);
        l.in_window = false;
        let lk = link(&l, "\"1\"");
        let mut sn = snap(vec![l.clone()], vec![lk.clone()]);
        sn.window = Some(Window::around(today, 1, 14));
        // Not in the (time-ranged) listing: neither deleted nor sent.
        assert!(plan(&sn, &HashMap::new(), &HashMap::new()).is_empty());
        // Edited here (moved further out): the edit goes out, read first.
        let mut moved = t.clone();
        moved.due_date = Some(today + Duration::days(41));
        let mut l2 = local(&moved);
        l2.in_window = false;
        sn.locals = vec![l2];
        assert_eq!(
            plan(&sn, &HashMap::new(), &HashMap::new()),
            vec![Step::Push {
                task_id: lk.task_id.clone(),
                uid: lk.uid.clone(),
                href: lk.href.clone(),
                if_match: Some("\"1\"".into()),
                base: None,
            }]
        );
        // Deleted here: deleted there, wherever it is.
        sn.locals = vec![];
        assert_eq!(
            plan(&sn, &HashMap::new(), &HashMap::new()),
            vec![Step::Delete {
                task_id: lk.task_id.clone(),
                href: lk.href.clone(),
            }]
        );
        // Another app's event far away is not taken in.
        let mut far_event = remote_of(&l, "theirs", now());
        far_event.uid = "x@elsewhere".into();
        let mut sn2 = snap(vec![], vec![]);
        sn2.adopt = true;
        sn2.window = Some(Window::around(today, 1, 14));
        let href = "https://dav.example/cal/x.ics".to_string();
        let listing = HashMap::from([(href.clone(), "\"9\"".to_string())]);
        let fetched = HashMap::from([(href, ("\"9\"".to_string(), far_event))]);
        assert!(plan(&sn2, &listing, &fetched).is_empty());
    }

    #[test]
    fn views_choose_the_tasks() {
        let mut d = AppData::default();
        let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let mut work = task("report");
        work.project_id = Some("work".into());
        let mut old = task("old");
        old.due_date = NaiveDate::from_ymd_opt(2026, 12, 1);
        let mut tagged = task("call");
        tagged.tags = vec!["phone".into()];
        d.tasks = vec![work, old, tagged];
        // Wide enough for the old task.
        d.settings.calendar_days_back = 30;
        let ids = |view: &str| {
            let s = CalDavSettings {
                view: view.into(),
                ..CalDavSettings::default()
            };
            let mut v: Vec<String> = snapshot(&d, &s, today)
                .locals
                .into_iter()
                .filter(|l| l.wanted)
                .map(|l| l.task_id)
                .collect();
            v.sort();
            v
        };
        assert_eq!(ids(""), vec!["id-call", "id-old", "id-report"]);
        assert_eq!(ids("upcoming"), vec!["id-call", "id-report"]);
        assert_eq!(ids("today"), vec!["id-old"]);
        assert_eq!(ids("project:work"), vec!["id-report"]);
        assert_eq!(ids("tag:phone"), vec!["id-call"]);
    }

    #[test]
    fn multi_day_events_both_ways() {
        // Three days by duration.
        let mut t = task("Trip");
        t.duration = Some(3 * 1440);
        let item = Item::of(&t, Kind::Event, None);
        assert_eq!(item.days, Some(3));
        let text = render("u", &item, Kind::Event, &[], None, now());
        assert!(text.contains("DTSTART;VALUE=DATE:20261214"));
        assert!(text.contains("DTEND;VALUE=DATE:20261217"));
        assert_eq!(parse(&text).unwrap().item, item);
        // Through a later deadline.
        let mut d = task("Sprint");
        d.deadline = NaiveDate::from_ymd_opt(2026, 12, 18);
        let item = Item::of(&d, Kind::Event, None);
        assert_eq!(item.days, Some(5));
        // Stretched to seven days in the calendar: the deadline moves.
        let mut remote = item.clone();
        remote.days = Some(7);
        let mut copy = d.clone();
        assert!(apply(&remote, &item, Kind::Event, &mut copy).changed);
        assert_eq!(copy.deadline, NaiveDate::from_ymd_opt(2026, 12, 20));
        assert_eq!(Item::of(&copy, Kind::Event, None), remote);
        // Shrunk to one day: the duration goes.
        let mut remote = Item::of(&t, Kind::Event, None);
        remote.days = None;
        let mut copy = t.clone();
        apply(
            &remote,
            &Item::of(&t, Kind::Event, None),
            Kind::Event,
            &mut copy,
        );
        assert_eq!(copy.duration, None);
        // A timed event over two days keeps its length in minutes.
        let mut night = task("Night shift");
        night.due_time = Some("22:00".into());
        night.duration = Some(10 * 60 + 24 * 60);
        let item = Item::of(&night, Kind::Event, None);
        let text = render("u", &item, Kind::Event, &[], None, now());
        assert!(text.contains("DTEND:20261216T080000"), "{text}");
        assert_eq!(parse(&text).unwrap().item, item);
        // A one-day event's fingerprint has no days in it, so items synced
        // before multi-day events are not sent again.
        assert!(
            !serde_json::to_string(&Item::of(&task("x"), Kind::Event, None))
                .unwrap()
                .contains("days")
        );
    }

    #[test]
    fn items_the_server_renamed_are_followed() {
        let t = task("Dentist");
        let item = Item::of(&t, Kind::Event, None);
        let fp = fingerprint(&item);
        let uid = uid_for(&t.id);
        let link = CalDavLink {
            task_id: t.id.clone(),
            uid: uid.clone(),
            href: "https://dav.example/cal/sent-name.ics".into(),
            etag: "\"1\"".into(),
            hash: fp.clone(),
        };
        let snap = Snapshot {
            calendar_url: "https://dav.example/cal".into(),
            kind: Some(Kind::Event),
            locals: vec![Local {
                task_id: t.id.clone(),
                wanted: true,
                done: false,
                item: item.clone(),
                fingerprint: fp,
                updated: now(),
                reminders: vec![],
                in_window: true,
            }],
            links: vec![link],
            buried: Default::default(),
            adopt: false,
            window: None,
        };
        let moved = "https://dav.example/cal/stored-name.ics".to_string();
        let text = render(&uid, &item, Kind::Event, &[], None, now());
        let listing: HashMap<String, String> = [(moved.clone(), "\"2\"".to_string())].into();
        let fetched: HashMap<String, (String, Remote)> =
            [(moved.clone(), ("\"2\"".to_string(), parse(&text).unwrap()))].into();
        let steps = plan(&snap, &listing, &fetched);
        assert!(
            matches!(&steps[..], [Step::Relink { href, .. }] if *href == moved),
            "{steps:?}"
        );
    }

    #[test]
    fn new_items_are_named_after_their_uid() {
        assert_eq!(
            href_for(
                "https://www.google.com/calendar/dav/me@gmail.com/events/",
                "a1 b@dolisty"
            ),
            "https://www.google.com/calendar/dav/me@gmail.com/events/a1%20b@dolisty.ics"
        );
    }

    /// A linked task and the item Google Calendar hands back for it after
    /// someone moved it there: Google keeps no PRIORITY or CATEGORIES.
    fn google_round(carries: &[&str]) -> (AppData, Vec<Step>, Vec<CalDavLink>, Snapshot) {
        let mut d = AppData::default();
        d.settings.calendar_syncs.push(CalDavSettings {
            id: "g".into(),
            enabled: true,
            service: "google".into(),
            calendar_url: "https://dav.example/cal/".into(),
            carries: carries.iter().map(|c| c.to_string()).collect(),
            ..CalDavSettings::default()
        });
        let mut t = task("Plan trip");
        t.due_time = Some("10:00".into());
        t.priority = 1;
        t.tags = vec!["travel".into()];
        t.notes = "Book the train".into();
        t.project_id = Some("p1".into());
        t.updated_at = now() - Duration::days(1);
        d.tasks.push(t.clone());
        let l = local(&t);
        d.settings.calendar_syncs[0].links = vec![link(&l, "\"1\"")];
        let s = d.settings.calendar_syncs[0].clone();
        let sn = snapshot(&d, &s, NaiveDate::from_ymd_opt(2026, 12, 11).unwrap());
        // Moved to 11:00 in Google; what comes back has lost the rest.
        let mut moved = l.item.clone();
        moved.time = NaiveTime::from_hms_opt(11, 0, 0);
        let text: String = render(&uid_for(&t.id), &moved, Kind::Event, &[], None, now())
            .split_inclusive("\r\n")
            .filter(|line| !line.starts_with("PRIORITY") && !line.starts_with("CATEGORIES"))
            .collect();
        let remote = parse(&text).unwrap();
        assert_eq!(remote.item.priority, 4);
        assert!(remote.item.tags.is_empty());
        assert!(remote.has.is_empty());
        let href = d.settings.calendar_syncs[0].links[0].href.clone();
        let listing = HashMap::from([(href.clone(), "\"2\"".to_string())]);
        let fetched = HashMap::from([(href, ("\"2\"".to_string(), remote))]);
        let steps = plan(&sn, &listing, &fetched);
        assert!(matches!(steps.as_slice(), [Step::Pull { .. }]), "{steps:?}");
        let links = d.settings.calendar_syncs[0].links.clone();
        (d, steps, links, sn)
    }

    #[test]
    fn what_the_calendar_drops_is_kept() {
        let (mut d, steps, links, sn) = google_round(&[]);
        let at = NaiveDate::from_ymd_opt(2026, 12, 11)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        assert_eq!(take_in(&mut d, "g", steps, links, &sn, at), 1);
        let t = &d.tasks[0];
        // The move came in…
        assert_eq!(t.due_time.as_deref(), Some("11:00"));
        // …and nothing Google can't hold was wiped.
        assert_eq!(t.priority, 1);
        assert_eq!(t.tags, vec!["travel"]);
        assert_eq!(t.notes, "Book the train");
        assert_eq!(t.project_id.as_deref(), Some("p1"));
        assert!(d.settings.calendar_syncs[0].carries.is_empty());
    }

    #[test]
    fn what_the_calendar_keeps_can_be_cleared_there() {
        // A server seen to keep priorities and tags: an item without them
        // was cleared in another app.
        let (mut d, steps, links, sn) = google_round(&["CATEGORIES", "PRIORITY"]);
        let at = NaiveDate::from_ymd_opt(2026, 12, 11)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        take_in(&mut d, "g", steps, links, &sn, at);
        assert_eq!(d.tasks[0].priority, 4);
        assert!(d.tasks[0].tags.is_empty());
    }

    #[test]
    fn the_calendar_is_learned_from_what_it_keeps() {
        let mut t = task("Water plants");
        t.priority = 2;
        t.tags = vec!["home".into()];
        let mine = Item::of(&t, Kind::Todo, Some("p@x".into()));
        let text = render("w@dolisty", &mine, Kind::Todo, &[], None, now());
        let r = parse(&text).unwrap();
        assert_eq!(r.has, vec!["PRIORITY", "CATEGORIES", "RELATED-TO"]);
        // Everything there: taken as it is.
        let mut other = mine.clone();
        other.priority = 4;
        other.tags.clear();
        other.parent = None;
        assert_eq!(keeping(&r, &other, &[]), mine);
        // Nothing optional there, nothing known: the task's own stay.
        let bare = Remote {
            has: Vec::new(),
            item: Item {
                priority: 4,
                tags: Vec::new(),
                parent: None,
                ..mine.clone()
            },
            ..r.clone()
        };
        assert_eq!(keeping(&bare, &mine, &[]), mine);
        // Known to be kept: an item without them cleared them.
        let all: Vec<String> = OPTIONAL.iter().map(|s| s.to_string()).collect();
        assert_eq!(keeping(&bare, &mine, &all), bare.item);
        // Learned in a round from the items read.
        let mut d = AppData::default();
        d.settings.calendar_syncs.push(CalDavSettings {
            id: "n".into(),
            kind: "todo".into(),
            only_dated: false,
            ..CalDavSettings::default()
        });
        let s = d.settings.calendar_syncs[0].clone();
        let sn = snapshot(&d, &s, NaiveDate::from_ymd_opt(2026, 12, 11).unwrap());
        let steps = vec![Step::Create {
            task_id: "w".into(),
            href: "https://dav.example/cal/w.ics".into(),
            etag: "\"1\"".into(),
            remote: r,
        }];
        let at = NaiveDate::from_ymd_opt(2026, 12, 11)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        take_in(&mut d, "n", steps, Vec::new(), &sn, at);
        assert_eq!(
            d.settings.calendar_syncs[0].carries,
            vec!["CATEGORIES", "PRIORITY", "RELATED-TO"]
        );
        assert_eq!(d.tasks[0].priority, 2);
    }
}
