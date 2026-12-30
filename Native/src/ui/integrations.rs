//! Files Dolisty keeps in step with other apps: the .ics copy of dated
//! tasks, and the calendar files whose events show in the calendar.

use super::app::App;
use crate::core::ics;
use std::time::Duration;
use web_time::Instant;

/// How often calendar files are read again.
const CALENDAR_REFRESH: Duration = Duration::from_secs(10 * 60);

impl App {
    /// Read every calendar file in Settings again, and fetch the calendar
    /// addresses again.
    pub fn reload_calendars(&mut self) {
        self.read_calendars(true);
    }

    pub(crate) fn read_calendars(&mut self, fetch: bool) {
        let mut events = Vec::new();
        let mut errors = Vec::new();
        for path in self.data.settings.calendar_files.clone() {
            let read = if is_address(&path) {
                if fetch {
                    feeds::fetch(&path);
                }
                match feeds::last(&path) {
                    Some(Ok(bytes)) => Ok((bytes, feeds::short(&path))),
                    Some(Err(e)) => Err(e),
                    // Still on its way.
                    None => continue,
                }
            } else {
                read_calendar(&path)
                    .map_err(|e| e.to_string())
                    .map(|bytes| {
                        let name = std::path::Path::new(&path)
                            .file_stem()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.clone());
                        (bytes, name)
                    })
            };
            match read {
                Ok((bytes, name)) => {
                    let parsed = ics::parse(&String::from_utf8_lossy(&bytes), &name);
                    let source = parsed.name.clone().unwrap_or(name);
                    events.extend(parsed.events.into_iter().map(|mut e| {
                        e.source = source.clone();
                        e
                    }));
                }
                Err(e) => {
                    let shown = if is_address(&path) {
                        feeds::short(&path)
                    } else {
                        path.clone()
                    };
                    errors.push(format!("{shown}: {e}"));
                }
            }
        }
        // The synced CalDAV calendar's own events.
        events.extend(self.caldav_events.values().flatten().cloned());
        self.data.calendar_events = events;
        if fetch {
            self.calendars_read = Some((Instant::now(), self.data.settings.calendar_files.clone()));
        }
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
        } else if feeds::arrived() {
            // A calendar address answered: show its events.
            self.read_calendars(false);
        }
    }

    /// After each save: the .ics copy, if Settings ask for one.
    pub(crate) fn write_ics_copy(&mut self) {
        if crate::WEB {
            return;
        }
        let path = self.data.settings.ics_export.trim().to_string();
        if path.is_empty() {
            return;
        }
        let text = ics::export(&self.data);
        if self.ics_written.as_deref() == Some(text.as_str()) {
            return;
        }
        match crate::core::safe_write::write_export(path.as_ref(), text.as_bytes()) {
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

/// In the web app a calendar file picked by the person is kept in the
/// browser's storage, under `browser:<name>`.
#[cfg(target_arch = "wasm32")]
pub const WEB_CALENDAR: &str = "dolisty.calendar.";

#[cfg(target_arch = "wasm32")]
fn read_calendar(path: &str) -> std::io::Result<Vec<u8>> {
    crate::web::read_key(&format!("{WEB_CALENDAR}{path}"))
        .map(String::into_bytes)
        .ok_or_else(|| std::io::Error::other("no longer in this browser; add it again"))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_calendar(path: &str) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
}

/// A calendar's address rather than a file: `https://…`, or `webcal://…`
/// as Google, Outlook and Apple Calendar give them out.
pub fn is_address(path: &str) -> bool {
    let p = path.trim().to_ascii_lowercase();
    ["https://", "http://", "webcal://", "webcals://"]
        .iter()
        .any(|s| p.starts_with(s))
}

/// Calendars followed by their address, fetched in the background.
pub mod feeds {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{LazyLock, Mutex};

    #[derive(Default)]
    struct Feed {
        last: Option<Result<Vec<u8>, String>>,
        fetching: bool,
    }

    static FEEDS: LazyLock<Mutex<HashMap<String, Feed>>> = LazyLock::new(Default::default);
    static ARRIVED: AtomicBool = AtomicBool::new(false);

    /// The address to fetch: `webcal://` is HTTPS.
    pub fn url(address: &str) -> String {
        let a = address.trim();
        let lower = a.to_ascii_lowercase();
        for scheme in ["webcals://", "webcal://"] {
            if lower.starts_with(scheme) {
                return format!("https://{}", &a[scheme.len()..]);
            }
        }
        a.to_string()
    }

    /// The address without its secret part, to show: `calendar.google.com/…/basic.ics`.
    pub fn short(address: &str) -> String {
        let url = url(address);
        let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(&url);
        let rest = rest.split(['?', '#']).next().unwrap_or(rest);
        let parts: Vec<&str> = rest.split('/').filter(|p| !p.is_empty()).collect();
        let host = parts.first().copied().unwrap_or("").to_string();
        match parts.get(1..).and_then(|p| p.last()) {
            Some(file) => format!("{host}/…/{file}"),
            None => host,
        }
    }

    /// Fetch it again, unless a fetch is under way.
    pub fn fetch(address: &str) {
        {
            let Ok(mut feeds) = FEEDS.lock() else { return };
            let feed = feeds.entry(address.to_string()).or_default();
            if feed.fetching {
                return;
            }
            feed.fetching = true;
        }
        let address = address.to_string();
        crate::cloud::http::spawn(async move {
            let req = crate::cloud::http::Request::new("GET", &url(&address));
            let got = match crate::cloud::http::send(req).await {
                Ok(r) if (200..300).contains(&r.status) => Ok(r.body),
                Ok(r) if r.status == 0 => Err(crate::i18n::t("no answer").to_string()),
                Ok(r) => Err(format!("HTTP {}", r.status)),
                Err(e) => Err(e),
            };
            if let Ok(mut feeds) = FEEDS.lock() {
                let feed = feeds.entry(address).or_default();
                feed.fetching = false;
                feed.last = Some(got);
            }
            ARRIVED.store(true, Ordering::Relaxed);
        });
    }

    /// What the last fetch brought, if it is back.
    pub fn last(address: &str) -> Option<Result<Vec<u8>, String>> {
        FEEDS.lock().ok()?.get(address)?.last.clone()
    }

    /// Whether a fetch came back since the last call.
    pub fn arrived() -> bool {
        ARRIVED.swap(false, Ordering::Relaxed)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn addresses() {
            assert!(super::super::is_address(
                "webcal://p01-caldav.icloud.com/published/2/abc"
            ));
            assert!(!super::super::is_address("/home/me/work.ics"));
            assert_eq!(
                url("webcal://example.com/a.ics"),
                "https://example.com/a.ics"
            );
            assert_eq!(
                short("https://calendar.google.com/calendar/ical/me%40gmail.com/private-secret/basic.ics"),
                "calendar.google.com/…/basic.ics"
            );
            assert_eq!(short("https://example.com"), "example.com");
        }
    }
}
