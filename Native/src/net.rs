//! Sync between computers on the same network, with no server.
//!
//! Every computer with sync switched on:
//! - says on the local network, every few seconds, that it is there (a UDP
//!   broadcast naming its sync group, never its data);
//! - listens for other computers of its group on a TCP port;
//! - when it hears of one, or the data changed, the computer with the lower
//!   id connects, sends its copy, and gets the merged copy back;
//! - the files attached to tasks follow on the same connection: each side
//!   sends the ones it has and the other lacks.
//!
//! What travels over TCP is encrypted and authenticated with a key made
//! from the sync code (ChaCha20-Poly1305), so only computers that know the
//! code can read or change it. The group name in the broadcast is a hash of
//! the code, which tells nothing about the code itself.

use crate::core::files::{self, Claim, Files, Transfer};
use crate::core::model::AppData;
use crate::core::sync::{self, SyncDoc};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// The TCP port computers listen on, and the UDP port they announce on.
pub const PORT: u16 = 47321;
pub const DISCOVERY_PORT: u16 = 47322;
/// Whether this build can sync over the local network.
pub const AVAILABLE: bool = true;
const MAX_FRAME: usize = 64 << 20;
const RESYNC: Duration = Duration::from_secs(60);

/// What sync needs to know, from Settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub code: String,
    pub device_id: String,
    pub device_name: String,
    /// `host` or `host:port`, reached directly.
    pub peers: Vec<String>,
    /// 0 means [`PORT`]. Tests use their own.
    pub port: u16,
    /// Broadcast and listen for other computers.
    pub discovery: bool,
}

/// What the Settings page shows.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub port: Option<u16>,
    pub peers: Vec<Peer>,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Peer {
    pub name: String,
    pub addr: String,
    pub last_sync: Option<DateTime<Local>>,
    pub error: Option<String>,
}

/// The key both sides derive from the sync code.
pub fn key_for(code: &str) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(
        normalise_code(code).as_bytes(),
        b"dolisty-sync-v1",
        60_000,
        &mut key,
    );
    key
}

/// This computer's address on the local network, for typing into a phone
/// (phones often cannot use discovery). Connecting a UDP socket sends
/// nothing; it only asks the system which address it would send from.
pub fn local_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(10, 254, 254, 254), 9)).ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

/// Codes are compared without case, spaces or dashes.
pub fn normalise_code(code: &str) -> String {
    code.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The name of the group in broadcasts: says which computers belong
/// together without giving the code away.
pub fn group_of(code: &str) -> String {
    let digest = Sha256::digest(format!("dolisty-group:{}", normalise_code(code)).as_bytes());
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// A random code that is easy to read out and type: four groups of four.
pub fn new_code() -> String {
    const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut bytes = [0u8; 16];
    let _ = getrandom::fill(&mut bytes);
    let chars: Vec<char> = bytes
        .iter()
        .map(|b| LETTERS[*b as usize % LETTERS.len()] as char)
        .collect();
    chars
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

struct Cipher(ChaCha20Poly1305);

impl Cipher {
    fn new(key: &[u8; 32]) -> Cipher {
        Cipher(ChaCha20Poly1305::new(&Key::from(*key)))
    }
    fn send(&self, stream: &mut TcpStream, plain: &[u8]) -> Result<(), String> {
        let mut nonce = [0u8; 12];
        getrandom::fill(&mut nonce).map_err(|e| e.to_string())?;
        let sealed = self
            .0
            .encrypt(&Nonce::from(nonce), plain)
            .map_err(|_| crate::i18n::t("could not encrypt").to_string())?;
        let len = (sealed.len() + 12) as u32;
        let mut frame = Vec::with_capacity(sealed.len() + 16);
        frame.extend_from_slice(&len.to_be_bytes());
        frame.extend_from_slice(&nonce);
        frame.extend_from_slice(&sealed);
        stream.write_all(&frame).map_err(|e| e.to_string())
    }
    fn receive(&self, stream: &mut TcpStream) -> Result<Vec<u8>, String> {
        let mut len = [0u8; 4];
        stream.read_exact(&mut len).map_err(|e| e.to_string())?;
        let len = u32::from_be_bytes(len) as usize;
        if !(12 + 16..=MAX_FRAME).contains(&len) {
            return Err(crate::i18n::t("not a Dolisty sync message").into());
        }
        let mut body = vec![0u8; len];
        stream.read_exact(&mut body).map_err(|e| e.to_string())?;
        let nonce: [u8; 12] = body[..12]
            .try_into()
            .map_err(|_| crate::i18n::t("not a Dolisty sync message").to_string())?;
        self.0
            .decrypt(&Nonce::from(nonce), &body[12..])
            .map_err(|_| crate::i18n::t("the other computer has a different sync code").to_string())
    }
}

/// One message each way: the caller's copy, then the merged copy.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Message {
    device_id: String,
    device_name: String,
    /// Seconds since 1970, to refuse old recorded messages.
    sent: i64,
    doc: SyncDoc,
    /// The sender goes on with attached files after the copies. Older
    /// versions do not say so, and hang up instead.
    #[serde(default)]
    files: bool,
    /// Attached files the answering side lacks.
    #[serde(default)]
    wants: Vec<String>,
}

/// Before each attached file; no name means there are no more.
#[derive(Serialize, Deserialize)]
struct FileHead {
    name: Option<String>,
    size: u64,
}

const FILE_PIECE: usize = 1 << 20;

fn pack<T: Serialize>(v: &T) -> Result<Vec<u8>, String> {
    serde_json::to_vec(v).map_err(|e| e.to_string())
}

/// Moving attached files over a connection, after the copies went.
struct FileLink {
    stream: TcpStream,
    cipher: Cipher,
    files: Files,
    stop: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
}

impl FileLink {
    fn go_on(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Relaxed) {
            return Err("stopped".into());
        }
        Ok(())
    }

    /// Send the files the other side asked for, if they are here.
    fn send(&mut self, wants: &[String]) -> Result<(), String> {
        for name in wants.iter().filter(|n| files::valid(n)) {
            let Some(size) = self.files.size(name) else {
                continue;
            };
            let head = FileHead {
                name: Some(name.clone()),
                size,
            };
            self.cipher.send(&mut self.stream, &pack(&head)?)?;
            let before = self.files.transfer(name);
            let sent = self.send_one(name, size);
            match (&sent, before) {
                (Ok(()), _) => self.files.set(name, Transfer::Sent),
                (Err(_), Some(t)) => self.files.set(name, t),
                (Err(_), None) => self.files.clear(name),
            }
            (self.wake)();
            sent?;
        }
        let end = FileHead {
            name: None,
            size: 0,
        };
        self.cipher.send(&mut self.stream, &pack(&end)?)
    }

    fn send_one(&mut self, name: &str, total: u64) -> Result<(), String> {
        let mut done = 0;
        while done < total {
            self.go_on()?;
            self.files.set(name, Transfer::Sending { done, total });
            (self.wake)();
            let len = (total - done).min(FILE_PIECE as u64) as usize;
            let piece = self
                .files
                .read(name, done, len)
                .map_err(|e| e.to_string())?;
            self.cipher.send(&mut self.stream, &piece)?;
            done += len as u64;
        }
        Ok(())
    }

    /// Take the files that were asked for, until the other side is done.
    fn receive(&mut self, claims: Vec<Claim>) -> Result<(), String> {
        loop {
            let head: FileHead = serde_json::from_slice(&self.cipher.receive(&mut self.stream)?)
                .map_err(|e| e.to_string())?;
            let Some(name) = head.name else {
                return Ok(());
            };
            let Some(claim) = claims.iter().find(|c| c.name() == name) else {
                return Err(crate::i18n::t("not a Dolisty sync message").into());
            };
            if let Err(e) = self.receive_one(claim, head.size) {
                self.files.set(&name, Transfer::Failed(e.clone()));
                (self.wake)();
                return Err(e);
            }
            (self.wake)();
        }
    }

    fn receive_one(&mut self, claim: &Claim, total: u64) -> Result<(), String> {
        let mut writer = self.files.writer(claim).map_err(|e| e.to_string())?;
        let mut done = 0;
        while done < total {
            self.go_on()?;
            self.files
                .set(claim.name(), Transfer::Receiving { done, total });
            (self.wake)();
            let piece = self.cipher.receive(&mut self.stream)?;
            done += piece.len() as u64;
            if piece.is_empty() || done > total {
                return Err(crate::i18n::t("not a Dolisty sync message").into());
            }
            writer.write(&piece).map_err(|e| e.to_string())?;
        }
        writer.finish().map_err(|e| e.to_string())
    }
}

/// The files this device lacks and nothing else is fetching.
fn missing(files: &Files, doc: &SyncDoc) -> Vec<Claim> {
    files::names(doc)
        .iter()
        .filter_map(|n| files.claim(n))
        .collect()
}

fn names_of(claims: &[Claim]) -> Vec<String> {
    claims.iter().map(|c| c.name().to_string()).collect()
}

#[derive(Serialize, Deserialize, Debug)]
struct Announce {
    app: String,
    group: String,
    id: String,
    name: String,
    port: u16,
    rev: u64,
}

struct Shared {
    /// This computer's latest copy, as sent to others.
    local: SyncDoc,
    rev: u64,
    status: Status,
}

/// The running sync. Dropping it stops the threads.
pub struct Sync {
    pub config: Config,
    shared: Arc<Mutex<Shared>>,
    inbox: Receiver<SyncDoc>,
    stop: Arc<AtomicBool>,
    last_published: u64,
}

impl Drop for Sync {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn doc_hash(doc: &SyncDoc) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(doc).unwrap_or_default().hash(&mut h);
    h.finish()
}

impl Sync {
    /// Start listening and announcing. `wake` is called when a merged copy
    /// arrives, so the window can pick it up.
    pub fn start(
        config: Config,
        data: &AppData,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        Sync::start_with_files(config, data, None, wake)
    }

    /// The same, with the files attached to the tasks.
    pub fn start_with_files(
        config: Config,
        data: &AppData,
        attached: Option<Files>,
        wake: impl Fn() + Send + std::marker::Sync + 'static,
    ) -> Sync {
        let wake: Arc<dyn Fn() + Send + std::marker::Sync> = Arc::new(wake);
        let local = SyncDoc::of(data);
        let last_published = doc_hash(&local);
        let shared = Arc::new(Mutex::new(Shared {
            local,
            rev: 1,
            status: Status::default(),
        }));
        let (tx, inbox) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let key = key_for(&config.code);
        let port = if config.port == 0 { PORT } else { config.port };
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))
            .or_else(|_| TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)));
        match listener {
            Ok(listener) => {
                let bound = listener.local_addr().map(|a| a.port()).ok();
                shared.lock().unwrap().status.port = bound;
                let _ = listener.set_nonblocking(true);
                let (shared, tx, stop, wake, config) = (
                    shared.clone(),
                    tx.clone(),
                    stop.clone(),
                    wake.clone(),
                    config.clone(),
                );
                let attached = attached.clone();
                thread::spawn(move || {
                    listen(listener, key, config, shared, tx, attached, stop, wake)
                });
            }
            Err(e) => {
                shared.lock().unwrap().status.error = Some(crate::i18n::tf!(
                    "Could not listen for other computers: {error}",
                    error = e
                ));
            }
        }
        {
            let (shared, stop, config) = (shared.clone(), stop.clone(), config.clone());
            thread::spawn(move || reach_out(key, config, shared, tx, attached, stop, wake));
        }
        Sync {
            config,
            shared,
            inbox,
            stop,
            last_published,
        }
    }

    /// Hand the current data to the sync threads, if it changed.
    pub fn publish(&mut self, data: &AppData) {
        let doc = SyncDoc::of(data);
        let hash = doc_hash(&doc);
        if hash == self.last_published {
            return;
        }
        self.last_published = hash;
        let mut s = self.shared.lock().unwrap();
        s.local = doc;
        s.rev += 1;
    }

    /// Merged copies that arrived since the last call.
    pub fn received(&self) -> Vec<SyncDoc> {
        self.inbox.try_iter().collect()
    }

    pub fn status(&self) -> Status {
        self.shared.lock().unwrap().status.clone()
    }
}

fn note_peer(shared: &Mutex<Shared>, name: &str, addr: &str, result: Result<(), String>) {
    let mut s = shared.lock().unwrap();
    let peers = &mut s.status.peers;
    let i = match peers
        .iter()
        .position(|p| p.addr == addr || (!name.is_empty() && p.name == name))
    {
        Some(i) => i,
        None => {
            peers.push(Peer {
                name: name.to_string(),
                addr: addr.to_string(),
                last_sync: None,
                error: None,
            });
            peers.len() - 1
        }
    };
    let peer = &mut peers[i];
    if !name.is_empty() {
        peer.name = name.to_string();
    }
    peer.addr = addr.to_string();
    match result {
        Ok(()) => {
            peer.last_sync = Some(Local::now());
            peer.error = None;
        }
        Err(e) => peer.error = Some(e),
    }
}

fn fresh(sent: i64) -> bool {
    (Utc::now().timestamp() - sent).abs() < 60 * 60 * 24
}

/// Answer computers that connect: take their copy, merge, send it back.
#[allow(clippy::too_many_arguments)]
fn listen(
    listener: TcpListener,
    key: [u8; 32],
    config: Config,
    shared: Arc<Mutex<Shared>>,
    tx: Sender<SyncDoc>,
    attached: Option<Files>,
    stop: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((mut stream, addr)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
                let cipher = Cipher::new(&key);
                let result = (|| -> Result<String, String> {
                    let bytes = cipher.receive(&mut stream)?;
                    let msg: Message = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                    if !fresh(msg.sent) || msg.device_id == config.device_id {
                        return Err(crate::i18n::t("refused an old or looped-back message").into());
                    }
                    let local = shared.lock().unwrap().local.clone();
                    let mut merged = AppData {
                        project_groups: Vec::new(),
                        ..AppData::default()
                    };
                    sync::merge(&mut merged, local);
                    sync::merge(&mut merged, msg.doc);
                    let doc = SyncDoc::from_data(merged);
                    let attached = attached.clone().filter(|_| msg.files);
                    let claims = attached
                        .as_ref()
                        .map(|f| missing(f, &doc))
                        .unwrap_or_default();
                    let reply = Message {
                        device_id: config.device_id.clone(),
                        device_name: config.device_name.clone(),
                        sent: Utc::now().timestamp(),
                        doc: doc.clone(),
                        files: attached.is_some(),
                        wants: names_of(&claims),
                    };
                    cipher.send(
                        &mut stream,
                        &serde_json::to_vec(&reply).map_err(|e| e.to_string())?,
                    )?;
                    let _ = tx.send(doc);
                    wake();
                    if let Some(files) = attached {
                        // On its own, so a long video does not hold up the
                        // other computers.
                        let mut link = FileLink {
                            stream,
                            cipher,
                            files,
                            stop: stop.clone(),
                            wake: wake.clone(),
                        };
                        thread::spawn(move || -> Result<(), String> {
                            let asked = link.cipher.receive(&mut link.stream)?;
                            let wants: Vec<String> =
                                serde_json::from_slice(&asked).map_err(|e| e.to_string())?;
                            link.receive(claims)?;
                            link.send(&wants)
                        });
                    }
                    Ok(msg.device_name)
                })();
                match result {
                    Ok(name) => note_peer(&shared, &name, &addr.ip().to_string(), Ok(())),
                    Err(e) => note_peer(&shared, "", &addr.ip().to_string(), Err(e)),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(200));
            }
            Err(_) => thread::sleep(Duration::from_secs(1)),
        }
    }
}

/// Connect to one computer and exchange copies. The connection comes back
/// too when the other side goes on with attached files.
fn exchange(
    addr: SocketAddr,
    key: &[u8; 32],
    config: &Config,
    local: SyncDoc,
    files: bool,
) -> Result<(Message, Option<(TcpStream, Cipher)>), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .map_err(|e| crate::i18n::tf!("could not connect: {error}", error = e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
    let cipher = Cipher::new(key);
    let msg = Message {
        device_id: config.device_id.clone(),
        device_name: config.device_name.clone(),
        sent: Utc::now().timestamp(),
        doc: local,
        files,
        wants: Vec::new(),
    };
    cipher.send(
        &mut stream,
        &serde_json::to_vec(&msg).map_err(|e| e.to_string())?,
    )?;
    let reply: Message =
        serde_json::from_slice(&cipher.receive(&mut stream)?).map_err(|e| e.to_string())?;
    if !fresh(reply.sent) {
        return Err(crate::i18n::t("the other computer's clock is more than a day off").into());
    }
    let link = (files && reply.files).then_some((stream, cipher));
    Ok((reply, link))
}

fn resolve(peer: &str, port: u16) -> Option<SocketAddr> {
    let with_port =
        if peer.contains(':') && !peer.starts_with('[') && peer.matches(':').count() == 1 {
            peer.to_string()
        } else {
            format!("{peer}:{port}")
        };
    with_port.to_socket_addrs().ok()?.next()
}

struct Known {
    addr: SocketAddr,
    name: String,
    id: String,
    rev: u64,
    seen: Instant,
}

/// Announce this computer, hear the others, and start exchanges.
fn reach_out(
    key: [u8; 32],
    config: Config,
    shared: Arc<Mutex<Shared>>,
    tx: Sender<SyncDoc>,
    attached: Option<Files>,
    stop: Arc<AtomicBool>,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    let group = group_of(&config.code);
    let udp = if config.discovery {
        discovery_socket()
    } else {
        None
    };
    let mut known: HashMap<String, Known> = HashMap::new();
    // When each peer was last synced, and at which of our revisions.
    let mut synced: HashMap<String, (Instant, u64, u64)> = HashMap::new();
    let mut last_announce: Option<(Instant, u64)> = None;
    let mut buf = [0u8; 2048];
    while !stop.load(Ordering::Relaxed) {
        let (rev, port) = {
            let s = shared.lock().unwrap();
            (s.rev, s.status.port.unwrap_or(PORT))
        };
        if let Some(udp) = &udp {
            // Announce every 5 seconds, and at once after a change.
            if last_announce
                .is_none_or(|(at, r)| at.elapsed() >= Duration::from_secs(5) || r != rev)
            {
                last_announce = Some((Instant::now(), rev));
                let msg = Announce {
                    app: "dolisty".into(),
                    group: group.clone(),
                    id: config.device_id.clone(),
                    name: config.device_name.clone(),
                    port,
                    rev,
                };
                if let Ok(bytes) = serde_json::to_vec(&msg) {
                    let _ = udp.send_to(
                        &bytes,
                        SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), DISCOVERY_PORT),
                    );
                }
            }
            while let Ok((n, from)) = udp.recv_from(&mut buf) {
                let Ok(a) = serde_json::from_slice::<Announce>(&buf[..n]) else {
                    continue;
                };
                if a.app != "dolisty" || a.group != group || a.id == config.device_id {
                    continue;
                }
                known.insert(
                    a.id.clone(),
                    Known {
                        addr: SocketAddr::new(from.ip(), a.port),
                        name: a.name,
                        id: a.id,
                        rev: a.rev,
                        seen: Instant::now(),
                    },
                );
            }
        }
        known.retain(|_, k| k.seen.elapsed() < Duration::from_secs(60));
        // Who to sync with now: discovered computers (the lower id calls),
        // and the computers typed into Settings (always called).
        let mut due: Vec<(String, SocketAddr, String)> = Vec::new();
        for k in known.values() {
            if config.device_id >= k.id {
                continue;
            }
            let stale = synced.get(&k.id).is_none_or(|(at, our, their)| {
                *our != rev || *their != k.rev || at.elapsed() >= RESYNC
            });
            if stale {
                due.push((k.id.clone(), k.addr, k.name.clone()));
            }
        }
        for peer in &config.peers {
            let Some(addr) = resolve(peer.trim(), PORT) else {
                continue;
            };
            let id = format!("manual:{peer}");
            let stale = synced
                .get(&id)
                .is_none_or(|(at, our, _)| *our != rev || at.elapsed() >= RESYNC);
            if stale {
                due.push((id, addr, String::new()));
            }
        }
        for (id, addr, name) in due {
            let local = shared.lock().unwrap().local.clone();
            let their_rev = known.get(&id).map(|k| k.rev).unwrap_or(0);
            match exchange(addr, &key, &config, local, attached.is_some()) {
                Ok((reply, link)) => {
                    if let (Some((stream, cipher)), Some(files)) = (link, attached.clone()) {
                        let claims = missing(&files, &reply.doc);
                        let mut link = FileLink {
                            stream,
                            cipher,
                            files,
                            stop: stop.clone(),
                            wake: wake.clone(),
                        };
                        let wants = reply.wants;
                        thread::spawn(move || -> Result<(), String> {
                            let asked = pack(&names_of(&claims))?;
                            link.cipher.send(&mut link.stream, &asked)?;
                            link.send(&wants)?;
                            link.receive(claims)
                        });
                    }
                    let _ = tx.send(reply.doc);
                    wake();
                    note_peer(&shared, &reply.device_name, &addr.ip().to_string(), Ok(()));
                }
                Err(e) => note_peer(&shared, &name, &addr.to_string(), Err(e)),
            }
            synced.insert(id, (Instant::now(), rev, their_rev));
        }
        thread::sleep(Duration::from_millis(500));
    }
}

fn discovery_socket() -> Option<UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).ok()?;
    socket.set_reuse_address(true).ok()?;
    #[cfg(all(unix, not(target_os = "solaris")))]
    let _ = socket.set_reuse_port(true);
    socket.set_broadcast(true).ok()?;
    socket
        .bind(&SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), DISCOVERY_PORT).into())
        .ok()?;
    socket.set_nonblocking(true).ok()?;
    Some(socket.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Task;

    fn config(id: &str, port: u16, peers: Vec<String>, code: &str) -> Config {
        Config {
            code: code.into(),
            device_id: id.into(),
            device_name: id.into(),
            peers,
            port,
            discovery: false,
        }
    }

    fn wait_for(sync: &Sync, data: &mut AppData, pred: impl Fn(&AppData) -> bool) -> bool {
        for _ in 0..100 {
            for doc in sync.received() {
                sync::merge(data, doc);
            }
            if pred(data) {
                return true;
            }
            thread::sleep(Duration::from_millis(100));
        }
        false
    }

    #[test]
    fn codes_and_groups() {
        assert_eq!(normalise_code("AB-cd 12"), "abcd12");
        assert_eq!(group_of("ab-cd"), group_of("ABCD"));
        assert_ne!(group_of("abcd"), group_of("abce"));
        let code = new_code();
        assert_eq!(code.len(), 19);
        assert_ne!(code, new_code());
    }

    #[test]
    fn two_computers_sync_over_tcp() {
        let mut a = AppData::default();
        a.tasks.push(Task::new("Made on A"));
        let mut b = AppData::default();
        b.tasks.push(Task::new("Made on B"));
        let sync_b = Sync::start(config("b", 47391, vec![], "same code"), &b, || {});
        thread::sleep(Duration::from_millis(200));
        let mut sync_a = Sync::start(
            config("a", 47392, vec!["127.0.0.1:47391".into()], "Same-Code"),
            &a,
            || {},
        );
        assert!(wait_for(&sync_a, &mut a, |d| d.tasks.len() == 2));
        assert!(wait_for(&sync_b, &mut b, |d| d.tasks.len() == 2));
        // A change on A reaches B.
        a.tasks[0].title = "Renamed on A".into();
        a.tasks[0].updated_at = Utc::now();
        sync_a.publish(&a);
        assert!(wait_for(&sync_b, &mut b, |d| d
            .tasks
            .iter()
            .any(|t| t.title == "Renamed on A")));
        assert!(sync_a.status().peers.iter().any(|p| p.last_sync.is_some()));
    }

    fn with_file(title: &str, stored: &str) -> AppData {
        let mut d = AppData::default();
        let mut t = Task::new(title);
        t.attachments.push(stored.into());
        d.tasks.push(t);
        d
    }

    #[test]
    fn attached_files_follow_their_tasks_both_ways() {
        let (home_a, home_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let write = |home: &std::path::Path, name: &str, bytes: &[u8]| {
            std::fs::create_dir_all(home.join("attachments")).unwrap();
            std::fs::write(home.join("attachments").join(name), bytes).unwrap();
        };
        let video: Vec<u8> = (0..3_500_000u32).map(|i| (i % 251) as u8).collect();
        write(home_a.path(), "aaaaaaaa-Záznam 14.44.53.mov", &video);
        write(home_b.path(), "bbbbbbbb-note.txt", b"from b");
        let a = with_file("Video", "aaaaaaaa-Záznam 14.44.53.mov");
        let b = with_file("Note", "bbbbbbbb-note.txt");
        let files_a = Files::new(home_a.path().into());
        let files_b = Files::new(home_b.path().into());
        let _b = Sync::start_with_files(
            config("b", 47397, vec![], "files"),
            &b,
            Some(files_b.clone()),
            || {},
        );
        thread::sleep(Duration::from_millis(200));
        let _a = Sync::start_with_files(
            config("a", 47398, vec!["127.0.0.1:47397".into()], "files"),
            &a,
            Some(files_a.clone()),
            || {},
        );
        let start = Instant::now();
        while !(files_a.has("bbbbbbbb-note.txt") && files_b.has("aaaaaaaa-Záznam 14.44.53.mov")) {
            assert!(start.elapsed() < Duration::from_secs(20), "too slow");
            thread::sleep(Duration::from_millis(50));
        }
        let got = files_b.read("aaaaaaaa-Záznam 14.44.53.mov", 0, video.len());
        assert_eq!(got.unwrap(), video);
        assert_eq!(files_a.read("bbbbbbbb-note.txt", 0, 6).unwrap(), b"from b");
        assert_eq!(
            files_a.transfer("aaaaaaaa-Záznam 14.44.53.mov"),
            Some(Transfer::Sent)
        );
    }

    /// What versions before attached files sent and expected.
    #[test]
    fn older_versions_still_sync() {
        let old = r#"{"deviceId":"o","deviceName":"Old","sent":0,"doc":{}}"#;
        let msg: Message = serde_json::from_str(old).unwrap();
        assert!(!msg.files && msg.wants.is_empty());
    }

    /// Needs a network that carries broadcasts, so it runs on request:
    /// `cargo test -- --ignored discovery`.
    #[test]
    #[ignore]
    fn discovery_finds_the_other_computer() {
        let mut a = AppData::default();
        a.tasks.push(Task::new("From A"));
        let mut b = AppData::default();
        let mut ca = config("a", 47395, vec![], "found");
        ca.discovery = true;
        let mut cb = config("b", 47396, vec![], "found");
        cb.discovery = true;
        let _sync_a = Sync::start(ca, &a, || {});
        let sync_b = Sync::start(cb, &b, || {});
        assert!(wait_for(&sync_b, &mut b, |d| d.tasks.len() == 1));
        a.tasks.clear();
    }

    #[test]
    fn a_wrong_code_reads_nothing() {
        let b = AppData::default();
        let mut a = AppData::default();
        a.tasks.push(Task::new("Secret"));
        let sync_b = Sync::start(config("b", 47393, vec![], "right"), &b, || {});
        thread::sleep(Duration::from_millis(200));
        let sync_a = Sync::start(
            config("a", 47394, vec!["127.0.0.1:47393".into()], "wrong"),
            &a,
            || {},
        );
        thread::sleep(Duration::from_secs(2));
        assert!(sync_b.received().is_empty());
        let status = sync_a.status();
        assert!(status.peers.iter().any(|p| p.error.is_some()), "{status:?}");
    }
}
