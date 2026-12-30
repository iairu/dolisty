//! A calendar feed with an address on the web: the .ics of dated tasks,
//! kept in the person's own cloud storage next to the sync file and shared
//! by a public link, so Google Calendar, Outlook.com or a phone can
//! subscribe to it without a Dolisty server.
//!
//! Unlike `dolisty.sync` this file is not encrypted: a calendar app has to
//! read it. Anyone with the link can see the dated tasks, so it is off
//! until the person turns it on, and Settings says so.
//!
//! - Dropbox: the file goes to the app folder and gets a shared link
//!   (needs the `sharing.write` permission on the Dropbox app). The link
//!   is turned into one that hands out the file itself (`raw=1`).
//! - WebDAV: the file goes to the sync folder. On Nextcloud and ownCloud
//!   a public share link is made through their sharing API; other servers
//!   have no such API, so the person shares the file there themselves.

use super::http::{self, Request};
use super::{base64, decode, dropbox_error, encode, json_field, spawn, Backend, Failure, Store};
use chrono::{DateTime, Local};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The file's name in the cloud folder.
pub const FEED_FILE: &str = "dolisty-calendar.ics";
/// How long to wait after an edit before uploading, so typing is one upload.
const SETTLE: Duration = Duration::from_secs(5);
/// The least time between two uploads: calendar apps read a feed every few
/// hours at best, so there is no point in sending each edit at once.
const GAP: Duration = Duration::from_secs(60);

/// What Settings shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FeedStatus {
    pub busy: bool,
    /// The address to subscribe to, once known.
    pub url: Option<String>,
    /// Where the file is when no public link could be made (a plain
    /// WebDAV server): the person shares it there.
    pub file: Option<String>,
    pub error: Option<String>,
    pub last_upload: Option<DateTime<Local>>,
}

struct Shared {
    text: String,
    rev: u64,
    edited: web_time::Instant,
    status: FeedStatus,
    stop: bool,
    poke: bool,
}

/// The feed while it is switched on. Dropping it stops it.
pub struct Feed {
    pub backend: Backend,
    shared: Arc<Mutex<Shared>>,
}

impl Drop for Feed {
    fn drop(&mut self) {
        if let Ok(mut s) = self.shared.lock() {
            s.stop = true;
        }
    }
}

impl Feed {
    /// Start publishing `text`; `known` is the address found last time, so
    /// Settings shows it straight away.
    pub fn start(
        backend: Backend,
        text: String,
        known: Option<String>,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Feed {
        let shared = Arc::new(Mutex::new(Shared {
            text,
            rev: 1,
            edited: web_time::Instant::now(),
            status: FeedStatus {
                busy: true,
                url: known.filter(|u| !u.is_empty()),
                ..FeedStatus::default()
            },
            stop: false,
            poke: true,
        }));
        spawn(run(backend.clone(), shared.clone(), Arc::new(wake)));
        Feed { backend, shared }
    }

    /// Hand over the calendar as it is now; uploaded after a pause.
    pub fn publish(&self, text: &str) {
        if let Ok(mut s) = self.shared.lock() {
            if s.text != text {
                s.text = text.to_string();
                s.rev += 1;
                s.edited = web_time::Instant::now();
            }
        }
    }

    pub fn status(&self) -> FeedStatus {
        self.shared
            .lock()
            .map(|s| s.status.clone())
            .unwrap_or_default()
    }

    /// Upload now, and look for the link again.
    pub fn poke(&self) {
        if let Ok(mut s) = self.shared.lock() {
            s.poke = true;
        }
    }
}

async fn run(
    backend: Backend,
    shared: Arc<Mutex<Shared>>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    let mut store = Store {
        backend,
        access: None,
        file: FEED_FILE.into(),
        watch: None,
    };
    let mut sent_rev = 0u64;
    let mut last_upload: Option<web_time::Instant> = None;
    let mut have_link = false;
    loop {
        let (stop, poke, rev, edited, text) = match shared.lock() {
            Ok(s) => (s.stop, s.poke, s.rev, s.edited, s.text.clone()),
            Err(_) => return,
        };
        if stop {
            return;
        }
        let due = poke
            || (rev != sent_rev
                && edited.elapsed() >= SETTLE
                && last_upload.is_none_or(|at| at.elapsed() >= GAP));
        if !due {
            super::sleep(Duration::from_millis(500)).await;
            continue;
        }
        if let Ok(mut s) = shared.lock() {
            s.poke = false;
            s.status.busy = true;
        }
        wake();
        last_upload = Some(web_time::Instant::now());
        let result = async {
            upload(&mut store, text.into_bytes()).await?;
            if have_link && !poke {
                return Ok(None);
            }
            link(&mut store).await.map(Some)
        }
        .await;
        if let Ok(mut s) = shared.lock() {
            s.status.busy = false;
            match result {
                Ok(found) => {
                    sent_rev = rev;
                    s.status.error = None;
                    s.status.last_upload = Some(Local::now());
                    match found {
                        Some(Link::Public(url)) => {
                            have_link = true;
                            s.status.url = Some(url);
                            s.status.file = None;
                        }
                        Some(Link::Private(file)) => {
                            have_link = true;
                            s.status.url = None;
                            s.status.file = Some(file);
                        }
                        None => {}
                    }
                }
                Err(Failure::SignedOut) => {
                    s.status.error =
                        Some(crate::i18n::t("Signed out of the storage. Sign in again.").into());
                }
                Err(Failure::Other(e)) => s.status.error = Some(e),
            }
        }
        wake();
    }
}

/// Write the file, replacing what is there.
async fn upload(store: &mut Store, bytes: Vec<u8>) -> Result<(), Failure> {
    match store.backend.clone() {
        Backend::Dropbox { .. } => {
            let mut req = Request::new(
                "POST",
                &super::api("https://content.dropboxapi.com/2/files/upload"),
            );
            req.header(
                "Dropbox-API-Arg",
                &format!(
                    "{{\"path\":\"{}\",\"mode\":\"overwrite\",\"autorename\":false,\"mute\":true}}",
                    store.dropbox_path()
                ),
            );
            req.header("Content-Type", "application/octet-stream");
            req.body = bytes;
            let r = store.dropbox(req).await?;
            match r.status {
                200 => Ok(()),
                _ => Err(Failure::Other(dropbox_error(&r))),
            }
        }
        Backend::WebDav {
            folder,
            user,
            password,
        } => {
            let mut req = Request::new("PUT", &store.webdav_url(&folder));
            Store::webdav_auth(&mut req, &user, &password);
            req.header("Content-Type", "text/calendar; charset=utf-8");
            req.body = bytes;
            let r = http::send(req).await?;
            super::webdav_status(&r)?;
            if r.status == 404 {
                return Err(Failure::Other(format!("WebDAV {}", r.status)));
            }
            Ok(())
        }
    }
}

/// Delete the feed's file, so its link no longer shows the tasks (best
/// effort: the feed was turned off).
pub async fn remove(backend: Backend) {
    let mut store = Store {
        backend,
        access: None,
        file: FEED_FILE.into(),
        watch: None,
    };
    match store.backend.clone() {
        Backend::Dropbox { .. } => {
            let mut req = Request::new(
                "POST",
                &super::api("https://api.dropboxapi.com/2/files/delete_v2"),
            );
            req.header("Content-Type", "application/json");
            req.body = format!("{{\"path\":\"{}\"}}", store.dropbox_path()).into_bytes();
            let _ = store.dropbox(req).await;
        }
        Backend::WebDav {
            folder,
            user,
            password,
        } => {
            let mut req = Request::new("DELETE", &store.webdav_url(&folder));
            Store::webdav_auth(&mut req, &user, &password);
            let _ = http::send(req).await;
        }
    }
}

enum Link {
    /// Anyone, a calendar app included, can read the file at this address.
    Public(String),
    /// Only the file's own (signed-in) address: no public link could be made.
    Private(String),
}

async fn link(store: &mut Store) -> Result<Link, Failure> {
    match store.backend.clone() {
        Backend::Dropbox { .. } => dropbox_link(store).await.map(Link::Public),
        Backend::WebDav {
            folder,
            user,
            password,
        } => {
            let file = store.webdav_url(&folder);
            match nextcloud_share(&file, &user, &password).await {
                Some(url) => Ok(Link::Public(url)),
                None => Ok(Link::Private(file)),
            }
        }
    }
}

/// The file's shared link, made if there is none yet.
async fn dropbox_link(store: &mut Store) -> Result<String, Failure> {
    let path = store.dropbox_path();
    let mut req = Request::new(
        "POST",
        &super::api("https://api.dropboxapi.com/2/sharing/create_shared_link_with_settings"),
    );
    req.header("Content-Type", "application/json");
    req.body = format!("{{\"path\":\"{path}\"}}").into_bytes();
    let r = store.dropbox(req).await?;
    if r.status == 200 {
        if let Some(url) = json_field(&r.body, "url") {
            return Ok(direct_link(&url));
        }
    }
    let text = String::from_utf8_lossy(&r.body).to_string();
    if missing_scope(r.status, &text) {
        return Err(Failure::Other(no_sharing()));
    }
    if r.status != 409 || !text.contains("shared_link_already_exists") {
        return Err(Failure::Other(dropbox_error(&r)));
    }
    // There is a link already: Dropbox sends it with the error, and lists it.
    if let Some(url) = existing_link(&r.body) {
        return Ok(direct_link(&url));
    }
    let mut req = Request::new(
        "POST",
        &super::api("https://api.dropboxapi.com/2/sharing/list_shared_links"),
    );
    req.header("Content-Type", "application/json");
    req.body = format!("{{\"path\":\"{path}\",\"direct_only\":true}}").into_bytes();
    let r = store.dropbox(req).await?;
    let text = String::from_utf8_lossy(&r.body).to_string();
    if missing_scope(r.status, &text) {
        return Err(Failure::Other(no_sharing()));
    }
    if r.status != 200 {
        return Err(Failure::Other(dropbox_error(&r)));
    }
    let v: serde_json::Value = serde_json::from_slice(&r.body).unwrap_or_default();
    v.get("links")
        .and_then(|l| l.as_array())
        .and_then(|l| l.iter().find_map(|x| x.get("url")?.as_str()))
        .map(direct_link)
        .ok_or_else(|| Failure::Other(dropbox_error(&r)))
}

fn missing_scope(status: u16, body: &str) -> bool {
    matches!(status, 400 | 401 | 403) && body.contains("missing_scope")
}

fn no_sharing() -> String {
    crate::i18n::t("The Dropbox app is not allowed to make share links. In the Dropbox App Console, tick sharing.read and sharing.write on the Permissions tab, then choose Sign in again here.").into()
}

/// The link in a `shared_link_already_exists` error, when Dropbox gives it.
fn existing_link(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    v.pointer("/error/shared_link_already_exists/metadata/url")?
        .as_str()
        .map(str::to_string)
}

/// A Dropbox shared link opens a preview page; `raw=1` makes it hand out
/// the file itself, which calendar apps need.
pub fn direct_link(url: &str) -> String {
    let (base, query) = match url.split_once('?') {
        Some((b, q)) => (b, q),
        None => (url, ""),
    };
    let mut parts: Vec<&str> = query
        .split('&')
        .filter(|p| !p.is_empty() && !p.starts_with("dl=") && !p.starts_with("raw="))
        .collect();
    parts.push("raw=1");
    format!("{base}?{}", parts.join("&"))
}

/// The server's address and the file's path in the account, from a
/// Nextcloud or ownCloud WebDAV address
/// (`https://host/remote.php/dav/files/<user>/<path>` or
/// `https://host/remote.php/webdav/<path>`).
pub fn nextcloud_parts(file_url: &str) -> Option<(String, String)> {
    let (base, rest) = file_url.split_once("/remote.php/")?;
    let path = if let Some(r) = rest.strip_prefix("dav/files/") {
        r.split_once('/').map(|(_, p)| p)?
    } else {
        rest.strip_prefix("webdav/")?
    };
    Some((base.to_string(), format!("/{}", decode(path))))
}

/// A public link to the file through Nextcloud's or ownCloud's sharing
/// API, made if there is none yet. `None` on servers without the API.
async fn nextcloud_share(file_url: &str, user: &str, password: &str) -> Option<String> {
    let (base, path) = nextcloud_parts(file_url)?;
    let api = format!("{base}/ocs/v2.php/apps/files_sharing/api/v1/shares");
    let auth = |req: &mut Request| {
        req.header("OCS-APIRequest", "true");
        req.header("Accept", "application/json");
        req.header(
            "Authorization",
            &format!("Basic {}", base64(format!("{user}:{password}").as_bytes())),
        );
    };
    // A public link made before.
    let mut req = Request::new(
        "GET",
        &format!("{api}?format=json&reshares=false&path={}", encode(&path)),
    );
    auth(&mut req);
    if let Ok(r) = http::send(req).await {
        if r.status == 200 {
            if let Some(url) = public_share(&r.body) {
                return Some(download_link(&url));
            }
        }
    }
    let mut req = Request::form(
        &format!("{api}?format=json"),
        format!("path={}&shareType=3&permissions=1", encode(&path)),
    );
    auth(&mut req);
    let r = http::send(req).await.ok()?;
    if r.status != 200 {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&r.body).ok()?;
    v.pointer("/ocs/data/url")?.as_str().map(download_link)
}

/// The first public link (share type 3) in a list of shares.
fn public_share(body: &[u8]) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    v.pointer("/ocs/data")?
        .as_array()?
        .iter()
        .find(|s| s.get("share_type").and_then(|t| t.as_i64()) == Some(3))?
        .get("url")?
        .as_str()
        .map(str::to_string)
}

/// A share page (`https://host/s/<token>`) as the file itself.
pub fn download_link(share: &str) -> String {
    let share = share.trim_end_matches('/');
    if share.ends_with("/download") {
        share.to_string()
    } else {
        format!("{share}/download")
    }
}

/// The address with `webcal://`, which opens straight in calendar apps
/// that register for it (Apple Calendar, Outlook).
pub fn webcal(url: &str) -> String {
    match url.split_once("://") {
        Some((_, rest)) => format!("webcal://{rest}"),
        None => url.to_string(),
    }
}

/// Google Calendar's page for adding a calendar by its address.
pub fn google_add(url: &str) -> String {
    format!(
        "https://calendar.google.com/calendar/r?cid={}",
        encode(&webcal(url))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropbox_links_hand_out_the_file() {
        assert_eq!(
            direct_link("https://www.dropbox.com/scl/fi/abc/dolisty-calendar.ics?rlkey=xyz&dl=0"),
            "https://www.dropbox.com/scl/fi/abc/dolisty-calendar.ics?rlkey=xyz&raw=1"
        );
        assert_eq!(
            direct_link("https://www.dropbox.com/s/abc/dolisty-calendar.ics?dl=0"),
            "https://www.dropbox.com/s/abc/dolisty-calendar.ics?raw=1"
        );
        assert_eq!(
            direct_link("https://www.dropbox.com/s/abc/x.ics"),
            "https://www.dropbox.com/s/abc/x.ics?raw=1"
        );
    }

    #[test]
    fn existing_dropbox_link_from_the_error() {
        let body = br#"{"error_summary":"shared_link_already_exists/metadata/..","error":{".tag":"shared_link_already_exists","shared_link_already_exists":{".tag":"metadata","metadata":{"url":"https://www.dropbox.com/scl/fi/q/dolisty-calendar.ics?rlkey=k&dl=0"}}}}"#;
        assert_eq!(
            existing_link(body).as_deref(),
            Some("https://www.dropbox.com/scl/fi/q/dolisty-calendar.ics?rlkey=k&dl=0")
        );
        assert!(missing_scope(
            401,
            r#"{"error_summary":"missing_scope/..","error":{".tag":"missing_scope","required_scope":"sharing.write"}}"#
        ));
        assert!(!missing_scope(
            409,
            r#"{"error_summary":"shared_link_already_exists/"}"#
        ));
    }

    #[test]
    fn nextcloud_addresses() {
        assert_eq!(
            nextcloud_parts(
                "https://cloud.example.com/remote.php/dav/files/me/Dolisty/dolisty-calendar.ics"
            ),
            Some((
                "https://cloud.example.com".into(),
                "/Dolisty/dolisty-calendar.ics".into()
            ))
        );
        assert_eq!(
            nextcloud_parts(
                "https://example.com/nc/remote.php/webdav/My%20Files/dolisty-calendar.ics"
            ),
            Some((
                "https://example.com/nc".into(),
                "/My Files/dolisty-calendar.ics".into()
            ))
        );
        assert_eq!(
            nextcloud_parts("https://nas.local/dav/dolisty-calendar.ics"),
            None
        );
        let list = br#"{"ocs":{"data":[{"share_type":0,"url":"x"},{"share_type":3,"url":"https://cloud.example.com/s/AbC"}]}}"#;
        assert_eq!(
            public_share(list).map(|u| download_link(&u)).as_deref(),
            Some("https://cloud.example.com/s/AbC/download")
        );
    }

    #[test]
    fn subscribe_addresses() {
        let url = "https://www.dropbox.com/s/abc/x.ics?raw=1";
        assert_eq!(webcal(url), "webcal://www.dropbox.com/s/abc/x.ics?raw=1");
        assert!(google_add(url)
            .starts_with("https://calendar.google.com/calendar/r?cid=webcal%3A%2F%2F"));
    }
}
