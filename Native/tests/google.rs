//! Signing in with Google and syncing through Google's CalDAV API, against
//! a stand-in for Google on this computer (`DOLISTY_GOOGLE_TEST_SERVER`):
//! the browser's trip through the sign-in page, the code traded for a
//! refresh token, bearer tokens on CalDAV requests, a new access token when
//! one is refused, and a sign-in that was taken back.

use dolisty::cloud::caldav::{self, Account};
use dolisty::cloud::google::{self, GoogleAuth};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const CLIENT: &str = "123-test.apps.googleusercontent.com";
const SECRET: &str = "GOCSPX-test";

/// What the stand-in saw.
#[derive(Default)]
struct Seen {
    token_forms: Vec<String>,
    auth_headers: Vec<String>,
}

fn seen() -> &'static Mutex<Seen> {
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    SEEN.get_or_init(Default::default)
}

fn b64url(bytes: &[u8]) -> String {
    dolisty::cloud::base64url(bytes)
}

fn read_request(s: &mut TcpStream) -> (String, String, Vec<(String, String)>, String) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        let n = s.read(&mut chunk).unwrap_or(0);
        if n == 0 {
            break buf.len();
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i + 4;
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.lines();
    let first = lines.next().unwrap_or_default().to_string();
    let mut parts = first.split(' ');
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let len: usize = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = s.read(&mut chunk).unwrap_or(0);
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    (
        method,
        path,
        headers,
        String::from_utf8_lossy(&body).to_string(),
    )
}

fn reply(s: &mut TcpStream, status: &str, kind: &str, body: &str) {
    let _ = s.write_all(
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .as_bytes(),
    );
}

fn form_field(form: &str, key: &str) -> Option<String> {
    form.split('&')
        .filter_map(|p| p.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.replace("%2F", "/").replace("%40", "@"))
}

/// Google's token endpoint and CalDAV API, as far as Dolisty uses them.
/// Access token `a1` comes with the sign-in but CalDAV takes only `a2`,
/// the one a refresh brings, so every first request is refused once.
fn handle(mut s: TcpStream) {
    let (method, path, headers, body) = read_request(&mut s);
    if path == "/token" {
        seen().lock().unwrap().token_forms.push(body.clone());
        let id_token = format!(
            "e30.{}.sig",
            b64url(br#"{"iss":"https://accounts.google.com","email":"me@gmail.com"}"#)
        );
        let ok_client = form_field(&body, "client_id").as_deref() == Some(CLIENT)
            && form_field(&body, "client_secret").as_deref() == Some(SECRET);
        if !ok_client {
            return reply(
                &mut s,
                "401 Unauthorized",
                "application/json",
                r#"{"error":"invalid_client","error_description":"Unauthorized"}"#,
            );
        }
        match form_field(&body, "grant_type").as_deref() {
            Some("authorization_code")
                if form_field(&body, "code").as_deref() == Some("good-code")
                    && form_field(&body, "code_verifier").is_some_and(|v| v.len() >= 43)
                    && form_field(&body, "redirect_uri")
                        .is_some_and(|r| r.starts_with("http%3A//127.0.0.1%3A")) =>
            {
                reply(
                    &mut s,
                    "200 OK",
                    "application/json",
                    &format!(
                        r#"{{"access_token":"a1","expires_in":3599,"refresh_token":"r1","scope":"openid email https://www.googleapis.com/auth/calendar","token_type":"Bearer","id_token":"{id_token}"}}"#
                    ),
                )
            }
            Some("refresh_token")
                if form_field(&body, "refresh_token").as_deref() == Some("r1") =>
            {
                reply(
                    &mut s,
                    "200 OK",
                    "application/json",
                    r#"{"access_token":"a2","expires_in":3599,"token_type":"Bearer"}"#,
                )
            }
            _ => reply(
                &mut s,
                "400 Bad Request",
                "application/json",
                r#"{"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#,
            ),
        }
        return;
    }
    let auth = headers
        .iter()
        .find(|(k, _)| k == "authorization")
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    seen().lock().unwrap().auth_headers.push(auth.clone());
    if !path.starts_with("/caldav/v2/") {
        return reply(&mut s, "404 Not Found", "text/plain", "");
    }
    if path.contains("/disabled%40gmail.com/") || path.contains("/disabled@gmail.com/") {
        return reply(
            &mut s,
            "403 Forbidden",
            "application/json",
            r#"{"error":{"code":403,"message":"CalDAV API has not been used in project 123 before or it is disabled.","status":"PERMISSION_DENIED"}}"#,
        );
    }
    if auth != "Bearer a2" {
        return reply(&mut s, "401 Unauthorized", "text/plain", "");
    }
    if method == "PROPFIND" && path.ends_with("/events/") {
        let body = format!(
            r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:cal="urn:ietf:params:xml:ns:caldav"><d:response><d:href>{path}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><cal:calendar/></d:resourcetype><d:displayname>Me</d:displayname><cal:supported-calendar-component-set><cal:comp name="VEVENT"/></cal:supported-calendar-component-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
        );
        return reply(&mut s, "207 Multi-Status", "application/xml", &body);
    }
    reply(&mut s, "404 Not Found", "text/plain", "")
}

/// Start the stand-in once and point Dolisty at it.
fn google_stand_in() {
    static STARTED: OnceLock<()> = OnceLock::new();
    STARTED.get_or_init(|| {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::env::set_var(
            "DOLISTY_GOOGLE_TEST_SERVER",
            format!("http://127.0.0.1:{port}"),
        );
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                std::thread::spawn(move || handle(s));
            }
        });
    });
}

fn query_field(url: &str, key: &str) -> String {
    url.split(['?', '&'])
        .filter_map(|p| p.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v.to_string())
        .unwrap_or_default()
}

/// What the browser does: go to the address the sign-in page sends it back to.
fn browser_comes_back(url: &str, query: String) -> String {
    let redirect = query_field(url, "redirect_uri")
        .replace("%3A", ":")
        .replace("%2F", "/");
    let addr = redirect.trim_start_matches("http://").to_string();
    let mut s = TcpStream::connect(&addr).unwrap();
    // A favicon first, as browsers do: not the sign-in's.
    let _ = s.write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: x\r\n\r\n");
    let mut page = String::new();
    let _ = s.read_to_string(&mut page);
    let mut s = TcpStream::connect(&addr).unwrap();
    s.write_all(format!("GET /?{query} HTTP/1.1\r\nHost: {addr}\r\n\r\n").as_bytes())
        .unwrap();
    let mut page = String::new();
    let _ = s.read_to_string(&mut page);
    page
}

#[test]
fn sign_in_then_find_calendars_with_bearer_tokens() {
    google_stand_in();
    let page = Arc::new(Mutex::new(String::new()));
    let shown = page.clone();
    let signed = google::sign_in(CLIENT, SECRET, "me@gmail.com", Arc::new(AtomicBool::new(false)), move |url| {
        assert!(url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
        assert!(url.contains("access_type=offline"));
        assert!(url.contains("login_hint=me%40gmail.com"));
        let state = query_field(url, "state");
        let url = url.to_string();
        std::thread::spawn(move || {
            *shown.lock().unwrap() = browser_comes_back(
                &url,
                format!("state={state}&code=good-code&scope=email%20https://www.googleapis.com/auth/calendar"),
            );
        });
        Ok(())
    })
    .expect("signed in");
    assert_eq!(signed.email.as_deref(), Some("me@gmail.com"));
    assert_eq!(signed.auth.refresh_token, "r1");
    assert_eq!(signed.auth.client_id, CLIENT);
    std::thread::sleep(Duration::from_millis(200));
    assert!(page.lock().unwrap().contains("200 OK"));

    // The access token that came with the sign-in is refused: a new one
    // is fetched and the request sent again.
    let account = Account {
        server: google::address("me@gmail.com", true),
        user: "me@gmail.com".into(),
        password: String::new(),
        google: Some(signed.auth.clone()),
    };
    let found = pollster::block_on(google::find(
        account,
        vec!["team#x@group.calendar.google.com".into()],
    ))
    .expect("calendars");
    let urls: Vec<&str> = found.calendars.iter().map(|c| c.url.as_str()).collect();
    assert!(
        urls.iter()
            .any(|u| u.ends_with("/caldav/v2/me@gmail.com/events/")),
        "{urls:?}"
    );
    assert!(
        urls.iter()
            .any(|u| u.contains("team%23x@group.calendar.google.com/events/")),
        "{urls:?}"
    );
    assert!(found.calendars.iter().all(|c| c.events && !c.todos));
    let seen = seen().lock().unwrap();
    assert!(seen.auth_headers.iter().any(|h| h == "Bearer a1"));
    assert!(seen.auth_headers.iter().any(|h| h == "Bearer a2"));
    assert!(seen.auth_headers.iter().all(|h| !h.starts_with("Basic")));
    assert!(seen
        .token_forms
        .iter()
        .any(|f| f.contains("grant_type=refresh_token")));
}

#[test]
fn a_cancelled_or_mismatched_sign_in_says_so() {
    google_stand_in();
    let denied = google::sign_in(
        CLIENT,
        SECRET,
        "",
        Arc::new(AtomicBool::new(false)),
        |url| {
            let state = query_field(url, "state");
            let url = url.to_string();
            std::thread::spawn(move || {
                browser_comes_back(&url, format!("state={state}&error=access_denied"))
            });
            Ok(())
        },
    );
    assert_eq!(denied.unwrap_err(), "Google sign-in was cancelled.");
    let forged = google::sign_in(
        CLIENT,
        SECRET,
        "",
        Arc::new(AtomicBool::new(false)),
        |url| {
            let url = url.to_string();
            std::thread::spawn(move || {
                browser_comes_back(&url, "state=forged&code=good-code".into())
            });
            Ok(())
        },
    );
    assert_eq!(
        forged.unwrap_err(),
        "The sign-in answer did not match. Try again."
    );
    let wrong_secret = google::sign_in(
        CLIENT,
        "nope",
        "",
        Arc::new(AtomicBool::new(false)),
        |url| {
            let state = query_field(url, "state");
            let url = url.to_string();
            std::thread::spawn(move || {
                browser_comes_back(&url, format!("state={state}&code=good-code"))
            });
            Ok(())
        },
    );
    assert!(wrong_secret
        .unwrap_err()
        .contains("Check the client ID and client secret"));
    let cancel = Arc::new(AtomicBool::new(true));
    assert_eq!(
        google::sign_in(CLIENT, SECRET, "", cancel, |_| Ok(())).unwrap_err(),
        "Sign-in cancelled."
    );
}

#[test]
fn a_sign_in_taken_back_or_an_api_left_off_is_explained() {
    google_stand_in();
    let revoked = Account {
        server: google::address("me@gmail.com", true),
        user: "me@gmail.com".into(),
        password: String::new(),
        google: Some(GoogleAuth {
            client_id: CLIENT.into(),
            client_secret: SECRET.into(),
            refresh_token: "revoked".into(),
        }),
    };
    assert_eq!(
        pollster::block_on(caldav::discover(revoked.clone())).unwrap_err(),
        google::expired_text()
    );
    let off = Account {
        server: google::address("disabled@gmail.com", true),
        google: Some(GoogleAuth {
            refresh_token: "r1".into(),
            ..revoked.google.clone().unwrap()
        }),
        ..revoked
    };
    let e = pollster::block_on(caldav::discover(off)).unwrap_err();
    assert!(e.contains("CalDAV API has not been used"), "{e}");
    assert!(e.contains("Turn on the CalDAV API"), "{e}");
}
