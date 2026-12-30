//! Where the data lives on disk, and the JSON and CSV that go in and out.

use super::lock::{self, LockKey};
use super::model::*;
#[cfg(not(target_arch = "wasm32"))]
use super::safe_write;
use super::secrets::{self, SecretKey};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::io;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// The folder that holds `data.json` and `attachments/`. `DOLISTY_HOME`
/// overrides the per-user data folder (used by tests and portable setups).
#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> PathBuf {
    match std::env::var_os("DOLISTY_HOME").filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Dolisty"),
    }
}

/// In the web app the "folder" is the browser's storage for the page.
#[cfg(target_arch = "wasm32")]
pub fn data_dir() -> PathBuf {
    PathBuf::from("browser")
}

/// Clones are the same store: they share whether the file can be read.
#[derive(Clone)]
pub struct Store {
    pub dir: PathBuf,
    /// The key the data file is locked with (see `core::lock`); `None`
    /// while it is plain JSON, or locked and not opened yet.
    pub(super) key: Option<LockKey>,
    /// The key the sign-ins in the file are encrypted with (see
    /// `core::secrets`). `None`: they are read and written as they are.
    secret_key: Option<SecretKey>,
    /// A new passcode (or none) is being written over the opened file.
    rekeying: bool,
    /// The data file is there but could not be read when it was last looked
    /// at. Nothing is saved until `load` has read it.
    unreadable: Arc<AtomicBool>,
}

/// Why the bytes of a data file gave no data.
pub(super) enum Trouble {
    /// Locked with a passcode that has not been given.
    Locked,
    /// Damaged, or not Dolisty's data.
    Broken(String),
}

/// What the note says when a locked data file was not opened.
pub const LOCKED_NOTE: &str = "Dolisty's data is locked with a passcode.";

/// Why nothing is saved while the data file cannot be read.
pub const UNREADABLE_NOTE: &str =
    crate::i18n::mark("The data file is there but cannot be read, so nothing is saved over it.");

/// The passcode the command line, the MCP server and other helpers open a
/// locked data file with.
pub const PASSCODE_ENV: &str = "DOLISTY_PASSCODE";

/// How long the command line and the other helpers wait for a data file
/// that another program holds.
#[cfg(not(target_arch = "wasm32"))]
pub const PATIENCE: std::time::Duration = std::time::Duration::from_secs(3);

impl Store {
    /// The store in `dir`. A locked data file opens with the passcode in
    /// `DOLISTY_PASSCODE`, when that is set and right.
    pub fn new(dir: PathBuf) -> Store {
        #[allow(unused_mut)]
        let mut store = Store {
            dir,
            key: None,
            secret_key: None,
            rekeying: false,
            unreadable: Default::default(),
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(code) = std::env::var_os(PASSCODE_ENV).filter(|v| !v.is_empty()) {
            if store.file_locked() {
                store.unlock(&code.to_string_lossy());
            }
        }
        store
    }

    /// The same, but when the data file is there and cannot be read (an
    /// antivirus or a sync program holds it), try again until `wait` is over.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn patient(dir: PathBuf, wait: std::time::Duration) -> Store {
        let start = std::time::Instant::now();
        while Store::at(dir.clone()).raw().is_err() && start.elapsed() < wait {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        Store::new(dir)
    }

    /// From now on the sign-ins are encrypted in the file, and opened when
    /// it is read.
    pub fn set_secret_key(&mut self, key: SecretKey) {
        self.secret_key = Some(key);
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn seals_secrets(&self) -> bool {
        self.secret_key.is_some()
    }

    /// The data file is there, but the last `load` could not read it. The
    /// data it gave is not what is saved, and `save` refuses until a later
    /// `load` works.
    pub fn unreadable(&self) -> bool {
        self.unreadable.load(Ordering::Relaxed)
    }

    /// The folder alone, for its attached files: never opens the data file.
    pub(crate) fn at(dir: PathBuf) -> Store {
        Store {
            dir,
            key: None,
            secret_key: None,
            rekeying: false,
            unreadable: Default::default(),
        }
    }

    /// The key of an opened, locked data file.
    pub(super) fn key(&self) -> Option<&LockKey> {
        self.key.as_ref()
    }

    /// The data file is locked with a passcode, and opened.
    pub fn is_locked(&self) -> bool {
        self.key.is_some()
    }

    /// The saved data file is locked: it needs the passcode to be read.
    pub fn file_locked(&self) -> bool {
        matches!(self.raw(), Ok(Some(b)) if lock::is_locked(&b))
    }

    /// There is no data file yet: Dolisty starts here for the first time.
    /// Not so when there is one that cannot be read just now.
    pub fn is_new(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.good_copies().is_empty() {
            return false;
        }
        matches!(self.raw(), Ok(None))
    }

    /// The data file is locked and the passcode has not been given yet.
    pub fn needs_passcode(&self) -> bool {
        self.key.is_none() && self.file_locked()
    }

    /// Open a locked data file with its passcode. Returns whether it was
    /// right (a file that is not locked opens with anything).
    pub fn unlock(&mut self, passcode: &str) -> bool {
        let Ok(Some(bytes)) = self.raw() else {
            return true;
        };
        if !lock::is_locked(&bytes) {
            return true;
        }
        match LockKey::for_file(passcode, &bytes) {
            Ok(key) => {
                self.key = Some(key);
                true
            }
            Err(_) => {
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(key) = self.key_of_copy(passcode, &bytes) {
                    // The passcode is right and the file is damaged: `load`
                    // puts the copy in its place.
                    self.key = Some(key);
                    return true;
                }
                false
            }
        }
    }

    /// Whether a passcode is the one the data is locked with.
    pub fn check_passcode(&self, passcode: &str) -> bool {
        self.key.as_ref().is_some_and(|k| k.matches(passcode))
    }

    /// Lock the data file with a new passcode, or (`None`) save it as plain
    /// JSON again, and save the data that way at once.
    pub fn set_passcode(&mut self, passcode: Option<&str>, data: &AppData) -> io::Result<()> {
        self.set_passcode_rounds(passcode, data, lock::ROUNDS)
    }

    /// The same with a number of PBKDF2 rounds (tests).
    pub fn set_passcode_rounds(
        &mut self,
        passcode: Option<&str>,
        data: &AppData,
        rounds: u32,
    ) -> io::Result<()> {
        if self.needs_passcode() {
            return Err(io::Error::other(crate::i18n::t(LOCKED_NOTE)));
        }
        let before = self.key.take();
        self.key = passcode.map(|p| LockKey::with_rounds(p, rounds));
        self.rekeying = true;
        let saved = self.save(data);
        self.rekeying = false;
        if saved.is_err() {
            self.key = before;
        } else {
            // The undo steps are still as readable as before: the next save
            // writes them with the new passcode.
            self.remove_history();
            #[cfg(not(target_arch = "wasm32"))]
            self.rekey_copies(before.as_ref());
        }
        saved
    }

    /// The data as it goes into the file: JSON, sealed when locked.
    pub(super) fn encode(&self, data: &AppData, pretty: bool) -> io::Result<Vec<u8>> {
        if self.unreadable() {
            // Never write over a file that is there but was not read.
            return Err(io::Error::other(crate::i18n::t(UNREADABLE_NOTE)));
        }
        // Nor over a locked one that was not opened, or one that cannot be
        // looked at to tell.
        if self.key.is_none() {
            if let Some(bytes) = self.raw()? {
                if !self.rekeying && lock::is_locked(&bytes) {
                    return Err(io::Error::other(crate::i18n::t(LOCKED_NOTE)));
                }
            }
        }
        let sealed = self
            .secret_key
            .as_ref()
            .filter(|_| secrets::any(&data.settings))
            .map(|key| {
                let mut copy = data.clone();
                secrets::seal(&mut copy, key);
                copy
            });
        let data = sealed.as_ref().unwrap_or(data);
        let json = if pretty {
            serde_json::to_vec_pretty(data)
        } else {
            serde_json::to_vec(data)
        }
        .map_err(io::Error::other)?;
        Ok(match &self.key {
            Some(key) => key.seal(&json),
            None => json,
        })
    }

    /// The data in the bytes of a saved file, opened with the key when it is
    /// locked.
    pub(super) fn decode(&self, bytes: &[u8]) -> Result<AppData, Trouble> {
        let plain = if lock::is_locked(bytes) {
            let key = self.key.as_ref().ok_or(Trouble::Locked)?;
            Some(key.open(bytes).map_err(|_| {
                Trouble::Broken(crate::i18n::t("The passcode does not open the data file.").into())
            })?)
        } else {
            None
        };
        let text = String::from_utf8_lossy(plain.as_deref().unwrap_or(bytes));
        let mut data = Store::parse(&text).map_err(|e| Trouble::Broken(e.to_string()))?;
        if let Some(key) = &self.secret_key {
            secrets::open(&mut data, key);
        }
        Ok(data)
    }

    /// Read the saved data. A missing file is a first start. A file that is
    /// there but cannot be read stays as it is: the note says so, and
    /// nothing is saved until a later call has read it. A file that is
    /// damaged is set aside, never overwritten, and the newest good copy
    /// (see `core::copies`) takes its place.
    pub fn load(&self) -> (AppData, Option<String>) {
        let raw = self.raw();
        self.unreadable.store(raw.is_err(), Ordering::Relaxed);
        let raw = match raw {
            Ok(Some(raw)) => raw,
            Ok(None) => return self.instead(None).unwrap_or_default(),
            Err(e) => {
                let note = crate::i18n::tf!(
                    "Could not read {path}: {error}",
                    path = self.file().display(),
                    error = e
                );
                return (AppData::default(), Some(note));
            }
        };
        let note = match self.decode(&raw) {
            Ok(data) => return (data, None),
            Err(Trouble::Locked) => crate::i18n::t(LOCKED_NOTE).to_string(),
            Err(Trouble::Broken(e)) => match self.set_aside(&raw) {
                Some(path) => match self.instead(Some(&path)) {
                    Some(copy) => return copy,
                    None => crate::i18n::tf!("The data file could not be read ({error}). It was kept as {path} and Dolisty started empty.", error = e, path = path),
                },
                None => crate::i18n::tf!("The data file could not be read ({error}).", error = e),
            },
        };
        (AppData::default(), Some(note))
    }

    pub fn file(&self) -> PathBuf {
        self.dir.join("data.json")
    }
    pub fn attachments_dir(&self) -> PathBuf {
        self.dir.join("attachments")
    }

    /// Read a saved data file's text into data. A file that cannot be read
    /// gives the default data and a message.
    fn parse(text: &str) -> Result<AppData, serde_json::Error> {
        serde_json::from_str::<AppData>(text).map(|mut data| {
            normalise(&mut data);
            data
        })
    }

    /// The bytes of an attached file. The browser may have to fetch them
    /// first (see `on_its_way`).
    pub fn read_attachment(&self, stored: &str) -> Option<Vec<u8>> {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::kept::file_now(stored).map(|b| b.to_vec())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            fs::read(self.attachment_path(stored)).ok()
        }
    }

    /// The browser is fetching this file; the window is drawn again when it
    /// has it.
    pub fn on_its_way(&self, _stored: &str) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::kept::on_its_way(_stored)
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// The size of an attached file; `None` when it is not on this device.
    pub fn attachment_size(&self, stored: &str) -> Option<u64> {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::kept::file_size(stored)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            fs::metadata(self.attachment_path(stored))
                .ok()
                .filter(|m| m.is_file())
                .map(|m| m.len())
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Store {
    /// The saved file's bytes (a locked one as its sealed bytes), `None`
    /// when nothing was saved yet.
    fn raw(&self) -> io::Result<Option<Vec<u8>>> {
        let text = crate::web::kept::read_data().map_err(io::Error::other)?;
        Ok(text.map(|text| lock::from_text(&text).unwrap_or_else(|| text.into_bytes())))
    }

    /// The web app keeps no good copies.
    fn instead(&self, _aside: Option<&str>) -> Option<(AppData, Option<String>)> {
        None
    }

    /// Keep a broken file under its own name. Returns that name.
    fn set_aside(&self, raw: &[u8]) -> Option<String> {
        let aside = format!("dolisty.data.broken-{}", Utc::now().format("%Y%m%d-%H%M%S"));
        let text = if lock::is_locked(raw) {
            lock::to_text(raw)
        } else {
            String::from_utf8_lossy(raw).into_owned()
        };
        crate::web::kept::keep_aside(&aside, &text).then_some(aside)
    }

    pub fn save(&self, data: &AppData) -> io::Result<()> {
        let bytes = self.encode(data, false)?;
        let text = if self.key.is_some() {
            lock::to_text(&bytes)
        } else {
            String::from_utf8(bytes).map_err(io::Error::other)?
        };
        crate::web::kept::write_data(&text).map_err(io::Error::other)
    }

    /// Data another tab saved. `None` when this one cannot open it.
    pub fn read_text(&self, text: &str) -> Option<AppData> {
        match lock::from_text(text) {
            Some(sealed) => self.decode(&sealed),
            None => self.decode(text.as_bytes()),
        }
        .ok()
    }

    pub fn remove_attachment(&self, stored: &str) {
        crate::web::kept::remove_file(stored);
    }
    /// Delete all data: attached files and picked calendar files too.
    pub fn remove_all_attachments(&self) {
        crate::web::kept::remove_all_files();
        crate::web::remove_keys_starting("dolisty.calendar.");
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Store {
    /// The saved file's bytes, `None` when there is no file. An error means
    /// that there is one (or may be), and it cannot be read now.
    fn raw(&self) -> io::Result<Option<Vec<u8>>> {
        match fs::read(self.file()) {
            Ok(raw) => Ok(Some(raw)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Rename a broken file to `data.broken-<time>.json`. Returns its path.
    fn set_aside(&self, _raw: &[u8]) -> Option<String> {
        let aside = self.dir.join(format!(
            "data.broken-{}.json",
            Utc::now().format("%Y%m%d-%H%M%S")
        ));
        if fs::rename(self.file(), &aside).is_ok() {
            return Some(aside.display().to_string());
        }
        // It stays where it is, so it must not be written over.
        self.unreadable.store(true, Ordering::Relaxed);
        None
    }

    /// The newest good copy instead of a file that is gone or was set aside,
    /// and the note that says so. `None` when there is no copy.
    fn instead(&self, aside: Option<&str>) -> Option<(AppData, Option<String>)> {
        Some(match self.restore_copy()? {
            Ok((data, copy)) => {
                let when = copy.label(super::ops::today());
                let note = match aside {
                    Some(path) => crate::i18n::tf!("The data file was damaged. Dolisty went back to its newest copy ({when}) and kept the damaged file as {path}.", when = when, path = path),
                    None => crate::i18n::tf!("The data file was missing or damaged, so Dolisty went back to its newest copy ({when}).", when = when),
                };
                (data, Some(note))
            }
            Err(_) => (AppData::default(), Some(crate::i18n::t(LOCKED_NOTE).to_string())),
        })
    }

    /// Save so that a crash or a power cut leaves the old data or the new,
    /// and keep a good copy of each day's.
    pub fn save(&self, data: &AppData) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let bytes = self.encode(data, true)?;
        let now = super::ops::now();
        // While the passcode changes the copies are still in the old one.
        if !self.rekeying {
            self.keep_last_day(now);
        }
        safe_write::write(&self.file(), &bytes)?;
        if !self.rekeying {
            self.keep_today(&bytes, now);
        }
        Ok(())
    }

    /// Copy a file into the attachments folder. Returns the stored name.
    pub fn attach(&self, source: &Path) -> io::Result<String> {
        let dir = self.attachments_dir();
        fs::create_dir_all(&dir)?;
        let name = source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".into());
        let stored = format!("{}-{}", &new_id()[..8], name);
        let kept = dir.join(&stored);
        fs::copy(source, &kept)?;
        // The original may be deleted now that it is attached.
        let _ = fs::File::options()
            .append(true)
            .open(&kept)
            .and_then(|f| safe_write::flush(&f));
        Ok(stored)
    }
    pub fn attach_bytes(&self, name: &str, bytes: &[u8]) -> io::Result<String> {
        let dir = self.attachments_dir();
        fs::create_dir_all(&dir)?;
        let name = Path::new(name)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "file".into());
        let stored = format!("{}-{}", &new_id()[..8], name);
        safe_write::write(&dir.join(&stored), bytes)?;
        Ok(stored)
    }
    pub fn attachment_path(&self, stored: &str) -> PathBuf {
        // Stored names never contain a path; drop anything that tries to.
        let safe = Path::new(stored)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.attachments_dir().join(if cfg!(windows) {
            windows_name(&safe)
        } else {
            safe
        })
    }
    pub fn remove_attachment(&self, stored: &str) {
        let _ = fs::remove_file(self.attachment_path(stored));
    }
    /// Delete every attached file, for "Delete all data".
    pub fn remove_all_attachments(&self) {
        let _ = fs::remove_dir_all(self.attachments_dir());
    }
}

/// A file name from a Mac, a phone or Linux as Windows can store it: some
/// characters common there (a colon in a time) are not allowed on Windows.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn windows_name(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    match safe.trim_end_matches(['.', ' ']) {
        kept if kept.len() < safe.len() => format!("{kept}_"),
        _ => safe,
    }
}

/// The name shown for a stored attachment (without the id prefix).
pub fn attachment_label(stored: &str) -> &str {
    match stored.split_once('-') {
        Some((prefix, rest)) if prefix.len() == 8 && !rest.is_empty() => rest,
        _ => stored,
    }
}

/// Make loaded data safe to use: the Default group exists, and nothing
/// points at a parent, project or section that is gone.
pub fn normalise(data: &mut AppData) {
    data.empty_old_trash(chrono::Utc::now());
    if !data.project_groups.iter().any(|g| g.id == DEFAULT_GROUP) {
        data.project_groups.insert(
            0,
            ProjectGroup {
                id: DEFAULT_GROUP.into(),
                name: "Default".into(),
                sort_order: 0.0,
                ..ProjectGroup::default()
            },
        );
    }
    let task_ids: std::collections::HashSet<String> =
        data.tasks.iter().map(|t| t.id.clone()).collect();
    let project_ids: std::collections::HashSet<String> =
        data.projects.iter().map(|p| p.id.clone()).collect();
    let section_ids: std::collections::HashSet<String> =
        data.sections.iter().map(|s| s.id.clone()).collect();
    for t in &mut data.tasks {
        if t.parent_id
            .as_ref()
            .is_some_and(|p| !task_ids.contains(p) || *p == t.id)
        {
            t.parent_id = None;
        }
        if t.project_id
            .as_ref()
            .is_some_and(|p| !project_ids.contains(p))
        {
            t.project_id = None;
            t.section_id = None;
        }
        if t.section_id
            .as_ref()
            .is_some_and(|s| !section_ids.contains(s))
        {
            t.section_id = None;
        }
        t.priority = t.priority.clamp(1, 4);
    }
    data.version = 2;
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Backup {
    version: u32,
    timestamp: String,
    tasks: Vec<Task>,
    projects: Vec<Project>,
    project_groups: Vec<ProjectGroup>,
    sections: Vec<Section>,
    action_logs: Vec<ActionLog>,
}

/// A backup in the same shape the Svelte app wrote, plus the action log.
pub fn export_json(data: &AppData) -> String {
    let backup = Backup {
        version: 1,
        timestamp: Utc::now().to_rfc3339(),
        tasks: data.tasks.clone(),
        projects: data.projects.clone(),
        project_groups: data.project_groups.clone(),
        sections: data.sections.clone(),
        action_logs: data.action_logs.clone(),
    };
    serde_json::to_string_pretty(&backup).unwrap_or_default()
}

fn csv_cell(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

/// The CSV header Dolisty writes and reads back (see `import::dolisty_csv`).
pub const CSV_HEADER: &str = "ID,ParentID,Title,Notes,IsChecked,CompletedAt,Priority,DueDate,DueTime,Deadline,Duration,Repeat,Project,Section,Tags,Assignee";

/// Every task as a CSV row, parents before their subtasks.
pub fn export_csv(data: &AppData) -> String {
    let mut order: Vec<&Task> = Vec::with_capacity(data.tasks.len());
    let mut seen = std::collections::HashSet::new();
    fn visit<'a>(
        data: &'a AppData,
        t: &'a Task,
        order: &mut Vec<&'a Task>,
        seen: &mut std::collections::HashSet<&'a str>,
    ) {
        if !seen.insert(t.id.as_str()) {
            return;
        }
        order.push(t);
        for c in data
            .tasks
            .iter()
            .filter(|c| c.parent_id.as_deref() == Some(t.id.as_str()))
        {
            visit(data, c, order, seen);
        }
    }
    let ids: std::collections::HashSet<&str> = data.tasks.iter().map(|t| t.id.as_str()).collect();
    for t in data
        .tasks
        .iter()
        .filter(|t| t.parent_id.as_deref().is_none_or(|p| !ids.contains(p)))
    {
        visit(data, t, &mut order, &mut seen);
    }
    export_csv_tasks(data, &order)
}

/// The given tasks as CSV rows, in the given order, in the same format as
/// `export_csv` (so the file can be imported again).
pub fn export_csv_tasks(data: &AppData, tasks: &[&Task]) -> String {
    let mut out = String::from(CSV_HEADER);
    out.push('\n');
    for &t in tasks {
        let section = t
            .section_id
            .as_deref()
            .and_then(|id| data.sections.iter().find(|s| s.id == id))
            .map(|s| s.name.as_str())
            .unwrap_or("");
        let project = t
            .project_id
            .as_deref()
            .and_then(|id| data.project(id))
            .map(|p| p.name.as_str())
            .unwrap_or("");
        let repeat = t
            .recurrence_rule
            .as_ref()
            .filter(|_| t.is_recurring)
            .and_then(super::ics::rrule)
            .unwrap_or_default();
        let cells = [
            t.id.clone(),
            t.parent_id.clone().unwrap_or_default(),
            t.title.clone(),
            t.notes.clone(),
            t.is_checked.to_string(),
            t.completed_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
            t.priority.to_string(),
            t.due_date.map(|d| d.to_string()).unwrap_or_default(),
            t.due_time.clone().unwrap_or_default(),
            t.deadline.map(|d| d.to_string()).unwrap_or_default(),
            t.duration.map(|m| m.to_string()).unwrap_or_default(),
            repeat,
            project.to_string(),
            section.to_string(),
            t.tags.join(", "),
            t.assignee.clone().unwrap_or_default(),
        ];
        let row: Vec<String> = cells.iter().map(|c| csv_cell(c)).collect();
        out += &row.join(",");
        out.push('\n');
    }
    out
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Imported {
    pub tasks_added: usize,
    pub tasks_updated: usize,
    pub projects: usize,
}

/// Merge a backup into the data. Items are matched by id: a task that
/// already exists takes the newer of the two versions and keeps the tags and
/// comments of both.
pub fn import_json(data: &mut AppData, text: &str) -> Result<Imported, String> {
    let backup: Backup = serde_json::from_str(text)
        .map_err(|e| crate::i18n::tf!("This file is not a Dolisty backup: {error}", error = e))?;
    if backup.tasks.is_empty()
        && backup.projects.is_empty()
        && backup.project_groups.is_empty()
        && backup.sections.is_empty()
    {
        return Err(crate::i18n::t("This file holds no tasks or projects.").into());
    }
    let mut out = Imported::default();
    let index: HashMap<String, usize> = data
        .tasks
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.clone(), i))
        .collect();
    for mut incoming in backup.tasks {
        match index.get(&incoming.id) {
            Some(&i) => {
                let existing = &data.tasks[i];
                for tag in &existing.tags {
                    if !incoming.tags.contains(tag) {
                        incoming.tags.push(tag.clone());
                    }
                }
                for a in &existing.attachments {
                    if !incoming.attachments.contains(a) {
                        incoming.attachments.push(a.clone());
                    }
                }
                for c in &existing.comments {
                    if !incoming.comments.iter().any(|x| x.id == c.id) {
                        incoming.comments.push(c.clone());
                    }
                }
                if incoming.updated_at >= existing.updated_at {
                    data.tasks[i] = incoming;
                } else {
                    let (tags, attachments, comments) =
                        (incoming.tags, incoming.attachments, incoming.comments);
                    let keep = &mut data.tasks[i];
                    keep.tags = tags;
                    keep.attachments = attachments;
                    keep.comments = comments;
                }
                out.tasks_updated += 1;
            }
            None => {
                data.tasks.push(incoming);
                out.tasks_added += 1;
            }
        }
    }
    fn merge<T: Clone>(into: &mut Vec<T>, from: Vec<T>, id: impl Fn(&T) -> &str) -> usize {
        let mut n = 0;
        for item in from {
            match into.iter().position(|x| id(x) == id(&item)) {
                Some(i) => into[i] = item,
                None => {
                    into.push(item);
                    n += 1;
                }
            }
        }
        n
    }
    out.projects = merge(&mut data.projects, backup.projects, |p| &p.id);
    merge(&mut data.project_groups, backup.project_groups, |g| &g.id);
    merge(&mut data.sections, backup.sections, |s| &s.id);
    for log in backup.action_logs {
        if !data.action_logs.iter().any(|l| l.id == log.id) {
            data.action_logs.push(log);
        }
    }
    data.action_logs.sort_by_key(|l| l.timestamp);
    normalise(data);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("nested"));
        let (fresh, note) = store.load();
        assert!(note.is_none() && fresh.tasks.is_empty());
        let mut data = AppData::default();
        data.tasks.push(Task::new("Persist me"));
        data.settings.theme = "dark".into();
        store.save(&data).unwrap();
        let (back, note) = store.load();
        assert!(note.is_none());
        assert_eq!(back.tasks[0].title, "Persist me");
        assert_eq!(back.settings.theme, "dark");
        assert!(!dir.path().join("nested/data.json.tmp").exists());
    }

    #[test]
    fn a_locked_file_needs_its_passcode() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::new(dir.path().to_path_buf());
        let mut data = AppData::default();
        data.tasks.push(Task::new("Secret plan"));
        store.save(&data).unwrap();
        store.set_passcode_rounds(Some("2468"), &data, 10).unwrap();
        assert!(store.is_locked());
        let bytes = fs::read(store.file()).unwrap();
        assert!(crate::core::lock::is_locked(&bytes));
        assert!(!String::from_utf8_lossy(&bytes).contains("Secret plan"));
        // The same store still reads and writes it.
        let (back, note) = store.load();
        assert!(note.is_none());
        assert_eq!(back.tasks[0].title, "Secret plan");
        assert!(store.check_passcode("2468") && !store.check_passcode("0000"));

        // A new store (the next start) cannot read it without the passcode,
        // and never writes over it.
        let mut other = Store::new(dir.path().to_path_buf());
        assert!(other.needs_passcode());
        let (empty, note) = other.load();
        assert!(empty.tasks.is_empty());
        assert_eq!(note.as_deref(), Some(LOCKED_NOTE));
        assert!(other.save(&AppData::default()).is_err());
        assert_eq!(fs::read(other.file()).unwrap(), bytes);
        assert!(!other.unlock("1111"));
        assert!(other.unlock("2468"));
        assert_eq!(other.load().0.tasks[0].title, "Secret plan");

        // Turning the lock off writes plain JSON again.
        other.set_passcode(None, &back).unwrap();
        assert!(!other.is_locked());
        let text = fs::read_to_string(other.file()).unwrap();
        assert!(text.contains("Secret plan"));
        assert!(!Store::new(dir.path().to_path_buf()).needs_passcode());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_never_written_over() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_path_buf());
        // A folder in the file's place: there, but not readable as a file.
        fs::create_dir(store.file()).unwrap();
        let (data, note) = store.load();
        assert!(data.tasks.is_empty() && note.is_some());
        assert!(store.unreadable() && !store.is_new());
        assert!(store.save(&AppData::default()).is_err());
        // A store that never loaded does not write over it either.
        assert!(Store::new(dir.path().to_path_buf())
            .save(&AppData::default())
            .is_err());
        assert!(store.file().is_dir());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);

        // Even once it can be read again, nothing is saved before it was.
        fs::remove_dir(store.file()).unwrap();
        let mut real = AppData::default();
        real.tasks.push(Task::new("Still here"));
        Store::new(dir.path().to_path_buf()).save(&real).unwrap();
        assert!(store.save(&AppData::default()).is_err());
        let (back, note) = store.load();
        assert!(note.is_none() && !store.unreadable());
        assert_eq!(back.tasks[0].title, "Still here");
        store.save(&back).unwrap();
    }

    #[test]
    fn a_patient_store_waits_for_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_path_buf();
        let mut data = AppData::default();
        data.tasks.push(Task::new("Held for a moment"));
        let json = serde_json::to_vec(&data).unwrap();
        let file = Store::new(path.clone()).file();
        fs::create_dir(&file).unwrap();
        let free = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            fs::remove_dir(&file).unwrap();
            fs::write(&file, json).unwrap();
        });
        let store = Store::patient(path, std::time::Duration::from_secs(10));
        free.join().unwrap();
        let (back, note) = store.load();
        assert!(note.is_none(), "{note:?}");
        assert_eq!(back.tasks[0].title, "Held for a moment");
    }

    #[test]
    fn a_damaged_locked_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::new(dir.path().to_path_buf());
        store
            .set_passcode_rounds(Some("2468"), &AppData::default(), 10)
            .unwrap();
        let mut bytes = fs::read(store.file()).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(store.file(), &bytes).unwrap();
        let (_, note) = store.load();
        assert!(note.unwrap().contains("kept as"));
        assert!(!store.file().exists());
    }

    #[test]
    fn a_broken_file_is_kept_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_path_buf());
        fs::write(store.file(), "{ not json").unwrap();
        let (data, note) = store.load();
        assert!(data.tasks.is_empty());
        assert!(note.unwrap().contains("kept as"));
        let kept: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("data.broken-"))
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(fs::read_to_string(kept[0].path()).unwrap(), "{ not json");
    }

    #[test]
    fn imports_a_backup_from_the_svelte_app() {
        let backup = r##"{"version":1,"timestamp":"2026-03-12T10:00:00.000Z",
          "tasks":[{"id":"t1","title":"From web","isChecked":false,"priority":2,"isRecurring":false,"kanbanOrder":1,"createdDate":"2026-03-01T08:00:00.000Z","projectId":"p1","sectionId":"s1","attachments":[],"updatedAt":"2026-03-02T08:00:00.000Z"},
                   {"id":"t2","title":"Child","isChecked":true,"priority":4,"isRecurring":false,"kanbanOrder":2,"createdDate":"2026-03-01T08:00:00.000Z","parentId":"t1","projectId":"gone","attachments":[],"updatedAt":"2026-03-02T08:00:00.000Z"}],
          "projects":[{"id":"p1","name":"School","color":"#808080","viewStyle":"list","isFavorite":false,"parentId":"g1","updatedAt":"2026-03-02T08:00:00.000Z"}],
          "projectGroups":[{"id":"g1","name":"Personal","sortOrder":1,"updatedAt":"2026-03-02T08:00:00.000Z"}],
          "sections":[{"id":"s1","name":"Doing","projectId":"p1","sortOrder":0,"updatedAt":"2026-03-02T08:00:00.000Z"}]}"##;
        let mut data = AppData::default();
        let got = import_json(&mut data, backup).unwrap();
        assert_eq!(
            got,
            Imported {
                tasks_added: 2,
                tasks_updated: 0,
                projects: 1
            }
        );
        assert_eq!(data.project_groups.len(), 2);
        assert_eq!(data.task("t2").unwrap().parent_id.as_deref(), Some("t1"));
        assert!(
            data.task("t2").unwrap().project_id.is_none(),
            "a project that is not in the file is dropped"
        );
        // Importing the same file again changes nothing but the counts.
        let again = import_json(&mut data, backup).unwrap();
        assert_eq!((again.tasks_added, again.tasks_updated), (0, 2));
        assert_eq!(data.tasks.len(), 2);
        assert!(import_json(&mut data, "[1,2]").is_err());
        assert!(import_json(&mut data, "{}").is_err());
    }

    #[test]
    fn import_keeps_the_newer_task_and_both_sets_of_tags() {
        let mut data = AppData::default();
        let mut mine = Task::new("Mine, edited later");
        mine.id = "t1".into();
        mine.tags = vec!["local".into()];
        data.tasks.push(mine);
        let old = r##"{"tasks":[{"id":"t1","title":"Old title","tags":["remote"],"updatedAt":"2020-01-01T00:00:00.000Z"}]}"##;
        import_json(&mut data, old).unwrap();
        let t = data.task("t1").unwrap();
        assert_eq!(t.title, "Mine, edited later");
        assert_eq!(t.tags, vec!["remote", "local"]);
    }

    #[test]
    fn export_round_trips_and_csv_escapes() {
        let mut data = AppData::default();
        let mut t = Task::new("Say \"hi\", then leave");
        t.tags = vec!["a".into(), "b".into()];
        data.tasks.push(t);
        let mut other = AppData::default();
        import_json(&mut other, &export_json(&data)).unwrap();
        assert_eq!(other.tasks, data.tasks);
        let csv = export_csv(&data);
        assert!(csv
            .lines()
            .nth(1)
            .unwrap()
            .contains("\"Say \"\"hi\"\", then leave\""));
        assert!(csv.lines().nth(1).unwrap().ends_with("\"a, b\",\"\""));
    }

    #[test]
    fn attachments_are_copied_and_cannot_escape_their_folder() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("home"));
        let source = dir.path().join("notes.txt");
        fs::write(&source, "hello").unwrap();
        let stored = store.attach(&source).unwrap();
        assert_eq!(attachment_label(&stored), "notes.txt");
        assert_eq!(
            fs::read_to_string(store.attachment_path(&stored)).unwrap(),
            "hello"
        );
        assert_eq!(
            store.attachment_path("../../etc/passwd"),
            store.attachments_dir().join("passwd")
        );
        store.remove_attachment(&stored);
        assert!(!store.attachment_path(&stored).exists());
    }

    #[test]
    fn names_from_other_systems_fit_windows() {
        assert_eq!(windows_name("ab-Call 14:05?.mov"), "ab-Call 14_05_.mov");
        assert_eq!(
            windows_name("ab-Záznam 14.44.53.mov"),
            "ab-Záznam 14.44.53.mov"
        );
        assert_eq!(windows_name("ab-odd. "), "ab-odd_");
    }

    #[test]
    fn delete_all_removes_every_attachment() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("home"));
        let source = dir.path().join("a.txt");
        fs::write(&source, "a").unwrap();
        store.attach(&source).unwrap();
        store.attach(&source).unwrap();
        store.remove_all_attachments();
        assert!(!store.attachments_dir().exists());
        // A second call on a missing folder is fine.
        store.remove_all_attachments();
        assert!(source.exists());
    }
}
