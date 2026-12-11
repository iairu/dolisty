//! A live .ics file: a calendar view written to an .ics file and kept up
//! to date, with changes made to the file by other apps taken back in.
//!
//! The file is treated like a CalDAV calendar with one item per UID, so a
//! round is planned by `core::caldav::plan` exactly as for a server: the
//! same links, fingerprints, newer-edit-wins and keeping of what other
//! apps put in an item. Thunderbird, Evolution and other calendar apps can
//! open such a file as a read-write calendar; in a Dropbox, OneDrive or
//! iCloud Drive folder it is also a calendar other devices can read.
//!
//! No file access here: the app reads and writes the file (see
//! `ui::caldav`), so this part can be tested on its own.

use super::caldav::{self as plan, href_for, Kind, Remote, Snapshot, Step};
use super::ics;
use super::model::{CalDavLink, CalendarEvent};
use chrono::{DateTime, Utc};
use std::collections::{BTreeMap, HashMap};

/// The file's items, by their address (`href_for(path, uid)`): the item
/// as a calendar of its own, the way a server would hand it out.
#[derive(Debug, Default, Clone)]
pub struct Items {
    pub items: BTreeMap<String, String>,
    /// Time zones and the like, kept as they are.
    pub timezones: Vec<String>,
}

/// A stable tag of an item's text, standing in for a server's ETag.
pub fn etag_of(text: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes().filter(|b| !b.is_ascii_whitespace()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("\"{h:016x}\"")
}

fn wrap(components: &[String]) -> String {
    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Dolisty//Dolisty//EN",
    ] {
        ics::fold(l, &mut out);
    }
    for c in components {
        out.push_str(c);
    }
    ics::fold("END:VCALENDAR", &mut out);
    out
}

/// Split a file into its items: every event or to-do with the same UID
/// (a repeating item and its exceptions) is one item.
pub fn read(path: &str, text: &str) -> Items {
    let mut by_uid: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut timezones = Vec::new();
    let mut current: Option<(String, String, Option<String>)> = None; // kind, text, uid
    let mut depth = 0usize;
    let mut unnamed = 0usize;
    for line in ics::unfold(text) {
        if line.trim().is_empty() {
            continue;
        }
        let p = ics::prop(&line);
        let name = p.as_ref().map(|p| p.name.clone()).unwrap_or_default();
        let value = p
            .as_ref()
            .map(|p| p.value.trim().to_ascii_uppercase())
            .unwrap_or_default();
        match current.as_mut() {
            None => {
                if name == "BEGIN" && value != "VCALENDAR" {
                    let mut t = String::new();
                    ics::fold(&line, &mut t);
                    current = Some((value, t, None));
                    depth = 0;
                }
            }
            Some((kind, t, uid)) => {
                ics::fold(&line, t);
                match name.as_str() {
                    "BEGIN" => depth += 1,
                    "END" if depth > 0 => depth -= 1,
                    "END" => {
                        let (kind, t, uid) = current.take().unwrap();
                        if kind == "VEVENT" || kind == "VTODO" {
                            let uid = uid.unwrap_or_else(|| {
                                unnamed += 1;
                                format!("no-uid-{unnamed}")
                            });
                            by_uid.entry(uid).or_default().push(t);
                        } else {
                            timezones.push(t);
                        }
                    }
                    "UID" if depth == 0 && (kind == "VEVENT" || kind == "VTODO") => {
                        *uid = p.map(|p| p.value.trim().to_string());
                    }
                    _ => {}
                }
            }
        }
    }
    let items = by_uid
        .into_iter()
        .map(|(uid, comps)| (href_for(path, &uid), wrap(&comps)))
        .collect();
    Items { items, timezones }
}

/// The components of an item's calendar, without the calendar around them
/// and without time zones (the file keeps one copy of those).
fn inner(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    let mut skip = false;
    for line in ics::unfold(text) {
        let Some(p) = ics::prop(&line) else { continue };
        let value = p.value.trim().to_ascii_uppercase();
        match p.name.as_str() {
            "BEGIN" if value == "VCALENDAR" => continue,
            "END" if value == "VCALENDAR" => continue,
            "BEGIN" => {
                if depth == 0 {
                    skip = value == "VTIMEZONE";
                }
                depth += 1;
            }
            "END" => {
                depth = depth.saturating_sub(1);
                if skip {
                    if depth == 0 {
                        skip = false;
                    }
                    continue;
                }
            }
            _ if depth == 0 => continue,
            _ => {}
        }
        if !skip {
            ics::fold(&line, &mut out);
        }
    }
    out
}

/// The whole file for these items.
pub fn write(items: &Items, name: &str) -> String {
    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//Dolisty//Dolisty//EN",
        "CALSCALE:GREGORIAN",
        "METHOD:PUBLISH",
    ] {
        ics::fold(l, &mut out);
    }
    ics::fold(&format!("X-WR-CALNAME:{}", ics::escape(name)), &mut out);
    // Apps that subscribe to the file look again this often.
    ics::fold("REFRESH-INTERVAL;VALUE=DURATION:PT15M", &mut out);
    ics::fold("X-PUBLISHED-TTL:PT15M", &mut out);
    for tz in &items.timezones {
        out.push_str(tz);
    }
    for text in items.items.values() {
        out.push_str(&inner(text));
    }
    ics::fold("END:VCALENDAR", &mut out);
    out
}

/// What a round on a live file brings back.
#[derive(Debug, Clone)]
pub struct FileRound {
    /// The file as it should be now; `None` when it needs no writing.
    pub text: Option<String>,
    /// Pull, Create and DeleteTask steps, for `caldav::take_in`.
    pub steps: Vec<Step>,
    /// The links after the round.
    pub links: Vec<CalDavLink>,
    /// Other apps' events in the file.
    pub events: Vec<CalendarEvent>,
    /// Changes written to the file.
    pub sent: usize,
}

/// One round: what changed in the file comes back, what changed in the
/// tasks goes to the file. `file`: the file as read, `None` when it is not
/// there yet.
pub fn round(snap: &Snapshot, file: Option<&str>, name: &str, now: DateTime<Utc>) -> FileRound {
    let path = snap.calendar_url.as_str();
    let kind = snap.kind.unwrap_or(Kind::Event);
    let mut items = file.map(|f| read(path, f)).unwrap_or_default();
    let listing: HashMap<String, String> = items
        .items
        .iter()
        .map(|(h, t)| (h.clone(), etag_of(t)))
        .collect();
    let known: HashMap<&str, &str> = snap
        .links
        .iter()
        .map(|l| (l.href.as_str(), l.etag.as_str()))
        .collect();
    let mut fetched: HashMap<String, (String, Remote)> = HashMap::new();
    let mut events = Vec::new();
    for (href, text) in &items.items {
        let etag = &listing[href];
        let Some(remote) = plan::parse(text) else {
            continue;
        };
        if remote.kind == Kind::Event
            && !snap.adopt
            && !(remote.uid.ends_with("@dolisty") && remote.kind == kind)
        {
            events.extend(ics::parse(text, name).events);
        }
        if known.get(href.as_str()) != Some(&etag.as_str()) {
            fetched.insert(href.clone(), (etag.clone(), remote));
        }
    }
    let steps = plan::plan(snap, &listing, &fetched);
    let locals: HashMap<&str, &plan::Local> = snap
        .locals
        .iter()
        .map(|l| (l.task_id.as_str(), l))
        .collect();
    let mut links = snap.links.clone();
    let mut for_app = Vec::new();
    let mut written: Vec<String> = Vec::new();
    let mut sent = 0;
    let set_link = |links: &mut Vec<CalDavLink>, link: CalDavLink| {
        links.retain(|l| l.task_id != link.task_id && l.href != link.href);
        links.push(link);
    };
    for step in steps {
        match step {
            Step::Push {
                task_id,
                uid,
                href,
                base,
                ..
            } => {
                let Some(local) = locals.get(task_id.as_str()) else {
                    continue;
                };
                let base = base.or_else(|| items.items.get(&href).cloned());
                let text = plan::render(
                    &uid,
                    &local.item,
                    kind,
                    &local.reminders,
                    base.as_deref(),
                    now,
                );
                items.items.insert(href.clone(), text);
                written.push(href.clone());
                sent += 1;
                set_link(
                    &mut links,
                    CalDavLink {
                        task_id,
                        uid,
                        href,
                        etag: String::new(),
                        hash: local.fingerprint.clone(),
                    },
                );
            }
            Step::Delete { task_id, href } => {
                items.items.remove(&href);
                links.retain(|l| l.task_id != task_id);
                sent += 1;
            }
            Step::Unlink { task_id } => links.retain(|l| l.task_id != task_id),
            Step::Relink {
                task_id,
                uid,
                href,
                etag,
                hash,
            } => set_link(
                &mut links,
                CalDavLink {
                    task_id,
                    uid,
                    href,
                    etag,
                    hash,
                },
            ),
            Step::Pull {
                ref task_id,
                ref href,
                ref etag,
                ref remote,
            }
            | Step::Create {
                ref task_id,
                ref href,
                ref etag,
                ref remote,
            } => {
                let uid = links
                    .iter()
                    .find(|l| l.task_id == *task_id)
                    .map(|l| l.uid.clone())
                    .unwrap_or_else(|| remote.uid.clone());
                set_link(
                    &mut links,
                    CalDavLink {
                        task_id: task_id.clone(),
                        uid,
                        href: href.clone(),
                        etag: etag.clone(),
                        hash: String::new(),
                    },
                );
                for_app.push(step);
            }
            Step::DeleteTask { ref task_id } => {
                links.retain(|l| l.task_id != *task_id);
                for_app.push(step);
            }
        }
    }
    let text = write(&items, name);
    // The tags of what was written, as the next read will see them.
    let again = read(path, &text);
    for l in links.iter_mut().filter(|l| written.contains(&l.href)) {
        if let Some(t) = again.items.get(&l.href) {
            l.etag = etag_of(t);
        }
    }
    let changed = file.is_none_or(|f| f != text) && (sent > 0 || file.is_none());
    events.sort_by_key(|e| e.start);
    FileRound {
        text: changed.then_some(text),
        steps: for_app,
        links,
        events,
        sent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::caldav::{snapshot, take_in};
    use crate::core::model::{AppData, CalDavSettings, Task};
    use chrono::{NaiveDate, TimeZone};

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 11, 9, 0, 0).unwrap()
    }
    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 11).unwrap()
    }

    fn data_with(view: &str) -> AppData {
        let mut d = AppData::default();
        d.settings.calendar_syncs.push(CalDavSettings {
            id: "live".into(),
            enabled: true,
            service: "file".into(),
            calendar_url: "/tmp/upcoming.ics".into(),
            calendar_name: "Upcoming".into(),
            view: view.into(),
            ..CalDavSettings::default()
        });
        d
    }

    fn task(id: &str, title: &str, day: u32) -> Task {
        let mut t = Task::new(title);
        t.id = id.into();
        t.due_date = NaiveDate::from_ymd_opt(2026, 12, day);
        t
    }

    /// One round: the file after it, with the changes taken in.
    fn sync(d: &mut AppData, file: Option<&str>) -> Option<String> {
        let s = d.settings.calendar_syncs[0].clone();
        let snap = snapshot(d, &s, today());
        let r = round(&snap, file, "Upcoming", now());
        take_in(
            d,
            "live",
            r.steps,
            r.links,
            &snap,
            today().and_hms_opt(9, 0, 0).unwrap(),
        );
        r.text
    }

    #[test]
    fn the_view_goes_to_the_file_and_edits_come_back() {
        let mut d = data_with("upcoming");
        let mut meeting = task("m1", "Planning", 14);
        meeting.due_time = Some("10:00".into());
        meeting.duration = Some(90);
        let mut trip = task("t1", "Conference", 15);
        trip.duration = Some(3 * 1440);
        let past = task("p1", "Last week", 2);
        d.tasks = vec![meeting, trip, past];

        let text = sync(&mut d, None).expect("the file is written");
        assert!(text.contains("X-WR-CALNAME:Upcoming"));
        assert!(text.contains("DTSTART:20261214T100000") && text.contains("DTEND:20261214T113000"));
        assert!(
            text.contains("DTSTART;VALUE=DATE:20261215")
                && text.contains("DTEND;VALUE=DATE:20261218")
        );
        assert!(!text.contains("Last week"), "only the view's tasks");
        assert_eq!(d.settings.calendar_syncs[0].links.len(), 2);

        // Nothing changed: nothing to write.
        assert_eq!(sync(&mut d, Some(&text)), None);

        // Another app moves the meeting to 14:00 for two hours, stretches the
        // trip to five days and adds an event of its own.
        let edited = text
            .replace("DTSTART:20261214T100000", "DTSTART:20261214T140000")
            .replace("DTEND:20261214T113000", "DTEND:20261214T160000")
            .replace("DTEND;VALUE=DATE:20261218", "DTEND;VALUE=DATE:20261220")
            .replace("LAST-MODIFIED:20261211T090000Z", "LAST-MODIFIED:20261211T100000Z")
            .replace(
                "END:VCALENDAR",
                "BEGIN:VEVENT\r\nUID:lunch-1\r\nDTSTART:20261216T120000\r\nDTEND:20261216T130000\r\nSUMMARY:Lunch\r\nEND:VEVENT\r\nEND:VCALENDAR",
            );
        let after = sync(&mut d, Some(&edited));
        let m = d.task("m1").unwrap();
        assert_eq!(m.due_time.as_deref(), Some("14:00"));
        assert_eq!(m.duration, Some(120));
        let t = d.task("t1").unwrap();
        assert_eq!(t.duration, Some(5 * 1440));
        assert!(
            d.task("caldav-lunch-1").is_none(),
            "other apps' events only show"
        );
        // Taking the changes in leaves nothing to send back.
        let file = after.unwrap_or(edited.clone());
        assert_eq!(sync(&mut d, Some(&file)), None);

        // Deleted in the file: deleted here.
        let without: String = {
            let items = read("/tmp/upcoming.ics", &file);
            let mut kept = items.clone();
            kept.items.retain(|_, t| !t.contains("Planning"));
            write(&kept, "Upcoming")
        };
        sync(&mut d, Some(&without));
        assert!(d.task("m1").is_none());

        // Ticked off here: it leaves the file, the other app's event stays.
        let id = "t1".to_string();
        d.toggle(&id, today().and_hms_opt(9, 0, 0).unwrap());
        let last = sync(&mut d, Some(&without)).expect("rewritten");
        assert!(!last.contains("Conference"));
        assert!(last.contains("Lunch"));
    }

    #[test]
    fn upcoming_keeps_events_as_the_days_pass() {
        let mut d = data_with("upcoming");
        d.tasks = vec![task("a", "Tomorrow", 12)];
        let text = sync(&mut d, None).unwrap();
        // A week later the task is in the past, out of Upcoming, but stays.
        let s = d.settings.calendar_syncs[0].clone();
        let later = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let snap = snapshot(&d, &s, later);
        let r = round(&snap, Some(&text), "Upcoming", now());
        assert_eq!(r.text, None);
        assert_eq!(r.links.len(), 1);
    }

    #[test]
    fn projects_and_tags_scope_the_file() {
        let mut d = data_with("tag:work");
        let mut a = task("a", "Report", 14);
        a.tags = vec!["work".into()];
        d.tasks = vec![a, task("b", "Groceries", 14)];
        let text = sync(&mut d, None).unwrap();
        assert!(text.contains("Report") && !text.contains("Groceries"));
        // An item made by Dolisty on another computer becomes a task here,
        // in the view.
        let more = text.replace(
            "END:VCALENDAR",
            "BEGIN:VEVENT\r\nUID:x9@dolisty\r\nDTSTART;VALUE=DATE:20261220\r\nDTEND;VALUE=DATE:20261221\r\nSUMMARY:Review\r\nEND:VEVENT\r\nEND:VCALENDAR",
        );
        sync(&mut d, Some(&more));
        assert_eq!(d.task("x9").unwrap().tags, vec!["work".to_string()]);
    }

    #[test]
    fn every_event_is_a_task_when_asked() {
        let mut d = data_with("");
        d.settings.calendar_events_as_tasks = true;
        d.tasks = vec![task("a", "Undated time: all day", 14)];
        let text = sync(&mut d, None).unwrap();
        assert!(text.contains("DTSTART;VALUE=DATE:20261214"));
        // Another app's events, timed and over three days, become tasks.
        let more = text.replace(
            "END:VCALENDAR",
            "BEGIN:VEVENT\r\nUID:meet-1\r\nDTSTART:20261216T120000\r\nDTEND:20261216T133000\r\nSUMMARY:Lunch with Eva\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:trip-1\r\nDTSTART;VALUE=DATE:20261220\r\nDTEND;VALUE=DATE:20261223\r\nSUMMARY:Ski trip\r\nEND:VEVENT\r\nEND:VCALENDAR",
        );
        assert_eq!(
            sync(&mut d, Some(&more)),
            None,
            "taking in changes nothing there"
        );
        let lunch = d.task("caldav-meet-1").expect("an event became a task");
        assert_eq!(lunch.due_time.as_deref(), Some("12:00"));
        assert_eq!(lunch.duration, Some(90));
        let trip = d.task("caldav-trip-1").unwrap();
        assert_eq!(trip.duration, Some(3 * 1440));
        // Renamed here: renamed there, the other app's UID kept.
        d.edit("caldav-meet-1", "test", |t| {
            t.title = "Lunch with Eva and Jan".into();
            t.updated_at = now() + chrono::Duration::minutes(5);
        });
        let after = sync(&mut d, Some(&more)).expect("sent");
        assert!(after.contains("UID:meet-1") && after.contains("SUMMARY:Lunch with Eva and Jan"));
        // Ticked off: it stays in the calendar.
        d.toggle("caldav-meet-1", today().and_hms_opt(9, 0, 0).unwrap());
        let ticked = sync(&mut d, Some(&after));
        assert!(ticked
            .as_deref()
            .unwrap_or(&after)
            .contains("Lunch with Eva and Jan"));
    }
}
