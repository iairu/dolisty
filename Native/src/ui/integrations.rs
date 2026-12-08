//! Files Dolisty keeps in step with other apps: the .ics copy of dated
//! tasks, and the calendar files whose events show in the calendar.

use super::app::App;
use crate::core::ics;
use std::time::{Duration, Instant};

/// How often calendar files are read again.
const CALENDAR_REFRESH: Duration = Duration::from_secs(10 * 60);

impl App {
    /// Read every calendar file in Settings again.
    pub fn reload_calendars(&mut self) {
        let mut events = Vec::new();
        let mut errors = Vec::new();
        for path in self.data.settings.calendar_files.clone() {
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let name = std::path::Path::new(&path)
                        .file_stem()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| path.clone());
                    let parsed = ics::parse(&String::from_utf8_lossy(&bytes), &name);
                    let source = parsed.name.clone().unwrap_or(name);
                    events.extend(parsed.events.into_iter().map(|mut e| {
                        e.source = source.clone();
                        e
                    }));
                }
                Err(e) => errors.push(format!("{path}: {e}")),
            }
        }
        self.data.calendar_events = events;
        self.calendars_read = Some((Instant::now(), self.data.settings.calendar_files.clone()));
        if !errors.is_empty() {
            self.toast(crate::i18n::tf!(
                "Could not read {path}",
                path = errors.join("; ")
            ));
        }
    }

    /// Once per frame: calendar files when they are due a read.
    pub(crate) fn files_tick(&mut self) {
        if self.fixed_now.is_some() {
            return;
        }
        let stale = match &self.calendars_read {
            None => true,
            Some((at, files)) => {
                at.elapsed() >= CALENDAR_REFRESH || *files != self.data.settings.calendar_files
            }
        };
        if stale {
            self.reload_calendars();
        }
    }

    /// After each save: the .ics copy, if Settings ask for one.
    pub(crate) fn write_ics_copy(&mut self) {
        let path = self.data.settings.ics_export.trim().to_string();
        if path.is_empty() {
            return;
        }
        let text = ics::export(&self.data);
        if self.ics_written.as_deref() == Some(text.as_str()) {
            return;
        }
        match std::fs::write(&path, &text) {
            Ok(()) => self.ics_written = Some(text),
            Err(e) => {
                self.ics_written = Some(text);
                self.toast(crate::i18n::tf!(
                    "Could not write the calendar file {path}: {error}",
                    path = path,
                    error = e
                ));
            }
        }
    }
}
