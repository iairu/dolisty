//! Talking to a local Ollama server for the assistant pane.
//!
//! Ollama serves a small HTTP API, by default on port 11434. Dolisty finds
//! it wherever it runs on this computer:
//! - the address typed in Settings, when there is one;
//! - `OLLAMA_HOST`, the variable Ollama itself reads;
//! - this computer (`127.0.0.1:11434`): Ollama for Windows, macOS and
//!   Linux, and Ollama inside WSL 2, whose ports Windows forwards to its own
//!   localhost;
//! - on Windows, the WSL virtual machine's own address, for WSL setups
//!   that do not forward localhost (Ollama must then listen on all
//!   addresses: `OLLAMA_HOST=0.0.0.0 ollama serve`);
//! - inside WSL, the Windows host, for Ollama for Windows reached from a
//!   Dolisty running in WSL.
//!
//! Only plain HTTP is spoken, with nothing but the standard library: Ollama
//! does not use TLS, and nothing leaves the computer unless an address
//! elsewhere is typed in Settings.
#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

// The web app talks to Ollama through the browser's fetch instead (web/ollama.rs).
#[cfg(target_arch = "wasm32")]
#[path = "web/ollama.rs"]
mod web_impl;
#[cfg(target_arch = "wasm32")]
pub use web_impl::{find_in_background, Chat};

pub const DEFAULT_PORT: u16 = 11434;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(700);
/// A model can take a while to load before its first word.
const READ_TIMEOUT: Duration = Duration::from_secs(300);

/// One message of a conversation, as the chat API takes it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn new(role: &str, content: impl Into<String>) -> Message {
        Message {
            role: role.into(),
            content: content.into(),
        }
    }
}

/// A server that answered, and the models it has.
#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    pub url: String,
    pub version: String,
    pub models: Vec<String>,
    /// Where it was found: "this computer", "WSL", "Settings", …
    pub found_by: String,
}

/// What the background threads report.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Found(Server),
    /// No server answered: the addresses tried, and why.
    NotFound(Vec<(String, String)>),
    /// The next piece of the answer.
    Token(String),
    /// The model is reasoning before it answers.
    Thinking,
    Done,
    Failed(String),
}

/// An address to try, and what to call it.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub url: String,
    pub label: String,
}

/// Turns `host`, `host:port`, `:port` or `http://host:port/` into
/// `http://host:port`. `0.0.0.0` (listen everywhere) means this computer.
pub fn normalise_url(text: &str) -> Option<String> {
    let text = text.trim().trim_end_matches('/');
    if text.is_empty() {
        return None;
    }
    let rest = text
        .strip_prefix("http://")
        .or_else(|| text.strip_prefix("HTTP://"))
        .unwrap_or(text);
    if rest.contains("://") {
        return None;
    }
    let rest = rest.split('/').next().unwrap_or(rest);
    let (host, port) = split_host_port(rest)?;
    let host = match host.as_str() {
        "" | "0.0.0.0" | "[::]" | "::" => "127.0.0.1".to_string(),
        _ => host,
    };
    Some(format!("http://{host}:{port}"))
}

fn split_host_port(text: &str) -> Option<(String, u16)> {
    if let Some(v6) = text.strip_prefix('[') {
        let (host, after) = v6.split_once(']')?;
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse().ok()?,
            None if after.is_empty() => DEFAULT_PORT,
            None => return None,
        };
        return Some((format!("[{host}]"), port));
    }
    match text.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => Some((host.to_string(), port.parse().ok()?)),
        Some(_) => Some((format!("[{text}]"), DEFAULT_PORT)),
        None => Some((text.to_string(), DEFAULT_PORT)),
    }
}

/// The addresses to try, best first, without repeats.
pub fn candidates(custom: &str) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    let mut push = |url: Option<String>, label: &str| {
        if let Some(url) = url {
            if !out.iter().any(|c| c.url == url) {
                out.push(Candidate {
                    url,
                    label: label.into(),
                });
            }
        }
    };
    if !custom.trim().is_empty() {
        // An address typed in Settings is the only one tried.
        push(normalise_url(custom), crate::i18n::mark("Settings"));
        return out;
    }
    if let Ok(host) = std::env::var("OLLAMA_HOST") {
        push(normalise_url(&host), "OLLAMA_HOST");
    }
    push(
        Some(format!("http://127.0.0.1:{DEFAULT_PORT}")),
        crate::i18n::mark("this computer"),
    );
    #[cfg(windows)]
    for ip in wsl_addresses() {
        push(normalise_url(&ip), crate::i18n::mark("WSL"));
    }
    #[cfg(target_os = "linux")]
    if let Some(ip) = windows_host_from_wsl() {
        push(normalise_url(&ip), crate::i18n::mark("Windows"));
    }
    out
}

/// The addresses of the WSL virtual machine, as `wsl hostname -I` lists them.
#[cfg(windows)]
fn wsl_addresses() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = std::process::Command::new("wsl.exe")
        .args(["-e", "hostname", "-I"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match output {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .split_whitespace()
            .filter(|a| a.parse::<std::net::Ipv4Addr>().is_ok())
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

/// Running inside WSL: the Windows host, which WSL names as its DNS server.
#[cfg(target_os = "linux")]
fn windows_host_from_wsl() -> Option<String> {
    let version = std::fs::read_to_string("/proc/version").ok()?;
    if !version.to_lowercase().contains("microsoft") {
        return None;
    }
    let resolv = std::fs::read_to_string("/etc/resolv.conf").ok()?;
    windows_host_in_resolv(&resolv)
}

/// The first IPv4 name server in a resolv.conf, unless it is a local stub.
pub fn windows_host_in_resolv(resolv: &str) -> Option<String> {
    resolv
        .lines()
        .filter_map(|l| l.trim().strip_prefix("nameserver"))
        .map(str::trim)
        .find(|ip| {
            ip.parse::<std::net::Ipv4Addr>()
                .map(|a| !a.is_loopback())
                .unwrap_or(false)
        })
        .map(str::to_string)
}

/// A response: its status and a reader over its body.
struct Response {
    status: u16,
    body: Box<dyn BufRead + Send>,
}

impl Response {
    fn text(mut self) -> Result<String, String> {
        let mut s = String::new();
        self.body
            .read_to_string(&mut s)
            .map_err(|e| crate::i18n::tf!("Could not read the answer: {error}", error = e))?;
        Ok(s)
    }
}

/// One HTTP/1.1 request to `base` (`http://host:port`).
fn request(base: &str, method: &str, path: &str, body: Option<&str>) -> Result<Response, String> {
    let authority = base
        .strip_prefix("http://")
        .ok_or_else(|| format!("{base} is not an http:// address"))?;
    let addrs: Vec<_> = authority
        .to_socket_addrs()
        .map_err(|e| {
            crate::i18n::tf!(
                "Unknown address {address}: {error}",
                address = authority,
                error = e
            )
        })?
        .collect();
    let mut last = crate::i18n::tf!("Nothing at {address}", address = authority);
    let mut stream = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last = connect_error(&e),
        }
    }
    let mut stream = stream.ok_or(last)?;
    let _ = stream.set_read_timeout(Some(READ_TIMEOUT));
    let _ = stream.set_nodelay(true);
    let body = body.unwrap_or("");
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: {authority}\r\nUser-Agent: Dolisty/{}\r\nAccept: application/json\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        env!("CARGO_PKG_VERSION"),
        body.len()
    );
    stream
        .write_all(head.as_bytes())
        .and_then(|_| stream.write_all(body.as_bytes()))
        .map_err(|e| {
            crate::i18n::tf!(
                "Could not send to {address}: {error}",
                address = authority,
                error = e
            )
        })?;
    read_response(Box::new(BufReader::new(stream)))
}

fn connect_error(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::ConnectionRefused => {
            crate::i18n::t("Nothing is listening there").into()
        }
        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => {
            crate::i18n::t("No answer").into()
        }
        _ => e.to_string(),
    }
}

fn read_response(mut reader: Box<dyn BufRead + Send>) -> Result<Response, String> {
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| crate::i18n::tf!("No answer: {error}", error = e))?;
    let status: u16 = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| crate::i18n::t("This is not an Ollama server").to_string())?;
    let mut chunked = false;
    let mut length: Option<u64> = None;
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| crate::i18n::tf!("The answer broke off: {error}", error = e))?;
        let header = line.trim_end();
        if n == 0 || header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            let name = name.trim().to_ascii_lowercase();
            let value = value.trim();
            if name == "transfer-encoding" && value.to_ascii_lowercase().contains("chunked") {
                chunked = true;
            } else if name == "content-length" {
                length = value.parse().ok();
            }
        }
    }
    let body: Box<dyn BufRead + Send> = if chunked {
        Box::new(BufReader::new(Chunked {
            inner: reader,
            left: 0,
            done: false,
        }))
    } else if let Some(n) = length {
        Box::new(BufReader::new(reader.take(n)))
    } else {
        reader
    };
    Ok(Response { status, body })
}

/// Reads the body of a `Transfer-Encoding: chunked` response.
struct Chunked {
    inner: Box<dyn BufRead + Send>,
    left: usize,
    done: bool,
}

impl Read for Chunked {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.done || buf.is_empty() {
            return Ok(0);
        }
        if self.left == 0 {
            let mut line = String::new();
            // The line after a chunk's data is empty; skip it.
            while line.trim().is_empty() {
                line.clear();
                if self.inner.read_line(&mut line)? == 0 {
                    self.done = true;
                    return Ok(0);
                }
            }
            let size = line.trim().split(';').next().unwrap_or("");
            self.left = usize::from_str_radix(size, 16).map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::InvalidData, "bad chunk size")
            })?;
            if self.left == 0 {
                self.done = true;
                return Ok(0);
            }
        }
        let want = buf.len().min(self.left);
        let n = self.inner.read(&mut buf[..want])?;
        if n == 0 {
            self.done = true;
        }
        self.left -= n;
        Ok(n)
    }
}

fn api_error(status: u16, body: &str) -> String {
    #[derive(Deserialize)]
    struct E {
        error: String,
    }
    match serde_json::from_str::<E>(body) {
        Ok(e) => e.error,
        Err(_) => crate::i18n::tf!("Ollama answered {status}", status = status),
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Asks one address for its version and models.
pub fn probe(url: &str) -> Result<(String, Vec<String>), String> {
    #[derive(Deserialize)]
    struct Version {
        version: String,
    }
    #[derive(Deserialize)]
    struct Tags {
        #[serde(default)]
        models: Vec<Model>,
    }
    #[derive(Deserialize)]
    struct Model {
        name: String,
    }
    let response = request(url, "GET", "/api/version", None)?;
    let status = response.status;
    let text = response.text()?;
    if status != 200 {
        return Err(api_error(status, &text));
    }
    let version = serde_json::from_str::<Version>(&text)
        .map_err(|_| crate::i18n::t("This is not an Ollama server").to_string())?
        .version;
    let response = request(url, "GET", "/api/tags", None)?;
    let status = response.status;
    let text = response.text()?;
    if status != 200 {
        return Err(api_error(status, &text));
    }
    let mut models: Vec<String> = serde_json::from_str::<Tags>(&text)
        .map_err(|e| crate::i18n::tf!("Could not read the model list: {error}", error = e))?
        .models
        .into_iter()
        .map(|m| m.name)
        .collect();
    models.sort();
    Ok((version, models))
}

#[cfg(not(target_arch = "wasm32"))]
/// Tries each address in turn; the first that answers wins.
pub fn find(candidates: &[Candidate]) -> Event {
    let mut tried = Vec::new();
    for c in candidates {
        match probe(&c.url) {
            Ok((version, models)) => {
                return Event::Found(Server {
                    url: c.url.clone(),
                    version,
                    models,
                    found_by: c.label.clone(),
                })
            }
            Err(e) => tried.push((c.url.clone(), e)),
        }
    }
    Event::NotFound(tried)
}

#[cfg(not(target_arch = "wasm32"))]
/// Looks for a server on a thread of its own.
pub fn find_in_background(custom: String, wake: impl Fn() + Send + 'static) -> Receiver<Event> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let _ = tx.send(find(&candidates(&custom)));
        wake();
    });
    rx
}

/// One streamed line of `/api/chat`.
#[derive(Deserialize, Default)]
struct ChatLine {
    #[serde(default)]
    message: Option<ChatPiece>,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Deserialize, Default)]
struct ChatPiece {
    #[serde(default)]
    content: String,
    #[serde(default)]
    thinking: Option<String>,
}

/// Reads a streamed chat answer line by line, sending each piece on.
/// Returns early, quietly, when `stop` is set.
fn stream_chat(
    body: &mut dyn BufRead,
    stop: &AtomicBool,
    send: &mut dyn FnMut(Event),
) -> Result<(), String> {
    let mut line = String::new();
    let mut thinking = false;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        line.clear();
        let n = body
            .read_line(&mut line)
            .map_err(|e| crate::i18n::tf!("The answer broke off: {error}", error = e))?;
        if n == 0 {
            return Ok(());
        }
        if line.trim().is_empty() {
            continue;
        }
        let parsed: ChatLine = serde_json::from_str(line.trim())
            .map_err(|e| crate::i18n::tf!("Could not read the answer: {error}", error = e))?;
        if let Some(error) = parsed.error {
            return Err(error);
        }
        if let Some(piece) = parsed.message {
            if !piece.content.is_empty() {
                send(Event::Token(piece.content));
            } else if piece.thinking.is_some_and(|t| !t.is_empty()) && !thinking {
                thinking = true;
                send(Event::Thinking);
            }
        }
        if parsed.done {
            return Ok(());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// A chat answer being streamed in on a thread of its own.
pub struct Chat {
    pub events: Receiver<Event>,
    stop: Arc<AtomicBool>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Chat {
    pub fn start(
        url: String,
        model: String,
        messages: Vec<Message>,
        wake: impl Fn() + Send + 'static,
    ) -> Chat {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        thread::spawn(move || {
            let result = chat(&url, &model, &messages, &flag, &tx, &wake);
            if !flag.load(Ordering::Relaxed) {
                let _ = tx.send(match result {
                    Ok(()) => Event::Done,
                    Err(e) => Event::Failed(e),
                });
            }
            wake();
        });
        Chat { events: rx, stop }
    }

    /// Stop reading; the thread ends at the next piece.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Chat {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn chat(
    url: &str,
    model: &str,
    messages: &[Message],
    stop: &AtomicBool,
    tx: &Sender<Event>,
    wake: &(impl Fn() + Send),
) -> Result<(), String> {
    let body = serde_json::json!({
        "model": model,
        "messages": messages,
        "stream": true,
    })
    .to_string();
    let mut response = request(url, "POST", "/api/chat", Some(&body))?;
    if response.status != 200 {
        let status = response.status;
        return Err(api_error(status, &response.text().unwrap_or_default()));
    }
    stream_chat(&mut *response.body, stop, &mut |event| {
        let _ = tx.send(event);
        wake();
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_normalised() {
        assert_eq!(
            normalise_url("localhost").as_deref(),
            Some("http://localhost:11434")
        );
        assert_eq!(
            normalise_url("http://10.0.0.5:8080/").as_deref(),
            Some("http://10.0.0.5:8080")
        );
        assert_eq!(
            normalise_url("0.0.0.0").as_deref(),
            Some("http://127.0.0.1:11434")
        );
        assert_eq!(
            normalise_url("0.0.0.0:1234").as_deref(),
            Some("http://127.0.0.1:1234")
        );
        assert_eq!(
            normalise_url(":5000").as_deref(),
            Some("http://127.0.0.1:5000")
        );
        assert_eq!(
            normalise_url("[::1]:11434").as_deref(),
            Some("http://[::1]:11434")
        );
        assert_eq!(normalise_url("https://example.com"), None);
        assert_eq!(normalise_url("host:notaport"), None);
        assert_eq!(normalise_url("  "), None);
    }

    #[test]
    fn a_typed_address_is_the_only_candidate() {
        let c = candidates("192.168.1.9");
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].url, "http://192.168.1.9:11434");
        assert!(candidates("")
            .iter()
            .any(|c| c.url == "http://127.0.0.1:11434"));
    }

    #[test]
    fn the_windows_host_is_read_from_resolv_conf() {
        let resolv = "# generated by WSL\nnameserver 127.0.0.53\nnameserver 172.22.96.1\n";
        assert_eq!(
            windows_host_in_resolv(resolv).as_deref(),
            Some("172.22.96.1")
        );
        assert_eq!(windows_host_in_resolv("nameserver 127.0.0.1\n"), None);
    }

    #[test]
    fn chunked_bodies_are_joined() {
        let raw = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n7\r\n, world\r\n0\r\n\r\n";
        let r = read_response(Box::new(std::io::Cursor::new(raw.as_bytes().to_vec()))).unwrap();
        assert_eq!(r.status, 200);
        assert_eq!(r.text().unwrap(), "hello, world");
    }

    #[test]
    fn streamed_answers_come_in_pieces() {
        let body = concat!(
            "{\"message\":{\"role\":\"assistant\",\"content\":\"\",\"thinking\":\"hmm\"},\"done\":false}\n",
            "{\"message\":{\"role\":\"assistant\",\"content\":\"Hi\"},\"done\":false}\n",
            "{\"message\":{\"role\":\"assistant\",\"content\":\" there\"},\"done\":false}\n",
            "{\"done\":true}\n",
            "{\"message\":{\"role\":\"assistant\",\"content\":\"ignored\"},\"done\":false}\n",
        );
        let mut events = Vec::new();
        stream_chat(
            &mut std::io::Cursor::new(body.as_bytes()),
            &AtomicBool::new(false),
            &mut |e| events.push(e),
        )
        .unwrap();
        assert_eq!(
            events,
            vec![
                Event::Thinking,
                Event::Token("Hi".into()),
                Event::Token(" there".into())
            ]
        );
        let err = stream_chat(
            &mut std::io::Cursor::new(&b"{\"error\":\"model not found\"}\n"[..]),
            &AtomicBool::new(false),
            &mut |_| {},
        );
        assert_eq!(err, Err("model not found".into()));
    }
}
