//! Calendar sync as every app runs it: the services a view can sync with,
//! finding a Google account's calendars, and [`Syncs`], which keeps one
//! [`caldav::Sync`] running for each sync that is on in Settings and takes
//! what they bring back into the tasks.
//!
//! The desktop app draws its own Settings around this (`ui::caldav`); the
//! phone apps (Mobile/core) and the web app use it as it is. What to send
//! and take in is decided in `core::caldav`, the talking in `caldav`.

use super::caldav::{self, Account, Found, Outcome, Status};
use crate::core::caldav::{self as plan, Kind};
use crate::core::model::{AppData, CalDavSettings, CalendarEvent};
use crate::i18n::{mark, t};
use chrono::{NaiveDate, NaiveDateTime};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

/// Where a view can be synced to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Google,
    ICloud,
    Fastmail,
    Nextcloud,
    Other,
    /// A live .ics file.
    File,
}

impl Service {
    pub const ALL: [Service; 6] = [
        Service::Google,
        Service::ICloud,
        Service::Fastmail,
        Service::Nextcloud,
        Service::Other,
        Service::File,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Service::Google => "Google Calendar",
            Service::ICloud => "iCloud",
            Service::Fastmail => "Fastmail",
            Service::Nextcloud => "Nextcloud",
            Service::Other => t("Other CalDAV"),
            Service::File => t("Live .ics file"),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Service::Google => "google",
            Service::ICloud => "icloud",
            Service::Fastmail => "fastmail",
            Service::Nextcloud => "nextcloud",
            Service::Other => "",
            Service::File => "file",
        }
    }
    pub fn of(id: &str) -> Service {
        Service::ALL
            .into_iter()
            .find(|s| s.id() == id && !id.is_empty())
            .unwrap_or(Service::Other)
    }
    pub fn address(self) -> &'static str {
        match self {
            Service::ICloud => "https://caldav.icloud.com",
            Service::Fastmail => "https://caldav.fastmail.com",
            _ => "",
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            Service::Google => t("Your Gmail address and an app password: turn on 2-Step Verification, then make one at myaccount.google.com/apppasswords. Google's own sign-in page is not needed and nothing is paid. Dolisty uses Google's CalDAV address for calendar apps."),
            Service::ICloud => t("Your Apple Account email and an app-specific password, made at account.apple.com under Sign-In and Security."),
            Service::Fastmail => t("Your Fastmail address and an app password with calendar access, made under Settings → Privacy & Security."),
            Service::Nextcloud => t("Your server's address, such as https://cloud.example.com/remote.php/dav, and an app password made under Settings → Security."),
            Service::Other => t("The CalDAV address of your server (Radicale, Baïkal, Synology, mailbox.org, Zoho…) or of one calendar, and its user name and password."),
            Service::File => t("Dolisty writes the view to an .ics file and keeps it up to date. Open the file in Thunderbird or Evolution as a calendar that can be changed, and changes made there come back here. In a Dropbox, OneDrive or iCloud Drive folder, other devices can follow it too."),
        }
    }
}

// Texts used through `Service::help` and the Google steps.
const _: [&str; 3] = [
    mark("Your main calendar is found by itself. For others, tick them at calendar.google.com/calendar/u/0/syncselect and paste their IDs here (Google Calendar → Settings → the calendar → Integrate calendar → Calendar ID)."),
    mark("Google refused the app password. Check that 2-Step Verification is on and make a new app password at myaccount.google.com/apppasswords. If your account cannot use app passwords (work or school accounts often can't), sync this view to a live .ics file instead."),
    mark("Google Calendar keeps all-day, timed and multi-day events, not to-dos."),
];

/// The CalDAV address of a Google calendar: Google's address for calendar
/// apps, which takes an app password.
pub fn google_address(calendar_id: &str) -> String {
    let id: String = calendar_id
        .trim()
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.@".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("https://www.google.com/calendar/dav/{id}/events/")
}

/// Google's calendars: the main one, the IDs pasted, and any Google lists
/// for the account. Each is looked up at its own address.
pub async fn google_find(user: String, password: String, ids: Vec<String>) -> Result<Found, String> {
    let mut found = Found::default();
    let mut first_error = None;
    let account = |server: String| Account {
        server,
        user: user.clone(),
        password: password.clone(),
    };
    let principal = google_address(&user).replace("/events/", "/user/");
    if let Ok(f) = caldav::discover(account(principal)).await {
        found
            .calendars
            .extend(f.calendars.into_iter().filter(|c| c.events));
    }
    let mut wanted = vec![user.clone()];
    wanted.extend(ids);
    for id in wanted {
        let url = caldav::canonical(&google_address(&id));
        if found
            .calendars
            .iter()
            .any(|c| caldav::canonical(&c.url) == url)
        {
            continue;
        }
        match caldav::discover(account(google_address(&id))).await {
            Ok(f) => {
                for mut cal in f.calendars {
                    if cal.name.is_empty() || cal.name == "events" {
                        cal.name = id.clone();
                    }
                    found.calendars.push(cal);
                }
            }
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    if found.calendars.is_empty() {
        return Err(first_error.unwrap_or_else(|| t("No calendars found at this address.").into()));
    }
    for cal in found.calendars.iter_mut() {
        cal.todos = false;
    }
    Ok(found)
}

/// The calendar ID in a Google CalDAV address.
pub fn google_id_of(url: &str) -> Option<String> {
    let rest = url.split("/calendar/dav/").nth(1)?;
    let id = rest.split('/').next()?;
    Some(caldav::canonical(id).replace("%23", "#"))
}


/// Find the calendars of an account: Google's by their own addresses, any
/// other server's from its address.
pub async fn find(service: Service, account: Account, google_ids: Vec<String>) -> Result<Found, String> {
    if service == Service::Google {
        return google_find(account.user, account.password, google_ids).await;
    }
    caldav::discover(account).await
}

/// The account to sign in with for `service`: Google's address comes from
/// the Gmail address.
pub fn account_for(service: Service, server: &str, user: &str, password: &str) -> Account {
    let server = match service {
        Service::Google => google_address(user.trim()),
        _ if server.trim().is_empty() => service.address().to_string(),
        _ => server.trim().to_string(),
    };
    Account {
        server,
        user: user.trim().to_string(),
        password: password.to_string(),
    }
}

/// A new sync's id.
pub fn new_id() -> String {
    let mut id = [0u8; 6];
    let _ = getrandom::fill(&mut id);
    id.iter().map(|b| format!("{b:02x}")).collect()
}

/// The CalDAV syncs as Settings want them running (live files are the
/// desktop's own).
pub fn wanted(data: &AppData) -> Vec<(String, caldav::Config)> {
    data.settings
        .calendar_syncs
        .iter()
        .filter(|c| c.enabled && !c.calendar_url.trim().is_empty() && c.service != "file")
        .map(|c| {
            (
                c.id.clone(),
                caldav::Config {
                    account: Account {
                        server: c.server.clone(),
                        user: c.user.clone(),
                        password: c.password.clone(),
                    },
                    calendar_url: c.calendar_url.clone(),
                    calendar_name: c.calendar_name.clone(),
                    kind: Kind::of(c),
                },
            )
        })
        .collect()
}

/// How long edits wait before they go to the calendar.
pub fn send_delay(data: &AppData) -> Duration {
    Duration::from_secs(data.settings.calendar_send_delay.max(1) as u64)
}

/// What taking in a round brought.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Took {
    /// Tasks made, changed or deleted.
    pub tasks: usize,
    /// Which task is which item moved: Settings changed.
    pub links: bool,
    /// Other apps' events changed.
    pub events: bool,
}

/// The calendar syncs while they run.
#[derive(Default)]
pub struct Syncs {
    running: Vec<(String, caldav::Sync)>,
    /// Other apps' events in each synced calendar.
    events: BTreeMap<String, Vec<CalendarEvent>>,
}

impl Syncs {
    /// Start and stop syncs to match Settings; `on` false stops them all
    /// (the phone app is off screen). Returns whether events went away.
    pub fn run(
        &mut self,
        data: &AppData,
        today: NaiveDate,
        on: bool,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> bool {
        let want = if on { wanted(data) } else { Vec::new() };
        self.running
            .retain(|(id, sync)| want.iter().any(|(i, c)| i == id && *c == sync.config));
        for (id, config) in want {
            if self.running.iter().any(|(i, _)| *i == id) {
                continue;
            }
            let Some(s) = data.settings.calendar_syncs.iter().find(|s| s.id == id) else {
                continue;
            };
            let wake = wake.clone();
            let sync = caldav::Sync::start(
                config,
                plan::snapshot(data, s, today),
                send_delay(data),
                move || wake(),
            );
            self.running.push((id, sync));
        }
        let on: Vec<&str> = data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.id.as_str())
            .collect();
        let before = self.events.len();
        self.events.retain(|id, _| on.contains(&id.as_str()));
        before != self.events.len()
    }

    /// The tasks as they are now, to every sync that runs.
    pub fn publish(&self, data: &AppData, today: NaiveDate) {
        for (id, sync) in &self.running {
            sync.set_delay(send_delay(data));
            if let Some(s) = data.settings.calendar_syncs.iter().find(|s| s.id == *id) {
                sync.publish(plan::snapshot(data, s, today));
            }
        }
    }

    /// Take in what the syncs' last rounds brought.
    pub fn take_in(&mut self, data: &mut AppData, now: NaiveDateTime) -> Took {
        let outcomes: Vec<(String, Outcome)> = self
            .running
            .iter()
            .filter_map(|(id, s)| s.take().map(|o| (id.clone(), o)))
            .collect();
        let mut took = Took::default();
        for (id, o) in outcomes {
            let before = data
                .settings
                .calendar_syncs
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.links.clone());
            took.tasks += plan::take_in(data, &id, o.steps, o.links, &o.based_on, now);
            let Some(s) = data.settings.calendar_syncs.iter().find(|s| s.id == id) else {
                continue;
            };
            took.links |= before.as_ref() != Some(&s.links);
            if let Some((_, sync)) = self.running.iter().find(|(i, _)| *i == id) {
                sync.taken_in(plan::snapshot(data, s, now.date()));
            }
            if let Some(events) = o.events {
                took.events = true;
                self.events.insert(id, events);
            }
        }
        if took.tasks > 0 {
            // Other syncs hear of the change too.
            self.publish(data, now.date());
        }
        took
    }

    /// Send what waits now (the app goes off screen or closes). Returns
    /// the rounds to wait for, by sync.
    pub fn flush(&self, data: &AppData, today: NaiveDate) -> Vec<(String, u64)> {
        self.running
            .iter()
            .filter_map(|(id, sync)| {
                let s = data.settings.calendar_syncs.iter().find(|s| s.id == *id)?;
                sync.flush(plan::snapshot(data, s, today)).map(|r| (id.clone(), r))
            })
            .collect()
    }

    /// How many rounds a sync has run.
    pub fn rounds(&self, id: &str) -> u64 {
        self.running
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, s)| s.rounds())
            .unwrap_or(u64::MAX)
    }

    pub fn status(&self, id: &str) -> Status {
        self.running
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, s)| s.status())
            .unwrap_or_default()
    }

    /// Sync now.
    pub fn poke(&self) {
        for (_, s) in &self.running {
            s.poke();
        }
    }

    /// Stop one sync at once (it was removed).
    pub fn stop(&mut self, id: &str) {
        self.running.retain(|(i, _)| i != id);
        self.events.remove(id);
    }

    /// Whether a sync runs now.
    pub fn running(&self, id: &str) -> bool {
        self.running.iter().any(|(i, _)| i == id)
    }

    pub fn is_empty(&self) -> bool {
        self.running.is_empty()
    }

    /// Other apps' events in the synced calendars.
    pub fn events(&self) -> Vec<CalendarEvent> {
        self.events.values().flatten().cloned().collect()
    }
}

/// A sync for one calendar, as the "add a calendar sync" form makes it.
pub fn settings_for(
    service: Service,
    account: &Account,
    calendar: &caldav::Calendar,
    kind: Kind,
    view: &str,
    only_dated: bool,
) -> CalDavSettings {
    let kind = if service == Service::Google { Kind::Event } else { kind };
    CalDavSettings {
        id: new_id(),
        enabled: true,
        service: service.id().into(),
        server: account.server.clone(),
        user: account.user.clone(),
        password: account.password.clone(),
        calendar_url: calendar.url.clone(),
        calendar_name: calendar.name.clone(),
        kind: match kind {
            Kind::Event => "event".into(),
            Kind::Todo => "todo".into(),
        },
        view: view.to_string(),
        only_dated: only_dated || kind == Kind::Event,
        links: Vec::new(),
        carries: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_addresses() {
        assert_eq!(
            google_address("me@gmail.com"),
            "https://www.google.com/calendar/dav/me@gmail.com/events/"
        );
        assert_eq!(
            google_address(" en.usa#holiday@group.v.calendar.google.com "),
            "https://www.google.com/calendar/dav/en.usa%23holiday@group.v.calendar.google.com/events/"
        );
        assert_eq!(Service::of("google"), Service::Google);
        assert_eq!(Service::of(""), Service::Other);
        assert_eq!(Service::of("file"), Service::File);
    }

    #[test]
    fn accounts_and_wanted_syncs() {
        let a = account_for(Service::Google, "", " me@gmail.com ", "pw");
        assert_eq!(a.server, google_address("me@gmail.com"));
        assert_eq!(a.user, "me@gmail.com");
        let a = account_for(Service::ICloud, "", "me@icloud.com", "pw");
        assert_eq!(a.server, "https://caldav.icloud.com");
        let a = account_for(Service::Other, "dav.example.com/cal", "u", "p");
        assert_eq!(a.server, "dav.example.com/cal");

        let mut data = AppData::default();
        let cal = caldav::Calendar {
            url: "https://dav.example.com/cal/".into(),
            name: "Tasks".into(),
            events: true,
            todos: true,
        };
        let s = settings_for(Service::Google, &a, &cal, Kind::Todo, "upcoming", false);
        assert_eq!(s.kind, "event");
        assert!(s.only_dated);
        data.settings.calendar_syncs.push(s.clone());
        data.settings.calendar_syncs.push(CalDavSettings {
            service: "file".into(),
            calendar_url: "/tmp/x.ics".into(),
            enabled: true,
            ..CalDavSettings::default()
        });
        let w = wanted(&data);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].0, s.id);
        assert_eq!(w[0].1.calendar_url, cal.url);
    }
}
