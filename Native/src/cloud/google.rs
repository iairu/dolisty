//! Google Calendar: Google's CalDAV addresses, and signing in with Google.
//!
//! Google's CalDAV API (`apidata.googleusercontent.com/caldav/v2`) takes
//! only OAuth 2.0: a Google sign-in page in the browser, then a refresh
//! token that Dolisty keeps and trades for short-lived access tokens. Like
//! the Dropbox App key, the OAuth client is the person's own (a "Desktop
//! app" client made in their Google Cloud project, with the CalDAV API on),
//! unless the build carries one (`DOLISTY_GOOGLE_CLIENT_ID` and
//! `DOLISTY_GOOGLE_CLIENT_SECRET`). A desktop client's secret is not secret
//! (Google says so for installed apps); PKCE protects the sign-in.
//!
//! The older address, `www.google.com/calendar/dav`, took an app password.
//! Google calls it deprecated; syncs made with it keep working for as long
//! as Google answers there.
//!
//! The sign-in page sends the browser back to a one-off listener on this
//! computer (`http://127.0.0.1:<port>`), Google's "loopback" flow for
//! desktop apps; it is not in the web app.

use super::caldav::{self, Account, Found};
use super::http::{self, Request, Response};
use super::{base64url, encode, form, json_field, random};
use crate::i18n::t;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use web_time::Instant;

/// What the sign-in asks for: the calendars, and the account's email
/// address (to find its main calendar without typing it).
pub const SCOPE: &str = "openid email https://www.googleapis.com/auth/calendar";

/// The OAuth client this build carries, if any.
pub const CLIENT_ID: &str = match option_env!("DOLISTY_GOOGLE_CLIENT_ID") {
    Some(id) => id,
    None => "",
};
pub const CLIENT_SECRET: &str = match option_env!("DOLISTY_GOOGLE_CLIENT_SECRET") {
    Some(s) => s,
    None => "",
};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
const CALDAV: &str = "https://apidata.googleusercontent.com/caldav/v2/";
const LEGACY: &str = "https://www.google.com/calendar/dav/";

/// A Google sign-in that requests carry instead of a password.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GoogleAuth {
    /// The OAuth client the refresh token belongs to (the person's own,
    /// or the build's when they left it empty).
    pub client_id: String,
    pub client_secret: String,
    pub refresh_token: String,
}

/// Whether this build carries a client, so the person needs none of their own.
pub fn has_built_in() -> bool {
    !CLIENT_ID.trim().is_empty()
}

/// The client to sign in with: the person's own, or the build's.
pub fn client(id: &str, secret: &str) -> (String, String) {
    if id.trim().is_empty() {
        (CLIENT_ID.to_string(), CLIENT_SECRET.to_string())
    } else {
        (id.trim().to_string(), secret.trim().to_string())
    }
}

/// Whether `id` looks like a Google OAuth client ID. Empty is fine when the
/// build carries one.
pub fn client_id_ok(id: &str) -> bool {
    let id = id.trim();
    (id.is_empty() && has_built_in())
        || (id.ends_with(".apps.googleusercontent.com")
            && id.len() > ".apps.googleusercontent.com".len()
            && !id.contains(char::is_whitespace))
}

// ---------------------------------------------------------------- addresses

fn escape_id(calendar_id: &str) -> String {
    calendar_id
        .trim()
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.@".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// The CalDAV address of a Google calendar: the CalDAV API's, which takes
/// a Google sign-in (`oauth`), or the legacy one, which took an app password.
pub fn address(calendar_id: &str, oauth: bool) -> String {
    let base = if oauth { CALDAV } else { LEGACY };
    format!("{base}{}/events/", escape_id(calendar_id))
}

/// The calendar ID in a Google CalDAV address, either kind.
pub fn id_of(url: &str) -> Option<String> {
    let rest = url
        .split("/caldav/v2/")
        .nth(1)
        .or_else(|| url.split("/calendar/dav/").nth(1))?;
    let id = rest.split('/').next().filter(|s| !s.is_empty())?;
    Some(caldav::canonical(id).replace("%23", "#"))
}

/// Google's calendars: the main one, the IDs pasted, and any the account
/// lists. Each is looked up at its own address. `account.user` is the
/// Gmail address; with `account.google` set, the CalDAV API is used.
pub async fn find(account: Account, ids: Vec<String>) -> Result<Found, String> {
    let oauth = account.google.is_some();
    let user = account.user.trim().to_string();
    let mut found = Found::default();
    let mut first_error = None;
    let at = |server: String| Account {
        server,
        ..account.clone()
    };
    let principal = address(&user, oauth).replace("/events/", "/user/");
    match caldav::discover(at(principal)).await {
        Ok(f) => found
            .calendars
            .extend(f.calendars.into_iter().filter(|c| c.events)),
        Err(e) => {
            first_error = Some(e);
        }
    }
    let mut wanted = vec![user.clone()];
    wanted.extend(ids);
    for id in wanted {
        let url = caldav::canonical(&address(&id, oauth));
        if found
            .calendars
            .iter()
            .any(|c| caldav::canonical(&c.url) == url)
        {
            continue;
        }
        match caldav::discover(at(address(&id, oauth))).await {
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

/// A Google address, sent instead to a stand-in on this computer when
/// `DOLISTY_GOOGLE_TEST_SERVER=http://127.0.0.1:<port>` is set (the tests
/// do this). Anything but a loopback address is ignored.
pub fn api(url: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(base) = std::env::var("DOLISTY_GOOGLE_TEST_SERVER") {
        let base = base.trim_end_matches('/');
        let local = base.starts_with("http://127.0.0.1:") || base.starts_with("http://localhost:");
        for host in [
            "https://oauth2.googleapis.com",
            "https://apidata.googleusercontent.com",
            "https://www.google.com",
        ] {
            if local && url.starts_with(host) {
                return format!("{base}{}", &url[host.len()..]);
            }
        }
    }
    url.to_string()
}

// ---------------------------------------------------------------- tokens

/// Why no access token came.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenError {
    /// The refresh token no longer works: signed out, taken back, or (for
    /// a client still in "Testing") older than seven days.
    Expired,
    Other(String),
}

/// What the person reads when the sign-in stopped working.
pub fn expired_text() -> &'static str {
    t("Google sign-in has run out or was taken back. Sign in with Google again. If this keeps happening every week, your Google Cloud app is still in Testing: publish it (Google Auth Platform → Audience → Publish app).")
}

/// Access tokens in use, by refresh token, with when they run out.
fn cache() -> &'static Mutex<HashMap<String, (String, Instant)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (String, Instant)>>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

fn google_error(r: &Response) -> String {
    let text = String::from_utf8_lossy(&r.body);
    let detail = json_field(&r.body, "error_description")
        .or_else(|| json_field(&r.body, "error"))
        .or_else(|| {
            let v: serde_json::Value = serde_json::from_slice(&r.body).ok()?;
            v.get("error")?.get("message")?.as_str().map(str::to_string)
        })
        .unwrap_or_else(|| text.chars().take(160).collect());
    format!("Google {}: {}", r.status, detail.trim())
}

/// A token to send as `Authorization: Bearer`. `fresh` asks Google for a
/// new one even when the last is still good (it was refused).
pub async fn access_token(auth: &GoogleAuth, fresh: bool) -> Result<String, TokenError> {
    if !fresh {
        if let Ok(c) = cache().lock() {
            if let Some((token, until)) = c.get(&auth.refresh_token) {
                if Instant::now() < *until {
                    return Ok(token.clone());
                }
            }
        }
    }
    let (id, secret) = client(&auth.client_id, &auth.client_secret);
    let mut pairs = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", auth.refresh_token.as_str()),
        ("client_id", id.as_str()),
    ];
    if !secret.is_empty() {
        pairs.push(("client_secret", secret.as_str()));
    }
    let r = http::send(Request::form(&api(TOKEN_URL), form(&pairs)))
        .await
        .map_err(TokenError::Other)?;
    match r.status {
        200 => {
            let token = json_field(&r.body, "access_token")
                .ok_or_else(|| TokenError::Other(google_error(&r)))?;
            let secs = serde_json::from_slice::<serde_json::Value>(&r.body)
                .ok()
                .and_then(|v| v.get("expires_in")?.as_u64())
                .unwrap_or(3600);
            // A minute early, so a token never runs out mid-round.
            let until = Instant::now() + Duration::from_secs(secs.saturating_sub(60).max(30));
            if let Ok(mut c) = cache().lock() {
                c.insert(auth.refresh_token.clone(), (token.clone(), until));
            }
            Ok(token)
        }
        0 => Err(TokenError::Other(
            t("No answer from Google. Check the connection.").into(),
        )),
        400 | 401 if json_field(&r.body, "error").as_deref() == Some("invalid_grant") => {
            forget(&auth.refresh_token);
            Err(TokenError::Expired)
        }
        _ => Err(TokenError::Other(google_error(&r))),
    }
}

/// Drop the access token kept for `refresh_token`.
pub fn forget(refresh_token: &str) {
    if let Ok(mut c) = cache().lock() {
        c.remove(refresh_token);
    }
}

/// Let go of a sign-in, so its token stops working (best effort).
pub async fn sign_out(auth: GoogleAuth) {
    forget(&auth.refresh_token);
    let _ = http::send(Request::form(
        &api(REVOKE_URL),
        form(&[("token", auth.refresh_token.as_str())]),
    ))
    .await;
}

/// What a refused CalDAV request says, with what to do about the usual
/// cause: the CalDAV API is not on in the Google Cloud project.
pub fn refused_text(r: &Response) -> String {
    let e = google_error(r);
    if e.contains("has not been used")
        || e.contains("is disabled")
        || e.contains("SERVICE_DISABLED")
    {
        format!(
            "{e} {}",
            t("Turn on the CalDAV API for your Google Cloud project (APIs & Services → Library → CalDAV API → Enable), wait a minute and try again.")
        )
    } else {
        e
    }
}

// ---------------------------------------------------------------- sign-in

/// A finished sign-in.
#[derive(Clone, Debug, PartialEq)]
pub struct Signed {
    pub auth: GoogleAuth,
    /// The account's email address, from Google's answer.
    pub email: Option<String>,
}

/// A sign-in under way: the PKCE verifier and the state it was sent with.
#[derive(Clone, Debug)]
pub struct Pkce {
    pub verifier: String,
    pub state: String,
}

impl Pkce {
    pub fn new() -> Pkce {
        Pkce {
            verifier: base64url(&random::<32>()),
            state: base64url(&random::<12>()),
        }
    }
    fn challenge(&self) -> String {
        base64url(&Sha256::digest(self.verifier.as_bytes()))
    }
    /// Google's sign-in page, sending the browser back to `redirect`.
    pub fn url(&self, client_id: &str, redirect: &str, login_hint: &str) -> String {
        let mut url = format!(
            "{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}&access_type=offline&prompt=consent",
            encode(client_id),
            encode(redirect),
            encode(SCOPE),
            self.challenge(),
            encode(&self.state),
        );
        if login_hint.contains('@') {
            url.push_str(&format!("&login_hint={}", encode(login_hint.trim())));
        }
        url
    }
}

impl Default for Pkce {
    fn default() -> Self {
        Pkce::new()
    }
}

fn unbase64url(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.trim_end_matches('=').bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return None,
        } as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

/// The email address in an ID token. It came straight from Google's token
/// endpoint over TLS, so its signature needs no check here.
pub fn email_of_id_token(id_token: &str) -> Option<String> {
    let payload = unbase64url(id_token.split('.').nth(1)?)?;
    let v: serde_json::Value = serde_json::from_slice(&payload).ok()?;
    v.get("email")?.as_str().map(str::to_string)
}

/// Trade the code from the sign-in page for a refresh token.
pub async fn exchange(
    code: &str,
    pkce: &Pkce,
    redirect: &str,
    client_id: &str,
    client_secret: &str,
) -> Result<Signed, String> {
    let mut pairs = vec![
        ("code", code.trim()),
        ("grant_type", "authorization_code"),
        ("code_verifier", pkce.verifier.as_str()),
        ("client_id", client_id),
        ("redirect_uri", redirect),
    ];
    if !client_secret.is_empty() {
        pairs.push(("client_secret", client_secret));
    }
    let r = http::send(Request::form(&api(TOKEN_URL), form(&pairs))).await?;
    if r.status != 200 {
        let e = google_error(&r);
        return Err(
            if e.contains("client_secret is missing")
                || e.contains("invalid_client")
                || e.contains("Unauthorized")
            {
                format!("{e} {}", t("Check the client ID and client secret: copy both from the same Desktop app client."))
            } else {
                e
            },
        );
    }
    let refresh_token = json_field(&r.body, "refresh_token")
        .ok_or_else(|| t("Google did not send a sign-in token. Try again.").to_string())?;
    let email = json_field(&r.body, "id_token").and_then(|t| email_of_id_token(&t));
    if let Some(access) = json_field(&r.body, "access_token") {
        if let Ok(mut c) = cache().lock() {
            c.insert(
                refresh_token.clone(),
                (access, Instant::now() + Duration::from_secs(30 * 60)),
            );
        }
    }
    Ok(Signed {
        auth: GoogleAuth {
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
            refresh_token,
        },
        email,
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::*;

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    /// How long the sign-in page may take.
    pub const WAIT: Duration = Duration::from_secs(5 * 60);

    /// The one-off listener the sign-in page sends the browser back to.
    pub struct Loopback {
        listener: TcpListener,
        pub redirect: String,
    }

    impl Loopback {
        pub fn new() -> Result<Loopback, String> {
            let listener =
                TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|e| e.to_string())?;
            let port = listener.local_addr().map_err(|e| e.to_string())?.port();
            listener.set_nonblocking(true).map_err(|e| e.to_string())?;
            Ok(Loopback {
                listener,
                redirect: format!("http://127.0.0.1:{port}"),
            })
        }

        /// Wait for the browser to come back with the code (or an error),
        /// for at most `wait`, or until `cancel` is set.
        pub fn code(
            &self,
            state: &str,
            wait: Duration,
            cancel: &AtomicBool,
        ) -> Result<String, String> {
            let until = std::time::Instant::now() + wait;
            loop {
                if cancel.load(Ordering::Relaxed) {
                    return Err(t("Sign-in cancelled.").into());
                }
                if std::time::Instant::now() > until {
                    return Err(t("The Google sign-in page took too long. Try again.").into());
                }
                match self.listener.accept() {
                    Ok((stream, _)) => {
                        if let Some(answer) = answer(stream, state) {
                            return answer;
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    Err(e) => return Err(e.to_string()),
                }
            }
        }
    }

    /// Read one request: `None` when it is not the sign-in's (a favicon).
    fn answer(mut stream: TcpStream, state: &str) -> Option<Result<String, String>> {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = Vec::new();
        let mut chunk = [0u8; 2048];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16 * 1024 {
            match stream.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
        }
        let head = String::from_utf8_lossy(&buf);
        let target = head.lines().next()?.split(' ').nth(1)?.to_string();
        let query = match target.split_once('?') {
            Some((_, q)) if target.starts_with("/?") => q,
            _ => {
                let _ = stream.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                return None;
            }
        };
        let params: HashMap<String, String> = query
            .split('&')
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| (k.to_string(), crate::cloud::decode(&v.replace('+', " "))))
            .collect();
        let result = if params.get("state").map(String::as_str) != Some(state) {
            Err(t("The sign-in answer did not match. Try again.").to_string())
        } else if let Some(code) = params.get("code") {
            Ok(code.clone())
        } else if params.get("error").map(String::as_str) == Some("access_denied") {
            Err(t("Google sign-in was cancelled.").to_string())
        } else {
            Err(format!(
                "Google: {}",
                params.get("error").cloned().unwrap_or_default()
            ))
        };
        let (title, text) = match &result {
            Ok(_) => (
                t("Signed in to Google"),
                t("Dolisty is signed in. You can close this tab and go back to Dolisty."),
            ),
            Err(_) => (
                t("Google sign-in did not finish"),
                t("Go back to Dolisty to see why and try again."),
            ),
        };
        let page = format!(
            "<!doctype html><meta charset=utf-8><title>Dolisty</title><body style=\"font-family:system-ui,sans-serif;max-width:32em;margin:4em auto;padding:0 1em\"><h1 style=\"font-size:1.4em\">{}</h1><p>{}</p>",
            html(title),
            html(text)
        );
        let _ = stream.write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{page}",
                page.len()
            )
            .as_bytes(),
        );
        let _ = stream.flush();
        Some(result)
    }

    fn html(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// Sign in with Google from start to end: start the listener, hand the
    /// sign-in page to `open` (the browser), wait for the code and trade it
    /// for a refresh token. Blocks; run it off the interface's thread.
    pub fn sign_in(
        client_id: &str,
        client_secret: &str,
        login_hint: &str,
        cancel: Arc<AtomicBool>,
        open: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<Signed, String> {
        let (id, secret) = client(client_id, client_secret);
        if id.is_empty() {
            return Err(t("Enter the client ID of your Google Cloud app first.").into());
        }
        let loopback = Loopback::new()?;
        let pkce = Pkce::new();
        open(&pkce.url(&id, &loopback.redirect, login_hint))?;
        let code = loopback.code(&pkce.state, WAIT, &cancel)?;
        pollster::block_on(exchange(&code, &pkce, &loopback.redirect, &id, &secret))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(
            address("me@gmail.com", false),
            "https://www.google.com/calendar/dav/me@gmail.com/events/"
        );
        assert_eq!(
            address(" en.usa#holiday@group.v.calendar.google.com ", true),
            "https://apidata.googleusercontent.com/caldav/v2/en.usa%23holiday@group.v.calendar.google.com/events/"
        );
        for oauth in [false, true] {
            assert_eq!(
                id_of(&address("a#b@group.calendar.google.com", oauth)).as_deref(),
                Some("a#b@group.calendar.google.com")
            );
        }
        assert_eq!(
            id_of("https://apidata.googleusercontent.com/caldav/v2/me%40gmail.com/user/")
                .as_deref(),
            Some("me@gmail.com")
        );
        assert_eq!(id_of("https://caldav.icloud.com/123/"), None);
    }

    #[test]
    fn client_ids() {
        assert!(client_id_ok("123-abc.apps.googleusercontent.com"));
        assert!(!client_id_ok(".apps.googleusercontent.com"));
        assert!(!client_id_ok("123 abc.apps.googleusercontent.com"));
        assert!(!client_id_ok("abc"));
        assert_eq!(
            client(" x.apps.googleusercontent.com ", " s ").0,
            "x.apps.googleusercontent.com"
        );
    }

    #[test]
    fn sign_in_page() {
        let p = Pkce::new();
        let url = p.url(
            "id.apps.googleusercontent.com",
            "http://127.0.0.1:5000",
            "me@gmail.com",
        );
        assert!(url.starts_with(
            "https://accounts.google.com/o/oauth2/v2/auth?client_id=id.apps.googleusercontent.com"
        ));
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5000"));
        assert!(url.contains("access_type=offline"));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fcalendar"));
        assert!(url.contains("login_hint=me%40gmail.com"));
        assert!(!p.url("i", "r", "").contains("login_hint"));
    }

    #[test]
    fn id_token_email() {
        let payload = base64url(br#"{"iss":"https://accounts.google.com","email":"me@gmail.com"}"#);
        assert_eq!(
            email_of_id_token(&format!("e30.{payload}.sig")).as_deref(),
            Some("me@gmail.com")
        );
        assert_eq!(email_of_id_token("garbage"), None);
    }
}
