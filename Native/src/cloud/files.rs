//! Attached files in the cloud storage, next to `dolisty.sync`.
//!
//! The tasks in `dolisty.sync` only name their files. The files themselves
//! are in the folder `dolisty.files`, each cut into pieces so that there is
//! progress to show and no request is large. Every piece is encrypted with
//! a key made from the sync file's key, and named by a keyed hash, so the
//! storage sees neither the files nor their names.
//!
//! For a file `<id>` there are pieces `<id>.0`, `<id>.1`, … and, written
//! last, a small `<id>` that says how many: once it is there, the file is
//! complete. Files never change after they are attached, so whoever has one
//! sends it once, and whoever lacks it fetches it.

use super::http::{self, sleep, Request};
use super::{Config, Failure, Put, Shared, Store};
use crate::core::files::{Files, Transfer};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

pub(super) const FOLDER: &str = "dolisty.files";
const MAX_PIECE: u64 = 4 << 20;
const MIN_PIECE: u64 = 256 << 10;
/// After a file was not there or did not work: wait this long, then twice
/// as long each time, up to the longest.
const RETRY: Duration = Duration::from_secs(10);
const LONGEST: Duration = Duration::from_secs(600);

/// What the tasks sync hands over after each look at the cloud: the key of
/// the sync file and the files its tasks name.
#[derive(Clone, PartialEq)]
pub(super) struct Plan {
    pub key: [u8; 32],
    pub names: Vec<String>,
}

/// The small file that says a file is complete.
#[derive(Serialize, Deserialize)]
struct Head {
    size: u64,
    piece: u64,
}

impl Head {
    fn of(size: u64) -> Head {
        // About twenty steps of progress, in pieces that are not too small.
        Head {
            size,
            piece: (size / 20).clamp(MIN_PIECE, MAX_PIECE),
        }
    }
    fn pieces(&self) -> u64 {
        self.size.div_ceil(self.piece.max(1))
    }
}

struct Sealer {
    cipher: ChaCha20Poly1305,
    names: [u8; 32],
}

fn hmac(key: &[u8; 32], text: &[u8]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(key).expect("any key length");
    mac.update(text);
    mac.finalize().into_bytes().into()
}

impl Sealer {
    fn new(key: &[u8; 32]) -> Sealer {
        Sealer {
            cipher: ChaCha20Poly1305::new(&Key::from(hmac(key, b"dolisty-files-v1"))),
            names: hmac(key, b"dolisty-file-names-v1"),
        }
    }
    /// The file's name in the storage.
    fn id(&self, name: &str) -> String {
        hmac(&self.names, name.as_bytes())[..16]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }
    /// `place` (the piece's own name) is bound in, so the storage cannot
    /// swap pieces around.
    fn seal(&self, place: &str, plain: &[u8]) -> Result<Vec<u8>, Failure> {
        let nonce: [u8; 12] = super::random();
        let sealed = self
            .cipher
            .encrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: plain,
                    aad: place.as_bytes(),
                },
            )
            .map_err(|_| Failure::Other("could not encrypt".into()))?;
        Ok([&nonce[..], &sealed].concat())
    }
    fn open(&self, place: &str, bytes: &[u8]) -> Result<Vec<u8>, Failure> {
        let damaged =
            || Failure::Other(crate::i18n::t("The file in the storage is damaged.").into());
        let (nonce, sealed) = bytes.split_at_checked(12).ok_or_else(damaged)?;
        let nonce: [u8; 12] = nonce.try_into().map_err(|_| damaged())?;
        self.cipher
            .decrypt(
                &Nonce::from(nonce),
                Payload {
                    msg: sealed,
                    aad: place.as_bytes(),
                },
            )
            .map_err(|_| damaged())
    }
}

/// The sync was stopped, or the file left its task, in the middle.
const STOPPED: &str = "\u{1}stopped";

struct Mover {
    store: Store,
    shared: Arc<Mutex<Shared>>,
    files: Files,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
    /// The folder was made (WebDAV).
    folder: bool,
    /// Files known to be complete in the cloud.
    there: HashSet<String>,
    /// When to look at a file again.
    later: HashMap<String, (Instant, Duration)>,
}

impl Mover {
    fn plan(&self) -> Option<Plan> {
        self.shared.lock().ok()?.plan.clone()
    }

    fn stopped(&self) -> bool {
        self.shared.lock().map(|s| s.stop).unwrap_or(true)
    }

    /// Whether to go on with a file.
    fn go_on(&self, name: &str) -> Result<(), Failure> {
        let wanted = self
            .plan()
            .is_some_and(|p| p.names.iter().any(|n| n == name));
        if self.stopped() || !wanted {
            return Err(Failure::Other(STOPPED.into()));
        }
        Ok(())
    }

    fn progress(&self, name: &str, transfer: Transfer) {
        self.files.set(name, transfer);
        (self.wake)();
    }

    fn at(&mut self, place: &str) -> &mut Store {
        self.store.file = format!("{FOLDER}/{place}");
        &mut self.store
    }

    async fn fetch(&mut self, place: &str) -> Result<Option<Vec<u8>>, Failure> {
        let mut tries = 0;
        loop {
            match self.at(place).get().await {
                Err(Failure::Other(_)) if tries < 2 => tries += 1,
                other => return Ok(other?.map(|r| r.bytes)),
            }
            sleep(Duration::from_secs(2 * tries)).await;
        }
    }

    async fn write(&mut self, place: &str, bytes: Vec<u8>) -> Result<(), Failure> {
        if !self.folder {
            self.store.make_folder(FOLDER).await;
            self.folder = true;
        }
        let mut tries = 0;
        loop {
            match self.at(place).overwrite(bytes.clone()).await {
                Err(Failure::Other(_)) if tries < 2 => tries += 1,
                other => return other,
            }
            sleep(Duration::from_secs(2 * tries)).await;
        }
    }

    async fn head(&mut self, sealer: &Sealer, id: &str) -> Result<Option<Head>, Failure> {
        let Some(bytes) = self.fetch(id).await? else {
            return Ok(None);
        };
        serde_json::from_slice(&sealer.open(id, &bytes)?)
            .map(Some)
            .map_err(|e| Failure::Other(e.to_string()))
    }

    async fn send(&mut self, sealer: &Sealer, name: &str) -> Result<(), Failure> {
        let id = sealer.id(name);
        if self.at(&id).version().await?.is_some() {
            self.files.clear(name);
            return Ok(());
        }
        let total = self.files.size(name).unwrap_or(0);
        let head = Head::of(total);
        let first = self.files.pieces(&id);
        for i in first..head.pieces() {
            self.go_on(name)?;
            let from = i * head.piece;
            self.progress(name, Transfer::Sending { done: from, total });
            let len = head.piece.min(total - from) as usize;
            let plain = self
                .files
                .piece(name, from, len)
                .await
                .map_err(|e| Failure::Other(e.to_string()))?;
            let place = format!("{id}.{i}");
            let sealed = sealer.seal(&place, &plain)?;
            self.write(&place, sealed).await?;
            self.files.set_pieces(&id, i + 1);
        }
        self.go_on(name)?;
        let bytes = serde_json::to_vec(&head).map_err(|e| Failure::Other(e.to_string()))?;
        let sealed = sealer.seal(&id, &bytes)?;
        self.write(&id, sealed).await?;
        self.files.set_pieces(&id, 0);
        self.progress(name, Transfer::Sent);
        Ok(())
    }

    /// Fetch a file; `false` when nobody has sent it yet (or it is too big
    /// to fetch without being asked).
    async fn receive(&mut self, sealer: &Sealer, name: &str) -> Result<bool, Failure> {
        let id = sealer.id(name);
        let Some(claim) = self.files.claim(name) else {
            return Ok(false);
        };
        let Some(head) = self.head(sealer, &id).await? else {
            return Ok(false);
        };
        if head.size > self.files.auto_limit() && !self.files.asked(name) {
            return Ok(false);
        }
        let io = |e: std::io::Error| Failure::Other(e.to_string());
        let mut writer = self.files.writer(&claim).map_err(io)?;
        let mut done = 0u64;
        for i in 0..head.pieces() {
            self.go_on(name)?;
            self.progress(
                name,
                Transfer::Receiving {
                    done,
                    total: head.size,
                },
            );
            let place = format!("{id}.{i}");
            let Some(bytes) = self.fetch(&place).await? else {
                return Ok(false);
            };
            let plain = sealer.open(&place, &bytes)?;
            done += plain.len() as u64;
            writer.write(&plain).map_err(io)?;
        }
        if done != head.size {
            return Err(Failure::Other(
                crate::i18n::t("The file in the storage is damaged.").into(),
            ));
        }
        writer.finish().map_err(io)?;
        (self.wake)();
        Ok(true)
    }

    /// Take a file no task names any more out of the storage.
    async fn remove(&mut self, sealer: &Sealer, name: &str) -> Result<(), Failure> {
        let id = sealer.id(name);
        let begun = self.files.pieces(&id);
        self.files.set_pieces(&id, 0);
        self.there.remove(name);
        let pieces = self
            .head(sealer, &id)
            .await?
            .map_or(begun, |h| h.pieces().max(begun));
        if pieces == 0 {
            return Ok(());
        }
        self.at(&id).delete().await?;
        for i in 0..pieces {
            self.at(&format!("{id}.{i}")).delete().await?;
        }
        Ok(())
    }

    /// The next file to move: what somebody waits for first, then what is
    /// only here, then the rest. The flag says it is to be sent.
    fn next(&mut self, plan: &Plan) -> Option<(String, bool)> {
        let mut fetch = None;
        let mut send = None;
        for name in &plan.names {
            let asked = self.files.asked(name);
            let rest = self
                .later
                .get(name)
                .is_some_and(|(at, _)| *at > Instant::now());
            if !asked && (rest || self.there.contains(name)) {
                continue;
            }
            if self.files.has(name) {
                self.files.unask(name);
                if !rest && !self.there.contains(name) && send.is_none() {
                    send = Some((name.clone(), true));
                }
            } else if asked {
                return Some((name.clone(), false));
            } else if self.files.auto_limit() > 0 && fetch.is_none() {
                fetch = Some((name.clone(), false));
            }
        }
        send.or(fetch)
    }

    fn put_off(&mut self, name: &str) {
        let wait = self
            .later
            .get(name)
            .map_or(RETRY, |(_, w)| (*w * 2).min(LONGEST));
        self.later
            .insert(name.into(), (Instant::now() + wait, wait));
    }
}

pub(super) async fn run(
    config: Config,
    shared: Arc<Mutex<Shared>>,
    files: Files,
    wake: Arc<dyn Fn() + Send + std::marker::Sync>,
) {
    let mut m = Mover {
        store: Store {
            backend: config.backend,
            access: None,
            file: String::new(),
            watch: None,
        },
        shared,
        files,
        wake,
        folder: false,
        there: HashSet::new(),
        later: HashMap::new(),
    };
    let mut last: Option<Plan> = None;
    while !m.stopped() {
        let Some(plan) = m.plan() else {
            sleep(Duration::from_millis(500)).await;
            continue;
        };
        let sealer = Sealer::new(&plan.key);
        if last.as_ref().is_some_and(|l| l.key != plan.key) {
            // The sync file was started afresh: so are the files.
            m.there.clear();
            m.later.clear();
            last = None;
        }
        if last.as_ref() != Some(&plan) {
            let before = last.replace(plan.clone()).map_or(vec![], |l| l.names);
            for name in before.iter().filter(|n| !plan.names.contains(n)) {
                // Best effort: a leftover is unreadable and harmless.
                let _ = m.remove(&sealer, name).await;
                m.files.clear(name);
                m.files.unask(name);
                m.later.remove(name);
            }
        }
        let Some((name, sending)) = m.next(&plan) else {
            sleep(Duration::from_millis(500)).await;
            continue;
        };
        let result = if sending {
            m.send(&sealer, &name).await.map(|()| true)
        } else {
            m.receive(&sealer, &name).await
        };
        match result {
            Ok(true) => {
                m.there.insert(name.clone());
                m.later.remove(&name);
            }
            Ok(false) => {
                m.files.unask(&name);
                m.files.clear(&name);
                m.put_off(&name);
            }
            Err(Failure::Other(e)) if e == STOPPED => m.files.clear(&name),
            Err(e) => {
                m.files.unask(&name);
                m.put_off(&name);
                m.progress(
                    &name,
                    Transfer::Failed(match e {
                        Failure::Other(e) => e,
                        Failure::SignedOut => {
                            crate::i18n::t("Signed out of the storage. Sign in again.").into()
                        }
                    }),
                );
            }
        }
    }
}

/// What a file needs of the storage beyond the sync file's reads.
impl Store {
    /// Make a folder in the WebDAV folder. Dropbox makes its own.
    async fn make_folder(&mut self, name: &str) {
        if let super::Backend::WebDav {
            folder,
            user,
            password,
        } = &self.backend
        {
            let url = format!("{}/{name}", folder.trim().trim_end_matches('/'));
            let mut req = Request::new("MKCOL", &url);
            Self::webdav_auth(&mut req, user, password);
            // An answer that it is there already is as good.
            let _ = http::send(req).await;
        }
    }

    /// Write the file whether or not there is one.
    async fn overwrite(&mut self, bytes: Vec<u8>) -> Result<(), Failure> {
        match self.put_as(bytes, super::When::Always).await? {
            Put::Done(_) => Ok(()),
            Put::Conflict => Err(Failure::Other(
                crate::i18n::t("The storage did not take the file. It may be full.").into(),
            )),
        }
    }

    async fn delete(&mut self) -> Result<(), Failure> {
        match self.backend.clone() {
            super::Backend::Dropbox { .. } => {
                let mut req = Request::new(
                    "POST",
                    &super::api("https://api.dropboxapi.com/2/files/delete_v2"),
                );
                req.header("Content-Type", "application/json");
                req.body = format!("{{\"path\":\"{}\"}}", self.dropbox_path()).into_bytes();
                let r = self.dropbox(req).await?;
                match r.status {
                    200 | 409 => Ok(()),
                    _ => Err(Failure::Other(super::dropbox_error(&r))),
                }
            }
            super::Backend::WebDav {
                folder,
                user,
                password,
            } => {
                let mut req = Request::new("DELETE", &self.webdav_url(&folder));
                Self::webdav_auth(&mut req, &user, &password);
                super::webdav_status(&http::send(req).await?)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_cover_the_file() {
        assert_eq!(Head::of(0).pieces(), 0);
        assert_eq!(Head::of(1).pieces(), 1);
        assert_eq!(Head::of(10 << 20).pieces(), 20);
        let h = Head::of((1 << 30) + 1);
        assert_eq!((h.piece, h.pieces()), (MAX_PIECE, 257));
    }

    #[test]
    fn pieces_open_only_in_their_place() {
        let s = Sealer::new(&[7; 32]);
        let id = s.id("ab12cd34-secret plan.pdf");
        assert_eq!(id.len(), 32);
        assert_ne!(id, Sealer::new(&[8; 32]).id("ab12cd34-secret plan.pdf"));
        let sealed = s.seal("x.0", b"bytes").ok().unwrap();
        assert_eq!(s.open("x.0", &sealed).ok().unwrap(), b"bytes");
        assert!(s.open("x.1", &sealed).is_err());
        assert!(s.open("x.0", b"short").is_err());
    }
}
