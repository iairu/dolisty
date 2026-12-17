//! Settings → Calendar sync: calendar views kept in step with a calendar,
//! both ways. Each sync takes one view (Upcoming, Today, a project, a tag,
//! a saved filter or every task) to a calendar on a CalDAV server (iCloud,
//! Google Calendar, Fastmail, Nextcloud…) or to a live .ics file. See
//! `crate::cloud::caldav`, `crate::core::caldav` and `crate::core::livecal`.
//!
//! Not in the web app: calendar servers do not let web pages talk to them,
//! and a web page cannot keep a file up to date.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

use super::app::{App, Page};
use super::pages::heading;
use super::theme;
use crate::cloud::caldav::{self, Account, Calendar, Found, Status};
use crate::core::caldav::{self as plan, Kind, Snapshot};
#[cfg(not(target_arch = "wasm32"))]
use crate::core::livecal;
use crate::core::model::CalDavSettings;
use crate::core::ops::View;
use crate::i18n::{mark, t, tf, tn};
use eframe::egui::{self, vec2, Id, Ui};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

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
    fn id(self) -> &'static str {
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
    fn address(self) -> &'static str {
        match self {
            Service::ICloud => "https://caldav.icloud.com",
            Service::Fastmail => "https://caldav.fastmail.com",
            _ => "",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Service::Google => t("Sign in with Google in your browser. Google's CalDAV API takes only a Google sign-in, through an OAuth client of your own: a free Google Cloud project, made once in about five minutes (the steps are below). Nothing is paid and there is no Dolisty server."),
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

use crate::cloud::google::{self, GoogleAuth, Signed};
use google::id_of as google_id_of;

enum Answer {
    Found(Found),
    Made(Calendar),
}

/// A live .ics file while it is on.
#[derive(Default)]
pub struct LiveFile {
    /// What the last round started from, and when the file was last seen
    /// changed: a round runs when either moves.
    snap: Option<Snapshot>,
    modified: Option<std::time::SystemTime>,
    at: Option<Instant>,
    pub status: Status,
    poke: bool,
}

/// A Google sign-in waiting for the browser.
struct GoogleSigning {
    answer: Receiver<Result<Signed, String>>,
    cancel: Arc<AtomicBool>,
    /// The sync it is for; empty for the form.
    sync: String,
}

/// What the "add a calendar sync" form holds.
pub struct CalDavUi {
    pub service: Service,
    pub server: String,
    pub user: String,
    pub password: String,
    /// Google: the calendar's ID; empty for the main calendar.
    pub google_calendar: String,
    /// Google: sign in with Google (the CalDAV API), not an app password.
    pub google_oauth: bool,
    /// Google: the person's own OAuth client (empty ID: the build's).
    pub google_client_id: String,
    pub google_client_secret: String,
    /// Google: the sign-in just made, until a sync takes it.
    pub google_signed: Option<GoogleAuth>,
    /// Google: a sign-in under way in the browser, and the sync it is for
    /// (empty: the form; otherwise a sync whose sign-in ran out).
    google_signing: Option<GoogleSigning>,
    pub google_steps_open: bool,
    /// A live file: where it goes.
    pub file: String,
    /// Google: which view (the Inbox or a project) syncs with which of the
    /// calendars found, by its place in the list.
    pub google_map: std::collections::BTreeMap<String, usize>,
    pub found: Option<Found>,
    pub chosen: usize,
    pub kind: Kind,
    /// The view to sync (`View::sync_id`), empty for every task.
    pub view: String,
    pub only_dated: bool,
    waiting: Option<Receiver<Result<Answer, String>>>,
    pub error: Option<String>,
    /// Scroll Settings to the calendar sync section once.
    pub scroll_to: bool,
}

impl Default for CalDavUi {
    fn default() -> Self {
        CalDavUi {
            service: Service::Google,
            server: String::new(),
            user: String::new(),
            password: String::new(),
            google_calendar: String::new(),
            google_oauth: true,
            google_client_id: String::new(),
            google_client_secret: String::new(),
            google_signed: None,
            google_signing: None,
            google_steps_open: false,
            file: String::new(),
            google_map: Default::default(),
            found: None,
            chosen: 0,
            kind: Kind::Event,
            view: "upcoming".into(),
            only_dated: true,
            waiting: None,
            error: None,
            scroll_to: false,
        }
    }
}

/// How to make the Google Cloud app the sign-in goes through.
fn google_steps() -> Vec<String> {
    vec![
        t("1. At console.cloud.google.com, make a project (any name, such as Dolisty).").to_string(),
        t("2. Under APIs & Services → Library, find CalDAV API and click Enable.").to_string(),
        t("3. Under Google Auth Platform, click Get started: app name Dolisty, your email, Audience External, then Create.").to_string(),
        t("4. Under Audience, click Publish app and confirm. (Left in Testing, Google signs Dolisty out every seven days.)").to_string(),
        t("5. Under Clients, click Create client, choose Desktop app, then Create. Copy its client ID and client secret here.").to_string(),
        t("6. Click Sign in with Google. Google warns that it hasn't verified the app: it is your own, so click Advanced → Go to Dolisty, then allow calendar access.").to_string(),
    ]
}

/// The Google sign-in a sync carries, if it was made with one.
pub(crate) fn google_auth(c: &CalDavSettings) -> Option<GoogleAuth> {
    (c.service == "google" && !c.google_refresh_token.is_empty()).then(|| GoogleAuth {
        client_id: c.google_client_id.clone(),
        client_secret: c.google_client_secret.clone(),
        refresh_token: c.google_refresh_token.clone(),
    })
}

fn new_id() -> String {
    let mut id = [0u8; 6];
    let _ = getrandom::fill(&mut id);
    id.iter().map(|b| format!("{b:02x}")).collect()
}

impl App {
    /// The name of a view, as the sidebar shows it; "Every task" for none.
    pub(crate) fn view_name(&self, id: &str) -> String {
        match View::from_sync_id(id) {
            None => t("Every task").into(),
            Some(View::Inbox) => t("Inbox").into(),
            Some(View::Today) => t("Today").into(),
            Some(View::Upcoming) => t("Upcoming").into(),
            Some(View::Someday) => t("Someday").into(),
            Some(View::Project(p)) => self.data.project_name(Some(&p)),
            Some(View::Tag(tag)) => format!("@{tag}"),
            Some(View::Search(q)) => tf!("Search: {query}", query = q),
            Some(View::Filter(f)) => self
                .data
                .filters
                .iter()
                .find(|x| x.id == f)
                .map(|x| x.name.clone())
                .unwrap_or_else(|| t("Filter").into()),
        }
    }

    fn sync_snapshot(&self, s: &CalDavSettings) -> Snapshot {
        plan::snapshot(&self.data, s, self.today())
    }

    /// How long calendar edits wait before they are sent.
    fn send_delay(&self) -> Duration {
        Duration::from_secs(self.data.settings.calendar_send_delay.max(1) as u64)
    }

    /// The tasks as they are now, to every sync that is on.
    pub(crate) fn caldav_publish(&self) {
        for (id, sync) in &self.caldav {
            sync.set_delay(self.send_delay());
            if let Some(s) = self
                .data
                .settings
                .calendar_syncs
                .iter()
                .find(|s| s.id == *id)
            {
                sync.publish(self.sync_snapshot(s));
            }
        }
    }

    /// The CalDAV syncs as they should run now.
    pub(crate) fn wanted_caldav(&self) -> Vec<(String, caldav::Config)> {
        if crate::WEB {
            return Vec::new();
        }
        self.data
            .settings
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
                            google: google_auth(c),
                        },
                        calendar_url: c.calendar_url.clone(),
                        calendar_name: c.calendar_name.clone(),
                        kind: Kind::of(c),
                    },
                )
            })
            .collect()
    }

    /// How a sync is doing.
    pub(crate) fn sync_status(&self, id: &str) -> Status {
        if let Some(f) = self.live_files.get(id) {
            return f.status.clone();
        }
        self.caldav
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, s)| s.status())
            .unwrap_or_default()
    }

    /// Once per frame: start or stop syncs, take in what they read, keep
    /// live files up to date, and finish a search for calendars.
    pub(crate) fn caldav_tick(&mut self, ctx: &egui::Context) {
        if let Some(signing) = &self.caldav_ui.google_signing {
            match signing.answer.try_recv() {
                Ok(result) => {
                    let sync = signing.sync.clone();
                    self.caldav_ui.google_signing = None;
                    self.google_signed_in(sync, result);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.caldav_ui.google_signing = None;
                }
                Err(_) => ctx.request_repaint_after(Duration::from_millis(250)),
            }
        }
        if let Some(rx) = &self.caldav_ui.waiting {
            if let Ok(answer) = rx.try_recv() {
                self.caldav_ui.waiting = None;
                match answer {
                    Ok(Answer::Found(found)) => {
                        self.caldav_ui.chosen = 0;
                        if self.caldav_ui.service == Service::Google {
                            self.caldav_ui.google_map = self.google_default_map(&found.calendars);
                        }
                        self.caldav_ui.found = Some(found);
                        self.caldav_ui.error = None;
                        self.caldav_fit_kind();
                    }
                    Ok(Answer::Made(cal)) => {
                        let found = self.caldav_ui.found.get_or_insert_with(Found::default);
                        found.calendars.push(cal);
                        self.caldav_ui.chosen = found.calendars.len() - 1;
                        self.caldav_ui.error = None;
                    }
                    Err(e) => self.caldav_ui.error = Some(e),
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.fixed_now.is_some() {
            return;
        }
        // CalDAV servers, each on a thread of its own.
        let want = self.wanted_caldav();
        let mut stopped = false;
        self.caldav.retain(|(id, sync)| {
            let keep = want.iter().any(|(i, c)| i == id && *c == sync.config);
            stopped |= !keep;
            keep
        });
        for (id, config) in want {
            if self.caldav.iter().any(|(i, _)| *i == id) {
                continue;
            }
            let Some(s) = self
                .data
                .settings
                .calendar_syncs
                .iter()
                .find(|s| s.id == id)
            else {
                continue;
            };
            let wake = ctx.clone();
            let sync = caldav::Sync::start(
                config,
                self.sync_snapshot(s),
                self.send_delay(),
                move || wake.request_repaint(),
            );
            self.caldav.push((id, sync));
        }
        self.caldav_take_outcomes();
        #[cfg(not(target_arch = "wasm32"))]
        self.live_files_tick();
        // Events of syncs that stopped.
        let on: Vec<String> = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.enabled)
            .map(|s| s.id.clone())
            .collect();
        let before = self.caldav_events.len();
        self.caldav_events.retain(|id, _| on.contains(id));
        if stopped || before != self.caldav_events.len() {
            self.read_calendars(false);
        }
        if !self.caldav.is_empty() || !self.live_files.is_empty() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    /// Take in what the CalDAV syncs' last rounds brought.
    fn caldav_take_outcomes(&mut self) {
        let outcomes: Vec<(String, caldav::Outcome)> = self
            .caldav
            .iter()
            .filter_map(|(id, s)| s.take().map(|o| (id.clone(), o)))
            .collect();
        for (id, outcome) in outcomes {
            self.caldav_take_in(
                &id,
                outcome.steps,
                outcome.links,
                &outcome.based_on,
                outcome.events,
            );
        }
    }

    /// Dolisty is closing: send the edits still waiting out their delay,
    /// for a few seconds at most, and keep what the rounds bring.
    pub(crate) fn caldav_flush(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            const LIMIT: Duration = Duration::from_secs(8);
            let start = Instant::now();
            if self.fixed_now.is_some() {
                return;
            }
            // Live files: write them now.
            if !self.live_files.is_empty() {
                for f in self.live_files.values_mut() {
                    f.poke = true;
                }
                self.live_files_tick();
            }
            if self.caldav.is_empty() {
                return;
            }
            self.caldav_take_outcomes();
            let mut waits: Vec<(String, u64)> = Vec::new();
            for (id, sync) in &self.caldav {
                let Some(s) = self
                    .data
                    .settings
                    .calendar_syncs
                    .iter()
                    .find(|s| s.id == *id)
                else {
                    continue;
                };
                if let Some(round) = sync.flush(self.sync_snapshot(s)) {
                    waits.push((id.clone(), round));
                }
            }
            while !waits.is_empty() && start.elapsed() < LIMIT {
                std::thread::sleep(Duration::from_millis(50));
                // Taking in lets a sync go on to its next round.
                self.caldav_take_outcomes();
                waits.retain(|(id, round)| {
                    self.caldav
                        .iter()
                        .find(|(i, _)| i == id)
                        .is_some_and(|(_, s)| s.rounds() < *round)
                });
            }
            self.caldav_take_outcomes();
        }
    }

    /// Bring a round's changes into the tasks.
    fn caldav_take_in(
        &mut self,
        id: &str,
        steps: Vec<plan::Step>,
        links: Vec<crate::core::model::CalDavLink>,
        based_on: &Snapshot,
        events: Option<Vec<crate::core::model::CalendarEvent>>,
    ) {
        let Some(at) = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .position(|s| s.id == id)
        else {
            return;
        };
        let before_links = self.data.settings.calendar_syncs[at].links.clone();
        if !steps.is_empty() {
            self.checkpoint(t("Calendar sync"));
        }
        let now = self.now();
        let changed = plan::take_in(&mut self.data, id, steps, links, based_on, now);
        if let Some(s) = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .find(|s| s.id == id)
        {
            let snap = self.sync_snapshot(s);
            if let Some((_, sync)) = self.caldav.iter().find(|(i, _)| i == id) {
                sync.taken_in(snap.clone());
            }
            if let Some(f) = self.live_files.get_mut(id) {
                f.status.linked = snap.links.len();
            }
        }
        if let Some(events) = events {
            self.caldav_events.insert(id.to_string(), events);
            self.read_calendars(false);
        }
        let links_moved = self
            .data
            .settings
            .calendar_syncs
            .get(at)
            .is_some_and(|s| s.links != before_links);
        if changed > 0 || links_moved {
            if changed > 0 {
                self.touch();
                // Other syncs hear of the change too.
                self.caldav_publish();
            }
            self.save_now();
        }
    }

    /// Live .ics files: a round when the tasks or the file changed.
    #[cfg(not(target_arch = "wasm32"))]
    fn live_files_tick(&mut self) {
        let files: Vec<CalDavSettings> = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.enabled && s.service == "file" && !s.calendar_url.trim().is_empty())
            .cloned()
            .collect();
        self.live_files
            .retain(|id, _| files.iter().any(|f| f.id == *id));
        for s in files {
            let snap = self.sync_snapshot(&s);
            let path = std::path::PathBuf::from(s.calendar_url.trim());
            let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            let state = self.live_files.entry(s.id.clone()).or_default();
            let quiet = state
                .at
                .is_some_and(|a| a.elapsed() < Duration::from_millis(1500));
            let due = state.poke
                || state.snap.as_ref() != Some(&snap)
                || state.modified != modified
                || state
                    .at
                    .is_none_or(|a| a.elapsed() >= Duration::from_secs(60));
            if !due || (quiet && !state.poke) {
                continue;
            }
            state.poke = false;
            state.at = Some(Instant::now());
            let file = match std::fs::read(&path) {
                Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(e) => {
                    state.status.error = Some(e.to_string());
                    state.modified = modified;
                    state.snap = Some(snap);
                    continue;
                }
            };
            let round =
                livecal::round(&snap, file.as_deref(), &s.calendar_name, chrono::Utc::now());
            let mut error = None;
            if let Some(text) = &round.text {
                if let Err(e) = std::fs::write(&path, text) {
                    error = Some(tf!(
                        "Could not write the calendar file {path}: {error}",
                        path = path.display(),
                        error = e
                    ));
                }
            }
            let received = round.steps.len();
            let state = self.live_files.get_mut(&s.id).expect("just added");
            state.modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            state.status.last_sync = Some(chrono::Local::now());
            if round.sent + received > 0 {
                state.status.sent = round.sent;
                state.status.received = received;
            }
            state.status.error = error.clone();
            if error.is_some() {
                state.snap = Some(snap);
                continue;
            }
            self.caldav_take_in(&s.id, round.steps, round.links, &snap, Some(round.events));
            // Start the next round from the tasks as they are after taking in.
            let after = self
                .data
                .settings
                .calendar_syncs
                .iter()
                .find(|x| x.id == s.id)
                .map(|x| self.sync_snapshot(x));
            if let Some(state) = self.live_files.get_mut(&s.id) {
                state.snap = after;
            }
        }
    }

    /// Pick events or to-dos as the chosen calendar allows.
    fn caldav_fit_kind(&mut self) {
        let Some(cal) = self
            .caldav_ui
            .found
            .as_ref()
            .and_then(|f| f.calendars.get(self.caldav_ui.chosen))
        else {
            return;
        };
        if self.caldav_ui.kind == Kind::Event && !cal.events {
            self.caldav_ui.kind = Kind::Todo;
        } else if self.caldav_ui.kind == Kind::Todo && !cal.todos {
            self.caldav_ui.kind = Kind::Event;
        }
    }

    /// The pairs to offer first: the main calendar with the Inbox, and each
    /// calendar with the project of its name, if there is one. Calendars
    /// already synced are left out.
    fn google_default_map(
        &self,
        calendars: &[Calendar],
    ) -> std::collections::BTreeMap<String, usize> {
        let user = self.caldav_ui.user.trim().to_lowercase();
        let mut map = std::collections::BTreeMap::new();
        for (i, cal) in calendars.iter().enumerate() {
            let synced = self
                .data
                .settings
                .calendar_syncs
                .iter()
                .any(|s| caldav::canonical(&s.calendar_url) == caldav::canonical(&cal.url));
            if synced {
                continue;
            }
            if google_id_of(&cal.url).is_some_and(|id| id.to_lowercase() == user) {
                map.entry(View::Inbox.sync_id()).or_insert(i);
            } else if let Some(p) = self
                .data
                .projects
                .iter()
                .find(|p| p.name.trim().eq_ignore_ascii_case(cal.name.trim()))
            {
                map.entry(View::Project(p.id.clone()).sync_id())
                    .or_insert(i);
            }
        }
        map
    }

    /// Start a sync for each ticked project and its calendar.
    fn google_start_map(&mut self, calendars: &[Calendar]) {
        let account = self.caldav_account();
        let mut started = 0;
        let mut used: Vec<String> = Vec::new();
        for (view, i) in self.caldav_ui.google_map.clone() {
            let Some(cal) = calendars.get(i) else {
                continue;
            };
            let url = caldav::canonical(&cal.url);
            let taken = used.contains(&url)
                || self
                    .data
                    .settings
                    .calendar_syncs
                    .iter()
                    .any(|s| caldav::canonical(&s.calendar_url) == url);
            if taken {
                // One calendar, one project: its events would come in twice.
                continue;
            }
            used.push(url);
            self.data.settings.calendar_syncs.push(CalDavSettings {
                id: new_id(),
                enabled: true,
                service: "google".into(),
                server: account.server.clone(),
                user: account.user.clone(),
                password: account.password.clone(),
                google_client_id: account
                    .google
                    .as_ref()
                    .map(|g| g.client_id.clone())
                    .unwrap_or_default(),
                google_client_secret: account
                    .google
                    .as_ref()
                    .map(|g| g.client_secret.clone())
                    .unwrap_or_default(),
                google_refresh_token: account
                    .google
                    .as_ref()
                    .map(|g| g.refresh_token.clone())
                    .unwrap_or_default(),
                calendar_url: cal.url.clone(),
                calendar_name: cal.name.clone(),
                kind: "event".into(),
                view,
                only_dated: true,
                links: Vec::new(),
                carries: Vec::new(),
            });
            started += 1;
        }
        self.caldav_ui.password.clear();
        self.caldav_ui.found = None;
        self.caldav_ui.google_signed = None;
        self.caldav_ui.google_map.clear();
        self.settings_changed();
        self.toast(tn!(
            "{n} project syncs with Google Calendar.",
            "{n} projects sync with Google Calendar.",
            started as i64
        ));
    }

    /// Google: tick the projects to sync and pick each one's calendar.
    fn google_map_ui(&mut self, ui: &mut Ui, calendars: &[Calendar]) -> bool {
        let p = self.pal;
        let muted = |text: &str| {
            egui::RichText::new(text.to_string())
                .font(theme::body(12.0))
                .color(p.muted)
        };
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(t("Projects and their Google calendars")).font(theme::semi(13.0)),
        );
        super::widgets::link_label(ui, muted(t("Tick the projects to sync and choose each one's calendar. Projects left unticked stay out of Google Calendar.")));
        let mut rows: Vec<(String, String)> = vec![(View::Inbox.sync_id(), t("Inbox").to_string())];
        let mut projects: Vec<(String, String)> = self
            .data
            .projects
            .iter()
            .map(|pr| (View::Project(pr.id.clone()).sync_id(), pr.name.clone()))
            .collect();
        projects.sort_by_key(|(_, n)| n.to_lowercase());
        rows.extend(projects);
        let synced: Vec<String> = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.service == "google")
            .map(|s| s.view.clone())
            .collect();
        egui::Grid::new("settings-google-map")
            .num_columns(2)
            .spacing(vec2(24.0, 6.0))
            .show(ui, |ui| {
                for (view, name) in rows {
                    if synced.contains(&view) {
                        ui.add_enabled(false, egui::Checkbox::new(&mut true, &name));
                        super::widgets::link_label(ui, muted(t("Synced already")));
                        ui.end_row();
                        continue;
                    }
                    let mut on = self.caldav_ui.google_map.contains_key(&view);
                    if ui.checkbox(&mut on, &name).changed() {
                        if on {
                            let guess = calendars
                                .iter()
                                .position(|c| c.name.trim().eq_ignore_ascii_case(name.trim()))
                                .unwrap_or(0);
                            self.caldav_ui.google_map.insert(view.clone(), guess);
                        } else {
                            self.caldav_ui.google_map.remove(&view);
                        }
                    }
                    if let Some(at) = self.caldav_ui.google_map.get_mut(&view) {
                        egui::ComboBox::from_id_salt(("google-cal", &view))
                            .selected_text(
                                calendars
                                    .get(*at)
                                    .map(|c| c.name.clone())
                                    .unwrap_or_default(),
                            )
                            .show_ui(ui, |ui| {
                                for (i, c) in calendars.iter().enumerate() {
                                    ui.selectable_value(at, i, &c.name);
                                }
                            });
                    } else {
                        ui.label("");
                    }
                    ui.end_row();
                }
            });
        // Calendars no project has yet: make one for each.
        let names: Vec<String> = calendars
            .iter()
            .filter(|c| {
                google_id_of(&c.url)
                    .is_none_or(|id| id.to_lowercase() != self.caldav_ui.user.trim().to_lowercase())
                    && !self
                        .data
                        .projects
                        .iter()
                        .any(|p| p.name.trim().eq_ignore_ascii_case(c.name.trim()))
            })
            .map(|c| c.name.clone())
            .collect();
        let mut make = None;
        if !names.is_empty() {
            ui.horizontal_wrapped(|ui| {
                super::widgets::link_label(ui, muted(t("New project for:")));
                for n in &names {
                    if ui.small_button(n).clicked() {
                        make = Some(n.clone());
                    }
                }
            });
        }
        if let Some(name) = make {
            self.checkpoint(t("Calendar sync"));
            let id = self.data.add_project(&name, "");
            self.touch();
            if let Some(i) = calendars.iter().position(|c| c.name == name) {
                self.caldav_ui
                    .google_map
                    .insert(View::Project(id).sync_id(), i);
            }
        }
        super::widgets::link_label(ui, muted(t("Google's address for calendar apps cannot make calendars: for a new one, make it in Google Calendar, tick it at calendar.google.com/calendar/u/0/syncselect and find calendars again.")));
        ui.add_space(4.0);
        ui.add_enabled(
            !self.caldav_ui.google_map.is_empty(),
            egui::Button::new(t("Start syncing the ticked projects")),
        )
        .clicked()
    }

    /// The password to sign in with: the one typed, or the one a running
    /// sync with the same account already has.
    fn caldav_password(&self, server: &str) -> String {
        if !self.caldav_ui.password.is_empty() {
            return self.caldav_ui.password.clone();
        }
        let user = self.caldav_ui.user.trim();
        let service = self.caldav_ui.service.id();
        self.data
            .settings
            .calendar_syncs
            .iter()
            .find(|s| {
                s.user == user
                    && !s.password.is_empty()
                    && (s.server == server || (service == "google" && s.service == "google"))
            })
            .map(|s| s.password.clone())
            .unwrap_or_default()
    }

    fn caldav_account(&self) -> Account {
        let user = self.caldav_ui.user.trim().to_string();
        if self.caldav_ui.service == Service::Google && self.caldav_ui.google_oauth {
            return Account {
                server: google::address(&user, true),
                password: String::new(),
                google: self.google_sign_in_for(&user),
                user,
            };
        }
        let server = match self.caldav_ui.service {
            Service::Google => google::address(&user, false),
            _ => self.caldav_ui.server.trim().to_string(),
        };
        Account {
            password: self.caldav_password(&server),
            server,
            user,
            google: None,
        }
    }

    /// The Google sign-in to use for `user`: the one just made, or the one
    /// a sync of the same account already has.
    fn google_sign_in_for(&self, user: &str) -> Option<GoogleAuth> {
        if let Some(g) = &self.caldav_ui.google_signed {
            return Some(g.clone());
        }
        self.data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.user.eq_ignore_ascii_case(user))
            .find_map(google_auth)
    }

    /// Open Google's sign-in page in the browser and wait for it on a
    /// thread of its own. `sync` is the sync whose sign-in ran out, or
    /// empty for the form.
    #[cfg(not(target_arch = "wasm32"))]
    fn google_sign_in(
        &mut self,
        sync: &str,
        client_id: String,
        client_secret: String,
        hint: String,
    ) {
        if let Some(s) = self.caldav_ui.google_signing.take() {
            s.cancel.store(true, Ordering::Relaxed);
        }
        let (tx, rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = cancel.clone();
        self.caldav_ui.error = None;
        std::thread::Builder::new()
            .name("google-sign-in".into())
            .spawn(move || {
                let r = google::sign_in(&client_id, &client_secret, &hint, stop, |url| {
                    open::that(url).map_err(|e| e.to_string())
                });
                let _ = tx.send(r);
            })
            .ok();
        self.caldav_ui.google_signing = Some(GoogleSigning {
            answer: rx,
            cancel,
            sync: sync.to_string(),
        });
    }

    #[cfg(target_arch = "wasm32")]
    fn google_sign_in(&mut self, _: &str, _: String, _: String, _: String) {}

    /// A sign-in that finished: for the form, find the calendars next; for
    /// a sync whose sign-in ran out, give it (and the other syncs of the
    /// same account) the new one.
    fn google_signed_in(&mut self, sync: String, result: Result<Signed, String>) {
        let signed = match result {
            Ok(s) => s,
            Err(e) => {
                if sync.is_empty() {
                    self.caldav_ui.error = Some(e);
                } else {
                    self.toast(e);
                }
                return;
            }
        };
        if sync.is_empty() {
            match &signed.email {
                Some(email) => self.caldav_ui.user = email.clone(),
                None if !self.caldav_ui.user.contains('@') => {
                    self.caldav_ui.error =
                        Some(t("Google did not say which account signed in. Try again.").into());
                    return;
                }
                None => {}
            }
            self.caldav_ui.google_signed = Some(signed.auth);
            if self.caldav_ui.user.contains('@') {
                self.caldav_find();
            }
            return;
        }
        let Some(old) = self
            .data
            .settings
            .calendar_syncs
            .iter()
            .find(|s| s.id == sync)
            .cloned()
        else {
            return;
        };
        let same_account = signed
            .email
            .as_deref()
            .is_none_or(|e| e.eq_ignore_ascii_case(old.user.trim()));
        if !same_account {
            self.toast(tf!(
                "That was another Google account. Sign in as {user}.",
                user = old.user
            ));
            return;
        }
        for s in self.data.settings.calendar_syncs.iter_mut() {
            // Syncs at the legacy address keep their app password.
            if s.service == "google"
                && !s.google_refresh_token.is_empty()
                && s.user.eq_ignore_ascii_case(old.user.trim())
            {
                s.google_client_id = signed.auth.client_id.clone();
                s.google_client_secret = signed.auth.client_secret.clone();
                s.google_refresh_token = signed.auth.refresh_token.clone();
                s.password.clear();
            }
        }
        self.settings_changed();
        self.toast(t("Signed in to Google again."));
    }

    fn caldav_find(&mut self) {
        let (tx, rx) = channel();
        self.caldav_ui.waiting = Some(rx);
        self.caldav_ui.error = None;
        self.caldav_ui.found = None;
        let account = self.caldav_account();
        if self.caldav_ui.service == Service::Google {
            let ids: Vec<String> = self
                .caldav_ui
                .google_calendar
                .split(['\n', ',', ' '])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            crate::cloud::spawn(async move {
                let _ = tx.send(google::find(account, ids).await.map(Answer::Found));
            });
            return;
        }
        crate::cloud::spawn(async move {
            let _ = tx.send(caldav::discover(account).await.map(Answer::Found));
        });
    }

    fn caldav_make(&mut self, home: String) {
        let (tx, rx) = channel();
        self.caldav_ui.waiting = Some(rx);
        self.caldav_ui.error = None;
        let account = self.caldav_account();
        let kind = self.caldav_ui.kind;
        crate::cloud::spawn(async move {
            let made = caldav::make_calendar(account, home, "Dolisty".into(), kind).await;
            let _ = tx.send(made.map(Answer::Made));
        });
    }

    fn caldav_start(&mut self, cal: Calendar) {
        let account = self.caldav_account();
        let ui = &self.caldav_ui;
        let kind = if ui.service == Service::Google {
            Kind::Event
        } else {
            ui.kind
        };
        self.data.settings.calendar_syncs.push(CalDavSettings {
            id: new_id(),
            enabled: true,
            service: ui.service.id().into(),
            server: account.server,
            user: account.user,
            password: account.password,
            google_client_id: account
                .google
                .as_ref()
                .map(|g| g.client_id.clone())
                .unwrap_or_default(),
            google_client_secret: account
                .google
                .as_ref()
                .map(|g| g.client_secret.clone())
                .unwrap_or_default(),
            google_refresh_token: account.google.map(|g| g.refresh_token).unwrap_or_default(),
            calendar_url: cal.url,
            calendar_name: cal.name,
            kind: match kind {
                Kind::Event => "event".into(),
                Kind::Todo => "todo".into(),
            },
            view: ui.view.clone(),
            only_dated: ui.only_dated || kind == Kind::Event,
            links: Vec::new(),
            carries: Vec::new(),
        });
        self.caldav_ui.password.clear();
        self.caldav_ui.found = None;
        self.caldav_ui.google_signed = None;
        self.settings_changed();
        self.toast(t("Calendar sync is on."));
    }

    /// Keep a view in a live .ics file at `path`.
    pub fn live_file_start(&mut self, view: &str, path: String, kind: Kind) {
        let name = format!("Dolisty · {}", self.view_name(view));
        self.data.settings.calendar_syncs.push(CalDavSettings {
            id: new_id(),
            enabled: true,
            service: "file".into(),
            calendar_url: path.clone(),
            calendar_name: name,
            kind: match kind {
                Kind::Event => "event".into(),
                Kind::Todo => "todo".into(),
            },
            view: view.to_string(),
            only_dated: kind == Kind::Event,
            ..CalDavSettings::default()
        });
        self.caldav_ui.file.clear();
        self.settings_changed();
        self.toast(tf!("Keeping {path} up to date, both ways.", path = path));
    }

    fn caldav_stop(&mut self, id: &str) {
        self.data.settings.calendar_syncs.retain(|s| s.id != id);
        self.caldav.retain(|(i, _)| i != id);
        self.live_files.remove(id);
        self.caldav_events.remove(id);
        self.read_calendars(false);
        self.settings_changed();
    }

    /// Open the form to sync the view on screen.
    pub(crate) fn sync_this_view(&mut self, service: Service) {
        self.caldav_ui.view = self.view.sync_id();
        self.caldav_ui.found = None;
        self.caldav_ui.error = None;
        if self.caldav_ui.service != service {
            self.caldav_ui.service = service;
            self.caldav_ui.server = service.address().into();
        }
        if service == Service::Google {
            // The Gmail address of a Google sync already on.
            if let Some(s) = self
                .data
                .settings
                .calendar_syncs
                .iter()
                .find(|s| s.service == "google")
            {
                if self.caldav_ui.user.is_empty() {
                    self.caldav_ui.user = s.user.clone();
                }
                if self.caldav_ui.google_client_id.is_empty() {
                    self.caldav_ui.google_client_id = s.google_client_id.clone();
                    self.caldav_ui.google_client_secret = s.google_client_secret.clone();
                }
            }
        }
        self.caldav_ui.scroll_to = true;
        self.page = Page::Settings;
    }

    /// Ask where the view's live file goes, and start it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn live_file_for_view(&mut self) {
        let view = self.view.sync_id();
        let name: String = self
            .view_name(&view)
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == ' ' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("Dolisty {}.ics", name.trim()))
            .add_filter(t("Calendar"), &["ics"])
            .save_file()
        else {
            return;
        };
        self.live_file_start(&view, path.display().to_string(), Kind::Event);
    }

    /// The syncs of the view on screen, to show beside the calendar.
    pub(crate) fn view_syncs(&self) -> Vec<&CalDavSettings> {
        let id = self.view.sync_id();
        self.data
            .settings
            .calendar_syncs
            .iter()
            .filter(|s| s.enabled && s.view == id)
            .collect()
    }

    /// The Sync menu in the calendar's bar.
    pub(crate) fn calendar_sync_menu(&mut self, ui: &mut Ui) {
        if crate::WEB {
            return;
        }
        let synced = self.view_syncs().len();
        let label = if synced > 0 {
            tf!("Synced · {n}", n = synced)
        } else {
            t("Sync…").to_string()
        };
        ui.menu_button(label, |ui| {
            for s in self.view_syncs() {
                let status = self.sync_status(&s.id);
                let line = match Service::of(&s.service) {
                    Service::File => tf!("Live file: {path}", path = s.calendar_url),
                    service => tf!("{service}: {calendar}", service = service.name(), calendar = s.calendar_name),
                };
                ui.label(line);
                if let Some(e) = status.error {
                    ui.label(egui::RichText::new(e).color(self.pal.accent_text));
                }
            }
            if synced > 0 {
                ui.separator();
            }
            if ui.button(t("Sync with Google Calendar…")).clicked() {
                self.sync_this_view(Service::Google);
                ui.close();
            }
            if ui.button(t("Sync with iCloud, Fastmail, Nextcloud or CalDAV…")).clicked() {
                self.sync_this_view(Service::ICloud);
                ui.close();
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button(t("Keep in a live .ics file…")).clicked() {
                ui.close();
                self.live_file_for_view();
            }
            if synced > 0 && ui.button(t("Calendar sync settings")).clicked() {
                self.caldav_ui.scroll_to = true;
                self.page = Page::Settings;
                ui.close();
            }
        })
        .response
        .on_hover_text(t("Keep this view in step with Google Calendar, another calendar or an .ics file, both ways"));
    }

    /// Which view goes to the calendar.
    fn caldav_view_combo(&mut self, ui: &mut Ui, view: &mut String) -> bool {
        let mut changed = false;
        let mut choices: Vec<(String, String)> = [
            String::new(),
            "upcoming".into(),
            "today".into(),
            "inbox".into(),
            "someday".into(),
        ]
        .into_iter()
        .map(|id| (self.view_name(&id), id))
        .collect();
        let mut projects: Vec<(String, String)> = self
            .data
            .projects
            .iter()
            .map(|p| (p.name.clone(), View::Project(p.id.clone()).sync_id()))
            .collect();
        projects.sort_by_key(|(n, _)| n.to_lowercase());
        choices.extend(projects);
        choices.extend(
            self.data
                .filters
                .iter()
                .map(|f| (f.name.clone(), View::Filter(f.id.clone()).sync_id())),
        );
        choices.extend(
            self.data
                .tags()
                .into_iter()
                .map(|(tag, _)| (format!("@{tag}"), View::Tag(tag).sync_id())),
        );
        if !choices.iter().any(|(_, id)| id == view) {
            choices.push((self.view_name(view), view.clone()));
        }
        egui::ComboBox::from_id_salt("caldav-view")
            .selected_text(self.view_name(view))
            .show_ui(ui, |ui| {
                for (name, id) in choices {
                    changed |= ui.selectable_value(view, id, name).changed();
                }
            });
        changed
    }

    /// The Calendar sync section of Settings.
    pub(crate) fn settings_caldav(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let muted = |text: &str| {
            egui::RichText::new(text.to_string())
                .font(theme::body(12.0))
                .color(p.muted)
        };
        heading(ui, t("Calendar sync"));
        if std::mem::take(&mut self.caldav_ui.scroll_to) {
            ui.scroll_to_cursor(Some(egui::Align::TOP));
        }
        super::widgets::link_label(ui, muted(t("Keep any calendar view (Upcoming, Today, a project, a tag or a filter) in step with Google Calendar, iCloud, Fastmail, Nextcloud, any CalDAV calendar or a live .ics file, both ways. All-day, timed and multi-day tasks show as such, and moving, renaming, ticking off or deleting them there changes them here too. Dolisty talks to the calendar itself: there is no Dolisty server and no account.")));
        if self.data.settings.cloud.enabled {
            super::widgets::link_label(ui, muted(t("Cloud sync is on: these calendar syncs, their sign-ins (in the encrypted file) and your other settings go to your other devices too.")));
        }
        ui.add_space(4.0);
        let mut adopt = self.data.settings.calendar_events_as_tasks;
        let mut back = self.data.settings.calendar_days_back;
        let mut ahead = self.data.settings.calendar_days_ahead;
        let mut delay = self.data.settings.calendar_send_delay;
        egui::Grid::new("settings-caldav-mode")
            .num_columns(2)
            .spacing(vec2(24.0, 6.0))
            .show(ui, |ui| {
                ui.label(t("Calendar events"));
                ui.vertical(|ui| {
                    ui.radio_value(&mut adopt, false, t("Show them beside the tasks"));
                    ui.radio_value(&mut adopt, true, t("Every event is a task"));
                    super::widgets::link_label(ui, muted(t("Every event is a task: events in synced calendars become tasks, and every task with a date is an event, all day when it has no time. Ticking a task off keeps its event.")));
                });
                ui.end_row();

                ui.label(t("Days kept in step"));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut back).range(0..=365));
                        ui.label(t("days back"));
                        ui.add_space(8.0);
                        ui.add(egui::DragValue::new(&mut ahead).range(1..=730));
                        ui.label(t("days ahead"));
                    });
                    super::widgets::link_label(ui, muted(t("Google Calendar and CalDAV syncs only read and send tasks and events in these days; the rest of the calendar is left as it is. A task moved out of them is still updated there.")));
                });
                ui.end_row();

                ui.label(t("Send edits after"));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut delay).range(1..=600));
                        ui.label(t("seconds without edits"));
                    });
                    super::widgets::link_label(ui, muted(t("Several edits in a row go to the calendar server once. Whatever still waits is sent when Dolisty closes.")));
                });
                ui.end_row();
            });
        let s = &self.data.settings;
        if (back, ahead, delay)
            != (
                s.calendar_days_back,
                s.calendar_days_ahead,
                s.calendar_send_delay,
            )
        {
            let s = &mut self.data.settings;
            s.calendar_days_back = back;
            s.calendar_days_ahead = ahead;
            s.calendar_send_delay = delay;
            self.settings_changed();
            self.caldav_publish();
        }
        if adopt != self.data.settings.calendar_events_as_tasks {
            self.data.settings.calendar_events_as_tasks = adopt;
            self.settings_changed();
            self.caldav_publish();
        }
        ui.add_space(4.0);

        // The syncs that are on.
        let syncs = self.data.settings.calendar_syncs.clone();
        let mut stop = None;
        let mut resign: Option<CalDavSettings> = None;
        for c in syncs.iter().filter(|c| c.enabled) {
            let status = self.sync_status(&c.id);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width().min(560.0));
                let service = Service::of(&c.service);
                ui.label(match service {
                    Service::File => tf!(
                        "{view} → live file {path}",
                        view = self.view_name(&c.view),
                        path = c.calendar_url
                    ),
                    _ => tf!(
                        "{view} ↔ {calendar} on {server}",
                        view = self.view_name(&c.view),
                        calendar = c.calendar_name,
                        server = if service == Service::Google {
                            "Google Calendar".to_string()
                        } else {
                            caldav::host(&c.calendar_url)
                        }
                    ),
                });
                let line = if status.busy {
                    t("Syncing…").to_string()
                } else if let Some(at) = status.last_sync {
                    tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))
                } else {
                    t("Waiting to sync.").to_string()
                };
                let what = match Kind::of(c) {
                    Kind::Event => tn!("{n} task in the calendar", "{n} tasks in the calendar", c.links.len() as i64),
                    Kind::Todo => tn!("{n} task in the to-do list", "{n} tasks in the to-do list", c.links.len() as i64),
                };
                super::widgets::link_label(ui, muted(&format!("{line} {what}.")));
                let oauth = google_auth(c).is_some();
                let signin = !oauth && status.error.as_deref() == Some(t("The server refused the user name or password."));
                let google_out = oauth && status.error.as_deref() == Some(google::expired_text());
                if let Some(e) = &status.error {
                    let e = if signin && service == Service::Google {
                        t("Google refused the app password. Check that 2-Step Verification is on and make a new app password at myaccount.google.com/apppasswords. If your account cannot use app passwords (work or school accounts often can't), sync this view to a live .ics file instead.")
                    } else {
                        e.as_str()
                    };
                    super::widgets::link_label(ui, egui::RichText::new(e).color(p.accent_text));
                }
                ui.horizontal(|ui| {
                    if ui.button(t("Sync now")).clicked() {
                        if let Some((_, s)) = self.caldav.iter().find(|(i, _)| *i == c.id) {
                            s.poke();
                        }
                        if let Some(f) = self.live_files.get_mut(&c.id) {
                            f.poke = true;
                        }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if service == Service::File && ui.button(t("Show the file")).clicked() {
                        let path = std::path::PathBuf::from(&c.calendar_url);
                        if let Some(dir) = path.parent() {
                            let _ = open::that(dir);
                        }
                    }
                    if ui.button(t("Stop")).on_hover_text(t("Stopping leaves the calendar as it is.")).clicked() {
                        stop = Some(c.id.clone());
                    }
                    if google_out {
                        let busy = self.caldav_ui.google_signing.as_ref().is_some_and(|s| s.sync == c.id);
                        if busy {
                            ui.spinner();
                        } else if ui.button(t("Sign in with Google again")).clicked() {
                            resign = Some(c.clone());
                        }
                    }
                });
                if signin {
                    let mut apply = false;
                    ui.horizontal(|ui| {
                        ui.label(t("App password"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.caldav_ui.password)
                                .password(true)
                                .desired_width(200.0)
                                .id(Id::unique(("caldav-pass-fix", &c.id))),
                        );
                        apply = ui.button(t("Use this password")).clicked();
                    });
                    if apply && !self.caldav_ui.password.is_empty() {
                        let pass = std::mem::take(&mut self.caldav_ui.password);
                        for s in self.data.settings.calendar_syncs.iter_mut() {
                            if s.server == c.server && s.user == c.user {
                                s.password = pass.clone();
                            }
                        }
                        self.settings_changed();
                    }
                }
            });
        }
        if let Some(id) = stop {
            self.caldav_stop(&id);
        }
        if let Some(c) = resign {
            self.google_sign_in(&c.id, c.google_client_id, c.google_client_secret, c.user);
        }
        if syncs.iter().any(|c| c.enabled) {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t("Sync another view")).font(theme::semi(13.0)));
        }

        // A new sync.
        let waiting = self.caldav_ui.waiting.is_some();
        let mut find = false;
        let mut view = self.caldav_ui.view.clone();
        let mut choose_file = false;
        egui::Grid::new("settings-caldav")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Calendar view"));
                self.caldav_view_combo(ui, &mut view);
                ui.end_row();
                ui.label(t("Sync with"));
                ui.horizontal_wrapped(|ui| {
                    for service in Service::ALL {
                        if ui.radio(self.caldav_ui.service == service, service.name()).clicked()
                            && self.caldav_ui.service != service
                        {
                            self.caldav_ui.service = service;
                            self.caldav_ui.server = service.address().into();
                            self.caldav_ui.found = None;
                            self.caldav_ui.error = None;
                        }
                    }
                });
                ui.end_row();
                let service = self.caldav_ui.service;
                match service {
                    Service::File => {
                        ui.label(t("File"));
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(if self.caldav_ui.file.is_empty() {
                                    t("None yet").to_string()
                                } else {
                                    self.caldav_ui.file.clone()
                                });
                                choose_file = ui.button(t("Choose file…")).clicked();
                            });
                            super::widgets::link_label(ui, muted(service.help()));
                        });
                        ui.end_row();
                    }
                    Service::Google => {
                        ui.label(t("Sign in"));
                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                let mut oauth = self.caldav_ui.google_oauth;
                                ui.radio_value(&mut oauth, true, t("Sign in with Google"));
                                ui.radio_value(&mut oauth, false, t("App password (Google's older address)"));
                                if oauth != self.caldav_ui.google_oauth {
                                    self.caldav_ui.google_oauth = oauth;
                                    self.caldav_ui.found = None;
                                    self.caldav_ui.error = None;
                                }
                            });
                            super::widgets::link_label(ui, muted(if self.caldav_ui.google_oauth {
                                service.help()
                            } else {
                                t("Your Gmail address and an app password, made at myaccount.google.com/apppasswords with 2-Step Verification on. Google calls this address deprecated and may refuse app passwords; work and school accounts usually can't use them.")
                            }));
                        });
                        ui.end_row();
                        if self.caldav_ui.google_oauth {
                            let built_in = google::has_built_in();
                            ui.label(t("Client ID"));
                            ui.vertical(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.caldav_ui.google_client_id)
                                        .hint_text(if built_in { t("Optional: Dolisty's own is used") } else { "123-abc.apps.googleusercontent.com" })
                                        .desired_width(360.0)
                                        .id(Id::unique("caldav-google-client")),
                                );
                                if !self.caldav_ui.google_client_id.trim().is_empty()
                                    && !google::client_id_ok(&self.caldav_ui.google_client_id)
                                {
                                    super::widgets::link_label(ui, egui::RichText::new(t("That does not look like a client ID: it ends in .apps.googleusercontent.com.")).color(p.accent_text));
                                }
                            });
                            ui.end_row();
                            ui.label(t("Client secret"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.caldav_ui.google_client_secret)
                                    .password(true)
                                    .desired_width(360.0)
                                    .id(Id::unique("caldav-google-secret")),
                            );
                            ui.end_row();
                            ui.label("");
                            ui.vertical(|ui| {
                                let open = self.caldav_ui.google_steps_open;
                                if ui.link(if open { t("Hide the steps") } else { t("How to get a client ID (once, about five minutes)") }).clicked() {
                                    self.caldav_ui.google_steps_open = !open;
                                }
                                if self.caldav_ui.google_steps_open {
                                    for step in google_steps() {
                                        super::widgets::link_label(ui, muted(&step));
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        ui.hyperlink_to(t("Google Cloud console"), "https://console.cloud.google.com/projectcreate");
                                        ui.hyperlink_to(t("CalDAV API"), "https://console.cloud.google.com/apis/library/caldav.googleapis.com");
                                        ui.hyperlink_to(t("Clients"), "https://console.cloud.google.com/auth/clients");
                                        ui.hyperlink_to(t("Audience"), "https://console.cloud.google.com/auth/audience");
                                    });
                                }
                            });
                            ui.end_row();
                            ui.label(t("Google account"));
                            ui.vertical(|ui| {
                                let signing = self.caldav_ui.google_signing.as_ref().is_some_and(|s| s.sync.is_empty());
                                ui.horizontal_wrapped(|ui| {
                                    if signing {
                                        ui.spinner();
                                        ui.label(t("Finish signing in in your browser…"));
                                        if ui.button(t("Cancel")).clicked() {
                                            if let Some(s) = self.caldav_ui.google_signing.take() {
                                                s.cancel.store(true, Ordering::Relaxed);
                                            }
                                        }
                                    } else {
                                        let can = google::client_id_ok(&self.caldav_ui.google_client_id)
                                            && (!self.caldav_ui.google_client_id.trim().is_empty()
                                                || built_in);
                                        let label = if self.caldav_ui.google_signed.is_some() {
                                            t("Sign in with another account")
                                        } else {
                                            t("Sign in with Google")
                                        };
                                        if ui.add_enabled(can && !waiting, egui::Button::new(label)).clicked() {
                                            let (id, secret, hint) = (
                                                self.caldav_ui.google_client_id.clone(),
                                                self.caldav_ui.google_client_secret.clone(),
                                                self.caldav_ui.user.clone(),
                                            );
                                            self.google_sign_in("", id, secret, hint);
                                        }
                                        if self.caldav_ui.google_signed.is_some() {
                                            ui.label(tf!("Signed in as {user}.", user = self.caldav_ui.user));
                                        }
                                    }
                                });
                                if self.caldav_ui.google_signed.is_none() {
                                    let prev = self
                                        .data
                                        .settings
                                        .calendar_syncs
                                        .iter()
                                        .find(|s| google_auth(s).is_some())
                                        .map(|s| s.user.clone());
                                    if let Some(user) = prev.filter(|u| *u != self.caldav_ui.user) {
                                        if ui.link(tf!("Or use {user}, signed in already", user = user)).clicked() {
                                            self.caldav_ui.user = user;
                                            self.caldav_ui.found = None;
                                        }
                                    }
                                }
                            });
                            ui.end_row();
                        } else {
                            ui.label(t("Gmail address"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.caldav_ui.user)
                                    .hint_text("name@gmail.com")
                                    .desired_width(260.0)
                                    .id(Id::unique("caldav-user")),
                            );
                            ui.end_row();
                            ui.label(t("App password"));
                            let pass = ui.add(
                                egui::TextEdit::singleline(&mut self.caldav_ui.password)
                                    .password(true)
                                    .desired_width(260.0)
                                    .id(Id::unique("caldav-pass")),
                            );
                            find |= pass.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            ui.end_row();
                        }
                        ui.label(t("Other calendars"));
                        ui.vertical(|ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.caldav_ui.google_calendar)
                                    .hint_text(t("Calendar IDs, one per line"))
                                    .desired_rows(2)
                                    .desired_width(360.0)
                                    .id(Id::unique("caldav-google-calendar")),
                            );
                            super::widgets::link_label(ui, muted(t("Your main calendar is found by itself. For others, tick them at calendar.google.com/calendar/u/0/syncselect and paste their IDs here (Google Calendar → Settings → the calendar → Integrate calendar → Calendar ID).")));
                            ui.horizontal(|ui| {
                                if !self.caldav_ui.google_oauth {
                                    ui.hyperlink_to(t("Make an app password"), "https://myaccount.google.com/apppasswords");
                                }
                                ui.hyperlink_to(t("Choose calendars to sync"), "https://calendar.google.com/calendar/u/0/syncselect");
                            });
                        });
                        ui.end_row();
                    }
                    _ => {
                        ui.label(t("Server address"));
                        ui.vertical(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.caldav_ui.server)
                                    .hint_text("https://cloud.example.com/remote.php/dav")
                                    .desired_width(360.0)
                                    .id(Id::unique("caldav-server")),
                            );
                            super::widgets::link_label(ui, muted(service.help()));
                        });
                        ui.end_row();
                        ui.label(t("User name"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.caldav_ui.user)
                                .desired_width(240.0)
                                .id(Id::unique("caldav-user")),
                        );
                        ui.end_row();
                        ui.label(t("App password"));
                        let pass = ui.add(
                            egui::TextEdit::singleline(&mut self.caldav_ui.password)
                                .password(true)
                                .desired_width(240.0)
                                .id(Id::unique("caldav-pass")),
                        );
                        find |= pass.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.end_row();
                    }
                }
            });
        self.caldav_ui.view = view;
        let service = self.caldav_ui.service;

        if service == Service::File {
            #[cfg(not(target_arch = "wasm32"))]
            if choose_file {
                let name: String = self
                    .view_name(&self.caldav_ui.view)
                    .chars()
                    .map(|c| {
                        if c.is_alphanumeric() || c == '-' || c == ' ' {
                            c
                        } else {
                            '-'
                        }
                    })
                    .collect();
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("Dolisty {}.ics", name.trim()))
                    .add_filter(t("Calendar"), &["ics"])
                    .save_file()
                {
                    self.caldav_ui.file = path.display().to_string();
                }
            }
            let _ = choose_file;
            let mut kind = self.caldav_ui.kind;
            ui.horizontal(|ui| {
                ui.radio_value(&mut kind, Kind::Event, t("Events in the calendar"));
                ui.radio_value(&mut kind, Kind::Todo, t("To-dos, with their tick"));
            });
            self.caldav_ui.kind = kind;
            ui.add_space(4.0);
            if ui
                .add_enabled(
                    !self.caldav_ui.file.is_empty(),
                    egui::Button::new(t("Start calendar sync")),
                )
                .clicked()
            {
                let view = self.caldav_ui.view.clone();
                let file = self.caldav_ui.file.clone();
                self.live_file_start(&view, file, kind);
            }
            return;
        }

        let ready = !waiting
            && match service {
                Service::Google if self.caldav_ui.google_oauth => {
                    self.caldav_ui.user.contains('@')
                        && self
                            .google_sign_in_for(self.caldav_ui.user.trim())
                            .is_some()
                }
                Service::Google => self.caldav_ui.user.contains('@'),
                _ => !self.caldav_ui.server.trim().is_empty(),
            };
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            find |= ui
                .add_enabled(ready, egui::Button::new(t("Find calendars")))
                .clicked();
            if waiting {
                ui.spinner();
            }
        });
        if find && ready {
            self.caldav_find();
        }
        if let Some(e) = &self.caldav_ui.error {
            let e = if service == Service::Google
                && !self.caldav_ui.google_oauth
                && e == t("The server refused the user name or password.")
            {
                t("Google refused the app password. Check that 2-Step Verification is on and make a new app password at myaccount.google.com/apppasswords. If your account cannot use app passwords (work or school accounts often can't), sync this view to a live .ics file instead.")
            } else {
                e.as_str()
            };
            super::widgets::link_label(ui, egui::RichText::new(e).color(p.accent_text));
        }

        let Some(found) = self.caldav_ui.found.clone() else {
            return;
        };
        ui.add_space(6.0);
        let mut make = None;
        let mut start = None;
        let mut picked = false;
        let mut kind = self.caldav_ui.kind;
        let mut only_dated = self.caldav_ui.only_dated;
        egui::Grid::new("settings-caldav-pick")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Calendar"));
                ui.vertical(|ui| {
                    if found.calendars.is_empty() {
                        super::widgets::link_label(ui, muted(t("This account has no calendar Dolisty can write to yet.")));
                    }
                    for (i, cal) in found.calendars.iter().enumerate() {
                        let holds = match (cal.events, cal.todos) {
                            (true, true) => t("events and to-dos"),
                            (true, false) => t("events"),
                            _ => t("to-dos"),
                        };
                        if ui
                            .radio(self.caldav_ui.chosen == i, format!("{}  ({holds})", cal.name))
                            .clicked()
                        {
                            self.caldav_ui.chosen = i;
                            picked = true;
                        }
                    }
                    if let Some(home) = found.home.as_ref().filter(|_| service != Service::Google) {
                        if ui
                            .add_enabled(!waiting, egui::Button::new(t("Make a new Dolisty calendar")))
                            .clicked()
                        {
                            make = Some(home.clone());
                        }
                    }
                });
                ui.end_row();
                let cal = found.calendars.get(self.caldav_ui.chosen);
                ui.label(t("Show tasks as"));
                ui.vertical(|ui| {
                    if service == Service::Google {
                        kind = Kind::Event;
                        ui.label(t("Events in the calendar"));
                        super::widgets::link_label(ui, muted(t("Google Calendar keeps all-day, timed and multi-day events, not to-dos.")));
                        return;
                    }
                    ui.add_enabled_ui(cal.is_some_and(|c| c.events), |ui| {
                        ui.radio_value(&mut kind, Kind::Event, t("Events in the calendar"));
                    });
                    super::widgets::link_label(ui, muted(t("For Apple, Google, Outlook and other calendars. Ticking a task off takes it out of the calendar.")));
                    ui.add_enabled_ui(cal.is_some_and(|c| c.todos), |ui| {
                        ui.radio_value(&mut kind, Kind::Todo, t("To-dos, with their tick"));
                    });
                    super::widgets::link_label(ui, muted(t("For Nextcloud Tasks, Thunderbird, Tasks.org, Fantastical and others. To-dos made there come here too.")));
                    if kind == Kind::Todo {
                        ui.checkbox(&mut only_dated, t("Only tasks with a date"));
                    }
                });
                ui.end_row();
            });
        self.caldav_ui.kind = kind;
        self.caldav_ui.only_dated = only_dated;
        if picked {
            self.caldav_fit_kind();
        }
        ui.add_space(4.0);
        if let Some(cal) = found.calendars.get(self.caldav_ui.chosen) {
            let fits = match self.caldav_ui.kind {
                Kind::Event => cal.events,
                Kind::Todo => cal.todos,
            };
            if ui
                .add_enabled(
                    fits && !waiting,
                    egui::Button::new(t("Start calendar sync")),
                )
                .clicked()
            {
                start = Some(cal.clone());
            }
        }
        let mut to_projects = false;
        if service == Service::Google && !found.calendars.is_empty() {
            to_projects = self.google_map_ui(ui, &found.calendars);
        }
        super::widgets::link_label(ui, muted(t("Tasks already in the calendar are matched, not doubled. The sign-in stays on this computer.")));
        if to_projects {
            self.google_start_map(&found.calendars);
            return;
        }
        if let Some(home) = make {
            self.caldav_make(home);
        }
        if let Some(cal) = start {
            self.caldav_start(cal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services() {
        assert_eq!(Service::of("google"), Service::Google);
        assert_eq!(Service::of(""), Service::Other);
        assert_eq!(Service::of("file"), Service::File);
    }

    #[test]
    fn google_sign_in_of_a_sync() {
        let mut c = CalDavSettings {
            service: "google".into(),
            google_client_id: "x.apps.googleusercontent.com".into(),
            ..CalDavSettings::default()
        };
        assert_eq!(google_auth(&c), None);
        c.google_refresh_token = "1//r".into();
        assert_eq!(google_auth(&c).unwrap().refresh_token, "1//r");
        c.service = String::new();
        assert_eq!(google_auth(&c), None);
    }
}
