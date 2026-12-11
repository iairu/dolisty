//! Settings → Calendar sync: signing in to a CalDAV account, picking the
//! calendar, and taking in what changed there (see `crate::cloud::caldav`
//! and `crate::core::caldav`).
//!
//! Not in the web app: calendar servers do not let web pages talk to them.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

use super::app::App;
use super::pages::heading;
use super::theme;
use crate::cloud::caldav::{self, Account, Calendar, Found};
use crate::core::caldav::{self as plan, Kind};
use crate::core::model::CalDavSettings;
use crate::i18n::{mark, t, tf, tn};
use eframe::egui::{self, vec2, Id, Ui};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// Services with a known address, and what to sign in with.
const SERVICES: &[(&str, &str, &str)] = &[
    (
        "iCloud",
        "https://caldav.icloud.com",
        mark("Your Apple Account email and an app-specific password, made at account.apple.com under Sign-In and Security."),
    ),
    (
        "Fastmail",
        "https://caldav.fastmail.com",
        mark("Your Fastmail address and an app password with calendar access, made under Settings → Privacy & Security."),
    ),
    (
        "Nextcloud",
        "",
        mark("Your server's address, such as https://cloud.example.com/remote.php/dav, and an app password made under Settings → Security."),
    ),
    (
        "Other",
        "",
        mark("The CalDAV address of your server (Radicale, Baïkal, Synology, mailbox.org, Zoho…) or of one calendar, and its user name and password."),
    ),
];

enum Answer {
    Found(Found),
    Made(Calendar),
}

/// What the calendar sync section is in the middle of.
pub struct CalDavUi {
    pub service: usize,
    pub server: String,
    pub user: String,
    pub password: String,
    pub found: Option<Found>,
    pub chosen: usize,
    pub kind: Kind,
    pub project_id: String,
    pub only_dated: bool,
    waiting: Option<Receiver<Result<Answer, String>>>,
    pub error: Option<String>,
}

impl Default for CalDavUi {
    fn default() -> Self {
        CalDavUi {
            service: 0,
            server: SERVICES[0].1.into(),
            user: String::new(),
            password: String::new(),
            found: None,
            chosen: 0,
            kind: Kind::Event,
            project_id: String::new(),
            only_dated: true,
            waiting: None,
            error: None,
        }
    }
}

impl App {
    /// The calendar sync settings as the sync needs them, or `None` when off.
    pub(crate) fn wanted_caldav(&self) -> Option<caldav::Config> {
        let c = &self.data.settings.caldav;
        if !c.enabled || c.calendar_url.trim().is_empty() || crate::WEB {
            return None;
        }
        Some(caldav::Config {
            account: Account {
                server: c.server.clone(),
                user: c.user.clone(),
                password: c.password.clone(),
            },
            calendar_url: c.calendar_url.clone(),
            calendar_name: c.calendar_name.clone(),
            kind: Kind::of(c),
        })
    }

    /// Once per frame: start or stop calendar sync, take in what it read,
    /// and finish a search for calendars.
    pub(crate) fn caldav_tick(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.caldav_ui.waiting {
            if let Ok(answer) = rx.try_recv() {
                self.caldav_ui.waiting = None;
                match answer {
                    Ok(Answer::Found(found)) => {
                        self.caldav_ui.chosen = 0;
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
        let want = self.wanted_caldav();
        if want.as_ref() != self.caldav.as_ref().map(|s| &s.config) {
            self.caldav = None;
            if let Some(config) = want {
                let wake = ctx.clone();
                self.caldav = Some(caldav::Sync::start(
                    config,
                    plan::snapshot(&self.data),
                    move || wake.request_repaint(),
                ));
            } else if !self.caldav_events.is_empty() {
                self.caldav_events.clear();
                self.read_calendars(false);
            }
        }
        let outcome = self.caldav.as_ref().and_then(|s| s.take());
        if let Some(outcome) = outcome {
            self.caldav_take_in(outcome);
        }
        if self.caldav.is_some() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    /// Bring a round's changes into the tasks.
    fn caldav_take_in(&mut self, outcome: caldav::Outcome) {
        let before_links = self.data.settings.caldav.links.clone();
        if !outcome.steps.is_empty() {
            self.checkpoint(t("Calendar sync"));
        }
        let now = self.now();
        let changed = plan::take_in(
            &mut self.data,
            outcome.steps,
            outcome.links,
            &outcome.based_on,
            now,
        );
        if let Some(sync) = &self.caldav {
            sync.taken_in(plan::snapshot(&self.data));
        }
        if let Some(events) = outcome.events {
            self.caldav_events = events;
            self.read_calendars(false);
        }
        if changed > 0 || self.data.settings.caldav.links != before_links {
            if changed > 0 {
                self.touch();
            }
            self.save_now();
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

    fn caldav_account(&self) -> Account {
        Account {
            server: self.caldav_ui.server.trim().to_string(),
            user: self.caldav_ui.user.trim().to_string(),
            password: self.caldav_ui.password.clone(),
        }
    }

    fn caldav_find(&mut self) {
        let (tx, rx) = channel();
        self.caldav_ui.waiting = Some(rx);
        self.caldav_ui.error = None;
        self.caldav_ui.found = None;
        let account = self.caldav_account();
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
        let ui = &self.caldav_ui;
        self.data.settings.caldav = CalDavSettings {
            enabled: true,
            server: ui.server.trim().to_string(),
            user: ui.user.trim().to_string(),
            password: ui.password.clone(),
            calendar_url: cal.url,
            calendar_name: cal.name,
            kind: match ui.kind {
                Kind::Event => "event".into(),
                Kind::Todo => "todo".into(),
            },
            project_id: ui.project_id.clone(),
            only_dated: ui.only_dated || ui.kind == Kind::Event,
            links: Vec::new(),
        };
        self.caldav_ui.password.clear();
        self.caldav_ui.found = None;
        self.settings_changed();
        self.toast(t("Calendar sync is on."));
    }

    fn caldav_stop(&mut self) {
        let c = &mut self.data.settings.caldav;
        c.enabled = false;
        c.password.clear();
        c.links.clear();
        self.caldav = None;
        self.caldav_ui.server = c.server.clone();
        self.caldav_ui.user = c.user.clone();
        self.caldav_events.clear();
        self.read_calendars(false);
        self.settings_changed();
    }

    /// Which tasks go to the calendar: a project, and whether undated ones too.
    fn caldav_scope(&mut self, ui: &mut Ui, project_id: &mut String, only_dated: &mut bool, kind: Kind) -> bool {
        let mut changed = false;
        let mut projects: Vec<(String, String)> = self
            .data
            .projects
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        projects.sort_by_key(|(_, n)| n.to_lowercase());
        let shown = if project_id.is_empty() {
            t("Every project").to_string()
        } else {
            self.data.project_name(Some(project_id))
        };
        ui.label(t("Tasks to sync"));
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt("caldav-project")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    changed |= ui
                        .selectable_value(project_id, String::new(), t("Every project"))
                        .changed();
                    for (id, name) in projects {
                        changed |= ui.selectable_value(project_id, id, name).changed();
                    }
                });
            if kind == Kind::Todo {
                changed |= ui
                    .checkbox(only_dated, t("Only tasks with a date"))
                    .changed();
            }
        });
        ui.end_row();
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
        ui.label(muted(t("Two-way sync with your calendar on iCloud, Fastmail, Nextcloud or any CalDAV server. Tasks show in the calendar, and moving, renaming, ticking off or deleting them there changes them here too. Dolisty talks to the server itself: there is no Dolisty server and no account.")));
        ui.add_space(4.0);

        let c = self.data.settings.caldav.clone();
        if c.enabled {
            let status = self.caldav.as_ref().map(|s| s.status()).unwrap_or_default();
            ui.label(tf!(
                "Syncing with {calendar} on {server}.",
                calendar = c.calendar_name,
                server = caldav::host(&c.calendar_url)
            ));
            let line = if status.busy {
                t("Syncing…").to_string()
            } else if let Some(at) = status.last_sync {
                tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))
            } else {
                t("Waiting to sync.").to_string()
            };
            let what = match Kind::of(&c) {
                Kind::Event => tn!("{n} task in the calendar", "{n} tasks in the calendar", c.links.len() as i64),
                Kind::Todo => tn!("{n} task in the to-do list", "{n} tasks in the to-do list", c.links.len() as i64),
            };
            ui.label(muted(&format!("{line} {what}.")));
            if let Some(e) = &status.error {
                ui.label(egui::RichText::new(e).color(p.accent_text));
            }
            let mut project_id = c.project_id.clone();
            let mut only_dated = c.only_dated;
            let kind = Kind::of(&c);
            egui::Grid::new("settings-caldav-on")
                .num_columns(2)
                .spacing(vec2(24.0, 10.0))
                .show(ui, |ui| {
                    ui.label(t("Shown as"));
                    ui.label(match kind {
                        Kind::Event => t("Events in the calendar"),
                        Kind::Todo => t("To-dos, with their tick"),
                    });
                    ui.end_row();
                    if self.caldav_scope(ui, &mut project_id, &mut only_dated, kind) {
                        self.data.settings.caldav.project_id = project_id;
                        self.data.settings.caldav.only_dated = only_dated;
                        self.settings_changed();
                    }
                });
            let mut stop = false;
            ui.horizontal(|ui| {
                if ui.button(t("Sync now")).clicked() {
                    if let Some(s) = &self.caldav {
                        s.poke();
                    }
                }
                stop = ui.button(t("Stop calendar sync")).clicked();
            });
            ui.label(muted(t("Stopping leaves the calendar as it is.")));
            if status.error.as_deref() == Some(t("The server refused the user name or password.")) {
                let mut apply = false;
                ui.horizontal(|ui| {
                    ui.label(t("App password"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.caldav_ui.password)
                            .password(true)
                            .desired_width(240.0)
                            .id(Id::unique("caldav-pass-fix")),
                    );
                    apply = ui.button(t("Use this password")).clicked();
                });
                if apply && !self.caldav_ui.password.is_empty() {
                    self.data.settings.caldav.password = std::mem::take(&mut self.caldav_ui.password);
                    self.settings_changed();
                }
            }
            if stop {
                self.caldav_stop();
            }
            return;
        }

        let waiting = self.caldav_ui.waiting.is_some();
        let mut find = false;
        egui::Grid::new("settings-caldav")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Service"));
                ui.horizontal_wrapped(|ui| {
                    for (i, (name, address, _)) in SERVICES.iter().enumerate() {
                        let label = if *name == "Other" { t("Other") } else { name };
                        if ui.radio(self.caldav_ui.service == i, label).clicked() && self.caldav_ui.service != i {
                            self.caldav_ui.service = i;
                            self.caldav_ui.server = address.to_string();
                            self.caldav_ui.found = None;
                        }
                    }
                });
                ui.end_row();
                ui.label(t("Server address"));
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.caldav_ui.server)
                            .hint_text("https://cloud.example.com/remote.php/dav")
                            .desired_width(360.0)
                            .id(Id::unique("caldav-server")),
                    );
                    ui.label(muted(t(SERVICES[self.caldav_ui.service.min(SERVICES.len() - 1)].2)));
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
            });
        let ready = !self.caldav_ui.server.trim().is_empty() && !waiting;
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
            ui.label(egui::RichText::new(e).color(p.accent_text));
        }

        let Some(found) = self.caldav_ui.found.clone() else {
            return;
        };
        ui.add_space(6.0);
        let mut make = None;
        let mut start = None;
        let mut picked = false;
        let mut kind = self.caldav_ui.kind;
        let mut project_id = self.caldav_ui.project_id.clone();
        let mut only_dated = self.caldav_ui.only_dated;
        egui::Grid::new("settings-caldav-pick")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Calendar"));
                ui.vertical(|ui| {
                    if found.calendars.is_empty() {
                        ui.label(muted(t("This account has no calendar Dolisty can write to yet.")));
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
                    if let Some(home) = &found.home {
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
                    ui.add_enabled_ui(cal.is_some_and(|c| c.events), |ui| {
                        ui.radio_value(&mut kind, Kind::Event, t("Events in the calendar"));
                    });
                    ui.label(muted(t("For Apple, Google, Outlook and other calendars. Ticking a task off takes it out of the calendar.")));
                    ui.add_enabled_ui(cal.is_some_and(|c| c.todos), |ui| {
                        ui.radio_value(&mut kind, Kind::Todo, t("To-dos, with their tick"));
                    });
                    ui.label(muted(t("For Nextcloud Tasks, Thunderbird, Tasks.org, Fantastical and others. To-dos made there come here too.")));
                });
                ui.end_row();
                self.caldav_scope(ui, &mut project_id, &mut only_dated, kind);
            });
        self.caldav_ui.kind = kind;
        self.caldav_ui.project_id = project_id;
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
                .add_enabled(fits && !waiting, egui::Button::new(t("Start calendar sync")))
                .clicked()
            {
                start = Some(cal.clone());
            }
        }
        ui.label(muted(t("Tasks already in the calendar are matched, not doubled. The sign-in stays on this computer.")));
        if let Some(home) = make {
            self.caldav_make(home);
        }
        if let Some(cal) = start {
            self.caldav_start(cal);
        }
    }
}
