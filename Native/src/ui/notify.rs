//! Reminders as the system's own notifications. On Windows and on a Mac the
//! coming reminders are handed to the system ahead of time (see
//! `crate::toast` and `crate::macnote`), so they come with Dolisty closed or
//! in the tray; the window then only shows what the system was not given:
//! snoozes from its own window, place reminders and the test reminder. On
//! Linux this does nothing and reminders show in Dolisty's own window.

use super::app::App;
use super::reminder::Reminder;
use std::collections::HashSet;
use web_time::Instant;

/// The system's side of reminders, kept by the app.
#[derive(Default)]
pub struct SystemReminders {
    #[cfg(any(windows, target_os = "macos"))]
    worker: Option<crate::sysnote::Worker>,
    /// What was handed over last, so only changes go to the system.
    #[cfg(any(windows, target_os = "macos"))]
    last: Option<(
        Vec<crate::sysnote::Note>,
        crate::sysnote::Style,
        HashSet<String>,
    )>,
    /// Keys of the reminders the system shows by itself.
    pub(crate) handed: HashSet<String>,
    last_check: Option<Instant>,
}

/// How far ahead reminders are handed over, and at most how many.
#[cfg(any(windows, target_os = "macos"))]
const AHEAD_HOURS: i64 = 24 * 14;
#[cfg(any(windows, target_os = "macos"))]
const LIMIT: usize = 200;

impl App {
    /// Whether reminders go to the system's notifications.
    pub(crate) fn system_reminders(&self) -> bool {
        #[cfg(any(windows, target_os = "macos"))]
        {
            self.data.settings.system_notifications
                && self.fixed_now.is_none()
                && self.store.is_some()
                && !self
                    .system
                    .worker
                    .as_ref()
                    .is_some_and(|w| w.failed.load(std::sync::atomic::Ordering::Relaxed))
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            false
        }
    }

    /// Show a reminder as a system notification, if reminders go there.
    /// False when the app should show it itself.
    pub(crate) fn remind_by_system(&mut self, reminder: &Reminder) -> bool {
        if !self.system_reminders() {
            return false;
        }
        #[cfg(any(windows, target_os = "macos"))]
        {
            let style = crate::sysnote::Style::from_settings(&self.data.settings);
            let mut body = reminder.project.clone();
            if !reminder.time.is_empty() {
                body = if body.is_empty() {
                    reminder.time.clone()
                } else {
                    format!("{} · {body}", reminder.time)
                };
            }
            let note = crate::sysnote::Note {
                key: String::new(),
                task_id: reminder.task_id.clone(),
                title: reminder.title.clone(),
                body,
                at: 0,
            };
            self.system
                .worker
                .get_or_insert_with(crate::sysnote::Worker::start)
                .show(note, style);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = reminder;
        true
    }

    /// Keep what the system will show in step with the tasks: every couple
    /// of seconds, hand over the coming reminders if they changed.
    pub(crate) fn system_tick(&mut self) {
        // Nor with an empty start, which would take every reminder back.
        if self.fixed_now.is_some() || self.store.is_none() || self.unread {
            return;
        }
        if self
            .system
            .last_check
            .is_some_and(|t| t.elapsed().as_secs_f32() < 2.0)
        {
            return;
        }
        self.system.last_check = Some(Instant::now());
        #[cfg(any(windows, target_os = "macos"))]
        self.hand_over();
    }

    #[cfg(any(windows, target_os = "macos"))]
    fn hand_over(&mut self) {
        use crate::core::ops;
        use crate::sysnote::{Note, Style};
        use chrono::{Duration, Local, TimeZone};
        let on = self.data.settings.notifications && self.system_reminders();
        if !on && self.system.worker.is_none() {
            return;
        }
        let now = self.now();
        let mut notes = Vec::new();
        if on {
            // Windows refuses times already past: one due in a moment that
            // was not handed over yet the window shows itself; one handed
            // over before stays with Windows.
            let soon = now + Duration::seconds(15);
            for (id, key, at) in self
                .data
                .reminder_times(
                    now - Duration::hours(12),
                    now + Duration::hours(AHEAD_HOURS),
                )
                .into_iter()
                .filter(|(_, key, at)| *at > soon || self.system.handed.contains(key))
                .take(LIMIT)
            {
                let Some(task) = self.data.task(&id) else {
                    continue;
                };
                let Some(unix) = Local.from_local_datetime(&at).earliest() else {
                    continue;
                };
                let mut body = task
                    .due_date
                    .map(|day| {
                        // Said as on the day it shows: "Today 10:30".
                        let mut label = ops::day_label(day, at.date());
                        if let Some(time) = &task.due_time {
                            label.push(' ');
                            label.push_str(&crate::core::recurrence::format_time(time));
                        }
                        label
                    })
                    .unwrap_or_default();
                if task.project_id.is_some() {
                    let project = self.data.project_name(task.project_id.as_deref());
                    body = format!("{body} · {project}");
                }
                notes.push(Note {
                    key,
                    task_id: id,
                    title: task.display_title().to_string(),
                    body,
                    at: unix.timestamp(),
                });
            }
        }
        let style = Style::from_settings(&self.data.settings);
        // Reminders of the other tasks (done or deleted) are taken back.
        let open = self.data.reminding();
        let restyle = match &self.system.last {
            Some((n, s, o)) if *n == notes && *s == style && *o == open => return,
            Some((_, s, _)) => *s != style,
            None => false,
        };
        self.system.handed = notes.iter().map(|n| n.key.clone()).collect();
        self.system.last = Some((notes.clone(), style.clone(), open.clone()));
        self.system
            .worker
            .get_or_insert_with(crate::sysnote::Worker::start)
            .sync(notes, style, open, restyle);
    }

    /// A task asked for from a notification while this window was open.
    pub(crate) fn open_requests(&mut self) {
        #[cfg(target_os = "macos")]
        self.mac_responses();
        #[cfg(windows)]
        {
            if self.store.is_none() || self.fixed_now.is_some() {
                return;
            }
            let file = crate::toast::open_request_file();
            let Ok(id) = std::fs::read_to_string(&file) else {
                return;
            };
            let _ = std::fs::remove_file(&file);
            self.hidden = false;
            self.window_cmd
                .push(eframe::egui::ViewportCommand::Visible(true));
            self.window_cmd
                .push(eframe::egui::ViewportCommand::Minimized(false));
            self.window_cmd.push(eframe::egui::ViewportCommand::Focus);
            let id = id.trim();
            if !id.is_empty() {
                self.open_detail(id);
            }
        }
    }
}

#[cfg(target_os = "macos")]
impl App {
    /// The buttons and clicks on the Mac's notifications: complete the
    /// task, snooze its reminder, or show it.
    fn mac_responses(&mut self) {
        use super::app::Action;
        use crate::macnote::Response;
        if self.store.is_none() || self.fixed_now.is_some() {
            return;
        }
        for response in crate::macnote::responses() {
            match response {
                Response::Done(id) => self.act(Action::Complete(vec![id])),
                Response::Snooze(minutes, id) => {
                    let Some(task) = self.data.task(&id).filter(|t| !t.is_checked) else {
                        continue;
                    };
                    let note = crate::macnote::Note {
                        key: String::new(),
                        task_id: id.clone(),
                        title: task.display_title().to_string(),
                        body: self.data.project_name(task.project_id.as_deref()),
                        at: chrono::Utc::now().timestamp() + minutes * 60,
                    };
                    let style = crate::macnote::Style::from_settings(&self.data.settings);
                    self.system
                        .worker
                        .get_or_insert_with(crate::macnote::Worker::start)
                        .show(note, style);
                }
                Response::Open(id) => {
                    self.hidden = false;
                    self.window_cmd
                        .push(eframe::egui::ViewportCommand::Visible(true));
                    self.window_cmd
                        .push(eframe::egui::ViewportCommand::Minimized(false));
                    self.window_cmd.push(eframe::egui::ViewportCommand::Focus);
                    if !id.is_empty() {
                        self.open_detail(&id);
                    }
                }
            }
        }
    }
}
