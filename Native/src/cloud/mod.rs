//! Sync through a cloud storage account the person already has: Dropbox,
//! or any WebDAV server (Nextcloud, ownCloud, a NAS, …).
//!
//! There is no Dolisty server. Each device signs in to the person's own
//! storage and keeps one file there, `dolisty.sync` (and the files attached
//! to tasks beside it, see [`files`]). The file is encrypted
//! on the device with a key made from a passphrase the person picks
//! (PBKDF2-SHA256 → ChaCha20-Poly1305), so the storage provider only ever
//! holds bytes it cannot read. The sign-in (a Dropbox refresh token, or a
//! WebDAV password) is kept in Settings on this device and never synced.
//!
//! Every device merges the file with its own copy the same way network sync
//! does (`core::sync::merge`: the newest edit of each record wins) and writes
//! the merged copy back only if the file has not changed in the meantime
//! (Dropbox revisions, WebDAV ETags); otherwise it reads it again.
//!
//! The same code runs in the desktop app, where it has a thread of its own,
//! and in the web app, where it runs on the page's event loop.

pub mod caldav;
pub mod calsync;
pub mod feed;
mod files;
pub mod google;
pub(crate) mod http;
#[cfg(not(target_arch = "wasm32"))]
pub mod imap;
pub mod invite;
pub mod shares;

use crate::core::files::Files;
use crate::core::model::AppData;
use crate::core::sync::{self, SyncDoc};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use chrono::{DateTime, Local};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub use http::{sleep, spawn, Request, Response};

/// Dropbox's App key for Dolisty (not a secret: public clients use PKCE).
/// A build can set its own with `DOLISTY_DROPBOX_KEY`.
pub const DROPBOX_APP_KEY: &str = match option_env!("DOLISTY_DROPBOX_KEY") {
    Some(key) => key,
    None => "69asb7mu4bengxg",
};

/// The App key to sign in with: the person's own Dropbox app when they
/// entered one in Settings, otherwise [`DROPBOX_APP_KEY`]. Each app has a
/// folder of its own (`Apps/<app name>`), so every device must use the same.
pub fn dropbox_key(custom: &str) -> &str {
    match custom.trim() {
        "" => DROPBOX_APP_KEY,
        key => key,
    }
}

/// Whether `key` looks like a Dropbox App key (letters and digits, 15 of
/// them today). Empty is fine: it means Dolisty's own app.
pub fn dropbox_key_ok(key: &str) -> bool {
    let key = key.trim();
    key.is_empty()
        || ((8..=64).contains(&key.len()) && key.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// The file every device reads and writes.
pub const FILE_NAME: &str = "dolisty.sync";
const MAGIC: &[u8; 8] = b"DLCLOUD1";
/// OWASP's 2023 figure for PBKDF2-HMAC-SHA256.
const ROUNDS: u32 = 600_000;
/// How often to look for changes made elsewhere.
const POLL: Duration = Duration::from_secs(30);
/// How long to wait after an edit before sending it, so typing is one upload.
const SETTLE: Duration = Duration::from_secs(3);

/// Where the file is kept.
#[derive(Clone, Debug, PartialEq)]
pub enum Backend {
    /// A Dropbox app folder (`Apps/<app name>/dolisty.sync`). `app_key` is
    /// the person's own Dropbox app, or empty for Dolisty's
    /// (see [`dropbox_key`]); the refresh token only works with that key.
    Dropbox {
        refresh_token: String,
        app_key: String,
    },
    /// A folder on a WebDAV server.
    WebDav {
        folder: String,
        user: String,
        password: String,
    },
}

/// What sync needs, from Settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub backend: Backend,
    pub passphrase: String,
    /// The file's name in the folder: [`FILE_NAME`] for your own data, the
    /// shared file's name for a shared project.
    pub file: String,
}

impl Config {
    /// Your own data's sync, in [`FILE_NAME`].
    pub fn own(backend: Backend, passphrase: String) -> Config {
        Config {
            backend,
            passphrase,
            file: FILE_NAME.into(),
        }
    }

    /// A shared project's file, from its full address
    /// (`https://server/folder/Party.dolisty`).
    pub fn shared(address: &str, user: String, password: String, passphrase: String) -> Config {
        let (folder, file) = split_address(address);
        Config {
            backend: Backend::WebDav {
                folder: folder.into(),
                user,
                password,
            },
            passphrase,
            file: file.into(),
        }
    }
}

/// The shared file's name when an address names only a folder.
pub const SHARE_FILE: &str = "dolisty.share";

/// A shared file's address split into its folder and its name; an address
/// without a file name (no dot in its last part) is a folder holding
/// [`SHARE_FILE`].
pub fn split_address(address: &str) -> (&str, &str) {
    let address = address.trim().trim_end_matches('/');
    match address.rsplit_once('/') {
        Some((folder, file)) if file.contains('.') && !folder.ends_with('/') => (folder, file),
        _ => (address, SHARE_FILE),
    }
}

/// Where a round of sync is, for the first one after a sign-in or a start:
/// that one can take a while.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Asking the storage what it has.
    Looking,
    /// Between 0 and 1 of the file is here.
    Receiving(f32),
    /// Making the key from the passphrase, decrypting and merging.
    Opening,
    Sending,
}

impl Step {
    /// How far along the whole round is, between 0 and 1.
    pub fn fraction(self) -> f32 {
        match self {
            Step::Looking => 0.05,
            Step::Receiving(part) => 0.1 + 0.45 * part.clamp(0.0, 1.0),
            Step::Opening => 0.6,
            Step::Sending => 0.8,
        }
    }

    pub fn text(self) -> &'static str {
        use crate::i18n::t;
        match self {
            Step::Looking => t("Looking in your storage…"),
            Step::Receiving(_) => t("Downloading your tasks…"),
            Step::Opening => t("Opening them with your passphrase…"),
            Step::Sending => t("Sending your tasks…"),
        }
    }
}

/// What the Settings page shows.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub busy: bool,
    pub last_sync: Option<DateTime<Local>>,
    pub error: Option<String>,
    /// The passphrase does not open the file in the cloud.
    pub wrong_passphrase: bool,
    /// The sign-in no longer works (revoked or expired).
    pub signed_out: bool,
    /// Changes made here still wait to be sent.
    pub unsent: bool,
    /// The first round of this sync is under way, and this is where.
    pub step: Option<Step>,
}

// ---------------------------------------------------------------- crypto

/// The key for a passphrase and a file's salt.
pub fn key_for(passphrase: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(passphrase.trim().as_bytes(), salt, ROUNDS, &mut key);
    key
}

pub(crate) fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    let _ = getrandom::fill(&mut out);
    out
}

/// `DLCLOUD1`, 16 bytes of salt, 12 of nonce, then the sealed JSON.
pub fn seal(key: &[u8; 32], salt: &[u8; 16], doc: &SyncDoc) -> Result<Vec<u8>, String> {
    let plain = serde_json::to_vec(doc).map_err(|e| e.to_string())?;
    let nonce: [u8; 12] = random();
    let sealed = ChaCha20Poly1305::new(&Key::from(*key))
        .encrypt(&Nonce::from(nonce), plain.as_slice())
        .map_err(|_| "could not encrypt".to_string())?;
    let mut out = Vec::with_capacity(36 + sealed.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    Ok(out)
}

/// The salt a file was sealed with, if it is a Dolisty file.
pub fn salt_of(bytes: &[u8]) -> Option<[u8; 16]> {
    (bytes.len() > 36 && bytes.starts_with(MAGIC)).then(|| bytes[8..24].try_into().unwrap())
}

#[derive(Debug, PartialEq)]
pub enum OpenError {
    NotDolisty,
    WrongKey,
    Damaged,
}

pub fn open(key: &[u8; 32], bytes: &[u8]) -> Result<SyncDoc, OpenError> {
    if salt_of(bytes).is_none() {
        return Err(OpenError::NotDolisty);
    }
    let nonce: [u8; 12] = bytes[24..36].try_into().map_err(|_| OpenError::Damaged)?;
    let plain = ChaCha20Poly1305::new(&Key::from(*key))
        .decrypt(&Nonce::from(nonce), &bytes[36..])
        .map_err(|_| OpenError::WrongKey)?;
    serde_json::from_slice(&plain).map_err(|_| OpenError::Damaged)
}

// ---------------------------------------------------------------- helpers

pub fn base64url(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 2);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        for i in 0..=chunk.len() {
            out.push(TABLE[(n >> (18 - 6 * i)) as usize & 63] as char);
        }
    }
    out
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    let mut s = base64url(bytes).replace('-', "+").replace('_', "/");
    while !s.len().is_multiple_of(4) {
        s.push('=');
    }
    s
}

/// Percent-encoding for URLs and form bodies.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => match u8::from_str_radix(&text[i + 1..i + 3], 16) {
                Ok(b) => {
                    out.push(b);
                    i += 3;
                    continue;
                }
                Err(_) => out.push(b'%'),
            },
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A value from a `a=1&b=2` query or form body.
pub fn query_value(query: &str, name: &str) -> Option<String> {
    query
        .trim_start_matches(['?', '#'])
        .split('&')
        .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
        .map(decode)
}

pub(crate) fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

pub(crate) fn json_field(body: &[u8], field: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_slice(body).ok()?;
    v.get(field)?.as_str().map(str::to_string)
}

// ---------------------------------------------------------------- Dropbox sign-in

/// A sign-in in progress: the PKCE verifier, kept until the code comes back.
#[derive(Clone, Debug, PartialEq)]
pub struct Pkce {
    pub verifier: String,
    pub state: String,
    /// The person's own Dropbox App key, or empty for Dolisty's.
    pub app_key: String,
}

impl Pkce {
    pub fn new() -> Pkce {
        Pkce::with_key("")
    }
    /// A sign-in to the person's own Dropbox app (empty: Dolisty's).
    pub fn with_key(app_key: &str) -> Pkce {
        Pkce {
            verifier: base64url(&random::<32>()),
            state: base64url(&random::<12>()),
            app_key: app_key.trim().to_string(),
        }
    }
    fn challenge(&self) -> String {
        base64url(&Sha256::digest(self.verifier.as_bytes()))
    }
    /// The page to open. Without a `redirect`, Dropbox shows a code to copy
    /// back into the app (the desktop app does this).
    pub fn dropbox_url(&self, redirect: Option<&str>) -> String {
        let mut url = format!(
            "https://www.dropbox.com/oauth2/authorize?client_id={}&response_type=code&token_access_type=offline&code_challenge={}&code_challenge_method=S256",
            encode(dropbox_key(&self.app_key)),
            self.challenge(),
        );
        if let Some(redirect) = redirect {
            url.push_str(&format!(
                "&redirect_uri={}&state={}",
                encode(redirect),
                encode(&self.state)
            ));
        }
        url
    }
}

impl Default for Pkce {
    fn default() -> Self {
        Pkce::new()
    }
}

/// Trade the code Dropbox gave for a refresh token.
pub async fn dropbox_sign_in(
    code: String,
    pkce: Pkce,
    redirect: Option<String>,
) -> Result<String, String> {
    let mut pairs = vec![
        ("code", code.trim()),
        ("grant_type", "authorization_code"),
        ("code_verifier", pkce.verifier.as_str()),
        ("client_id", dropbox_key(&pkce.app_key)),
    ];
    if let Some(r) = &redirect {
        pairs.push(("redirect_uri", r));
    }
    let response = http::send(Request::form(
        &api("https://api.dropboxapi.com/oauth2/token"),
        form(&pairs),
    ))
    .await?;
    if response.status != 200 {
        return Err(dropbox_error(&response));
    }
    json_field(&response.body, "refresh_token")
        .ok_or_else(|| crate::i18n::t("Dropbox did not send a sign-in token.").to_string())
}

/// Let go of a refresh token, so it stops working (best effort).
pub async fn dropbox_sign_out(refresh_token: String, app_key: String) {
    if let Ok(access) = dropbox_access(&refresh_token, &app_key).await {
        let mut req = Request::new(
            "POST",
            &api("https://api.dropboxapi.com/2/auth/token/revoke"),
        );
        req.header("Authorization", &format!("Bearer {access}"));
        let _ = http::send(req).await;
    }
}

/// A Dropbox API address. The phone and Mac apps' tests point Dropbox at
/// a stand-in on the same machine with
/// `DOLISTY_DROPBOX_TEST_SERVER=http://127.0.0.1:<port>`, to sync two
/// devices end to end without an account; anything but a loopback address
/// is ignored.
fn api(url: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(base) = std::env::var("DOLISTY_DROPBOX_TEST_SERVER") {
        let base = base.trim_end_matches('/');
        let local = base.starts_with("http://127.0.0.1:") || base.starts_with("http://localhost:");
        if let (true, Some(i)) = (local, url.find(".com/")) {
            return format!("{base}{}", &url[i + 4..]);
        }
    }
    url.to_string()
}

fn dropbox_error(r: &Response) -> String {
    let text = String::from_utf8_lossy(&r.body);
    let detail = json_field(&r.body, "error_description")
        .or_else(|| json_field(&r.body, "error_summary"))
        .unwrap_or_else(|| text.chars().take(160).collect());
    format!("Dropbox {}: {}", r.status, detail.trim())
}

async fn dropbox_access(refresh_token: &str, app_key: &str) -> Result<String, Failure> {
    let response = http::send(Request::form(
        &api("https://api.dropboxapi.com/oauth2/token"),
        form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", dropbox_key(app_key)),
        ]),
    ))
    .await
    .map_err(Failure::Other)?;
    match response.status {
        200 => json_field(&response.body, "access_token")
            .ok_or_else(|| Failure::Other(dropbox_error(&response))),
        400 | 401 => Err(Failure::SignedOut),
        _ => Err(Failure::Other(dropbox_error(&response))),
    }
}

// ---------------------------------------------------------------- storage

enum Failure {
    SignedOut,
    Other(String),
}

impl From<String> for Failure {
    fn from(e: String) -> Self {
        Failure::Other(e)
    }
}

/// The file as stored, and its version (Dropbox rev or WebDAV ETag).
struct Remote {
    bytes: Vec<u8>,
    version: String,
}

enum Put {
    Done(String),
    /// Someone wrote the file since we read it.
    Conflict,
}

/// When to write a file.
#[derive(Clone, Copy)]
enum When<'a> {
    /// If it is still at this version, or still absent.
    At(Option<&'a str>),
    /// Whatever is there (a piece of an attached file).
    Always,
}

struct Store {
    backend: Backend,
    access: Option<String>,
    file: String,
    /// Follows what [`Store::get`] reads.
    watch: Option<http::Watch>,
}

impl Store {
    fn webdav_url(&self, folder: &str) -> String {
        format!("{}/{}", folder.trim().trim_end_matches('/'), self.file)
    }

    /// Pieces of attached files get more time than the small sync file.
    fn patient(&self) -> bool {
        self.file.starts_with(files::FOLDER)
    }

    fn dropbox_path(&self) -> String {
        format!("/{}", self.file)
    }

    fn webdav_auth(req: &mut Request, user: &str, password: &str) {
        if !user.is_empty() || !password.is_empty() {
            req.header(
                "Authorization",
                &format!("Basic {}", base64(format!("{user}:{password}").as_bytes())),
            );
        }
    }

    async fn dropbox(&mut self, mut req: Request) -> Result<Response, Failure> {
        let Backend::Dropbox {
            refresh_token,
            app_key,
        } = &self.backend
        else {
            unreachable!()
        };
        for attempt in 0..2 {
            if self.access.is_none() {
                self.access = Some(dropbox_access(refresh_token, app_key).await?);
            }
            let mut r = req.clone();
            r.header(
                "Authorization",
                &format!("Bearer {}", self.access.as_ref().unwrap()),
            );
            let response = http::send(r).await?;
            if response.status == 401 && attempt == 0 {
                self.access = None;
                continue;
            }
            if response.status == 401 {
                return Err(Failure::SignedOut);
            }
            return Ok(response);
        }
        req.body.clear();
        Err(Failure::SignedOut)
    }

    /// Dropbox: where the app folder's history is now.
    async fn dropbox_cursor(&mut self) -> Result<String, Failure> {
        let mut req = Request::new(
            "POST",
            &api("https://api.dropboxapi.com/2/files/list_folder/get_latest_cursor"),
        );
        req.header("Content-Type", "application/json");
        // The folder itself, not the pieces of attached files below it.
        req.body = br#"{"path":"","recursive":false}"#.to_vec();
        let r = self.dropbox(req).await?;
        match r.status {
            200 => json_field(&r.body, "cursor").ok_or_else(|| Failure::Other(dropbox_error(&r))),
            _ => Err(Failure::Other(dropbox_error(&r))),
        }
    }

    /// Dropbox: come back when something changed since `cursor`, or after a
    /// while. The cursor is the sign-in here: Dropbox wants no other.
    async fn dropbox_wait(&self, cursor: &str) -> Result<Heard, Failure> {
        let mut req = Request::new(
            "POST",
            &api("https://notify.dropboxapi.com/2/files/list_folder/longpoll"),
        );
        req.header("Content-Type", "application/json");
        req.patient = true;
        req.body = serde_json::json!({ "cursor": cursor, "timeout": HOLD })
            .to_string()
            .into_bytes();
        let r = http::send(req).await?;
        if r.status != 200 {
            return Err(Failure::Other(dropbox_error(&r)));
        }
        let v: serde_json::Value =
            serde_json::from_slice(&r.body).map_err(|e| Failure::Other(e.to_string()))?;
        let Some(changes) = v.get("changes").and_then(|c| c.as_bool()) else {
            return Err(Failure::Other(dropbox_error(&r)));
        };
        Ok(Heard {
            changes,
            backoff: Duration::from_secs(v.get("backoff").and_then(|b| b.as_u64()).unwrap_or(0)),
        })
    }

    /// The file's version, without reading it; `None` if there is no file.
    async fn version(&mut self) -> Result<Option<String>, Failure> {
        match self.backend.clone() {
            Backend::Dropbox { .. } => {
                let mut req = Request::new(
                    "POST",
                    &api("https://api.dropboxapi.com/2/files/get_metadata"),
                );
                req.header("Content-Type", "application/json");
                req.body = format!("{{\"path\":\"{}\"}}", self.dropbox_path()).into_bytes();
                let r = self.dropbox(req).await?;
                match r.status {
                    200 => Ok(json_field(&r.body, "rev")),
                    409 => Ok(None),
                    _ => Err(Failure::Other(dropbox_error(&r))),
                }
            }
            Backend::WebDav {
                folder,
                user,
                password,
            } => {
                let mut req = Request::new("HEAD", &self.webdav_url(&folder));
                Self::webdav_auth(&mut req, &user, &password);
                let r = http::send(req).await?;
                webdav_status(&r)?;
                Ok((r.status != 404).then(|| r.header("etag").unwrap_or_default()))
            }
        }
    }

    async fn get(&mut self) -> Result<Option<Remote>, Failure> {
        match self.backend.clone() {
            Backend::Dropbox { .. } => {
                let mut req = Request::new(
                    "POST",
                    &api("https://content.dropboxapi.com/2/files/download"),
                );
                req.patient = self.patient();
                req.watch = self.watch.clone();
                req.header(
                    "Dropbox-API-Arg",
                    &format!("{{\"path\":\"{}\"}}", self.dropbox_path()),
                );
                let r = self.dropbox(req).await?;
                match r.status {
                    200 => {
                        let version = r
                            .header("dropbox-api-result")
                            .and_then(|meta| json_field(meta.as_bytes(), "rev"))
                            .unwrap_or_default();
                        Ok(Some(Remote {
                            bytes: r.body,
                            version,
                        }))
                    }
                    409 => Ok(None),
                    _ => Err(Failure::Other(dropbox_error(&r))),
                }
            }
            Backend::WebDav {
                folder,
                user,
                password,
            } => {
                let mut req = Request::new("GET", &self.webdav_url(&folder));
                req.watch = self.watch.clone();
                req.patient = self.patient();
                Self::webdav_auth(&mut req, &user, &password);
                let r = http::send(req).await?;
                webdav_status(&r)?;
                if r.status == 404 {
                    return Ok(None);
                }
                let version = r.header("etag").unwrap_or_default();
                Ok(Some(Remote {
                    bytes: r.body,
                    version,
                }))
            }
        }
    }

    /// Write the file if it is still at `expected` (or still absent).
    async fn put(&mut self, bytes: Vec<u8>, expected: Option<&str>) -> Result<Put, Failure> {
        self.put_as(bytes, When::At(expected)).await
    }

    async fn put_as(&mut self, bytes: Vec<u8>, when: When<'_>) -> Result<Put, Failure> {
        match self.backend.clone() {
            Backend::Dropbox { .. } => {
                let mode = match when {
                    When::At(Some(rev)) => {
                        format!("{{\".tag\":\"update\",\"update\":\"{rev}\"}}")
                    }
                    When::At(None) => "\"add\"".into(),
                    When::Always => "\"overwrite\"".into(),
                };
                let mut req = Request::new(
                    "POST",
                    &api("https://content.dropboxapi.com/2/files/upload"),
                );
                req.header(
                    "Dropbox-API-Arg",
                    &format!(
                        "{{\"path\":\"{}\",\"mode\":{mode},\"autorename\":false,\"mute\":true}}",
                        self.dropbox_path()
                    ),
                );
                req.header("Content-Type", "application/octet-stream");
                req.patient = self.patient();
                req.body = bytes;
                let r = self.dropbox(req).await?;
                match r.status {
                    200 => Ok(Put::Done(json_field(&r.body, "rev").unwrap_or_default())),
                    409 => Ok(Put::Conflict),
                    _ => Err(Failure::Other(dropbox_error(&r))),
                }
            }
            Backend::WebDav {
                folder,
                user,
                password,
            } => {
                let url = self.webdav_url(&folder);
                let mut req = Request::new("PUT", &url);
                Self::webdav_auth(&mut req, &user, &password);
                req.header("Content-Type", "application/octet-stream");
                match when {
                    When::At(Some(etag)) if !etag.is_empty() => req.header("If-Match", etag),
                    When::At(None) => req.header("If-None-Match", "*"),
                    When::At(Some(_)) | When::Always => {}
                }
                req.patient = self.patient();
                req.body = bytes;
                let r = http::send(req.clone()).await?;
                if r.status == 412 {
                    return Ok(Put::Conflict);
                }
                if r.status == 409 {
                    // The folder is not there yet: make it, then try again.
                    let mut mk = Request::new("MKCOL", folder.trim());
                    Self::webdav_auth(&mut mk, &user, &password);
                    let _ = http::send(mk).await;
                    let r = http::send(req).await?;
                    webdav_status(&r)?;
                    return Ok(Put::Done(r.header("etag").unwrap_or_default()));
                }
                webdav_status(&r)?;
                let etag = match r.header("etag") {
                    Some(e) => e,
                    None => self.version().await?.unwrap_or_default(),
                };
                Ok(Put::Done(etag))
            }
        }
    }
}

fn webdav_status(r: &Response) -> Result<(), Failure> {
    match r.status {
        200..=299 | 404 => Ok(()),
        401 | 403 => Err(Failure::Other(
            crate::i18n::t("The server refused the user name or password.").into(),
        )),
        0 => Err(Failure::Other(crate::i18n::t("No answer from the server. Check the address; in the web app, the server must also allow this page (CORS).").into())),
        s => Err(Failure::Other(format!("WebDAV {s}"))),
    }
}

// ---------------------------------------------------------------- the running sync

struct Shared {
    /// The app's latest copy, and a counter that goes up when it changes.
    local: SyncDoc,
    rev: u64,
    /// When `rev` last changed.
    edited: web_time::Instant,
    inbox: Vec<SyncDoc>,
    status: Status,
    stop: bool,
    /// Look now instead of waiting for the next poll.
    poke: bool,
    /// The attached files to move, once the sync file was read.
    plan: Option<files::Plan>,
}

/// Cloud sync while it is switched on. Dropping it stops it.
pub struct Sync {
    pub config: Config,
    shared: Arc<Mutex<Shared>>,
    last_published: u64,
}

impl Drop for Sync {
    fn drop(&mut self) {
        if let Ok(mut s) = self.shared.lock() {
            s.stop = true;
        }
    }
}

fn doc_hash(doc: &SyncDoc) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(doc).unwrap_or_default().hash(&mut h);
    h.finish()
}

impl Sync {
    pub fn start(
        config: Config,
        data: &AppData,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        Sync::start_with(config, SyncDoc::with_settings(data), None, wake)
    }

    /// Sync your own data and the files attached to its tasks.
    pub fn start_with_files(
        config: Config,
        data: &AppData,
        files: Option<Files>,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        Sync::start_with(config, SyncDoc::with_settings(data), files, wake)
    }

    /// Start with a part of the data, as a shared project sends it.
    pub fn start_doc(
        config: Config,
        doc: SyncDoc,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        Sync::start_with(config, doc, None, wake)
    }

    fn start_with(
        config: Config,
        doc: SyncDoc,
        attached: Option<Files>,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        let hash = doc_hash(&doc);
        let shared = Arc::new(Mutex::new(Shared {
            local: doc,
            rev: 1,
            // No subtracting from Instant: in the browser it starts near zero.
            edited: web_time::Instant::now(),
            inbox: Vec::new(),
            status: Status {
                busy: true,
                step: Some(Step::Looking),
                ..Status::default()
            },
            stop: false,
            poke: true,
            plan: None,
        }));
        let wake: Arc<dyn Fn() + Send + std::marker::Sync> = Arc::new(wake);
        if let Some(attached) = attached {
            // On its own, so a long video does not hold up the tasks.
            spawn(files::run(
                config.clone(),
                shared.clone(),
                attached,
                wake.clone(),
            ));
        }
        spawn(run(config.clone(), shared.clone(), wake));
        Sync {
            config,
            shared,
            last_published: hash,
        }
    }

    /// Hear from Dropbox as soon as another device wrote, instead of at the
    /// next look. Dropbox holds one request open until something changes
    /// ("long poll"); a WebDAV server offers nothing of the kind. For apps
    /// that stay open: a phone is better off without the open request.
    pub fn listen(&self) {
        if matches!(self.config.backend, Backend::Dropbox { .. }) {
            spawn(listen(self.config.clone(), self.shared.clone()));
        }
    }

    /// Hand over the app's current data; sent after a short pause.
    pub fn publish(&mut self, data: &AppData) {
        self.publish_doc(SyncDoc::with_settings(data));
    }

    /// Hand over a part of the data (a shared project's records).
    pub fn publish_doc(&mut self, doc: SyncDoc) {
        let hash = doc_hash(&doc);
        if hash == self.last_published {
            return;
        }
        self.last_published = hash;
        if let Ok(mut s) = self.shared.lock() {
            s.local = doc;
            s.rev += 1;
            s.status.unsent = true;
            s.edited = web_time::Instant::now();
        }
    }

    /// Copies from the cloud to merge in.
    pub fn received(&self) -> Vec<SyncDoc> {
        self.shared
            .lock()
            .map(|mut s| std::mem::take(&mut s.inbox))
            .unwrap_or_default()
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

/// The key for the file's salt, made once (it takes a moment).
struct Keys {
    passphrase: String,
    salt: [u8; 16],
    key: Option<[u8; 32]>,
}

impl Keys {
    async fn for_salt(&mut self, salt: [u8; 16]) -> [u8; 32] {
        if self.salt != salt || self.key.is_none() {
            // Let the page draw "Syncing…" before the work starts.
            sleep(Duration::from_millis(20)).await;
            self.salt = salt;
            self.key = Some(key_for(&self.passphrase, &salt));
        }
        self.key.unwrap()
    }
}

async fn run(
    config: Config,
    shared: Arc<Mutex<Shared>>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    let first = First {
        shared: shared.clone(),
        wake: wake.clone(),
    };
    let watch = first.clone();
    let mut store = Store {
        backend: config.backend.clone(),
        access: None,
        file: config.file.clone(),
        watch: Some(http::Watch(Arc::new(move |done, total| {
            watch.at(Step::Receiving(done as f32 / total.max(1) as f32));
        }))),
    };
    let mut keys = Keys {
        passphrase: config.passphrase.clone(),
        salt: random(),
        key: None,
    };
    // What we know of the file: its version, and the copy in it.
    let mut known: Option<(String, SyncDoc)> = None;
    let mut sent_rev = 0u64;
    // The first look comes at once: `poke` starts set.
    let mut last_look = web_time::Instant::now();
    loop {
        let (stop, poke, rev, edited) = match shared.lock() {
            Ok(s) => (s.stop, s.poke, s.rev, s.edited),
            Err(_) => return,
        };
        if stop {
            return;
        }
        let due =
            poke || last_look.elapsed() >= POLL || (rev != sent_rev && edited.elapsed() >= SETTLE);
        if !due {
            sleep(Duration::from_millis(500)).await;
            continue;
        }
        if let Ok(mut s) = shared.lock() {
            s.poke = false;
            s.status.busy = true;
        }
        wake();
        last_look = web_time::Instant::now();
        let result = round(
            &mut store,
            &mut keys,
            &shared,
            &first,
            &mut known,
            &mut sent_rev,
        )
        .await;
        store.watch = None;
        let signed_out = matches!(result, Err(Failure::SignedOut));
        if let Ok(mut s) = shared.lock() {
            s.status.busy = false;
            s.status.step = None;
            s.status.signed_out = signed_out;
            match result {
                Ok(()) => {
                    if let (Some((_, doc)), Some(key)) = (&known, keys.key) {
                        s.plan = Some(files::Plan {
                            key,
                            names: crate::core::files::names(doc),
                        });
                    }
                    s.status.error = None;
                    s.status.unsent = s.rev != sent_rev;
                    s.status.wrong_passphrase = false;
                    s.status.last_sync = Some(Local::now());
                }
                Err(Failure::SignedOut) => {
                    s.status.error =
                        Some(crate::i18n::t("Signed out of the storage. Sign in again.").into());
                }
                Err(Failure::Other(e)) => {
                    s.status.wrong_passphrase = e == WRONG;
                    s.status.error = Some(if e == WRONG {
                        crate::i18n::t("This passphrase does not open the data already in this storage. Type the passphrase you used on your other devices.").into()
                    } else {
                        e
                    });
                }
            }
        }
        wake();
        if signed_out {
            // Nothing will work until the person signs in again.
            loop {
                if shared.lock().map(|s| s.stop || s.poke).unwrap_or(true) {
                    break;
                }
                sleep(Duration::from_millis(500)).await;
            }
        }
    }
}

/// How long Dropbox may hold a request open, in seconds. It adds up to 90
/// of its own; [`Request::patient`] waits 300.
const HOLD: u64 = 120;
/// After a failed long poll: the first pause, doubled up to the longest.
const LISTEN_RETRY: Duration = Duration::from_secs(5);
const LISTEN_LONGEST: Duration = Duration::from_secs(600);

/// Wait for changes in the Dropbox folder and have [`run`] look at once.
/// `run` keeps looking by itself, so nothing is lost while this fails.
async fn listen(config: Config, shared: Arc<Mutex<Shared>>) {
    let mut store = Store {
        backend: config.backend,
        access: None,
        file: config.file,
        watch: None,
    };
    let mut cursor: Option<String> = None;
    let mut retry = LISTEN_RETRY;
    loop {
        if shared.lock().map(|s| s.stop).unwrap_or(true) {
            return;
        }
        let heard = match &cursor {
            Some(c) => store.dropbox_wait(c).await,
            None => store.dropbox_cursor().await.map(|c| {
                cursor = Some(c);
                Heard::default()
            }),
        };
        let pause = match heard {
            Ok(heard) => {
                retry = LISTEN_RETRY;
                if heard.changes {
                    // The new place first, so a change right after the look
                    // is heard too.
                    cursor = store.dropbox_cursor().await.ok();
                    if let Ok(mut s) = shared.lock() {
                        s.poke = true;
                    }
                }
                heard.backoff
            }
            Err(_) => {
                cursor = None;
                let pause = retry;
                retry = (retry * 2).min(LISTEN_LONGEST);
                pause
            }
        };
        let since = web_time::Instant::now();
        while since.elapsed() < pause {
            if shared.lock().map(|s| s.stop).unwrap_or(true) {
                return;
            }
            sleep(Duration::from_millis(500)).await;
        }
    }
}

/// What a long poll came back with.
#[derive(Default)]
struct Heard {
    changes: bool,
    /// Dropbox asks to wait this long before the next one.
    backoff: Duration,
}

/// Reports the steps of the first round, and nothing after it.
#[derive(Clone)]
struct First {
    shared: Arc<Mutex<Shared>>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
}

impl First {
    fn at(&self, step: Step) {
        let changed = match self.shared.lock() {
            // Never backwards, when another device wrote meanwhile.
            Ok(mut s) => match s.status.step {
                Some(now) if step.fraction() > now.fraction() => {
                    s.status.step = Some(step);
                    true
                }
                _ => false,
            },
            Err(_) => false,
        };
        if changed {
            (self.wake)();
        }
    }
}

const WRONG: &str = "\u{1}wrong passphrase";

/// One look at the cloud: take in what changed there, send what changed here.
async fn round(
    store: &mut Store,
    keys: &mut Keys,
    shared: &Arc<Mutex<Shared>>,
    first: &First,
    known: &mut Option<(String, SyncDoc)>,
    sent_rev: &mut u64,
) -> Result<(), Failure> {
    for _ in 0..5 {
        let (local, rev) = match shared.lock() {
            Ok(s) => (s.local.clone(), s.rev),
            Err(_) => return Ok(()),
        };
        let version = store.version().await?;
        let unchanged_there =
            version.is_some() && version.as_deref() == known.as_ref().map(|(v, _)| v.as_str());
        if unchanged_there && rev == *sent_rev {
            return Ok(());
        }
        // The file's copy: the one read last if it has not changed since,
        // otherwise read again.
        let remote: Option<(String, SyncDoc)> = if unchanged_there {
            known.clone()
        } else if version.is_some() {
            first.at(Step::Receiving(0.0));
            match store.get().await? {
                Some(file) => {
                    first.at(Step::Opening);
                    let Some(salt) = salt_of(&file.bytes) else {
                        return Err(Failure::Other(
                            crate::i18n::t("The file in the storage is not Dolisty data.").into(),
                        ));
                    };
                    let key = keys.for_salt(salt).await;
                    let doc = match open(&key, &file.bytes) {
                        Ok(doc) => doc,
                        Err(OpenError::WrongKey) => {
                            keys.key = None;
                            return Err(Failure::Other(WRONG.into()));
                        }
                        Err(_) => {
                            return Err(Failure::Other(
                                crate::i18n::t("The file in the storage is damaged.").into(),
                            ))
                        }
                    };
                    if let Ok(mut s) = shared.lock() {
                        s.inbox.push(doc.clone());
                    }
                    // Browsers may hide the version header; use the one just read.
                    let v = if file.version.is_empty() {
                        version.clone().unwrap_or_default()
                    } else {
                        file.version
                    };
                    Some((v, doc))
                }
                None => None,
            }
        } else {
            None
        };
        let mut merged = AppData::default();
        sync::merge(&mut merged, local);
        if let Some((_, doc)) = &remote {
            sync::merge(&mut merged, doc.clone());
        }
        let merged = SyncDoc::from_data(merged);
        // The file already holds everything: nothing to write.
        if let Some((v, doc)) = &remote {
            let mut there = AppData::default();
            sync::merge(&mut there, doc.clone());
            if SyncDoc::from_data(there) == merged {
                *known = Some((v.clone(), doc.clone()));
                *sent_rev = rev;
                return Ok(());
            }
        }
        first.at(Step::Sending);
        let base = remote.as_ref().map(|(v, _)| v.clone());
        if keys.key.is_none() {
            keys.salt = random();
        }
        let salt = keys.salt;
        let key = keys.for_salt(salt).await;
        let bytes = seal(&key, &salt, &merged).map_err(Failure::Other)?;
        match store.put(bytes, base.as_deref()).await? {
            Put::Done(v) => {
                *known = Some((v, merged));
                *sent_rev = rev;
                return Ok(());
            }
            Put::Conflict => {
                // Another device wrote first: read theirs and merge again.
                *known = None;
            }
        }
    }
    Err(Failure::Other(
        crate::i18n::t("The file kept changing while syncing; trying again soon.").into(),
    ))
}

/// Check a WebDAV folder and the sign-in, for the Connect button.
pub async fn webdav_check(folder: String, user: String, password: String) -> Result<(), String> {
    webdav_check_file(folder, FILE_NAME.into(), user, password).await
}

/// Check a WebDAV folder and the sign-in for a given file.
pub async fn webdav_check_file(
    folder: String,
    file: String,
    user: String,
    password: String,
) -> Result<(), String> {
    let mut store = Store {
        backend: Backend::WebDav {
            folder,
            user,
            password,
        },
        access: None,
        file,
        watch: None,
    };
    match store.version().await {
        Ok(_) => Ok(()),
        Err(Failure::SignedOut) => {
            Err(crate::i18n::t("Signed out of the storage. Sign in again.").into())
        }
        Err(Failure::Other(e)) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Task;

    #[test]
    fn sealed_files_open_only_with_the_passphrase() {
        let salt = [7u8; 16];
        let mut doc = SyncDoc::default();
        doc.tasks.push(Task {
            id: "1".into(),
            title: "Secret plans".into(),
            ..Task::default()
        });
        let key = key_for("correct horse", &salt);
        let bytes = seal(&key, &salt, &doc).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("Secret"));
        assert_eq!(salt_of(&bytes), Some(salt));
        assert_eq!(open(&key, &bytes).unwrap(), doc);
        let wrong = key_for("wrong horse", &salt);
        assert_eq!(open(&wrong, &bytes), Err(OpenError::WrongKey));
        assert_eq!(open(&key, b"hello"), Err(OpenError::NotDolisty));
    }

    #[test]
    fn shared_addresses() {
        assert_eq!(
            split_address("https://dav.example.com/team/Party.dolisty"),
            ("https://dav.example.com/team", "Party.dolisty")
        );
        assert_eq!(
            split_address("https://dav.example.com/team/ "),
            ("https://dav.example.com/team", SHARE_FILE)
        );
        assert_eq!(
            split_address("https://dav.example.com"),
            ("https://dav.example.com", SHARE_FILE)
        );
        let c = Config::shared("https://x/y/z.share", "u".into(), "p".into(), "pw".into());
        assert_eq!(c.file, "z.share");
    }

    #[test]
    fn pkce_challenge_matches_the_rfc_example() {
        // RFC 7636, appendix B.
        let p = Pkce {
            verifier: "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".into(),
            state: "s".into(),
            app_key: String::new(),
        };
        assert_eq!(p.challenge(), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(Pkce::new().verifier.len(), 43);
    }

    #[test]
    fn own_dropbox_app_key() {
        assert_eq!(dropbox_key(""), DROPBOX_APP_KEY);
        assert_eq!(dropbox_key("  "), DROPBOX_APP_KEY);
        assert_eq!(dropbox_key(" abc123def456ghi "), "abc123def456ghi");
        assert!(Pkce::new()
            .dropbox_url(None)
            .contains(&format!("client_id={DROPBOX_APP_KEY}&")));
        assert!(Pkce::with_key("abc123def456ghi")
            .dropbox_url(None)
            .contains("client_id=abc123def456ghi&"));
        assert!(dropbox_key_ok(""));
        assert!(dropbox_key_ok("abc123def456ghi"));
        assert!(!dropbox_key_ok("abc 123"));
        assert!(!dropbox_key_ok("short"));
        assert!(!dropbox_key_ok("https://www.dropbox.com"));
    }

    #[test]
    fn encodings() {
        assert_eq!(base64(b"user:pass"), "dXNlcjpwYXNz");
        assert_eq!(base64(b"a"), "YQ==");
        assert_eq!(encode("a b/c"), "a%20b%2Fc");
        assert_eq!(
            query_value("?code=ab%2Fc&state=x+y", "code").as_deref(),
            Some("ab/c")
        );
        assert_eq!(
            query_value("?code=1&state=x+y", "state").as_deref(),
            Some("x y")
        );
        assert_eq!(query_value("?xcode=1", "code"), None);
    }
}
