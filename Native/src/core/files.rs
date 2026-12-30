//! Attached files on their way between devices: which ones are here, which
//! are being sent or fetched and how far along they are, and reading and
//! writing them in pieces. Cloud sync (`cloud::files`) and network sync
//! (`net`) move the bytes; the task window shows the progress from here.

use super::store::{attachment_label, Store};
use super::sync::SyncDoc;
use crate::i18n::{t, tf};
use std::collections::{HashMap, HashSet};
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

/// How far a file is on its way.
#[derive(Clone, Debug, PartialEq)]
pub enum Transfer {
    /// To the cloud or another computer.
    Sending { done: u64, total: u64 },
    /// To this device.
    Receiving { done: u64, total: u64 },
    /// Sent since the app started.
    Sent,
    /// The last try did not work; it is tried again by itself.
    Failed(String),
}

impl Transfer {
    /// Between 0 and 1, while it is moving.
    pub fn fraction(&self) -> Option<f32> {
        match self {
            Transfer::Sending { done, total } | Transfer::Receiving { done, total } => {
                Some((*done as f64 / (*total).max(1) as f64).clamp(0.0, 1.0) as f32)
            }
            _ => None,
        }
    }
}

struct Inner {
    store: Store,
    /// Files up to this size are fetched without being asked for.
    auto_limit: u64,
    transfers: Mutex<HashMap<String, Transfer>>,
    /// Files being fetched, so that two syncs do not fetch the same one.
    claimed: Mutex<HashSet<String>>,
    /// Files the person asked for by opening them.
    asked: Mutex<HashSet<String>>,
    /// Pieces already in the cloud of files whose sending broke off, by
    /// their name there. Kept here so that a phone that leaves the screen
    /// goes on where it was.
    pieces: Mutex<HashMap<String, u64>>,
    /// Files that came in since the window last looked.
    arrived: Mutex<Vec<String>>,
    /// The web app cannot keep big files: what was asked for waits here
    /// until the page hands it to the browser's downloads.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    ready: Mutex<Vec<(String, Vec<u8>)>>,
}

/// The attached files of one data folder. Clones share the same state.
#[derive(Clone)]
pub struct Files(Arc<Inner>);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A file being fetched; dropping it lets others fetch it.
pub struct Claim {
    files: Files,
    name: String,
}

impl Claim {
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        lock(&self.files.0.claimed).remove(&self.name);
    }
}

/// Whether a stored name from another device can be a file here.
pub fn valid(name: &str) -> bool {
    std::path::Path::new(name).file_name().is_some() && name.len() <= 1024
}

/// Every attached file the tasks name, each once.
pub fn names(doc: &SyncDoc) -> Vec<String> {
    let mut seen = HashSet::new();
    doc.tasks
        .iter()
        .flat_map(|t| &t.attachments)
        .filter(|a| valid(a) && seen.insert(a.as_str()))
        .cloned()
        .collect()
}

impl Files {
    /// The files in a data folder; every one is fetched by itself.
    pub fn new(dir: PathBuf) -> Files {
        Files::with_limit(dir, u64::MAX)
    }

    /// The same, but files over `auto_limit` bytes in the cloud wait until
    /// somebody opens them (phones, and the web app with 0).
    pub fn with_limit(dir: PathBuf, auto_limit: u64) -> Files {
        Files(Arc::new(Inner {
            store: Store::at(dir),
            auto_limit,
            transfers: Mutex::default(),
            claimed: Mutex::default(),
            asked: Mutex::default(),
            pieces: Mutex::default(),
            arrived: Mutex::default(),
            ready: Mutex::default(),
        }))
    }

    pub fn auto_limit(&self) -> u64 {
        self.0.auto_limit
    }

    /// Whether the file is on this device.
    pub fn has(&self, name: &str) -> bool {
        self.0.store.attachment_size(name).is_some()
    }

    pub fn size(&self, name: &str) -> Option<u64> {
        self.0.store.attachment_size(name)
    }

    /// `len` bytes from `offset`; an error if the file is shorter.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(&self, name: &str, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        use std::io::{Read, Seek, SeekFrom};
        let mut file = std::fs::File::open(self.0.store.attachment_path(name))?;
        file.seek(SeekFrom::Start(offset))?;
        let mut out = vec![0u8; len];
        file.read_exact(&mut out)?;
        Ok(out)
    }

    /// The same for the cloud, which can wait for the browser to give it.
    pub async fn piece(&self, name: &str, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.read(name, offset, len)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let all = crate::web::kept::file(name)
                .await
                .ok_or(io::ErrorKind::NotFound)?;
            let from = offset as usize;
            all.get(from..from + len)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
        }
    }

    pub fn transfer(&self, name: &str) -> Option<Transfer> {
        lock(&self.0.transfers).get(name).cloned()
    }

    pub fn set(&self, name: &str, transfer: Transfer) {
        lock(&self.0.transfers).insert(name.into(), transfer);
    }

    pub fn clear(&self, name: &str) {
        lock(&self.0.transfers).remove(name);
    }

    /// What to show under a file: how far it is on its way, or that it is
    /// not here. `None` when there is nothing to say.
    pub fn label(&self, name: &str) -> Option<String> {
        let transfer = self.transfer(name);
        let percent = transfer
            .as_ref()
            .and_then(Transfer::fraction)
            .map_or(0, |f| (f * 100.0) as u32);
        Some(match transfer {
            Some(Transfer::Sending { .. }) => tf!("Uploading {percent}%", percent = percent),
            Some(Transfer::Receiving { .. }) => tf!("Downloading {percent}%", percent = percent),
            Some(Transfer::Failed(e)) => tf!("Not transferred yet: {error}", error = e),
            Some(Transfer::Sent) => t("Uploaded").to_string(),
            None if self.has(name) => return None,
            None => t("Not on this device yet").to_string(),
        })
    }

    /// Why a file that is not here cannot be opened. With cloud sync on it
    /// is also asked for.
    pub fn explain_missing(&self, name: &str, cloud: bool, network: bool) -> String {
        if cloud {
            self.ask(name);
        }
        let name = attachment_label(name);
        if cloud || network {
            tf!("{name} is not on this device yet. It comes by itself while Dolisty is open here and on the device you attached it on.", name = name)
        } else {
            tf!("{name} is not on this device. Turn on sync here and on the device you attached it on to bring it over.", name = name)
        }
    }

    /// Whether any file is on the move (the window keeps drawing then).
    pub fn moving(&self) -> bool {
        lock(&self.0.transfers)
            .values()
            .any(|t| t.fraction().is_some())
    }

    /// Fetch this file as soon as possible, whatever its size.
    pub fn ask(&self, name: &str) {
        lock(&self.0.asked).insert(name.into());
    }

    pub fn asked(&self, name: &str) -> bool {
        lock(&self.0.asked).contains(name)
    }

    pub fn unask(&self, name: &str) {
        lock(&self.0.asked).remove(name);
    }

    pub(crate) fn pieces(&self, id: &str) -> u64 {
        lock(&self.0.pieces).get(id).copied().unwrap_or(0)
    }

    /// Remember how many pieces are in the cloud; 0 forgets the file.
    pub(crate) fn set_pieces(&self, id: &str, pieces: u64) {
        let mut all = lock(&self.0.pieces);
        if pieces == 0 {
            all.remove(id);
        } else {
            all.insert(id.into(), pieces);
        }
    }

    /// Start fetching a file, unless it is here or on its way already.
    pub fn claim(&self, name: &str) -> Option<Claim> {
        if self.has(name) || !lock(&self.0.claimed).insert(name.into()) {
            return None;
        }
        Some(Claim {
            files: self.clone(),
            name: name.into(),
        })
    }

    /// The files that came in since the last call.
    pub fn take_arrived(&self) -> Vec<String> {
        std::mem::take(&mut *lock(&self.0.arrived))
    }

    /// Files to hand to the browser's downloads (the web app).
    #[cfg(target_arch = "wasm32")]
    pub fn take_ready(&self) -> Vec<(String, Vec<u8>)> {
        std::mem::take(&mut *lock(&self.0.ready))
    }

    /// Write a file that is coming in. It appears under its name only when
    /// it is complete.
    pub fn writer(&self, claim: &Claim) -> io::Result<Writer> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = self.0.store.attachments_dir();
            std::fs::create_dir_all(&dir)?;
            let part = dir.join(format!(".{}.part", super::model::new_id()));
            Ok(Writer {
                files: self.clone(),
                name: claim.name.clone(),
                file: Some(std::fs::File::create(&part)?),
                part,
            })
        }
        #[cfg(target_arch = "wasm32")]
        Ok(Writer {
            files: self.clone(),
            name: claim.name.clone(),
            bytes: Vec::new(),
        })
    }
}

pub struct Writer {
    files: Files,
    name: String,
    #[cfg(not(target_arch = "wasm32"))]
    file: Option<std::fs::File>,
    #[cfg(not(target_arch = "wasm32"))]
    part: PathBuf,
    #[cfg(target_arch = "wasm32")]
    bytes: Vec<u8>,
}

impl Writer {
    pub fn write(&mut self, bytes: &[u8]) -> io::Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::io::Write;
            self.file
                .as_mut()
                .ok_or(io::ErrorKind::Other)?
                .write_all(bytes)
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.bytes.extend_from_slice(bytes);
            Ok(())
        }
    }

    /// The whole file is here: put it in its place.
    #[allow(unused_mut)]
    pub fn finish(mut self) -> io::Result<()> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(file) = &self.file {
                super::safe_write::flush(file)?;
            }
            // Closed first: Windows does not rename an open file.
            drop(self.file.take());
            std::fs::rename(&self.part, self.files.0.store.attachment_path(&self.name))?;
            lock(&self.files.0.arrived).push(self.name.clone());
        }
        #[cfg(target_arch = "wasm32")]
        lock(&self.files.0.ready).push((self.name.clone(), std::mem::take(&mut self.bytes)));
        self.files.unask(&self.name);
        self.files.clear(&self.name);
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Writer {
    fn drop(&mut self) {
        // Still there only when the file did not come in completely.
        drop(self.file.take());
        let _ = std::fs::remove_file(&self.part);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_appears_only_when_complete() {
        let dir = tempfile::tempdir().unwrap();
        let files = Files::new(dir.path().into());
        let name = "ab12cd34-Záznam.mov";
        let count = || {
            std::fs::read_dir(dir.path().join("attachments"))
                .unwrap()
                .count()
        };

        let claim = files.claim(name).unwrap();
        assert!(files.claim(name).is_none(), "one at a time");
        let mut w = files.writer(&claim).unwrap();
        w.write(b"half").unwrap();
        assert!(!files.has(name));
        drop(w);
        assert_eq!(count(), 0, "an interrupted file leaves nothing behind");
        drop(claim);

        files.ask(name);
        let claim = files.claim(name).unwrap();
        let mut w = files.writer(&claim).unwrap();
        w.write(b"first ").unwrap();
        w.write(b"second").unwrap();
        w.finish().unwrap();
        assert_eq!(files.size(name), Some(12));
        assert_eq!(files.read(name, 6, 6).unwrap(), b"second");
        assert!(files.read(name, 6, 7).is_err());
        assert!(!files.asked(name));
        assert_eq!(files.take_arrived(), vec![name.to_string()]);
        assert_eq!(count(), 1);
    }

    #[test]
    fn names_that_are_no_files_are_left_out() {
        let mut doc = SyncDoc::default();
        let mut t = crate::core::model::Task::new("x");
        t.attachments = vec!["a-1.txt".into(), "..".into(), "".into(), "a-1.txt".into()];
        doc.tasks.push(t);
        assert_eq!(names(&doc), vec!["a-1.txt"]);
    }
}
