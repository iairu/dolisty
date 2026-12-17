//! Capture from other apps: a web page sent from the browser, text or a
//! link shared from another app, or an email dropped on the window, turned
//! into a task in the Inbox.
//!
//! Three ways in, one result:
//! - `dolisty:add?title=…&url=…&text=…` links, which the "Save to Dolisty"
//!   bookmarklet opens (the desktop app registers the `dolisty:` scheme) and
//!   which scripts can open too. The web app reads the same fields from its
//!   address (`/app/?add&title=…`), which is also where the installed web
//!   app's share target sends shared pages.
//! - Text shared from another app on a phone (title, text and link).
//! - Email saved as an .eml file (Thunderbird, Apple Mail, Gmail's
//!   "Download message", Outlook on the web): the subject becomes the title,
//!   the sender, date and message the notes.

use super::model::AppData;
use super::ops::AddContext;
use super::parser::{self, Parsed};
use chrono::NaiveDateTime;

/// The longest title kept; the rest of a long first line goes to the notes.
const TITLE_MAX: usize = 200;
/// How much of an email's text is kept in the notes.
const BODY_MAX: usize = 4000;

/// A task to add, as it came from another app.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capture {
    pub title: String,
    pub notes: String,
    /// The title is typed text: read dates, #project, @tag and p1–p4 in it
    /// as quick add does. Page and email titles are taken as they are.
    pub quick: bool,
}

impl Capture {
    /// From the parts other apps hand over: a title or subject, a text and
    /// a link, any of them missing. Without a title the text's first line
    /// is the title, read as quick-add text.
    pub fn from_parts(
        title: Option<&str>,
        text: Option<&str>,
        url: Option<&str>,
    ) -> Option<Capture> {
        let clean = |s: Option<&str>| {
            s.map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
        };
        let title = clean(title);
        let mut text = clean(text);
        let url = clean(url);
        let quick = title.is_none();
        let title = match title {
            Some(t) => t,
            None => match text.take() {
                Some(t) => {
                    let (first, rest) = t.split_once('\n').unwrap_or((&t, ""));
                    let first = first.trim().to_string();
                    let rest = rest.trim();
                    if !rest.is_empty() {
                        text = Some(rest.to_string());
                    }
                    // A shared link alone: the link is the title, and stays a link.
                    if url.is_none() && is_link(&first) && text.is_none() {
                        return Some(Capture {
                            title: first.clone(),
                            notes: first,
                            quick: false,
                        });
                    }
                    first
                }
                None => url.clone()?,
            },
        };
        let (title, spill) = cut_title(&title);
        let mut notes: Vec<String> = Vec::new();
        if let Some(s) = spill {
            notes.push(s);
        }
        if let Some(t) = text.filter(|t| *t != title) {
            notes.push(t);
        }
        if let Some(u) = url {
            if !notes.iter().any(|n| n.contains(&u)) {
                notes.push(u);
            }
        }
        Some(Capture {
            quick: quick && !is_link(&title),
            title,
            notes: notes.join("\n\n"),
        })
    }

    /// From a `dolisty:add?…` link, or the query of the web app's address
    /// (`?add&title=…`, or a share's `?title=…&text=…&url=…`). None when it
    /// asks for something else.
    pub fn from_link(link: &str) -> Option<Capture> {
        let rest = link.trim();
        let query = if rest
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("dolisty:"))
        {
            let rest = rest[8..].trim_start_matches('/');
            let (what, query) = rest.split_once('?').unwrap_or((rest, ""));
            if !what.trim_end_matches('/').eq_ignore_ascii_case("add") {
                return None;
            }
            query
        } else {
            let query = rest.trim_start_matches('?');
            // `?add&…`, or what the installed web app's share target sends
            // (`?title=…&text=…&url=…`, with nothing else).
            let key = |kv: &str| kv.split('=').next().unwrap_or("").to_string();
            if !query
                .split('&')
                .any(|kv| ["add", "title", "text", "url"].contains(&key(kv).as_str()))
            {
                return None;
            }
            query
        };
        let get = |name: &str| query_value(query, name);
        let text = get("text").or_else(|| get("add").filter(|v| !v.is_empty()));
        let notes = get("notes");
        let text = match (text, notes) {
            (Some(t), Some(n)) => Some(format!("{t}\n{n}")),
            (t, n) => t.or(n),
        };
        Capture::from_parts(
            get("title").as_deref(),
            text.as_deref(),
            get("url").as_deref(),
        )
    }

    /// From an email saved as an .eml file.
    pub fn from_email(bytes: &[u8]) -> Option<Capture> {
        let mail = Part::read(bytes);
        let subject = mail.header("subject").map(|s| decode_words(&s));
        let from = mail.header("from").map(|s| decode_words(&s));
        // Not an email at all: no headers that every email has.
        if subject.is_none() && from.is_none() {
            return None;
        }
        let date = mail.header("date");
        let title = subject.filter(|s| !s.trim().is_empty()).or_else(|| {
            from.as_ref()
                .map(|f| crate::i18n::tf!("Email from {name}", name = sender_name(f)))
        })?;
        let (title, spill) = cut_title(title.trim());
        let mut notes = String::new();
        if let Some(f) = &from {
            notes.push_str(&format!("From: {}\n", f.trim()));
        }
        if let Some(d) = &date {
            notes.push_str(&format!("Date: {}\n", d.trim()));
        }
        if let Some(s) = spill {
            notes.push_str(&format!("\n{s}\n"));
        }
        let body = mail.text().unwrap_or_default();
        let body = tidy(&body);
        if !body.is_empty() {
            notes.push('\n');
            if body.chars().count() > BODY_MAX {
                notes.extend(body.chars().take(BODY_MAX));
                notes.push_str("\n…");
            } else {
                notes.push_str(&body);
            }
        }
        Some(Capture {
            title,
            notes: notes.trim().to_string(),
            quick: false,
        })
    }

    /// From a message read in the mail folder of email to task (see
    /// `cloud::imap`): as an .eml file, without the "Fwd:" of a forwarded
    /// message. With `read_subject` the subject is read as quick add, so
    /// "Call Anna friday #work p1" sent to yourself comes with its date,
    /// project and priority.
    pub fn from_mailbox(bytes: &[u8], read_subject: bool) -> Option<Capture> {
        let mut c = Capture::from_email(bytes)?;
        let mut title = c.title.as_str();
        // "Fwd: Re: FW: …" as mail programs and languages write it.
        loop {
            let lower = title.to_lowercase();
            let Some(p) = FORWARD_PREFIXES
                .iter()
                .find(|p| lower.starts_with(*p) && title.is_char_boundary(p.len()))
            else {
                break;
            };
            title = title[p.len()..].trim_start();
        }
        if !title.is_empty() {
            c.title = title.to_string();
        }
        c.quick = read_subject;
        Some(c)
    }

    /// Add it to the Inbox (or wherever `ctx` says). Returns the new task's id.
    pub fn add(&self, data: &mut AppData, ctx: &AddContext, now: NaiveDateTime) -> Option<String> {
        let parsed = if self.quick {
            parser::parse_in(&self.title, now, &data.project_names())
        } else {
            Parsed {
                title: self.title.clone(),
                ..Default::default()
            }
        };
        let id = data.add_parsed(parsed, ctx)?;
        if !self.notes.is_empty() {
            if let Some(t) = data.task_mut(&id) {
                t.notes = self.notes.clone();
            }
        }
        Some(id)
    }
}

/// What forwarded and answered subjects start with, in lower case.
const FORWARD_PREFIXES: &[&str] = &[
    "fwd:", "fw:", "re:", "aw:", "wg:", "tr:", "rv:", "enc:", "odp:", "pd:", "vs:", "sv:", "fwd :",
    "fw :", "re :", "tr :",
];

/// Whether a dropped or opened file looks like a saved email.
pub fn is_email_file(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".eml") || name.ends_with(".emlx")
}

/// The bookmarklet that sends the open page to Dolisty: to the desktop app
/// through a `dolisty:` link, or to the web app at `web` when given.
pub fn bookmarklet(web: Option<&str>) -> String {
    let fields =
        "'title='+e(document.title)+'&url='+e(location.href)+'&text='+e(String(getSelection()))";
    match web {
        Some(base) => format!(
            "javascript:(function(){{var e=encodeURIComponent;window.open('{base}?add&'+{fields},'_blank')}})()"
        ),
        None => format!(
            "javascript:(function(){{var e=encodeURIComponent;location.href='dolisty:add?'+{fields}}})()"
        ),
    }
}

fn is_link(s: &str) -> bool {
    let l = s.to_ascii_lowercase();
    (l.starts_with("http://") || l.starts_with("https://")) && !s.contains(char::is_whitespace)
}

fn cut_title(title: &str) -> (String, Option<String>) {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.chars().count() <= TITLE_MAX {
        return (title, None);
    }
    // Cut at the last space before the limit.
    let head: String = title.chars().take(TITLE_MAX).collect();
    let cut = head
        .rfind(' ')
        .filter(|&i| i > TITLE_MAX / 2)
        .unwrap_or(head.len());
    (format!("{}…", head[..cut].trim_end()), Some(title))
}

/// "Anna Novak <anna@example.com>" → "Anna Novak".
fn sender_name(from: &str) -> String {
    let name = from
        .split('<')
        .next()
        .unwrap_or(from)
        .trim()
        .trim_matches('"')
        .trim();
    if name.is_empty() {
        from.trim().trim_matches(['<', '>']).to_string()
    } else {
        name.to_string()
    }
}

/// A value from a `a=1&b=2` query, percent-decoded.
pub fn query_value(query: &str, name: &str) -> Option<String> {
    query
        .trim_start_matches(['?', '#'])
        .split('&')
        .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
        .map(percent_decode)
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 3 <= bytes.len() => {
                match std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Collapse the blank lines and trailing spaces mail programs leave.
fn tidy(text: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            blank += 1;
            continue;
        }
        if !out.is_empty() {
            out.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        out.push_str(line);
    }
    out
}

// ---- Reading email (RFC 5322 with MIME parts) ----

struct Part {
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Part {
    fn read(bytes: &[u8]) -> Part {
        // Headers end at the first empty line.
        let (head, body) = split_head(bytes);
        let head = String::from_utf8_lossy(head);
        let mut headers: Vec<(String, String)> = Vec::new();
        for line in head.lines() {
            if line.starts_with([' ', '\t']) {
                if let Some((_, v)) = headers.last_mut() {
                    v.push(' ');
                    v.push_str(line.trim());
                }
            } else if let Some((k, v)) = line.split_once(':') {
                headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }
        Part {
            headers,
            body: body.to_vec(),
        }
    }

    fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }

    fn content_type(&self) -> (String, Vec<(String, String)>) {
        let raw = self
            .header("content-type")
            .unwrap_or_else(|| "text/plain".into());
        let mut parts = raw.split(';');
        let kind = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        let params = parts
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| {
                (
                    k.trim().to_ascii_lowercase(),
                    v.trim().trim_matches('"').to_string(),
                )
            })
            .collect();
        (kind, params)
    }

    /// The decoded body as text.
    fn decoded(&self) -> String {
        let encoding = self
            .header("content-transfer-encoding")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let bytes = match encoding.trim() {
            "base64" => base64(&self.body),
            "quoted-printable" => quoted_printable(&self.body, false),
            _ => self.body.clone(),
        };
        let (_, params) = self.content_type();
        let charset = params
            .iter()
            .find(|(k, _)| k == "charset")
            .map(|(_, v)| v.to_ascii_lowercase())
            .unwrap_or_default();
        to_text(&bytes, &charset)
    }

    /// The message's text: its plain-text part, or its HTML part without tags.
    fn text(&self) -> Option<String> {
        let (kind, params) = self.content_type();
        if let Some(sub) = kind.strip_prefix("multipart/") {
            let boundary = params.iter().find(|(k, _)| k == "boundary")?.1.clone();
            let parts = split_parts(&self.body, &boundary);
            let parts: Vec<Part> = parts.iter().map(|p| Part::read(p)).collect();
            let attachment = |p: &Part| {
                p.header("content-disposition")
                    .is_some_and(|d| d.to_ascii_lowercase().starts_with("attachment"))
            };
            // Alternatives: the plain one. Mixed: the first readable one.
            let plain = parts.iter().filter(|p| !attachment(p)).find(|p| {
                let (k, _) = p.content_type();
                k == "text/plain"
            });
            if let Some(p) = plain {
                return Some(p.decoded());
            }
            if sub == "alternative" || sub == "related" || sub == "mixed" {
                for p in parts.iter().filter(|p| !attachment(p)) {
                    if let Some(t) = p.text() {
                        return Some(t);
                    }
                }
            }
            return None;
        }
        match kind.as_str() {
            "text/plain" | "" => Some(self.decoded()),
            "text/html" => Some(strip_html(&self.decoded())),
            _ => None,
        }
    }
}

fn split_head(bytes: &[u8]) -> (&[u8], &[u8]) {
    for i in 0..bytes.len() {
        if bytes[i..].starts_with(b"\r\n\r\n") {
            return (&bytes[..i], &bytes[i + 4..]);
        }
        if bytes[i..].starts_with(b"\n\n") {
            return (&bytes[..i], &bytes[i + 2..]);
        }
    }
    (bytes, &[])
}

fn split_parts(body: &[u8], boundary: &str) -> Vec<Vec<u8>> {
    let text = String::from_utf8_lossy(body);
    let mark = format!("--{boundary}");
    let mut parts = Vec::new();
    let mut current: Option<String> = None;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end();
        if bare == mark || bare == format!("{mark}--") {
            if let Some(p) = current.take() {
                parts.push(p.into_bytes());
            }
            if bare.ends_with("--") && bare.len() == mark.len() + 2 {
                break;
            }
            current = Some(String::new());
        } else if let Some(p) = current.as_mut() {
            p.push_str(line);
        }
    }
    if let Some(p) = current {
        parts.push(p.into_bytes());
    }
    parts
}

fn base64(input: &[u8]) -> Vec<u8> {
    fn value(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        } as u32)
    }
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for &c in input {
        let Some(v) = value(c) else { continue };
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

/// Quoted-printable; `header` also reads `_` as a space (RFC 2047 "Q").
fn quoted_printable(input: &[u8], header: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        let c = input[i];
        if c == b'=' {
            // A soft line break.
            if input[i + 1..].starts_with(b"\r\n") {
                i += 3;
                continue;
            }
            if input[i + 1..].starts_with(b"\n") {
                i += 2;
                continue;
            }
            if let Some(b) = input
                .get(i + 1..i + 3)
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(if header && c == b'_' { b' ' } else { c });
        i += 1;
    }
    out
}

/// Bytes in a named character set as text: UTF-8, or Latin-1 and its
/// Windows twin, which cover most older mail.
fn to_text(bytes: &[u8], charset: &str) -> String {
    match charset {
        "" | "utf-8" | "utf8" | "us-ascii" | "ascii" => match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => latin1(bytes),
        },
        c if c.starts_with("iso-8859-1") || c.starts_with("windows-1252") || c == "latin1" => {
            latin1(bytes)
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// RFC 2047 encoded words in headers: `=?UTF-8?B?…?=` and `=?UTF-8?Q?…?=`.
fn decode_words(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    let mut last_was_word = false;
    while let Some(start) = rest.find("=?") {
        let before = &rest[..start];
        // Space between two encoded words is not part of the text.
        if !(last_was_word && before.trim().is_empty()) {
            out.push_str(before);
        }
        let word = &rest[start + 2..];
        let mut fields = word.splitn(3, '?');
        let (Some(charset), Some(enc), Some(tail)) = (fields.next(), fields.next(), fields.next())
        else {
            out.push_str(&rest[start..]);
            return out;
        };
        let Some(end) = tail.find("?=") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let data = &tail.as_bytes()[..end];
        let bytes = match enc.to_ascii_lowercase().as_str() {
            "b" => base64(data),
            "q" => quoted_printable(data, true),
            _ => data.to_vec(),
        };
        let charset = charset.split('*').next().unwrap_or("").to_ascii_lowercase();
        out.push_str(&to_text(&bytes, &charset));
        let used = start + 2 + charset_len(word, end);
        rest = &rest[used.min(rest.len())..];
        last_was_word = true;
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// The length of `charset?E?data?=` after `=?`, given where data ends.
fn charset_len(word: &str, data_end: usize) -> usize {
    let first = word.find('?').unwrap_or(0);
    let second = first + 1 + word[first + 1..].find('?').unwrap_or(0);
    second + 1 + data_end + 2
}

/// The readable text of an HTML email.
fn strip_html(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut i = 0;
    let bytes = html.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip whole style and script blocks.
            for skip in ["style", "script", "head"] {
                if lower[i + 1..].starts_with(skip) {
                    if let Some(end) = lower[i..].find(&format!("</{skip}>")) {
                        i += end + skip.len() + 3;
                        break;
                    }
                }
            }
            if i >= bytes.len() {
                break;
            }
            if bytes[i] != b'<' {
                continue;
            }
            let end = html[i..]
                .find('>')
                .map(|e| i + e + 1)
                .unwrap_or(bytes.len());
            let tag = &lower[i..end];
            if tag.starts_with("<br")
                || tag.starts_with("<p")
                || tag.starts_with("</p")
                || tag.starts_with("<div")
                || tag.starts_with("</div")
                || tag.starts_with("<li")
                || tag.starts_with("<tr")
                || tag.starts_with("</h")
            {
                out.push('\n');
            }
            i = end;
            continue;
        }
        let next = html[i..].find('<').map(|n| i + n).unwrap_or(bytes.len());
        out.push_str(&html[i..next]);
        i = next;
    }
    out.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 11)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    #[test]
    fn page_from_bookmarklet_link() {
        let c = Capture::from_link(
            "dolisty:add?title=Rust%20%26%20egui%20%E2%80%93%20docs&url=https%3A%2F%2Fexample.com%2Fa%3Fb%3D1&text=",
        )
        .unwrap();
        assert_eq!(c.title, "Rust & egui – docs");
        assert_eq!(c.notes, "https://example.com/a?b=1");
        assert!(!c.quick);
        // Windows adds slashes after the scheme.
        assert_eq!(
            Capture::from_link("dolisty://add/?title=x").unwrap().title,
            "x"
        );
        assert!(Capture::from_link("dolisty:done/abc").is_none());
    }

    #[test]
    fn selected_text_goes_to_notes() {
        let c = Capture::from_link("dolisty:add?title=Recipe&url=https://e.com&text=200g+flour")
            .unwrap();
        assert_eq!(c.notes, "200g flour\n\nhttps://e.com");
    }

    #[test]
    fn typed_text_is_quick_add() {
        let mut d = AppData::default();
        let c = Capture::from_link("dolisty:add?text=Pay%20rent%20today%20p1").unwrap();
        assert!(c.quick);
        let id = c.add(&mut d, &AddContext::default(), at()).unwrap();
        let t = d.task(&id).unwrap();
        assert_eq!(t.title, "Pay rent");
        assert_eq!(t.priority, 1);
        assert_eq!(t.due_date, Some(at().date()));
    }

    #[test]
    fn page_titles_are_not_parsed() {
        let mut d = AppData::default();
        let c = Capture::from_parts(
            Some("Top 10 tips for today #rust"),
            None,
            Some("https://e.com"),
        )
        .unwrap();
        let id = c.add(&mut d, &AddContext::default(), at()).unwrap();
        let t = d.task(&id).unwrap();
        assert_eq!(t.title, "Top 10 tips for today #rust");
        assert!(t.due_date.is_none() && t.project_id.is_none());
        assert_eq!(t.notes, "https://e.com");
    }

    #[test]
    fn web_app_address() {
        let c = Capture::from_link("?add&title=Hi&url=https%3A%2F%2Fe.com").unwrap();
        assert_eq!(
            (c.title.as_str(), c.notes.as_str()),
            ("Hi", "https://e.com")
        );
        let c = Capture::from_link("?add=Call%20Anna").unwrap();
        assert_eq!(c.title, "Call Anna");
        assert!(Capture::from_link("?page=today").is_none());
        assert!(Capture::from_link("?demo").is_none());
        // The share target replaces the query.
        let c = Capture::from_link("?title=&text=Look+at+this&url=https%3A%2F%2Fe.com").unwrap();
        assert_eq!(
            (c.title.as_str(), c.notes.as_str()),
            ("Look at this", "https://e.com")
        );
    }

    #[test]
    fn shared_parts() {
        // A link alone.
        let c = Capture::from_parts(None, Some("https://e.com/x"), None).unwrap();
        assert_eq!(
            (c.title.as_str(), c.notes.as_str(), c.quick),
            ("https://e.com/x", "https://e.com/x", false)
        );
        // Chat text: first line the title, the rest notes.
        let c = Capture::from_parts(None, Some("Buy milk\nthe oat one"), None).unwrap();
        assert_eq!(
            (c.title.as_str(), c.notes.as_str()),
            ("Buy milk", "the oat one")
        );
        // A subject and a link in the text are not repeated.
        let c = Capture::from_parts(
            Some("Article"),
            Some("Look: https://e.com"),
            Some("https://e.com"),
        )
        .unwrap();
        assert_eq!(c.notes, "Look: https://e.com");
        assert!(Capture::from_parts(None, Some("  "), None).is_none());
    }

    #[test]
    fn long_titles_are_cut() {
        let long = "word ".repeat(80);
        let c = Capture::from_parts(Some(&long), None, None).unwrap();
        assert!(c.title.chars().count() <= TITLE_MAX + 1 && c.title.ends_with('…'));
        assert!(c.notes.starts_with("word word"));
    }

    #[test]
    fn plain_email() {
        let eml = b"From: \"Anna Novak\" <anna@example.com>\r\nTo: me@example.com\r\nSubject: Quarterly\r\n report due\r\nDate: Thu, 10 Dec 2026 10:00:00 +0100\r\n\r\nHi,\r\n\r\n\r\nplease send it by Friday.\r\n";
        let c = Capture::from_email(eml).unwrap();
        assert_eq!(c.title, "Quarterly report due");
        assert!(c
            .notes
            .starts_with("From: \"Anna Novak\" <anna@example.com>\nDate: Thu, 10 Dec 2026"));
        assert!(
            c.notes.ends_with("Hi,\n\nplease send it by Friday."),
            "{}",
            c.notes
        );
    }

    #[test]
    fn encoded_multipart_email() {
        let eml = "Subject: =?UTF-8?B?xIxlc2vDqQ==?= =?UTF-8?Q?_p=C3=ADsmena?=\n\
From: =?iso-8859-1?Q?J=F6rg?= <j@example.com>\n\
Content-Type: multipart/alternative; boundary=\"XX\"\n\
\n\
--XX\n\
Content-Type: text/html; charset=utf-8\n\
\n\
<p>ignored</p>\n\
--XX\n\
Content-Type: text/plain; charset=utf-8\n\
Content-Transfer-Encoding: quoted-printable\n\
\n\
Dobr=C3=BD de=\n\
n\n\
--XX--\n";
        let c = Capture::from_email(eml.as_bytes()).unwrap();
        assert_eq!(c.title, "České písmena");
        assert!(
            c.notes.starts_with("From: Jörg <j@example.com>"),
            "{}",
            c.notes
        );
        assert!(c.notes.ends_with("Dobrý den"), "{}", c.notes);
    }

    #[test]
    fn html_only_email() {
        let eml = "Subject: Hello\nContent-Type: text/html\nContent-Transfer-Encoding: base64\n\n\
PGh0bWw+PGhlYWQ+PHN0eWxlPnB7fTwvc3R5bGU+PC9oZWFkPjxwPk9uZSAmYW1wOyB0d288L3A+PHA+VGhyZWU8L3A+PC9odG1sPg==\n";
        let c = Capture::from_email(eml.as_bytes()).unwrap();
        assert!(c.notes.ends_with("One & two\n\nThree"), "{:?}", c.notes);
    }

    #[test]
    fn no_subject_and_not_email() {
        let c = Capture::from_email(b"From: Anna <a@e.com>\n\nhello").unwrap();
        assert_eq!(c.title, "Email from Anna");
        assert!(Capture::from_email(b"just some text").is_none());
    }

    #[test]
    fn mailbox_subjects() {
        let mail = b"Subject: Fwd: RE: Call Anna friday #work p1\r\nFrom: Me <me@example.com>\r\n\r\nHi\r\n";
        let c = Capture::from_mailbox(mail, true).unwrap();
        assert_eq!(c.title, "Call Anna friday #work p1");
        assert!(c.quick);
        assert!(c.notes.contains("Hi"));
        assert!(!Capture::from_mailbox(mail, false).unwrap().quick);
        // A subject that is only "Fwd:" keeps it.
        let bare = b"Subject: Fwd:\r\nFrom: a@b.c\r\n\r\nx";
        assert_eq!(Capture::from_mailbox(bare, false).unwrap().title, "Fwd:");
        assert!(Capture::from_mailbox(b"", true).is_none());
    }

    #[test]
    fn link_from_the_browser_extension() {
        // What Extension/send.js builds (see Extension/test/send.test.js).
        let c = Capture::from_link("dolisty:add?title=Rust%20%26%20egui%3A%20a%2Bb%3F&url=https%3A%2F%2Fexample.com%2Fa%3Fb%3D1%26c%3D2&text=picked%20text").unwrap();
        assert_eq!(c.title, "Rust & egui: a+b?");
        assert_eq!(c.notes, "picked text\n\nhttps://example.com/a?b=1&c=2");
        assert!(!c.quick);
        let c = Capture::from_link("?add&title=T&url=https%3A%2F%2Fx.y%2F").unwrap();
        assert_eq!((c.title.as_str(), c.notes.as_str()), ("T", "https://x.y/"));
    }

    #[test]
    fn bookmarklets() {
        assert!(bookmarklet(None).contains("location.href='dolisty:add?'"));
        assert!(bookmarklet(Some("https://dolisty.app/app/"))
            .contains("'https://dolisty.app/app/?add&'"));
    }
}
