//! Two-way calendar sync with a CalDAV server: iCloud, Fastmail, Nextcloud,
//! Radicale, Baïkal, SOGo, Synology and others.
//!
//! Like cloud sync there is no Dolisty server: the app signs in to the
//! person's own calendar account (with an app password, or for Google a
//! Google sign-in, see `super::google`) and talks to it
//! directly. What to do with each task and item is decided in
//! `core::caldav`; this part finds the calendars, lists and reads the items
//! and sends the changes, on a thread of its own, and hands what changed in
//! the calendar back to the app to take in.

use super::http::{self, Request, Response};
use super::{sleep, spawn};
use crate::core::caldav::{self as plan, Kind, Remote, Snapshot, Step};
use crate::core::model::{CalDavLink, CalendarEvent};
use crate::i18n::t;
use chrono::{DateTime, Local, Utc};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How often to look for changes made in the calendar.
const POLL: Duration = Duration::from_secs(60);
/// Items read per REPORT.
const BATCH: usize = 50;

/// A sign-in to a CalDAV account.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Account {
    pub server: String,
    pub user: String,
    pub password: String,
    /// Google's CalDAV API: a Google sign-in, sent as a bearer token
    /// instead of the user name and password.
    pub google: Option<super::google::GoogleAuth>,
}

/// A calendar found in the account.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Calendar {
    pub url: String,
    pub name: String,
    pub events: bool,
    pub todos: bool,
}

/// What the account holds.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Found {
    pub calendars: Vec<Calendar>,
    /// Where new calendars go.
    pub home: Option<String>,
}

// ---------------------------------------------------------------- addresses

/// `https://` in front, when the person left it out.
pub fn with_scheme(server: &str) -> String {
    let s = server.trim();
    if s.contains("://") {
        s.to_string()
    } else {
        format!("https://{s}")
    }
}

fn origin(url: &str) -> &str {
    let after = url.find("://").map(|i| i + 3).unwrap_or(0);
    match url[after..].find('/') {
        Some(i) => &url[..after + i],
        None => url,
    }
}

/// An address from a server answer, made whole against the request's.
pub fn join(base: &str, href: &str) -> String {
    let href = href.trim();
    let url = if href.contains("://") {
        href.to_string()
    } else if href.starts_with('/') {
        format!("{}{href}", origin(base))
    } else {
        let dir = match base.rfind('/') {
            Some(i) if i >= origin(base).len() => &base[..=i],
            _ => base,
        };
        let sep = if dir.ends_with('/') { "" } else { "/" };
        format!("{dir}{sep}{href}")
    };
    canonical(&url)
}

/// Servers spell the same address in different ways (`%40` or `@`):
/// decode what needs no encoding, so addresses compare equal.
pub fn canonical(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut out = String::with_capacity(url.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&url[i + 1..i + 3], 16) {
                if b.is_ascii_alphanumeric() || b"-_.~@:!$'()*+,;=".contains(&b) {
                    out.push(b as char);
                } else {
                    out.push_str(&format!("%{b:02X}"));
                }
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    // Only ASCII went through byte by byte above; keep anything else whole.
    if url.is_ascii() {
        out
    } else {
        url.to_string()
    }
}

/// The address without the server, as REPORT bodies want it.
fn path_of(url: &str) -> &str {
    let o = origin(url);
    let p = &url[o.len()..];
    if p.is_empty() {
        "/"
    } else {
        p
    }
}

/// The address to show: server and calendar name, no secrets.
pub fn host(url: &str) -> String {
    let o = origin(url);
    o.split("://").nth(1).unwrap_or(o).to_string()
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// ---------------------------------------------------------------- requests

/// The web app's relay (Settings → Calendar sync), see `set_relay`.
static RELAY: Mutex<String> = Mutex::new(String::new());

/// Send calendar requests through `relay` (the web app, for servers that do
/// not allow web pages): the target address is appended to it, so
/// `https://relay.example.workers.dev/` asks for
/// `https://relay.example.workers.dev/https://caldav.icloud.com/…`. Empty:
/// straight to the server. Only the web app uses it.
pub fn set_relay(relay: &str) {
    if let Ok(mut r) = RELAY.lock() {
        let relay = relay.trim();
        if *r != relay {
            *r = relay.to_string();
        }
    }
}

/// The address a request goes to: through the relay in the web app.
fn relayed(url: &str) -> String {
    if !crate::WEB {
        return url.to_string();
    }
    match RELAY.lock() {
        Ok(r) if !r.is_empty() => {
            let r = with_scheme(&r);
            if r.ends_with('/') {
                format!("{r}{url}")
            } else {
                format!("{r}/{url}")
            }
        }
        _ => url.to_string(),
    }
}

/// Whether the web app has a relay set.
pub fn has_relay() -> bool {
    RELAY.lock().is_ok_and(|r| !r.is_empty())
}

/// What the status says when a server gave no answer at all: in the web
/// app this is mostly a server that does not allow web pages (CORS).
pub fn no_answer() -> &'static str {
    if crate::WEB {
        t("No answer from the calendar server. In the browser, the server has to allow this page (CORS) or be reached through a relay.")
    } else {
        t("No answer from the server. Check the address.")
    }
}

#[derive(Debug)]
enum Failure {
    SignIn,
    /// The Google sign-in ran out or was taken back.
    GoogleSignIn,
    Other(String),
}

impl Failure {
    fn text(self) -> String {
        match self {
            Failure::SignIn => t("The server refused the user name or password.").into(),
            Failure::GoogleSignIn => super::google::expired_text().into(),
            Failure::Other(e) => e,
        }
    }
}

/// One request, following redirects with the same method and sign-in
/// (iCloud sends each account to a server of its own). Returns the answer
/// and the address that gave it.
async fn dav(
    acc: &Account,
    method: &str,
    url: &str,
    depth: Option<&str>,
    body: Option<String>,
    headers: &[(&str, &str)],
) -> Result<(Response, String), Failure> {
    let mut url = url.to_string();
    let mut fresh = false;
    let mut hops = 0;
    while hops < 6 {
        let mut req = Request::new(method, &relayed(&super::google::api(&url)));
        req.follow = false;
        if let Some(g) = &acc.google {
            let token = super::google::access_token(g, fresh)
                .await
                .map_err(|e| match e {
                    super::google::TokenError::Expired => Failure::GoogleSignIn,
                    super::google::TokenError::Other(e) => Failure::Other(e),
                })?;
            req.header("Authorization", &format!("Bearer {token}"));
        } else if !acc.user.is_empty() || !acc.password.is_empty() {
            req.header(
                "Authorization",
                &format!(
                    "Basic {}",
                    super::base64(format!("{}:{}", acc.user.trim(), acc.password).as_bytes())
                ),
            );
        }
        if let Some(d) = depth {
            req.header("Depth", d);
        }
        for (k, v) in headers {
            req.header(k, v);
        }
        if let Some(b) = &body {
            if !headers
                .iter()
                .any(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            {
                req.header("Content-Type", "application/xml; charset=utf-8");
            }
            req.body = b.clone().into_bytes();
        }
        let r = http::send(req).await.map_err(Failure::Other)?;
        hops += 1;
        match r.status {
            301 | 302 | 303 | 307 | 308 => {
                let Some(to) = r.header("location") else {
                    return Ok((r, url));
                };
                url = join(&url, &to);
            }
            // An access token Google no longer takes: one more try with a
            // new one before the sign-in counts as refused.
            401 if acc.google.is_some() && !fresh => {
                fresh = true;
                hops -= 1;
            }
            401 if acc.google.is_some() => return Err(Failure::GoogleSignIn),
            // Google answers 403 when the CalDAV API is off for the
            // project, or the sign-in lacks the calendar permission.
            403 if acc.google.is_some() => {
                return Err(Failure::Other(super::google::refused_text(&r)))
            }
            401 | 403 if method == "PROPFIND" || method == "REPORT" => return Err(Failure::SignIn),
            401 => return Err(Failure::SignIn),
            0 => return Err(Failure::Other(no_answer().into())),
            _ => return Ok((r, url)),
        }
    }
    Err(Failure::Other(
        t("The server kept sending Dolisty elsewhere.").into(),
    ))
}

fn status_error(what: &str, r: &Response) -> Failure {
    let text = String::from_utf8_lossy(&r.body);
    let detail: String = text
        .split(['<', '>'])
        .filter(|s| !s.trim().is_empty() && !s.contains('=') && !s.contains(':'))
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    Failure::Other(
        format!("{what}: HTTP {} {}", r.status, detail.trim())
            .trim()
            .to_string(),
    )
}

// ---------------------------------------------------------------- answers

/// One `<response>` of a multistatus answer, the properties that were found.
#[derive(Clone, Debug, Default)]
struct Entry {
    href: String,
    found: bool,
    etag: Option<String>,
    collection: bool,
    calendar: bool,
    name: Option<String>,
    comps: Vec<String>,
    principal: Option<String>,
    home: Option<String>,
    data: Option<String>,
    /// From current-user-privilege-set: `None` when the server did not say.
    writable: Option<bool>,
}

fn text_of(node: roxmltree::Node) -> String {
    node.descendants()
        .filter(|n| n.is_text())
        .filter_map(|n| n.text())
        .collect()
}

fn child_href(node: roxmltree::Node) -> Option<String> {
    node.descendants()
        .find(|n| n.tag_name().name() == "href")
        .map(|n| text_of(n).trim().to_string())
        .filter(|h| !h.is_empty())
}

fn entries(body: &[u8]) -> Result<Vec<Entry>, String> {
    let text = String::from_utf8_lossy(body);
    let doc = roxmltree::Document::parse(&text).map_err(|e| format!("XML: {e}"))?;
    let mut out = Vec::new();
    for resp in doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "response")
    {
        let mut e = Entry::default();
        for child in resp.children().filter(|n| n.is_element()) {
            match child.tag_name().name() {
                "href" if e.href.is_empty() => e.href = text_of(child).trim().to_string(),
                "status" => {
                    // A whole response with a status: 404 for an item gone.
                    e.found = text_of(child).contains(" 2");
                }
                "propstat" => {
                    let ok = child
                        .children()
                        .find(|n| n.tag_name().name() == "status")
                        .map(|s| text_of(s).contains(" 2"))
                        .unwrap_or(true);
                    if !ok {
                        continue;
                    }
                    e.found = true;
                    let Some(prop) = child.children().find(|n| n.tag_name().name() == "prop")
                    else {
                        continue;
                    };
                    for p in prop.children().filter(|n| n.is_element()) {
                        match p.tag_name().name() {
                            "getetag" => e.etag = Some(text_of(p).trim().to_string()),
                            "resourcetype" => {
                                for r in p.children().filter(|n| n.is_element()) {
                                    match r.tag_name().name() {
                                        "collection" => e.collection = true,
                                        "calendar" => e.calendar = true,
                                        _ => {}
                                    }
                                }
                            }
                            "displayname" => {
                                let name = text_of(p).trim().to_string();
                                if !name.is_empty() {
                                    e.name = Some(name);
                                }
                            }
                            "supported-calendar-component-set" => {
                                e.comps = p
                                    .children()
                                    .filter(|n| n.tag_name().name() == "comp")
                                    .filter_map(|n| n.attribute("name"))
                                    .map(|n| n.to_ascii_uppercase())
                                    .collect();
                            }
                            "current-user-principal" => e.principal = child_href(p),
                            "calendar-home-set" => e.home = child_href(p),
                            "calendar-data" => e.data = Some(text_of(p)),
                            "current-user-privilege-set" => {
                                e.writable = Some(p.descendants().any(|n| {
                                    matches!(
                                        n.tag_name().name(),
                                        "write" | "write-content" | "all" | "bind"
                                    ) && n
                                        .parent()
                                        .is_some_and(|x| x.tag_name().name() == "privilege")
                                }));
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        if !e.href.is_empty() {
            out.push(e);
        }
    }
    Ok(out)
}

const PROPS: &str = r#"<d:propfind xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:resourcetype/><d:displayname/><d:current-user-principal/><c:calendar-home-set/><c:supported-calendar-component-set/><d:current-user-privilege-set/></d:prop></d:propfind>"#;

async fn propfind(acc: &Account, url: &str, depth: &str) -> Result<(Vec<Entry>, String), Failure> {
    let (r, at) = dav(acc, "PROPFIND", url, Some(depth), Some(PROPS.into()), &[]).await?;
    if r.status != 207 {
        return Err(status_error("PROPFIND", &r));
    }
    Ok((entries(&r.body).map_err(Failure::Other)?, at))
}

fn calendar_of(e: &Entry, base: &str) -> Calendar {
    let url = join(base, &e.href);
    let name = e.name.clone().unwrap_or_else(|| {
        url.trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string()
    });
    let any = e.comps.is_empty();
    Calendar {
        url,
        name,
        events: any || e.comps.iter().any(|c| c == "VEVENT"),
        todos: any || e.comps.iter().any(|c| c == "VTODO"),
    }
}

/// Find the account's calendars from the server's address, or take the
/// calendar whose own address was given.
pub async fn discover(acc: Account) -> Result<Found, String> {
    discover_inner(&acc).await.map_err(Failure::text)
}

async fn discover_inner(acc: &Account) -> Result<Found, Failure> {
    let start = with_scheme(&acc.server);
    let mut tries = vec![start.clone()];
    let well_known = format!("{}/.well-known/caldav", origin(&start));
    // Google's addresses are whole already, and it has no well-known one.
    if acc.google.is_none() && canonical(&start) != canonical(&well_known) {
        tries.push(well_known);
    }
    let mut principal = None;
    let mut home = None;
    let mut last_error = None;
    for url in tries {
        match propfind(acc, &url, "0").await {
            Ok((list, at)) => {
                if let Some(e) = list.iter().find(|e| e.calendar) {
                    // The calendar's own address.
                    let cal = calendar_of(e, &at);
                    let parent = cal.url.trim_end_matches('/');
                    let home = parent.rfind('/').map(|i| parent[..=i].to_string());
                    return Ok(Found {
                        calendars: vec![cal],
                        home,
                    });
                }
                home = list
                    .iter()
                    .find_map(|e| e.home.clone())
                    .map(|h| join(&at, &h));
                principal = list
                    .iter()
                    .find_map(|e| e.principal.clone())
                    .map(|h| join(&at, &h));
                if home.is_some() || principal.is_some() {
                    break;
                }
            }
            Err(Failure::SignIn) => return Err(Failure::SignIn),
            Err(Failure::GoogleSignIn) => return Err(Failure::GoogleSignIn),
            Err(e) => last_error = Some(e),
        }
    }
    if home.is_none() {
        let Some(principal) = principal else {
            return Err(last_error.unwrap_or_else(|| {
                Failure::Other(t("No calendars found at this address.").into())
            }));
        };
        let (list, at) = propfind(acc, &principal, "0").await?;
        home = list
            .iter()
            .find_map(|e| e.home.clone())
            .map(|h| join(&at, &h));
    }
    let Some(home) = home else {
        return Err(Failure::Other(
            t("No calendars found at this address.").into(),
        ));
    };
    let (list, at) = propfind(acc, &home, "1").await?;
    let calendars: Vec<Calendar> = list
        .iter()
        .filter(|e| e.calendar && e.writable != Some(false))
        .map(|e| calendar_of(e, &at))
        .filter(|c| c.events || c.todos)
        .collect();
    // No calendar yet is fine: Dolisty can make one.
    Ok(Found {
        calendars,
        home: Some(home),
    })
}

/// Make a new calendar for Dolisty's tasks in the account.
pub async fn make_calendar(
    acc: Account,
    home: String,
    name: String,
    kind: Kind,
) -> Result<Calendar, String> {
    let mut id = [0u8; 6];
    let _ = getrandom::fill(&mut id);
    let slug: String = id.iter().map(|b| format!("{b:02x}")).collect();
    let url = format!("{}/dolisty-{slug}/", home.trim_end_matches('/'));
    let own = match kind {
        Kind::Event => "VEVENT",
        Kind::Todo => "VTODO",
    };
    // Both kinds first, so the person can switch later; some servers take
    // only one.
    for comps in [vec!["VEVENT", "VTODO"], vec![own]] {
        let set: String = comps
            .iter()
            .map(|c| format!(r#"<c:comp name="{c}"/>"#))
            .collect();
        let body = format!(
            r#"<?xml version="1.0" encoding="utf-8"?><c:mkcalendar xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop><d:displayname>{}</d:displayname><c:supported-calendar-component-set>{set}</c:supported-calendar-component-set></d:prop></d:set></c:mkcalendar>"#,
            xml_escape(&name)
        );
        let (r, _) = dav(&acc, "MKCALENDAR", &url, None, Some(body), &[])
            .await
            .map_err(Failure::text)?;
        if (200..300).contains(&r.status) {
            return Ok(Calendar {
                url: canonical(&url),
                name,
                events: comps.contains(&"VEVENT"),
                todos: comps.contains(&"VTODO"),
            });
        }
        if comps.len() == 1 || r.status == 401 {
            return Err(status_error("MKCALENDAR", &r).text());
        }
    }
    unreachable!()
}

/// Every item in the calendar: address → ETag.
async fn list(acc: &Account, calendar: &str) -> Result<HashMap<String, String>, Failure> {
    let body =
        r#"<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:resourcetype/></d:prop></d:propfind>"#;
    let (r, at) = dav(acc, "PROPFIND", calendar, Some("1"), Some(body.into()), &[]).await?;
    if r.status == 404 {
        return Err(Failure::Other(t("The calendar is no longer there.").into()));
    }
    if r.status != 207 {
        return Err(status_error("PROPFIND", &r));
    }
    let me = canonical(calendar.trim_end_matches('/'));
    Ok(entries(&r.body)
        .map_err(Failure::Other)?
        .into_iter()
        .filter(|e| e.found && !e.collection)
        .filter_map(|e| {
            let url = join(&at, &e.href);
            (url.trim_end_matches('/') != me).then_some((url, e.etag.unwrap_or_default()))
        })
        .collect())
}

/// The events near the window: address → ETag. `None` when the server
/// cannot query by time (then the whole calendar is listed).
async fn list_near(
    acc: &Account,
    calendar: &str,
    window: plan::Window,
) -> Result<Option<HashMap<String, String>>, Failure> {
    // A day either side, for time zones; the plan looks at the dates itself.
    let start = window.from - chrono::Duration::days(1);
    let end = window.to + chrono::Duration::days(2);
    let body = format!(
        r#"<?xml version="1.0" encoding="utf-8"?><c:calendar-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/></d:prop><c:filter><c:comp-filter name="VCALENDAR"><c:comp-filter name="VEVENT"><c:time-range start="{}T000000Z" end="{}T000000Z"/></c:comp-filter></c:comp-filter></c:filter></c:calendar-query>"#,
        start.format("%Y%m%d"),
        end.format("%Y%m%d"),
    );
    let (r, at) = dav(acc, "REPORT", calendar, Some("1"), Some(body), &[]).await?;
    match r.status {
        207 => {}
        401 => return Err(status_error("REPORT", &r)),
        404 => return Err(Failure::Other(t("The calendar is no longer there.").into())),
        _ => return Ok(None),
    }
    let me = canonical(calendar.trim_end_matches('/'));
    Ok(Some(
        entries(&r.body)
            .map_err(Failure::Other)?
            .into_iter()
            .filter(|e| e.found && !e.collection)
            .filter_map(|e| {
                let url = join(&at, &e.href);
                (url.trim_end_matches('/') != me).then_some((url, e.etag.unwrap_or_default()))
            })
            .collect(),
    ))
}

/// Read items: address → (ETag, file).
async fn read(
    acc: &Account,
    calendar: &str,
    hrefs: &[String],
) -> Result<HashMap<String, (String, String)>, Failure> {
    let mut out = HashMap::new();
    for chunk in hrefs.chunks(BATCH) {
        let mut body = String::from(
            r#"<?xml version="1.0" encoding="utf-8"?><c:calendar-multiget xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/><c:calendar-data/></d:prop>"#,
        );
        for h in chunk {
            body.push_str(&format!("<d:href>{}</d:href>", xml_escape(path_of(h))));
        }
        body.push_str("</c:calendar-multiget>");
        let (r, at) = dav(acc, "REPORT", calendar, Some("1"), Some(body), &[]).await?;
        if r.status == 207 {
            for e in entries(&r.body).map_err(Failure::Other)? {
                if let (true, Some(data)) = (e.found, e.data) {
                    out.insert(join(&at, &e.href), (e.etag.unwrap_or_default(), data));
                }
            }
            continue;
        }
        // No REPORT: one at a time.
        for h in chunk {
            if let Some(got) = get(acc, h).await? {
                out.insert(h.clone(), got);
            }
        }
    }
    Ok(out)
}

async fn get(acc: &Account, href: &str) -> Result<Option<(String, String)>, Failure> {
    let (r, _) = dav(acc, "GET", href, None, None, &[]).await?;
    match r.status {
        200..=299 => Ok(Some((
            r.header("etag").unwrap_or_default(),
            String::from_utf8_lossy(&r.body).into_owned(),
        ))),
        404 | 410 => Ok(None),
        _ => Err(status_error("GET", &r)),
    }
}

enum Put {
    Done(String),
    Conflict,
}

async fn put(
    acc: &Account,
    href: &str,
    text: String,
    if_match: Option<&str>,
) -> Result<Put, Failure> {
    let cond: (&str, &str) = match if_match {
        Some(e) if !e.is_empty() => ("If-Match", e),
        Some(_) => ("X-Dolisty", "1"),
        None => ("If-None-Match", "*"),
    };
    let (r, _) = dav(
        acc,
        "PUT",
        href,
        None,
        Some(text),
        &[("Content-Type", "text/calendar; charset=utf-8"), cond],
    )
    .await?;
    match r.status {
        200..=299 => Ok(Put::Done(r.header("etag").unwrap_or_default())),
        412 => Ok(Put::Conflict),
        _ => Err(status_error("PUT", &r)),
    }
}

async fn delete(acc: &Account, href: &str) -> Result<(), Failure> {
    let (r, _) = dav(acc, "DELETE", href, None, None, &[]).await?;
    match r.status {
        200..=299 | 404 | 410 => Ok(()),
        _ => Err(status_error("DELETE", &r)),
    }
}

// ---------------------------------------------------------------- the running sync

/// What sync needs from Settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub account: Account,
    pub calendar_url: String,
    pub calendar_name: String,
    pub kind: Kind,
}

/// Edits that keep coming are sent at the latest after this many delays.
const LONGEST_WAIT: u32 = 6;

/// What the Settings page shows.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub busy: bool,
    pub last_sync: Option<DateTime<Local>>,
    pub error: Option<String>,
    /// Tasks in the calendar.
    pub linked: usize,
    /// Sent and taken in, in the last round that did anything.
    pub sent: usize,
    pub received: usize,
}

/// What a round brings back for the app to take in.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Pull, Create and DeleteTask steps.
    pub steps: Vec<Step>,
    /// The links after the round. Pulled and created tasks' fingerprints
    /// are left for the app to fill in.
    pub links: Vec<CalDavLink>,
    /// The snapshot the round worked from.
    pub based_on: Snapshot,
    /// Other apps' events in the calendar, when they changed.
    pub events: Option<Vec<CalendarEvent>>,
}

struct Shared {
    snap: Snapshot,
    rev: u64,
    /// The revision the last round sent.
    sent_rev: u64,
    /// When the snapshot last changed, and when the oldest edit not yet
    /// sent was made.
    edited: web_time::Instant,
    unsent_since: web_time::Instant,
    /// Rounds run so far, finished or failed.
    rounds: u64,
    /// How long edits wait, counted from the last one, before a round
    /// sends them: a burst of edits goes out once.
    delay: Duration,
    outcome: Option<Outcome>,
    /// An outcome is out and not yet taken in.
    waiting: bool,
    status: Status,
    stop: bool,
    poke: bool,
}

/// Calendar sync while it is on. Dropping it stops it.
pub struct Sync {
    pub config: Config,
    shared: Arc<Mutex<Shared>>,
}

impl Drop for Sync {
    fn drop(&mut self) {
        if let Ok(mut s) = self.shared.lock() {
            s.stop = true;
        }
    }
}

impl Sync {
    pub fn start(
        config: Config,
        snap: Snapshot,
        delay: Duration,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        let shared = Arc::new(Mutex::new(Shared {
            snap,
            rev: 1,
            sent_rev: 0,
            edited: web_time::Instant::now(),
            unsent_since: web_time::Instant::now(),
            rounds: 0,
            delay,
            outcome: None,
            waiting: false,
            status: Status {
                busy: true,
                ..Status::default()
            },
            stop: false,
            poke: true,
        }));
        spawn(run(config.clone(), shared.clone(), Arc::new(wake)));
        Sync { config, shared }
    }

    /// The app's tasks as they are now; sent once edits pause for the
    /// delay.
    pub fn publish(&self, snap: Snapshot) {
        if let Ok(mut s) = self.shared.lock() {
            if s.snap != snap {
                s.snap = snap;
                s.bump();
            }
        }
    }

    /// Send what waits now, without the delay (Dolisty is closing). Returns
    /// the round to wait for (see `rounds`), or `None` when nothing waits.
    pub fn flush(&self, snap: Snapshot) -> Option<u64> {
        let mut s = self.shared.lock().ok()?;
        if s.snap != snap {
            s.snap = snap;
            s.bump();
        }
        if s.rev == s.sent_rev {
            return None;
        }
        s.poke = true;
        // A round under way started from older tasks: wait for the next.
        Some(s.rounds + if s.status.busy { 2 } else { 1 })
    }

    /// How long edits wait before they are sent.
    pub fn set_delay(&self, delay: Duration) {
        if let Ok(mut s) = self.shared.lock() {
            s.delay = delay;
        }
    }

    /// How many rounds ran so far.
    pub fn rounds(&self) -> u64 {
        self.shared.lock().map(|s| s.rounds).unwrap_or(u64::MAX)
    }

    /// What the last round brought, once.
    pub fn take(&self) -> Option<Outcome> {
        self.shared.lock().ok()?.outcome.take()
    }

    /// The outcome is taken in: the next round starts from this, soon if
    /// some task waits to be sent (one that taking it in made, say).
    pub fn taken_in(&self, snap: Snapshot) {
        if let Ok(mut s) = self.shared.lock() {
            s.status.linked = snap.links.len();
            if s.status.error.is_none() && plan::pending(&snap) {
                s.bump();
            }
            s.snap = snap;
            s.waiting = false;
        }
    }

    pub fn status(&self) -> Status {
        self.shared
            .lock()
            .map(|s| s.status.clone())
            .unwrap_or_default()
    }

    /// Sync now (the Sync now button).
    pub fn poke(&self) {
        if let Ok(mut s) = self.shared.lock() {
            s.poke = true;
        }
    }
}

impl Shared {
    /// The tasks changed: a round is due once they settle.
    fn bump(&mut self) {
        let now = web_time::Instant::now();
        if self.rev == self.sent_rev {
            self.unsent_since = now;
        }
        self.rev += 1;
        self.edited = now;
    }
}

/// Whether a round is due. Edits wait until none came for `delay` (or the
/// oldest has waited `LONGEST_WAIT` delays), and a look at the calendar
/// waits for them too, so half-made edits are not sent; Sync now and
/// closing don't wait.
fn due(
    poke: bool,
    unsent: bool,
    since_edit: Duration,
    since_first: Duration,
    since_look: Duration,
    delay: Duration,
) -> bool {
    let settled = !unsent || since_edit >= delay || since_first >= delay * LONGEST_WAIT;
    poke || (settled && (unsent || since_look >= POLL))
}

/// Events of other apps, kept between rounds: address → (ETag, events).
type Foreign = HashMap<String, (String, Vec<CalendarEvent>)>;

async fn run(
    config: Config,
    shared: Arc<Mutex<Shared>>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    let mut last_look = web_time::Instant::now();
    let mut foreign: Foreign = HashMap::new();
    let mut first = true;
    loop {
        let (stop, poke, rev, sent_rev, edited, first_edit, waiting, delay) = match shared.lock() {
            Ok(s) => (
                s.stop,
                s.poke,
                s.rev,
                s.sent_rev,
                s.edited,
                s.unsent_since,
                s.waiting,
                s.delay,
            ),
            Err(_) => return,
        };
        if stop {
            return;
        }
        let due = due(
            poke,
            rev != sent_rev,
            edited.elapsed(),
            first_edit.elapsed(),
            last_look.elapsed(),
            delay,
        );
        if waiting || !due {
            sleep(Duration::from_millis(400)).await;
            continue;
        }
        let (snap, rev) = match shared.lock() {
            Ok(mut s) => {
                s.poke = false;
                s.status.busy = true;
                (s.snap.clone(), s.rev)
            }
            Err(_) => return,
        };
        wake();
        last_look = web_time::Instant::now();
        let result = round(&config, snap, &mut foreign, first).await;
        first = false;
        if let Ok(mut s) = shared.lock() {
            s.status.busy = false;
            s.rounds += 1;
            match result {
                Ok((outcome, sent, failed)) => {
                    let received = outcome.steps.len();
                    if sent + received > 0 {
                        s.status.sent = sent;
                        s.status.received = received;
                    }
                    s.status.linked = outcome.links.len();
                    s.status.last_sync = Some(Local::now());
                    s.status.error = failed;
                    s.outcome = Some(outcome);
                    s.waiting = true;
                    s.sent_rev = rev;
                }
                Err(e) => s.status.error = Some(e.text()),
            }
        }
        wake();
    }
}

/// One look at the calendar: send what changed here, bring back what
/// changed there. Returns the outcome, how many changes were sent, and the
/// first error of a change that could not be sent.
async fn round(
    config: &Config,
    snap: Snapshot,
    foreign: &mut Foreign,
    first: bool,
) -> Result<(Outcome, usize, Option<String>), Failure> {
    let acc = &config.account;
    let kind = config.kind;
    // With a window, events are listed only near it (to-do lists are
    // short, and to-dos without a date belong to no time).
    let near = match snap.window {
        Some(w) if kind == Kind::Event => list_near(acc, &config.calendar_url, w).await?,
        _ => None,
    };
    let windowed = near.is_some();
    let mut listing = match near {
        Some(l) => l,
        None => list(acc, &config.calendar_url).await?,
    };
    let mut links: Vec<CalDavLink> = snap
        .links
        .iter()
        .map(|l| CalDavLink {
            href: canonical(&l.href),
            ..l.clone()
        })
        .collect();
    let snap = Snapshot {
        links: links.clone(),
        ..snap
    };

    // Tasks near the window whose item the listing left out: moved away
    // there, or deleted. Read them to tell which.
    let mut files: HashMap<String, (String, String)> = HashMap::new();
    if windowed {
        let near_here: HashSet<&str> = snap
            .locals
            .iter()
            .filter(|l| l.in_window)
            .map(|l| l.task_id.as_str())
            .collect();
        let missing: Vec<String> = links
            .iter()
            .filter(|l| near_here.contains(l.task_id.as_str()) && !listing.contains_key(&l.href))
            .map(|l| l.href.clone())
            .collect();
        if !missing.is_empty() {
            for (href, (etag, text)) in read(acc, &config.calendar_url, &missing).await? {
                listing.insert(href.clone(), etag.clone());
                files.insert(href, (etag, text));
            }
        }
    }

    // Every event a task: other apps' events are read again, to take in.
    let adopting = snap.adopt && !foreign.is_empty();
    if adopting {
        foreign.clear();
    }
    // Read what is new or changed (other apps' events only when they change).
    let wanted: Vec<String> = plan::to_fetch(&links, &listing)
        .into_iter()
        .filter(|h| !files.contains_key(h))
        .filter(|h| {
            foreign
                .get(h)
                .is_none_or(|(e, _)| e.is_empty() || Some(e) != listing.get(h))
        })
        .collect();
    files.extend(read(acc, &config.calendar_url, &wanted).await?);
    let mut fetched: HashMap<String, (String, Remote)> = HashMap::new();
    let before = foreign.len();
    let mut events_changed = first || adopting;
    foreign.retain(|h, _| {
        let keep = listing.contains_key(h);
        events_changed |= !keep;
        keep
    });
    events_changed |= foreign.len() != before;
    for (href, (etag, text)) in files {
        let etag = if etag.is_empty() {
            listing.get(&href).cloned().unwrap_or_default()
        } else {
            etag
        };
        let Some(remote) = plan::parse(&text) else {
            continue;
        };
        let ours = remote.uid.ends_with("@dolisty") && remote.kind == kind;
        if remote.kind == Kind::Event && !ours && !snap.adopt {
            let events = crate::core::ics::parse(&text, &config.calendar_name).events;
            foreign.insert(href.clone(), (etag.clone(), events));
            events_changed = true;
        }
        fetched.insert(href, (etag, remote));
    }

    let steps = plan::plan(&snap, &listing, &fetched);
    let locals: HashMap<&str, &plan::Local> = snap
        .locals
        .iter()
        .map(|l| (l.task_id.as_str(), l))
        .collect();
    let mut for_app = Vec::new();
    let mut sent = 0;
    let mut failed: Option<String> = None;
    let now = Utc::now();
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
                mut if_match,
                mut base,
            } => {
                let Some(local) = locals.get(task_id.as_str()) else {
                    continue;
                };
                if if_match.is_some() && base.is_none() {
                    // Read it first, to keep what other apps put in it.
                    match get(acc, &href).await {
                        Ok(Some((etag, text))) => {
                            if !etag.is_empty() {
                                if_match = Some(etag);
                            }
                            base = Some(text);
                        }
                        Ok(None) => if_match = None,
                        Err(e) => {
                            failed.get_or_insert(e.text());
                            continue;
                        }
                    }
                }
                let text = plan::render(
                    &uid,
                    &local.item,
                    kind,
                    &local.reminders,
                    base.as_deref(),
                    now,
                );
                match put(acc, &href, text, if_match.as_deref()).await {
                    Ok(Put::Done(etag)) => {
                        sent += 1;
                        set_link(
                            &mut links,
                            CalDavLink {
                                task_id,
                                uid,
                                href,
                                etag,
                                hash: local.fingerprint.clone(),
                            },
                        );
                    }
                    Ok(Put::Conflict) => {
                        // Changed there meanwhile: read it again next round.
                        if let Some(l) = links.iter_mut().find(|l| l.task_id == task_id) {
                            l.etag.clear();
                        }
                    }
                    Err(e) => {
                        failed.get_or_insert(e.text());
                    }
                }
            }
            Step::Delete { task_id, href } => match delete(acc, &href).await {
                Ok(()) => {
                    sent += 1;
                    links.retain(|l| l.task_id != task_id);
                }
                Err(e) => {
                    failed.get_or_insert(e.text());
                }
            },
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
                ref etag,
                ref href,
                ..
            } => {
                let uid = links
                    .iter()
                    .find(|l| l.task_id == *task_id)
                    .map(|l| l.uid.clone())
                    .or_else(|| {
                        if let Step::Pull { remote, .. } = &step {
                            Some(remote.uid.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default();
                set_link(
                    &mut links,
                    CalDavLink {
                        task_id: task_id.clone(),
                        uid,
                        href: href.clone(),
                        etag: etag.clone(),
                        // Filled in once the change is taken in.
                        hash: String::new(),
                    },
                );
                for_app.push(step);
            }
            Step::Create {
                ref task_id,
                ref href,
                ref etag,
                ref remote,
            } => {
                set_link(
                    &mut links,
                    CalDavLink {
                        task_id: task_id.clone(),
                        uid: remote.uid.clone(),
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
    let events = events_changed.then(|| {
        let mut all: Vec<CalendarEvent> = foreign.values().flat_map(|(_, e)| e.clone()).collect();
        all.sort_by_key(|e| e.start);
        all
    });
    Ok((
        Outcome {
            steps: for_app,
            links,
            based_on: snap,
            events,
        },
        sent,
        failed,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_wait_for_a_pause() {
        let d = Duration::from_secs(10);
        let s = Duration::from_secs;
        // Nothing waits: only the regular look.
        assert!(!due(false, false, s(0), s(0), s(5), d));
        assert!(due(false, false, s(0), s(0), POLL, d));
        // An edit 2 s ago waits, even past the regular look.
        assert!(!due(false, true, s(2), s(2), s(5), d));
        assert!(!due(false, true, s(2), s(20), POLL, d));
        // Quiet for the delay: sent.
        assert!(due(false, true, s(10), s(30), s(5), d));
        // Edits that keep coming are sent at the latest after six delays.
        assert!(due(false, true, s(1), s(60), s(5), d));
        // Sync now (and closing) don't wait.
        assert!(due(true, true, s(0), s(0), s(0), d));
    }

    #[test]
    fn addresses() {
        assert_eq!(
            with_scheme("caldav.fastmail.com"),
            "https://caldav.fastmail.com"
        );
        assert_eq!(
            join(
                "https://caldav.icloud.com/",
                "https://p42-caldav.icloud.com/123/calendars/"
            ),
            "https://p42-caldav.icloud.com/123/calendars/"
        );
        assert_eq!(
            join(
                "https://dav.example/remote.php/dav/",
                "/remote.php/dav/calendars/me%40x.org/home/"
            ),
            "https://dav.example/remote.php/dav/calendars/me@x.org/home/"
        );
        assert_eq!(
            join("https://dav.example/a/b/", "c.ics"),
            "https://dav.example/a/b/c.ics"
        );
        assert_eq!(canonical("https://x/a%20b%2fc"), "https://x/a%20b%2Fc");
        assert_eq!(path_of("https://x.org/a/b.ics"), "/a/b.ics");
        assert_eq!(
            host("https://caldav.fastmail.com/dav/calendars/"),
            "caldav.fastmail.com"
        );
    }

    #[test]
    fn reads_multistatus_answers() {
        let body = br#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:cal="urn:ietf:params:xml:ns:caldav" xmlns:cs="http://calendarserver.org/ns/">
 <d:response><d:href>/cal/me/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><d:current-user-principal><d:href>/principals/me/</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
  <d:propstat><d:prop><cal:calendar-home-set/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>
 </d:response>
 <d:response><d:href>/cal/me/work/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/><cal:calendar/></d:resourcetype><d:displayname>Work</d:displayname>
   <cal:supported-calendar-component-set><cal:comp name="VEVENT"/></cal:supported-calendar-component-set>
   <d:current-user-privilege-set><d:privilege><d:read/></d:privilege></d:current-user-privilege-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
 </d:response>
 <D:response xmlns:D="DAV:"><D:href>/cal/me/work/a.ics</D:href><D:propstat><D:prop><D:getetag>"e1"</D:getetag><C:calendar-data xmlns:C="urn:ietf:params:xml:ns:caldav"><![CDATA[BEGIN:VCALENDAR
END:VCALENDAR]]></C:calendar-data></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
 <d:response><d:href>/cal/me/work/gone.ics</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>
</d:multistatus>"#;
        let e = entries(body).unwrap();
        assert_eq!(e.len(), 4);
        assert_eq!(e[0].principal.as_deref(), Some("/principals/me/"));
        assert!(e[0].home.is_none());
        assert!(e[1].calendar && e[1].collection);
        assert_eq!(e[1].name.as_deref(), Some("Work"));
        assert_eq!(e[1].comps, vec!["VEVENT"]);
        assert_eq!(e[1].writable, Some(false));
        assert_eq!(e[2].etag.as_deref(), Some("\"e1\""));
        assert!(e[2].data.as_deref().unwrap().starts_with("BEGIN:VCALENDAR"));
        assert!(!e[3].found);
        let cal = calendar_of(&e[1], "https://dav.example/cal/me/");
        assert_eq!(cal.url, "https://dav.example/cal/me/work/");
        assert!(cal.events && !cal.todos);
    }
}
