//! Email to task: new messages in one folder of the person's mailbox
//! (a Gmail label, an iCloud or Fastmail folder) become tasks in the Inbox.
//!
//! Like calendar sync there is no Dolisty server and no forwarding address
//! of ours: the desktop app signs in to the person's own mailbox over IMAP
//! (with an app password) and reads the folder now and then. A mail filter
//! that moves mail sent to `you+dolisty@…` into that folder makes it a
//! forwarding address of their own.
//!
//! Only what this needs of IMAP4rev1 (RFC 3501), over TLS: LOGIN, SELECT,
//! UID SEARCH, UID FETCH of the start of each message, UID STORE of the
//! \Seen flag, LIST and LOGOUT. Which messages are new is told by their UID
//! (kept with the folder's UIDVALIDITY in `MailInboxSettings`), so a message
//! never becomes a task twice, read or not.

use crate::i18n::{t, tf};
use std::io::{BufRead, BufReader, Read, Write};
use std::time::Duration;

/// Messages taken in one look; the rest wait for the next, a moment later.
pub const MAX_PER_CHECK: usize = 25;
/// How much of each message is read: its text, not its attachments.
const PEEK: usize = 1 << 20;
const LINE_MAX: u64 = 1 << 20;
const LITERAL_MAX: usize = 4 << 20;
const TIMEOUT: Duration = Duration::from_secs(60);

/// A sign-in to a mailbox, and the folder to read.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Account {
    /// `imap.gmail.com`, `host:port` or `imaps://host:port`.
    pub server: String,
    pub user: String,
    pub password: String,
    pub folder: String,
}

/// A message read from the folder: its UID and its first bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mail {
    pub uid: u32,
    pub bytes: Vec<u8>,
}

/// What one look at the folder found.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Fetched {
    pub uid_validity: u32,
    /// Oldest first.
    pub mails: Vec<Mail>,
    /// More new messages wait than were read.
    pub more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No server could be reached (or no TLS with it).
    Connect(String),
    /// The server refused the user name or password.
    SignIn(String),
    /// The folder is not in the mailbox.
    NoFolder(String),
    /// Anything else the server said no to.
    Server(String),
}

impl Error {
    /// What to tell the person.
    pub fn message(&self) -> String {
        match self {
            Error::Connect(e) => tf!("Could not reach the mail server: {error}", error = e),
            Error::SignIn(_) => t("The mail server refused the email address or password. Gmail, iCloud, Yahoo and Fastmail need an app password, not your account's own.").to_string(),
            Error::NoFolder(f) => tf!("There is no folder named {folder} in this mailbox. Make it (a label in Gmail), or type the name of another one.", folder = f),
            Error::Server(e) => tf!("The mail server said: {error}", error = e),
        }
    }
}

// ------------------------------------------------------------ addresses

/// The IMAP server of well-known mail services, from an email address.
pub fn guess_server(email: &str) -> Option<String> {
    let domain = email.trim().rsplit_once('@')?.1.to_ascii_lowercase();
    if domain.is_empty() || !domain.contains('.') {
        return None;
    }
    let known = match domain.as_str() {
        "gmail.com" | "googlemail.com" => "imap.gmail.com",
        "icloud.com" | "me.com" | "mac.com" => "imap.mail.me.com",
        "yahoo.com" | "ymail.com" | "rocketmail.com" => "imap.mail.yahoo.com",
        "outlook.com" | "hotmail.com" | "live.com" | "msn.com" => "outlook.office365.com",
        "fastmail.com" | "fastmail.fm" => "imap.fastmail.com",
        "aol.com" => "imap.aol.com",
        "gmx.com" | "gmx.net" | "gmx.de" => "imap.gmx.net",
        "web.de" => "imap.web.de",
        "zoho.com" => "imap.zoho.com",
        "yandex.com" | "yandex.ru" => "imap.yandex.com",
        "mailbox.org" => "imap.mailbox.org",
        "posteo.de" | "posteo.net" => "posteo.de",
        "seznam.cz" => "imap.seznam.cz",
        _ => return Some(format!("imap.{domain}")),
    };
    Some(known.to_string())
}

impl Account {
    /// The server to use: as typed, or guessed from the email address.
    pub fn server_or_guess(&self) -> Option<String> {
        let typed = self.server.trim();
        if typed.is_empty() {
            guess_server(&self.user)
        } else {
            Some(typed.to_string())
        }
    }

    /// Host and port (993, IMAP over TLS, when none is given).
    pub fn host_port(&self) -> Option<(String, u16)> {
        let server = self.server_or_guess()?;
        let mut s = server.as_str();
        for scheme in ["imaps://", "imap://"] {
            if s.len() >= scheme.len() && s[..scheme.len()].eq_ignore_ascii_case(scheme) {
                s = &s[scheme.len()..];
            }
        }
        let s = s.trim_end_matches('/');
        let (host, port) = match s.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h, p.parse().ok()?),
            _ => (s, 993),
        };
        let host = host.trim();
        if host.is_empty() || host.contains(char::is_whitespace) {
            return None;
        }
        Some((host.to_string(), port))
    }

    /// Everything needed to sign in is filled in.
    pub fn usable(&self) -> bool {
        self.host_port().is_some()
            && !self.user.trim().is_empty()
            && !self.password.is_empty()
            && !self.folder.trim().is_empty()
    }
}

// ------------------------------------------------------------ the mailbox

/// Read the messages in the folder that are unread and newer than
/// `last_uid` (any unread ones, when the folder's UIDVALIDITY is no longer
/// `uid_validity`). The messages are left unread: see [`mark_read`].
pub fn fetch_new(
    account: &Account,
    uid_validity: u32,
    last_uid: u32,
    max: usize,
) -> Result<Fetched, Error> {
    let mut s = connect(account)?;
    let out = fetch_on(&mut s, account, uid_validity, last_uid, max);
    s.logout();
    out
}

/// Mark messages read, if the folder is still the one they were read from.
pub fn mark_read(account: &Account, uid_validity: u32, uids: &[u32]) -> Result<(), Error> {
    if uids.is_empty() {
        return Ok(());
    }
    let mut s = connect(account)?;
    let out = mark_on(&mut s, account, uid_validity, uids);
    s.logout();
    out
}

/// The mailbox's folders, to suggest one when the folder typed is not there.
pub fn folders(account: &Account) -> Result<Vec<String>, Error> {
    let mut s = connect(account)?;
    let out = folders_on(&mut s, account);
    s.logout();
    out
}

fn fetch_on<S: Read + Write>(
    s: &mut Session<S>,
    account: &Account,
    uid_validity: u32,
    last_uid: u32,
    max: usize,
) -> Result<Fetched, Error> {
    s.login(account)?;
    let validity = s.select(&account.folder)?;
    let last = if validity == uid_validity {
        last_uid
    } else {
        0
    };
    let lines = s.command(&[
        Arg::Atom("UID SEARCH UNSEEN UID".into()),
        Arg::Atom(format!("{}:*", last.saturating_add(1))),
    ])?;
    let mut uids: Vec<u32> = lines
        .iter()
        .filter_map(|l| l.text_str().strip_prefix("* SEARCH").map(str::to_string))
        .flat_map(|rest| {
            rest.split_whitespace()
                .filter_map(|n| n.parse::<u32>().ok())
                .collect::<Vec<_>>()
        })
        // `n:*` always takes in the newest message, even an older one.
        .filter(|&u| u > last)
        .collect();
    uids.sort_unstable();
    uids.dedup();
    let more = uids.len() > max;
    uids.truncate(max);
    let mut mails = Vec::new();
    for uid in uids {
        let lines = s.command(&[Arg::Atom(format!(
            "UID FETCH {uid} (UID BODY.PEEK[]<0.{PEEK}>)"
        ))])?;
        let body = lines
            .into_iter()
            .find(|l| l.text_str().contains("FETCH") && !l.literals.is_empty())
            .and_then(|mut l| l.literals.drain(..).next_back());
        // A message deleted meanwhile answers nothing: it comes back
        // empty and is passed by.
        mails.push(Mail {
            uid,
            bytes: body.unwrap_or_default(),
        });
    }
    Ok(Fetched {
        uid_validity: validity,
        mails,
        more,
    })
}

fn mark_on<S: Read + Write>(
    s: &mut Session<S>,
    account: &Account,
    uid_validity: u32,
    uids: &[u32],
) -> Result<(), Error> {
    s.login(account)?;
    if s.select(&account.folder)? != uid_validity {
        return Ok(());
    }
    let list = uids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    s.command(&[Arg::Atom(format!(
        "UID STORE {list} +FLAGS.SILENT (\\Seen)"
    ))])?;
    Ok(())
}

fn folders_on<S: Read + Write>(
    s: &mut Session<S>,
    account: &Account,
) -> Result<Vec<String>, Error> {
    s.login(account)?;
    let lines = s.command(&[Arg::Atom("LIST \"\" \"*\"".into())])?;
    let mut out: Vec<String> = lines
        .iter()
        .filter(|l| l.text_str().starts_with("* LIST"))
        .filter(|l| !l.text_str().contains("\\Noselect") && !l.text_str().contains("\\NonExistent"))
        .filter_map(list_name)
        .map(|n| utf7_decode(&n))
        .collect();
    out.sort_by_key(|n| (n != "INBOX", n.to_lowercase()));
    Ok(out)
}

/// The folder name at the end of a `* LIST (flags) "/" name` line.
fn list_name(line: &Line) -> Option<String> {
    let text = line.text_str();
    if text.ends_with("{}") {
        return line
            .literals
            .last()
            .map(|b| String::from_utf8_lossy(b).into_owned());
    }
    let text = text.trim_end();
    if let Some(inner) = text.strip_suffix('"') {
        // A quoted name: find its opening quote, minding escapes.
        let bytes = inner.as_bytes();
        let mut i = bytes.len();
        while i > 0 {
            i -= 1;
            if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
                return Some(inner[i + 1..].replace("\\\"", "\"").replace("\\\\", "\\"));
            }
        }
        None
    } else {
        text.rsplit(' ').next().map(str::to_string)
    }
}

// ------------------------------------------------------------ the protocol

/// One response line, with any literals in it (`{n}` and n bytes) taken
/// out: the text keeps `{}` where each one was.
#[derive(Debug, Default)]
struct Line {
    text: Vec<u8>,
    literals: Vec<Vec<u8>>,
}

impl Line {
    fn text_str(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(&self.text)
    }
}

enum Arg {
    Atom(String),
    /// Sent quoted, or as a literal when it holds what quotes cannot.
    Str(String),
}

struct Session<S: Read + Write> {
    io: BufReader<S>,
    tag: u32,
}

impl<S: Read + Write> Session<S> {
    fn new(stream: S) -> Result<Session<S>, Error> {
        let mut s = Session {
            io: BufReader::new(stream),
            tag: 0,
        };
        let hello = s.line().map_err(|e| Error::Connect(e.to_string()))?;
        let text = hello.text_str().to_string();
        if !(text.starts_with("* OK") || text.starts_with("* PREAUTH")) {
            return Err(Error::Connect(text));
        }
        Ok(s)
    }

    fn line(&mut self) -> std::io::Result<Line> {
        let mut line = Line::default();
        loop {
            let mut chunk = Vec::new();
            let n = (&mut self.io)
                .take(LINE_MAX)
                .read_until(b'\n', &mut chunk)?;
            if n == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "the server closed the connection",
                ));
            }
            while chunk.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
                chunk.pop();
            }
            match literal_size(&chunk) {
                Some((at, size)) => {
                    if size > LITERAL_MAX {
                        return Err(std::io::Error::other("message too large"));
                    }
                    let mut data = vec![0; size];
                    self.io.read_exact(&mut data)?;
                    line.text.extend_from_slice(&chunk[..at]);
                    line.text.extend_from_slice(b"{}");
                    line.literals.push(data);
                }
                None => {
                    line.text.extend_from_slice(&chunk);
                    return Ok(line);
                }
            }
        }
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.io
            .get_mut()
            .write_all(bytes)
            .map_err(|e| Error::Connect(e.to_string()))
    }

    /// Send a command; the untagged lines it brought, or what the server
    /// said when it refused.
    fn command(&mut self, args: &[Arg]) -> Result<Vec<Line>, Error> {
        self.tag += 1;
        let tag = format!("a{}", self.tag);
        let mut out = tag.clone().into_bytes();
        for arg in args {
            out.push(b' ');
            match arg {
                Arg::Atom(a) => out.extend_from_slice(a.as_bytes()),
                Arg::Str(s) if quotable(s) => {
                    out.push(b'"');
                    for c in s.bytes() {
                        if c == b'"' || c == b'\\' {
                            out.push(b'\\');
                        }
                        out.push(c);
                    }
                    out.push(b'"');
                }
                Arg::Str(s) => {
                    out.extend_from_slice(format!("{{{}}}\r\n", s.len()).as_bytes());
                    self.write(&out)?;
                    out.clear();
                    let _ = self.io.get_mut().flush();
                    // Wait for the server's go-ahead.
                    loop {
                        let l = self.line().map_err(|e| Error::Connect(e.to_string()))?;
                        let text = l.text_str().to_string();
                        if text.starts_with('+') {
                            break;
                        }
                        if let Some(rest) = text.strip_prefix(&format!("{tag} ")) {
                            return Err(Error::Server(rest.to_string()));
                        }
                    }
                    out.extend_from_slice(s.as_bytes());
                }
            }
        }
        out.extend_from_slice(b"\r\n");
        self.write(&out)?;
        let _ = self.io.get_mut().flush();
        let mut lines = Vec::new();
        loop {
            let l = self.line().map_err(|e| Error::Connect(e.to_string()))?;
            let text = l.text_str().to_string();
            if let Some(rest) = text.strip_prefix(&format!("{tag} ")) {
                let (status, said) = rest.split_once(' ').unwrap_or((rest, ""));
                return if status.eq_ignore_ascii_case("OK") {
                    Ok(lines)
                } else {
                    Err(Error::Server(said.trim().to_string()))
                };
            }
            if let Some(said) = text.strip_prefix("* BYE") {
                return Err(Error::Server(said.trim().to_string()));
            }
            if text.starts_with('*') {
                lines.push(l);
            }
        }
    }

    fn login(&mut self, account: &Account) -> Result<(), Error> {
        self.command(&[
            Arg::Atom("LOGIN".into()),
            Arg::Str(account.user.trim().to_string()),
            Arg::Str(account.password.clone()),
        ])
        .map(|_| ())
        .map_err(|e| match e {
            Error::Server(said) => Error::SignIn(said),
            e => e,
        })
    }

    /// Open the folder; its UIDVALIDITY.
    fn select(&mut self, folder: &str) -> Result<u32, Error> {
        let folder = folder.trim();
        let lines = self
            .command(&[Arg::Atom("SELECT".into()), Arg::Str(utf7_encode(folder))])
            .map_err(|e| match e {
                Error::Server(_) => Error::NoFolder(folder.to_string()),
                e => e,
            })?;
        Ok(lines
            .iter()
            .find_map(|l| {
                let text = l.text_str();
                let at = text.find("[UIDVALIDITY ")? + 13;
                text[at..]
                    .split(|c: char| !c.is_ascii_digit())
                    .next()?
                    .parse()
                    .ok()
            })
            .unwrap_or(0))
    }

    fn logout(&mut self) {
        let _ = self.command(&[Arg::Atom("LOGOUT".into())]);
    }
}

/// `{123}` at the end of a line: where it starts and the size.
fn literal_size(line: &[u8]) -> Option<(usize, usize)> {
    let inner = line.strip_suffix(b"}")?;
    let open = inner.iter().rposition(|&b| b == b'{')?;
    let digits = &inner[open + 1..];
    let digits = digits.strip_suffix(b"+").unwrap_or(digits);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some((open, std::str::from_utf8(digits).ok()?.parse().ok()?))
}

fn quotable(s: &str) -> bool {
    s.bytes().all(|b| (0x20..0x7f).contains(&b))
}

// ------------------------------------------------------------ folder names

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";

/// A folder name in IMAP's modified UTF-7 (RFC 3501 5.1.3).
pub fn utf7_encode(name: &str) -> String {
    let mut out = String::new();
    let mut run: Vec<u16> = Vec::new();
    let flush = |run: &mut Vec<u16>, out: &mut String| {
        if run.is_empty() {
            return;
        }
        let bytes: Vec<u8> = run.iter().flat_map(|u| u.to_be_bytes()).collect();
        out.push('&');
        for chunk in bytes.chunks(3) {
            let n = chunk
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        out.push('-');
        run.clear();
    };
    for c in name.chars() {
        if (' '..='~').contains(&c) {
            flush(&mut run, &mut out);
            if c == '&' {
                out.push_str("&-");
            } else {
                out.push(c);
            }
        } else {
            let mut buf = [0u16; 2];
            run.extend_from_slice(c.encode_utf16(&mut buf));
        }
    }
    flush(&mut run, &mut out);
    out
}

/// A folder name from modified UTF-7.
pub fn utf7_decode(name: &str) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let Some(end) = after.find('-') else {
            out.push_str(&rest[at..]);
            return out;
        };
        let code = &after[..end];
        if code.is_empty() {
            out.push('&');
        } else {
            let mut bits = 0u32;
            let mut nbits = 0;
            let mut bytes = Vec::new();
            for c in code.bytes() {
                let Some(v) = B64.iter().position(|&b| b == c) else {
                    break;
                };
                bits = bits << 6 | v as u32;
                nbits += 6;
                if nbits >= 8 {
                    nbits -= 8;
                    bytes.push((bits >> nbits) as u8);
                    bits &= (1 << nbits) - 1;
                }
            }
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&p| u16::from_be_bytes(p))
                .collect();
            out.push_str(&String::from_utf16_lossy(&units));
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

// ------------------------------------------------------------ TLS

#[cfg(not(target_arch = "wasm32"))]
fn connect(
    account: &Account,
) -> Result<Session<rustls::StreamOwned<rustls::ClientConnection, std::net::TcpStream>>, Error> {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::sync::{Arc, OnceLock};
    let (host, port) = account
        .host_port()
        .ok_or_else(|| Error::Connect(t("Type the mail server's address.").into()))?;
    static CONFIG: OnceLock<Result<Arc<rustls::ClientConfig>, String>> = OnceLock::new();
    let config = CONFIG
        .get_or_init(|| {
            let roots = rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            #[allow(deprecated)]
            let provider = rustls::crypto::ring::default_provider();
            rustls::ClientConfig::builder_with_provider(Arc::new(provider))
                .with_safe_default_protocol_versions()
                .map(|b| Arc::new(b.with_root_certificates(roots).with_no_client_auth()))
                .map_err(|e| e.to_string())
        })
        .clone()
        .map_err(Error::Connect)?;
    let addrs: Vec<_> = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| Error::Connect(format!("{host}: {e}")))?
        .collect();
    let mut last = None;
    let mut tcp = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_secs(20)) {
            Ok(s) => {
                tcp = Some(s);
                break;
            }
            Err(e) => last = Some(e),
        }
    }
    let tcp = tcp.ok_or_else(|| {
        Error::Connect(match last {
            Some(e) => format!("{host}:{port}: {e}"),
            None => host.clone(),
        })
    })?;
    let _ = tcp.set_read_timeout(Some(TIMEOUT));
    let _ = tcp.set_write_timeout(Some(TIMEOUT));
    let name = rustls::pki_types::ServerName::try_from(host.clone())
        .map_err(|e| Error::Connect(e.to_string()))?;
    let conn =
        rustls::ClientConnection::new(config, name).map_err(|e| Error::Connect(e.to_string()))?;
    Session::new(rustls::StreamOwned::new(conn, tcp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A server that answers from a script, and remembers what was sent.
    struct Fake {
        input: Cursor<Vec<u8>>,
        sent: Vec<u8>,
    }
    impl Read for Fake {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.input.read(buf)
        }
    }
    impl Write for Fake {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.sent.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn session(script: &str) -> Session<Fake> {
        Session::new(Fake {
            input: Cursor::new(script.replace('\n', "\r\n").into_bytes()),
            sent: Vec::new(),
        })
        .unwrap()
    }

    fn sent(s: &Session<Fake>) -> String {
        String::from_utf8_lossy(&s.io.get_ref().sent).into_owned()
    }

    fn account() -> Account {
        Account {
            server: String::new(),
            user: "me@gmail.com".into(),
            password: "abcd efgh \"q\"".into(),
            folder: "Dolisty".into(),
        }
    }

    const MAIL: &str = "Subject: Call Anna\nFrom: Me <me@gmail.com>\n\nAbout the trip.\n";

    #[test]
    fn reads_new_messages() {
        let n = MAIL.replace('\n', "\r\n").len();
        let script = format!(
            "* OK [CAPABILITY IMAP4rev1] ready
a1 OK LOGIN done
* FLAGS (\\Seen)
* 3 EXISTS
* OK [UIDVALIDITY 77] UIDs valid
* OK [UIDNEXT 15] next
a2 OK [READ-WRITE] SELECT done
* SEARCH 9 12 14
a3 OK SEARCH done
* 2 FETCH (UID 12 BODY[]<0> {{{n}}}
{MAIL})
a4 OK FETCH done
* 3 FETCH (UID 14 FLAGS () BODY[]<0> {{{n}}}
{MAIL} )
a5 OK FETCH done
"
        );
        let mut s = session(&script);
        let got = fetch_on(&mut s, &account(), 77, 9, 10).unwrap();
        assert_eq!(got.uid_validity, 77);
        assert!(!got.more);
        assert_eq!(
            got.mails.iter().map(|m| m.uid).collect::<Vec<_>>(),
            [12, 14]
        );
        assert_eq!(got.mails[0].bytes, MAIL.replace('\n', "\r\n").into_bytes());
        let sent = sent(&s);
        assert!(sent.contains("a1 LOGIN \"me@gmail.com\" \"abcd efgh \\\"q\\\"\"\r\n"));
        assert!(sent.contains("a2 SELECT \"Dolisty\"\r\n"));
        assert!(sent.contains("a3 UID SEARCH UNSEEN UID 10:*\r\n"));
        assert!(sent.contains("a4 UID FETCH 12 (UID BODY.PEEK[]<0.1048576>)\r\n"));
    }

    #[test]
    fn a_new_uidvalidity_starts_over_and_extra_messages_wait() {
        let script = "* OK hi
a1 OK
* OK [UIDVALIDITY 5]
a2 OK
* SEARCH 3 1 2
a3 OK
a4 OK
a5 OK
";
        let mut s = session(script);
        let got = fetch_on(&mut s, &account(), 77, 9, 2).unwrap();
        assert!(sent(&s).contains("UID SEARCH UNSEEN UID 1:*"));
        assert_eq!(got.uid_validity, 5);
        assert!(got.more);
        assert_eq!(got.mails.iter().map(|m| m.uid).collect::<Vec<_>>(), [1, 2]);
    }

    #[test]
    fn refusals() {
        let mut s = session("* OK hi\na1 NO [AUTHENTICATIONFAILED] Invalid credentials\n");
        assert!(matches!(
            fetch_on(&mut s, &account(), 0, 0, 5),
            Err(Error::SignIn(_))
        ));
        let mut s = session("* OK hi\na1 OK\na2 NO [NONEXISTENT] Unknown Mailbox\n");
        assert_eq!(
            fetch_on(&mut s, &account(), 0, 0, 5),
            Err(Error::NoFolder("Dolisty".into()))
        );
        assert!(Session::new(Fake {
            input: Cursor::new(b"* BYE go away\r\n".to_vec()),
            sent: Vec::new()
        })
        .is_err());
    }

    #[test]
    fn marks_read_in_the_same_folder_only() {
        let mut s = session("* OK hi\na1 OK\n* OK [UIDVALIDITY 77]\na2 OK\na3 OK\n");
        mark_on(&mut s, &account(), 77, &[12, 14]).unwrap();
        assert!(sent(&s).contains("a3 UID STORE 12,14 +FLAGS.SILENT (\\Seen)\r\n"));
        let mut s = session("* OK hi\na1 OK\n* OK [UIDVALIDITY 78]\na2 OK\n");
        mark_on(&mut s, &account(), 77, &[12]).unwrap();
        assert!(!sent(&s).contains("STORE"));
    }

    #[test]
    fn non_ascii_passwords_go_as_literals() {
        let mut a = account();
        a.password = "heslo€".into();
        let mut s = session("* OK hi\n+ go on\na1 OK\n");
        s.login(&a).unwrap();
        assert!(sent(&s).ends_with("a1 LOGIN \"me@gmail.com\" {8}\r\nheslo€\r\n"));
    }

    #[test]
    fn lists_folders() {
        let script = "* OK hi
a1 OK
* LIST (\\HasNoChildren) \"/\" \"INBOX\"
* LIST (\\Noselect \\HasChildren) \"/\" \"[Gmail]\"
* LIST (\\HasNoChildren) \"/\" \"&AWA-koda\"
* LIST (\\HasNoChildren) \"/\" Dolisty
* LIST (\\HasNoChildren) \"/\" {6}
Pr\"ace
a2 OK
";
        let mut s = session(script);
        assert_eq!(
            folders_on(&mut s, &account()).unwrap(),
            ["INBOX", "Dolisty", "Pr\"ace", "Škoda"]
        );
    }

    #[test]
    fn folder_names() {
        for name in ["Dolisty", "Úlohy & nápady", "日本語", "a&b", "😀 x"] {
            assert_eq!(utf7_decode(&utf7_encode(name)), name);
        }
        // RFC 3501's own example.
        assert_eq!(
            utf7_encode("~peter/mail/台北/日本語"),
            "~peter/mail/&U,BTFw-/&ZeVnLIqe-"
        );
        assert_eq!(utf7_encode("a&b"), "a&-b");
    }

    #[test]
    fn servers() {
        let a = |server: &str, user: &str| Account {
            server: server.into(),
            user: user.into(),
            ..Default::default()
        };
        assert_eq!(
            a("", "x@gmail.com").host_port(),
            Some(("imap.gmail.com".into(), 993))
        );
        assert_eq!(
            a("", "x@icloud.com").host_port(),
            Some(("imap.mail.me.com".into(), 993))
        );
        assert_eq!(
            a("", "x@example.org").host_port(),
            Some(("imap.example.org".into(), 993))
        );
        assert_eq!(
            a("mail.example.org:1993", "x").host_port(),
            Some(("mail.example.org".into(), 1993))
        );
        assert_eq!(
            a("imaps://mail.example.org/", "x").host_port(),
            Some(("mail.example.org".into(), 993))
        );
        assert_eq!(a("", "nobody").host_port(), None);
        assert_eq!(a("bad host", "x").host_port(), None);
    }

    #[test]
    fn literal_sizes() {
        assert_eq!(literal_size(b"* 1 FETCH (BODY[] {42}"), Some((18, 42)));
        assert_eq!(literal_size(b"* OK {x}"), None);
        assert_eq!(literal_size(b"* OK fine"), None);
    }
}
