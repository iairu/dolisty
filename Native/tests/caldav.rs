//! Two-way calendar sync against a real CalDAV server. Needs one, so it runs
//! only when `DOLISTY_CALDAV_TEST` names the server, for example with
//! Radicale:
//!
//! ```sh
//! pip install radicale
//! printf 'tester:secret\n' > /tmp/users
//! python3 -m radicale --server-hosts 127.0.0.1:5232 --auth-type htpasswd \
//!   --auth-htpasswd-filename /tmp/users --auth-htpasswd-encryption plain \
//!   --storage-filesystem-folder /tmp/collections &
//! DOLISTY_CALDAV_TEST=http://tester:secret@127.0.0.1:5232/ cargo test --test caldav
//! ```

use chrono::{NaiveDate, Utc};
use dolisty::cloud::caldav::{self, Account, Config, Sync};
use dolisty::core::caldav::{self as plan, Kind};
use dolisty::core::model::{AppData, CalDavSettings, Task};
use std::process::Command;
use std::time::{Duration, Instant};

/// The server, and the account in its address.
fn server() -> Option<(String, Account)> {
    let url = std::env::var("DOLISTY_CALDAV_TEST").ok()?;
    let (scheme, rest) = url.split_once("://")?;
    let (auth, host) = rest.rsplit_once('@').unwrap_or(("", rest));
    let (user, password) = auth.split_once(':').unwrap_or((auth, ""));
    let base = format!("{scheme}://{host}");
    Some((
        base.clone(),
        Account {
            server: base,
            user: user.into(),
            password: password.into(),
        },
    ))
}

fn curl(acc: &Account, args: &[&str]) -> String {
    let out = Command::new("curl")
        .args(["-s", "-u", &format!("{}:{}", acc.user, acc.password)])
        .args(args)
        .output()
        .expect("curl");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    pollster::block_on(f)
}

fn snap(data: &AppData) -> plan::Snapshot {
    plan::snapshot(
        data,
        &data.settings.calendar_syncs[0],
        chrono::Local::now().date_naive(),
    )
}

/// A device: its data, and its sync.
struct Device {
    data: AppData,
    sync: Sync,
}

impl Device {
    fn new(mut data: AppData, acc: &Account, cal: &caldav::Calendar, kind: Kind) -> Device {
        data.settings.calendar_syncs = vec![CalDavSettings {
            id: "cal".into(),
            enabled: true,
            server: acc.server.clone(),
            user: acc.user.clone(),
            password: acc.password.clone(),
            calendar_url: cal.url.clone(),
            calendar_name: cal.name.clone(),
            kind: if kind == Kind::Todo { "todo" } else { "event" }.into(),
            only_dated: kind == Kind::Event,
            ..CalDavSettings::default()
        }];
        let config = Config {
            account: acc.clone(),
            calendar_url: cal.url.clone(),
            calendar_name: cal.name.clone(),
            kind,
        };
        let sync = Sync::start(config, snap(&data), || {});
        let mut d = Device { data, sync };
        d.take();
        d
    }

    /// Wait for a round, take it in. Returns other apps' events, if sent.
    fn take(&mut self) -> Option<Vec<dolisty::core::model::CalendarEvent>> {
        let start = Instant::now();
        loop {
            if let Some(out) = self.sync.take() {
                let now = chrono::Local::now().naive_local();
                plan::take_in(
                    &mut self.data,
                    "cal",
                    out.steps,
                    out.links,
                    &out.based_on,
                    now,
                );
                self.sync.taken_in(snap(&self.data));
                assert_eq!(self.sync.status().error, None);
                return out.events;
            }
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "sync took too long: {:?}",
                self.sync.status()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Hand over the data and run a round now.
    fn round(&mut self) -> Option<Vec<dolisty::core::model::CalendarEvent>> {
        self.sync.publish(snap(&self.data));
        self.sync.poke();
        self.take()
    }

    fn task(&self, title: &str) -> Option<&Task> {
        self.data.tasks.iter().find(|t| t.title == title)
    }

    fn href(&self, id: &str) -> String {
        self.data.settings.calendar_syncs[0]
            .links
            .iter()
            .find(|l| l.task_id == id)
            .map(|l| l.href.clone())
            .expect("linked")
    }
}

fn dated(title: &str, day: u32, time: Option<&str>) -> Task {
    let mut t = Task::new(title);
    t.id = dolisty::core::model::new_id();
    t.due_date = NaiveDate::from_ymd_opt(2026, 12, day);
    t.due_time = time.map(str::to_string);
    t.updated_at = Utc::now() - chrono::Duration::minutes(5);
    t
}

#[test]
fn events_both_ways_between_two_devices() {
    let Some((_, acc)) = server() else { return };
    let found = block(caldav::discover(acc.clone())).expect("discover");
    let home = found.home.clone().expect("a calendar home");
    let cal = block(caldav::make_calendar(
        acc.clone(),
        home,
        "Dolisty events".into(),
        Kind::Event,
    ))
    .expect("make a calendar");
    let found = block(caldav::discover(acc.clone())).unwrap();
    assert!(found.calendars.iter().any(|c| c.url == cal.url && c.events));
    // A calendar's own address works too.
    let own = block(caldav::discover(Account {
        server: cal.url.clone(),
        ..acc.clone()
    }))
    .unwrap();
    assert_eq!(own.calendars.len(), 1);
    assert_eq!(own.calendars[0].name, "Dolisty events");

    // A has two dated tasks and one without a date.
    let mut a = AppData::default();
    a.tasks.push(dated("Dentist", 14, Some("09:30")));
    a.tasks.push(dated("Pay rent", 15, None));
    a.tasks.push(Task {
        id: "undated".into(),
        ..Task::new("Buy milk")
    });
    let mut a = Device::new(a, &acc, &cal, Kind::Event);
    a.round();
    assert_eq!(a.data.settings.calendar_syncs[0].links.len(), 2);
    let dentist = a.task("Dentist").unwrap().id.clone();
    let href = a.href(&dentist);
    let text = curl(&acc, &[&href]);
    assert!(text.contains("SUMMARY:Dentist"), "{text}");
    assert!(text.contains("DTSTART:20261214T093000"));

    // Moved and renamed in the calendar app, with a place added there.
    let moved = text
        .replace("SUMMARY:Dentist", "SUMMARY:Dentist (Dr. Novak)")
        .replace("DTSTART:20261214T093000", "DTSTART:20261216T110000")
        .replace("DTEND:20261214T100000", "DTEND:20261216T120000")
        .replace("END:VEVENT", "LOCATION:Main street 1\r\nEND:VEVENT");
    let moved = moved.replace(
        &text
            .lines()
            .find(|l| l.starts_with("LAST-MODIFIED"))
            .unwrap()
            .to_string(),
        &format!("LAST-MODIFIED:{}", Utc::now().format("%Y%m%dT%H%M%SZ")),
    );
    curl(
        &acc,
        &[
            "-X",
            "PUT",
            "-H",
            "Content-Type: text/calendar",
            "--data-binary",
            &moved,
            &href,
        ],
    );
    a.round();
    let t = a.data.task(&dentist).unwrap();
    assert_eq!(t.title, "Dentist (Dr. Novak)");
    assert_eq!(t.due_date, NaiveDate::from_ymd_opt(2026, 12, 16));
    assert_eq!(t.due_time.as_deref(), Some("11:00"));
    assert_eq!(t.duration, Some(60));

    // Edited here: sent back, keeping the place.
    a.data.edit(&dentist, "title", |t| {
        t.title = "Dentist, bring card".into()
    });
    a.round();
    let text = curl(&acc, &[&href]);
    assert!(text.contains("SUMMARY:Dentist\\, bring card"), "{text}");
    assert!(text.contains("LOCATION:Main street 1"));

    // B starts empty and gets A's tasks from the calendar.
    let mut b = Device::new(AppData::default(), &acc, &cal, Kind::Event);
    let mut titles: Vec<_> = b.data.tasks.iter().map(|t| t.title.clone()).collect();
    titles.sort();
    assert_eq!(titles, vec!["Dentist, bring card", "Pay rent"]);
    assert!(b.data.task(&dentist).is_some(), "the same task, by id");

    // Another app's event shows as an event, not as a task.
    let meeting = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:test\r\nBEGIN:VEVENT\r\nUID:meeting-1@example\r\nDTSTAMP:20261201T000000Z\r\nDTSTART:20261217T130000\r\nDTEND:20261217T140000\r\nSUMMARY:Team meeting\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    curl(
        &acc,
        &[
            "-X",
            "PUT",
            "-H",
            "Content-Type: text/calendar",
            "--data-binary",
            meeting,
            &format!("{}meeting.ics", cal.url),
        ],
    );
    let events = a.round().expect("events");
    assert!(events.iter().any(|e| e.title == "Team meeting"));
    assert!(a.task("Team meeting").is_none());

    // Ticked off here: the event goes. Deleted in the calendar: the task goes.
    let now = chrono::Local::now().naive_local();
    a.data.toggle(&dentist, now);
    a.round();
    assert!(curl(&acc, &["-o", "/dev/null", "-w", "%{http_code}", &href]).starts_with("404"));
    let rent = a.task("Pay rent").unwrap().id.clone();
    let rent_href = a.href(&rent);
    curl(&acc, &["-X", "DELETE", &rent_href]);
    a.round();
    assert!(a.data.task(&rent).is_none());
    assert!(a.data.settings.calendar_syncs[0].links.is_empty());

    // B follows: its copies go too.
    b.round();
    assert!(b.data.task(&rent).is_none());
    assert!(b.data.task(&dentist).is_none());

    curl(&acc, &["-X", "DELETE", &cal.url]);
}

#[test]
fn todos_with_their_tick_and_subtasks() {
    let Some((_, acc)) = server() else { return };
    let home = block(caldav::discover(acc.clone())).unwrap().home.unwrap();
    let cal = block(caldav::make_calendar(
        acc.clone(),
        home,
        "Dolisty to-dos".into(),
        Kind::Todo,
    ))
    .unwrap();
    let mut a = AppData::default();
    let parent = dated("Plan trip", 20, None);
    let mut child = Task::new("Book hotel");
    child.id = "hotel".into();
    child.parent_id = Some(parent.id.clone());
    child.priority = 1;
    child.tags = vec!["travel".into()];
    a.tasks.push(parent.clone());
    a.tasks.push(child);
    let mut a = Device::new(a, &acc, &cal, Kind::Todo);
    a.round();
    assert_eq!(
        a.data.settings.calendar_syncs[0].links.len(),
        2,
        "undated tasks too"
    );
    let text = curl(&acc, &[&a.href("hotel")]);
    assert!(
        text.contains("BEGIN:VTODO") && text.contains("STATUS:NEEDS-ACTION"),
        "{text}"
    );
    assert!(text.contains(&format!("RELATED-TO;RELTYPE=PARENT:{}@dolisty", parent.id)));
    assert!(text.contains("PRIORITY:1") && text.contains("CATEGORIES:travel"));

    // A to-do made in another app becomes a task; ticked there, ticked here.
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:test\r\nBEGIN:VTODO\r\nUID:nc-42\r\nDTSTAMP:20261201T000000Z\r\nSUMMARY:Water plants\r\nDUE;VALUE=DATE:20261218\r\nSTATUS:NEEDS-ACTION\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let todo_href = format!("{}nc-42.ics", cal.url);
    curl(
        &acc,
        &[
            "-X",
            "PUT",
            "-H",
            "Content-Type: text/calendar",
            "--data-binary",
            todo,
            &todo_href,
        ],
    );
    a.round();
    let plants = a.data.task("caldav-nc-42").expect("imported").clone();
    assert_eq!(plants.title, "Water plants");
    assert_eq!(plants.due_date, NaiveDate::from_ymd_opt(2026, 12, 18));
    let done = todo.replace(
        "STATUS:NEEDS-ACTION",
        &format!(
            "STATUS:COMPLETED\r\nLAST-MODIFIED:{}",
            Utc::now().format("%Y%m%dT%H%M%SZ")
        ),
    );
    curl(
        &acc,
        &[
            "-X",
            "PUT",
            "-H",
            "Content-Type: text/calendar",
            "--data-binary",
            &done,
            &todo_href,
        ],
    );
    a.round();
    assert!(a.data.task("caldav-nc-42").unwrap().is_checked);

    // Ticked here: ticked there, still in the list.
    let now = chrono::Local::now().naive_local();
    a.data.toggle("hotel", now);
    a.round();
    let text = curl(&acc, &[&a.href("hotel")]);
    assert!(text.contains("STATUS:COMPLETED"), "{text}");
    // Nothing more to send: a round changes nothing.
    let links = a.data.settings.calendar_syncs[0].links.clone();
    a.round();
    assert_eq!(a.data.settings.calendar_syncs[0].links, links);

    curl(&acc, &["-X", "DELETE", &cal.url]);
}

#[test]
fn finds_calendars_through_well_known() {
    let Ok(other) = std::env::var("DOLISTY_CALDAV_WELL_KNOWN") else {
        return;
    };
    let Some((_, acc)) = server() else { return };
    let found = block(caldav::discover(Account {
        server: other,
        ..acc
    }))
    .expect("discover");
    assert!(found.home.is_some());
}
