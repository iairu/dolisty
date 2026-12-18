//! Calendar sync on the phones: views kept in step with Google Calendar,
//! iCloud, Fastmail, Nextcloud or any CalDAV calendar, both ways. The same
//! code as the desktop's Settings → Calendar sync (`dolisty::cloud::calsync`
//! and `dolisty::core::caldav`); like network and cloud sync it runs while
//! the app is on screen, and edits made meanwhile go out the next time.

use super::*;
use dolisty::cloud::caldav::{self as dav, Calendar, Found};
use dolisty::cloud::calsync::{self, Service};
use dolisty::core::caldav::Kind;

/// A calendar sync in Settings.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CalendarSyncInfo {
    pub id: String,
    pub enabled: bool,
    /// `google`, `icloud`, `fastmail`, `nextcloud`, empty for another
    /// CalDAV server, `file` for a desktop's live .ics file (not run here).
    pub service: String,
    /// "Google Calendar", "iCloud"…
    pub service_name: String,
    pub user: String,
    pub calendar_name: String,
    /// `event` or `todo`.
    pub kind: String,
    /// The view whose tasks go to the calendar (`upcoming`, `project:<id>`…,
    /// empty for every task) and its name.
    pub view: String,
    pub view_name: String,
    pub only_dated: bool,
    /// Running on this phone now.
    pub running: bool,
    pub busy: bool,
    pub linked: u32,
    /// "Last synced at 14:02." and what the last round moved.
    pub last_sync: Option<String>,
    pub error: Option<String>,
}

/// A calendar found in an account.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CalendarChoice {
    pub url: String,
    pub name: String,
    pub events: bool,
    pub todos: bool,
    /// Another sync already uses it.
    pub taken: bool,
}

/// What signing in found.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CalendarFound {
    pub calendars: Vec<CalendarChoice>,
    /// Where a new calendar can be made; empty when the server says not.
    pub home: String,
    pub error: Option<String>,
}

/// A view that can sync, for the picker.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct SyncView {
    pub id: String,
    pub name: String,
}

/// A calendar service, for the picker.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CalendarService {
    pub id: String,
    pub name: String,
    /// The server address to fill in, empty when the person types one.
    pub address: String,
    /// How to sign in.
    pub help: String,
}

/// The calendar-wide settings.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct CalendarSyncOptions {
    /// Events become tasks, and every dated task is an event.
    pub events_as_tasks: bool,
    pub days_back: u32,
    pub days_ahead: u32,
    /// Seconds edits wait before they go out.
    pub send_delay: u32,
}

fn service_of(id: &str) -> Service {
    match id {
        "" | "other" => Service::Other,
        id => Service::of(id),
    }
}

impl State {
    /// The name of a view, as the lists show it; "Every task" for none.
    pub(crate) fn sync_view_name(&self, id: &str) -> String {
        match View::from_sync_id(id) {
            None => text("Every task").into(),
            Some(View::Inbox) => text("Inbox").into(),
            Some(View::Today) => text("Today").into(),
            Some(View::Upcoming) => text("Upcoming").into(),
            Some(View::Someday) => text("Someday").into(),
            Some(View::Project(p)) => self.data.project_name(Some(&p)),
            Some(View::Tag(tag)) => format!("@{tag}"),
            Some(View::Search(q)) => tf!("Search: {query}", query = q),
            Some(View::Filter(f)) => self
                .data
                .filters
                .iter()
                .find(|x| x.id == f)
                .map(|x| x.name.clone())
                .unwrap_or_else(|| text("Filter").into()),
        }
    }

    /// Start or stop the calendar syncs, and take in what they brought.
    /// Returns whether tasks changed.
    pub(crate) fn calendar_tick(&mut self) -> bool {
        let now = Local::now().naive_local();
        self.calendar
            .run(&self.data, now.date(), self.active, Arc::new(|| {}));
        if self.calendar.is_empty() {
            return false;
        }
        let took = self.calendar.take_in(&mut self.data, now);
        if took.tasks > 0 {
            self.tracker.stamp(&mut self.data);
            if let Some(sync) = &mut self.sync {
                sync.publish(&self.data);
            }
            if let Some(cloud) = &mut self.cloud {
                cloud.publish(&self.data);
            }
            self.shares.publish(&self.data);
        }
        if took.tasks > 0 || took.links {
            if let Err(e) = self.store.save(&self.data) {
                self.note = Some(tf!("Could not save: {error}", error = e));
            }
        }
        took.tasks > 0 || took.events
    }

    /// The password to sign in with: the one typed, or the one a sync with
    /// the same account already has.
    fn calendar_password(&self, service: Service, server: &str, user: &str, typed: &str) -> String {
        if !typed.is_empty() {
            return typed.to_string();
        }
        self.data
            .settings
            .calendar_syncs
            .iter()
            .find(|s| {
                s.user == user.trim()
                    && !s.password.is_empty()
                    && (s.server == server || (service == Service::Google && s.service == "google"))
            })
            .map(|s| s.password.clone())
            .unwrap_or_default()
    }

    fn calendar_account(
        &self,
        service: &str,
        server: &str,
        user: &str,
        password: &str,
    ) -> (Service, dav::Account) {
        let service = service_of(service);
        // Google: the sign-in of a sync of the same account (made in the
        // desktop app and brought here by cloud sync), else an app password
        // for Google's legacy address.
        let google = (service == Service::Google)
            .then(|| calsync::google_auth_of(&self.data, user))
            .flatten();
        let mut account = calsync::account_for(service, server, user, "", google);
        if account.google.is_none() {
            account.password = self.calendar_password(service, &account.server, user, password);
        }
        (service, account)
    }

    fn calendar_taken(&self, url: &str) -> bool {
        let url = dav::canonical(url);
        self.data
            .settings
            .calendar_syncs
            .iter()
            .any(|s| dav::canonical(&s.calendar_url) == url)
    }
}

#[uniffi::export]
impl Dolisty {
    // -- Calendar sync ------------------------------------------------------

    /// The calendar syncs in Settings, with how each is doing.
    pub fn calendar_syncs(&self) -> Vec<CalendarSyncInfo> {
        let s = self.lock();
        s.data
            .settings
            .calendar_syncs
            .iter()
            .map(|c| {
                let status = s.calendar.status(&c.id);
                let running = s.calendar.running(&c.id);
                CalendarSyncInfo {
                    id: c.id.clone(),
                    enabled: c.enabled,
                    service: c.service.clone(),
                    service_name: Service::of(&c.service).name().to_string(),
                    user: c.user.clone(),
                    calendar_name: if c.service == "file" {
                        c.calendar_url.clone()
                    } else {
                        c.calendar_name.clone()
                    },
                    kind: c.kind.clone(),
                    view: c.view.clone(),
                    view_name: s.sync_view_name(&c.view),
                    only_dated: c.only_dated,
                    running,
                    busy: status.busy,
                    linked: if running {
                        status.linked
                    } else {
                        c.links.len()
                    } as u32,
                    last_sync: status
                        .last_sync
                        .map(|at| tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))),
                    error: status.error,
                }
            })
            .collect()
    }

    /// The services a view can sync with (a live .ics file is the
    /// desktop's own).
    pub fn calendar_services(&self) -> Vec<CalendarService> {
        Service::ALL
            .into_iter()
            .filter(|s| *s != Service::File)
            .map(|s| CalendarService {
                id: if s == Service::Other { "other".into() } else { s.id().into() },
                name: s.name().into(),
                address: s.address().into(),
                help: if s == Service::Google {
                    text("Your Gmail address. Signing in with Google happens in the desktop app (Settings → Calendar sync); with cloud sync on, that sign-in comes to this phone too and is used here. Without it, Google's older address takes an app password, which Google may refuse.").into()
                } else {
                    text(s.help()).into()
                },
            })
            .collect()
    }

    /// The views that can sync: every task, the smart lists, projects,
    /// filters and tags.
    pub fn calendar_views(&self) -> Vec<SyncView> {
        let s = self.lock();
        let mut ids: Vec<String> = ["", "upcoming", "today", "inbox", "someday"]
            .into_iter()
            .map(String::from)
            .collect();
        let mut projects: Vec<(String, String)> = s
            .data
            .projects
            .iter()
            .map(|p| (p.name.to_lowercase(), View::Project(p.id.clone()).sync_id()))
            .collect();
        projects.sort();
        ids.extend(projects.into_iter().map(|(_, id)| id));
        ids.extend(
            s.data
                .filters
                .iter()
                .map(|f| View::Filter(f.id.clone()).sync_id()),
        );
        ids.extend(
            s.data
                .tags()
                .into_iter()
                .map(|(tag, _)| View::Tag(tag).sync_id()),
        );
        ids.into_iter()
            .map(|id| SyncView {
                name: s.sync_view_name(&id),
                id,
            })
            .collect()
    }

    /// Sign in and list the account's calendars. `google_ids`: other Google
    /// calendars' IDs, one per line or comma. Talks to the server: call it
    /// off the main thread.
    pub fn calendar_find(
        &self,
        service: String,
        server: String,
        user: String,
        password: String,
        google_ids: String,
    ) -> CalendarFound {
        let (service, account) = self
            .lock()
            .calendar_account(&service, &server, &user, &password);
        if account.user.is_empty() && service == Service::Google {
            return CalendarFound {
                calendars: Vec::new(),
                home: String::new(),
                error: Some(text("Type your Gmail address.").into()),
            };
        }
        let ids: Vec<String> = google_ids
            .split(['\n', ',', ' '])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        match pollster::block_on(calsync::find(service, account, ids)) {
            Ok(Found { calendars, home }) => {
                let s = self.lock();
                CalendarFound {
                    calendars: calendars
                        .into_iter()
                        .map(|c| CalendarChoice {
                            taken: s.calendar_taken(&c.url),
                            url: c.url,
                            name: c.name,
                            events: c.events,
                            todos: c.todos,
                        })
                        .collect(),
                    home: if service == Service::Google {
                        String::new()
                    } else {
                        home.unwrap_or_default()
                    },
                    error: None,
                }
            }
            Err(e) => CalendarFound {
                calendars: Vec::new(),
                home: String::new(),
                error: Some(e),
            },
        }
    }

    /// Make a calendar named "Dolisty" at `home` (from `calendar_find`).
    /// Talks to the server: call it off the main thread.
    pub fn calendar_make(
        &self,
        service: String,
        server: String,
        user: String,
        password: String,
        home: String,
        todos: bool,
    ) -> CalendarFound {
        let (_, account) = self
            .lock()
            .calendar_account(&service, &server, &user, &password);
        let kind = if todos { Kind::Todo } else { Kind::Event };
        match pollster::block_on(dav::make_calendar(
            account,
            home.clone(),
            "Dolisty".into(),
            kind,
        )) {
            Ok(c) => CalendarFound {
                calendars: vec![CalendarChoice {
                    url: c.url,
                    name: c.name,
                    events: c.events,
                    todos: c.todos,
                    taken: false,
                }],
                home,
                error: None,
            },
            Err(e) => CalendarFound {
                calendars: Vec::new(),
                home,
                error: Some(e),
            },
        }
    }

    /// Start syncing `view` with a calendar from `calendar_find`. `todos`:
    /// as to-dos with their tick rather than events (not for Google).
    /// Returns an error to show, or `None`.
    #[allow(clippy::too_many_arguments)]
    pub fn calendar_add(
        &self,
        service: String,
        server: String,
        user: String,
        password: String,
        calendar: CalendarChoice,
        view: String,
        todos: bool,
        only_dated: bool,
    ) -> Option<String> {
        let mut s = self.lock();
        if s.calendar_taken(&calendar.url) {
            return Some(text("Another sync already uses this calendar.").into());
        }
        let (service, account) = s.calendar_account(&service, &server, &user, &password);
        let kind = if todos && calendar.todos {
            Kind::Todo
        } else {
            Kind::Event
        };
        let cal = Calendar {
            url: calendar.url,
            name: calendar.name,
            events: calendar.events,
            todos: calendar.todos,
        };
        let settings = calsync::settings_for(service, &account, &cal, kind, &view, only_dated);
        s.data.settings.calendar_syncs.push(settings);
        s.data.settings.updated_at = Some(chrono::Utc::now());
        s.commit();
        s.tick();
        None
    }

    /// Turn a sync on or off; its calendar and links are kept.
    pub fn calendar_set_enabled(&self, id: String, enabled: bool) {
        let mut s = self.lock();
        if let Some(c) = s
            .data
            .settings
            .calendar_syncs
            .iter_mut()
            .find(|c| c.id == id)
        {
            c.enabled = enabled;
        }
        s.data.settings.updated_at = Some(chrono::Utc::now());
        s.commit();
        s.tick();
    }

    /// Stop a sync and forget it. The calendar keeps its items.
    pub fn calendar_remove(&self, id: String) {
        let mut s = self.lock();
        s.data.settings.calendar_syncs.retain(|c| c.id != id);
        s.calendar.stop(&id);
        s.data.settings.updated_at = Some(chrono::Utc::now());
        s.commit();
    }

    /// Look at every calendar now.
    pub fn calendar_sync_now(&self) {
        self.lock().calendar.poke();
    }

    pub fn calendar_options(&self) -> CalendarSyncOptions {
        let s = &self.lock().data.settings;
        CalendarSyncOptions {
            events_as_tasks: s.calendar_events_as_tasks,
            days_back: s.calendar_days_back,
            days_ahead: s.calendar_days_ahead,
            send_delay: s.calendar_send_delay,
        }
    }

    pub fn set_calendar_options(&self, options: CalendarSyncOptions) {
        let mut s = self.lock();
        let st = &mut s.data.settings;
        st.calendar_events_as_tasks = options.events_as_tasks;
        st.calendar_days_back = options.days_back.min(365);
        st.calendar_days_ahead = options.days_ahead.clamp(1, 730);
        st.calendar_send_delay = options.send_delay.clamp(1, 600);
        st.updated_at = Some(chrono::Utc::now());
        s.commit();
    }

    /// Other apps' events in the synced calendars, for the calendar views:
    /// the same JSON as `calendar_events`.
    pub fn calendar_sync_events(&self) -> String {
        serde_json::to_string(&self.lock().calendar.events()).unwrap_or_else(|_| "[]".into())
    }
}
