//! Good copies of the data file: one for each of the last days it changed
//! on, in `good-copies/` beside it. When the data file is damaged or gone,
//! the newest one takes its place, and Settings offers to go back to one.
//!
//! A copy holds the bytes of the data file, so a locked file has locked
//! copies.

use super::lock::{self, LockKey};
use super::model::AppData;
use super::safe_write;
use super::store::{Store, Trouble};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, Timelike};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// The days a copy is kept of.
const DAYS: usize = 5;
/// The copy of the running day is made again after this long.
const FRESH_MINUTES: i64 = 15;
const NAME: &str = "%Y-%m-%d-%H%M%S";

/// The data file as it was at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct GoodCopy {
    pub at: NaiveDateTime,
    path: PathBuf,
}

impl GoodCopy {
    pub fn day(&self) -> NaiveDate {
        self.at.date()
    }

    /// "Yesterday 18:05"
    pub fn label(&self, today: NaiveDate) -> String {
        format!(
            "{} {:02}:{:02}",
            super::ops::day_label(self.day(), today),
            self.at.hour(),
            self.at.minute()
        )
    }
}

impl Store {
    fn copies_dir(&self) -> PathBuf {
        self.dir.join("good-copies")
    }

    /// The copies there are, newest first.
    pub fn good_copies(&self) -> Vec<GoodCopy> {
        let mut copies: Vec<GoodCopy> = fs::read_dir(self.copies_dir())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                let time = name.strip_prefix("data-")?.strip_suffix(".json")?;
                Some(GoodCopy {
                    at: NaiveDateTime::parse_from_str(time, NAME).ok()?,
                    path: e.path(),
                })
            })
            .collect();
        copies.sort_by_key(|c| std::cmp::Reverse(c.at));
        copies
    }

    /// The data in a copy, `None` when it cannot be read.
    pub fn open_copy(&self, copy: &GoodCopy) -> Option<AppData> {
        self.decode(&fs::read(&copy.path).ok()?).ok()
    }

    /// Delete every copy, for "Delete all data".
    pub fn remove_good_copies(&self) {
        let _ = fs::remove_dir_all(self.copies_dir());
    }

    fn keep_copy(&self, bytes: &[u8], at: NaiveDateTime) -> io::Result<()> {
        let dir = self.copies_dir();
        fs::create_dir_all(&dir)?;
        safe_write::write(&dir.join(format!("data-{}.json", at.format(NAME))), bytes)
    }

    /// Before the first save of a day: keep the file as the last day it
    /// changed on left it, if it is good.
    pub(super) fn keep_last_day(&self, now: NaiveDateTime) {
        let Ok(changed) = fs::metadata(self.file()).and_then(|m| m.modified()) else {
            return;
        };
        let changed = DateTime::<Local>::from(changed).naive_local();
        if changed.date() >= now.date() {
            return;
        }
        // The name has no parts of a second, so a copy of this very state
        // can look a second older.
        let kept = self.good_copies().first().map(|c| c.at);
        if kept.is_some_and(|at| at + chrono::Duration::seconds(1) >= changed) {
            return;
        }
        if let Ok(bytes) = fs::read(self.file()) {
            if let Ok(data) = self.decode(&bytes) {
                // The file of an older Dolisty has sign-ins in the open.
                let bytes = match self.seals_secrets() {
                    true => self.encode(&data, true).unwrap_or(bytes),
                    false => bytes,
                };
                let _ = self.keep_copy(&bytes, changed);
            }
        }
    }

    /// After a save: keep what was saved as the copy of this day, unless
    /// the last one is only minutes old, and let old copies go.
    pub(super) fn keep_today(&self, saved: &[u8], now: NaiveDateTime) {
        let last = self.good_copies().first().map(|c| c.at);
        let fresh = last.is_some_and(|at| {
            at.date() == now.date() && (now - at).num_minutes().abs() < FRESH_MINUTES
        });
        if fresh || self.keep_copy(saved, now).is_err() {
            return;
        }
        let mut days: Vec<NaiveDate> = Vec::new();
        for copy in self.good_copies() {
            if days.last() != Some(&copy.day()) && days.len() < DAYS {
                days.push(copy.day());
            } else {
                let _ = safe_write::remove(&copy.path);
            }
        }
        self.sweep();
    }

    /// Files a crash left half written.
    fn sweep(&self) {
        let old = SystemTime::now() - Duration::from_secs(24 * 3600);
        for dir in [self.dir.clone(), self.copies_dir()] {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let ours = name.starts_with(".data") && name.ends_with(safe_write::UNFINISHED);
                let stale = || e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t < old);
                if ours && stale() {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }

    /// Encrypt sign-ins that are in the open in the copies, once there is a
    /// key for them (see `core::secrets`).
    pub fn seal_copies(&self) {
        if !self.seals_secrets() {
            return;
        }
        for copy in self.good_copies() {
            if let Some(bytes) = self
                .open_copy(&copy)
                .and_then(|data| self.encode(&data, true).ok())
            {
                let _ = safe_write::write(&copy.path, &bytes);
            }
        }
    }

    /// The data file is damaged or gone: put the newest good copy in its
    /// place. Returns its data and when it is from. A locked copy whose
    /// passcode is not known yet is put in place too, but gives
    /// `Trouble::Locked`.
    pub(super) fn restore_copy(&self) -> Option<Result<(AppData, GoodCopy), Trouble>> {
        for copy in self.good_copies() {
            let Ok(bytes) = fs::read(&copy.path) else {
                continue;
            };
            let found = match self.decode(&bytes) {
                Ok(data) => Ok((data, copy)),
                Err(Trouble::Locked) => Err(Trouble::Locked),
                Err(Trouble::Broken(_)) => continue,
            };
            if safe_write::write(&self.file(), &bytes).is_err() {
                return None;
            }
            return Some(found);
        }
        None
    }

    /// The key of the newest copy, when it opens with this passcode and was
    /// locked with the same key as `file`. When `file` itself does not open,
    /// that says it is damaged and not that the passcode is wrong.
    pub(super) fn key_of_copy(&self, passcode: &str, file: &[u8]) -> Option<LockKey> {
        let copy = self.good_copies().into_iter().next()?;
        let bytes = fs::read(&copy.path).ok()?;
        if !lock::same_key(&bytes, file) {
            return None;
        }
        let key = LockKey::for_file(passcode, &bytes).ok()?;
        key.open(&bytes).is_ok().then_some(key)
    }

    /// The passcode changed: lock the copies with the new key too, or
    /// unlock them. One that does not open goes, so that no copy can be
    /// read without the passcode in use.
    pub(super) fn rekey_copies(&self, old: Option<&LockKey>) {
        for copy in self.good_copies() {
            let plain = fs::read(&copy.path).ok().and_then(|bytes| {
                if lock::is_locked(&bytes) {
                    old?.open(&bytes).ok()
                } else {
                    Some(bytes)
                }
            });
            let done = plain.is_some_and(|plain| {
                let bytes = match &self.key {
                    Some(key) => key.seal(&plain),
                    None => plain,
                };
                safe_write::write(&copy.path, &bytes).is_ok()
            });
            if !done {
                let _ = fs::remove_file(&copy.path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::safe_write::trace::{self, Op};
    use super::*;
    use crate::core::model::Task;
    use std::collections::BTreeMap;
    use std::path::Path;

    fn with(titles: &[&str]) -> AppData {
        AppData {
            tasks: titles.iter().map(|t| Task::new(t)).collect(),
            ..AppData::default()
        }
    }

    fn titles(data: &AppData) -> Vec<&str> {
        data.tasks.iter().map(|t| t.title.as_str()).collect()
    }

    /// As if the file was last saved this many days ago.
    fn age(path: &Path, days: u64) {
        let then = SystemTime::now() - Duration::from_secs(days * 24 * 3600);
        fs::File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(then)
            .unwrap();
    }

    fn store(dir: &Path) -> Store {
        Store::new(dir.to_path_buf())
    }

    #[test]
    fn keeps_one_copy_for_each_of_the_last_five_days() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let day = |d: u32, h: u32, m: u32| {
            NaiveDate::from_ymd_opt(2026, 12, d)
                .unwrap()
                .and_hms_opt(h, m, 0)
                .unwrap()
        };
        for d in 1..=8 {
            store.keep_today(format!("{{\"tasks\":[{{\"title\":\"{d}\"}}]}}").as_bytes(), day(d, 9, 0));
            // Minutes later the copy stands; hours later it is made again.
            store.keep_today(b"{}", day(d, 9, 5));
            store.keep_today(format!("{{\"tasks\":[{{\"title\":\"{d} late\"}}]}}").as_bytes(), day(d, 18, 5));
        }
        let copies = store.good_copies();
        let days: Vec<u32> = copies.iter().map(|c| chrono::Datelike::day(&c.day())).collect();
        assert_eq!(days, [8, 7, 6, 5, 4]);
        assert_eq!(titles(&store.open_copy(&copies[1]).unwrap()), ["7 late"]);
        assert!(copies[1].label(day(8, 0, 0).date()).ends_with(" 18:05"));
    }

    #[test]
    fn the_first_save_of_a_day_keeps_the_day_before() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store.save(&with(&["Morning"])).unwrap();
        store.save(&with(&["Morning", "Evening"])).unwrap();
        store.remove_good_copies();
        age(&store.file(), 1);
        store.save(&with(&["Today"])).unwrap();
        let copies = store.good_copies();
        assert_eq!(copies.len(), 2);
        assert_eq!(titles(&store.open_copy(&copies[1]).unwrap()), ["Morning", "Evening"]);
        // A damaged file is no good copy.
        store.remove_good_copies();
        fs::write(store.file(), "{ dama").unwrap();
        age(&store.file(), 1);
        store.save(&with(&["Today"])).unwrap();
        assert_eq!(store.good_copies().len(), 1);
    }

    #[test]
    fn a_damaged_or_missing_file_goes_back_to_the_newest_good_copy() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store.save(&with(&["Safe"])).unwrap();
        for damage in [Some(&b"{\"tasks\":[{\"ti"[..]), Some(b""), Some(&[0; 64]), None] {
            match damage {
                Some(bytes) => fs::write(store.file(), bytes).unwrap(),
                None => fs::remove_file(store.file()).unwrap(),
            }
            let (data, note) = store.load();
            assert_eq!(titles(&data), ["Safe"]);
            assert!(note.unwrap().contains("went back to its newest copy"));
            // It is in place for the next start, also when nothing changes.
            let (data, note) = store.load();
            assert_eq!(titles(&data), ["Safe"]);
            assert_eq!(note, None);
        }
        // A damaged copy is passed over.
        let broken = store.copies_dir().join("data-2999-01-01-000000.json");
        fs::write(broken, "{").unwrap();
        fs::write(store.file(), "{").unwrap();
        assert_eq!(titles(&store.load().0), ["Safe"]);
    }

    #[test]
    fn copies_of_a_locked_file_are_locked() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = store(dir.path());
        let data = with(&["Secret plan"]);
        a.save(&data).unwrap();
        a.set_passcode_rounds(Some("2468"), &data, 10).unwrap();
        a.save(&data).unwrap();
        for copy in a.good_copies() {
            let bytes = fs::read(&copy.path).unwrap();
            assert!(lock::is_locked(&bytes));
            assert_eq!(titles(&a.open_copy(&copy).unwrap()), ["Secret plan"]);
        }
        // The locked file is damaged behind its header: the right passcode
        // opens the copy instead, a wrong one does not.
        let mut bytes = fs::read(a.file()).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(a.file(), &bytes).unwrap();
        let mut b = store(dir.path());
        assert!(!b.unlock("1111"));
        assert!(b.unlock("2468"));
        assert_eq!(titles(&b.load().0), ["Secret plan"]);
        // The header is damaged too: the copy is put in place, still locked.
        fs::write(b.file(), "").unwrap();
        let mut c = store(dir.path());
        let (none, _) = c.load();
        assert!(none.tasks.is_empty() && c.needs_passcode());
        assert!(c.unlock("2468"));
        assert_eq!(titles(&c.load().0), ["Secret plan"]);
        // An old passcode does not open an old copy.
        let old = fs::read(&c.good_copies()[0].path).unwrap();
        c.set_passcode_rounds(Some("1357"), &data, 10).unwrap();
        fs::write(&c.good_copies()[0].path, old).unwrap();
        assert!(!store(dir.path()).unlock("2468"));
        // Turning the lock off opens the copies; one that does not open goes.
        c.set_passcode(None, &data).unwrap();
        assert!(c.good_copies().is_empty());
    }

    // ------------------------------------------------------ power cuts

    /// A folder as a disk may have it after a power cut.
    type Files = BTreeMap<PathBuf, Vec<u8>>;

    /// Every state the disk can be in when the power goes after `done`:
    /// content that was not waited for is there, in part, or not at all,
    /// and names that were not waited for are the new or the old ones.
    fn after_cut(start: &Files, done: &[Op]) -> Vec<Files> {
        // Which steps on names the disk may not have yet: those after the
        // last wait for the folder they are in.
        let parent = |p: &Path| p.parent().unwrap().to_path_buf();
        let mut open = Vec::new();
        for (i, op) in done.iter().enumerate() {
            match op {
                Op::Rename(_, to) => open.push((i, parent(to))),
                Op::Remove(p) => open.push((i, parent(p))),
                Op::SyncDir(d) => open.retain(|(_, dir)| dir != d),
                _ => {}
            }
        }
        let mut states = Vec::new();
        // A journal keeps the order: the first n of the open ones happened.
        for happened in 0..=open.len() {
            let lost: Vec<usize> = open[happened..].iter().map(|(i, _)| *i).collect();
            for part in [0, 1, 2] {
                let mut files = start.clone();
                for (i, op) in done.iter().enumerate() {
                    if lost.contains(&i) {
                        continue;
                    }
                    match op {
                        Op::Write(p, bytes) => {
                            let safe = done[i..].contains(&Op::Sync(p.clone()));
                            let len = if safe { bytes.len() } else { bytes.len() * part / 2 };
                            files.insert(p.clone(), bytes[..len].to_vec());
                        }
                        Op::Rename(from, to) => {
                            let bytes = files.remove(from).unwrap();
                            files.insert(to.clone(), bytes);
                        }
                        Op::Remove(p) => {
                            files.remove(p);
                        }
                        Op::Sync(_) | Op::SyncDir(_) => {}
                    }
                }
                states.push(files);
            }
        }
        states
    }

    fn read_files(dir: &Path, base: &Path, out: &mut Files) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                read_files(&e.path(), base, out);
            } else {
                let name = e.path().strip_prefix(base).unwrap().to_path_buf();
                out.insert(name, fs::read(e.path()).unwrap());
            }
        }
    }

    /// Save `new` over `old`, cut the power after every step, and start
    /// again from every state that leaves. Returns the task titles found.
    fn cut_everywhere(old: Option<&AppData>, new: &AppData, waits: bool) -> Vec<Vec<String>> {
        let dir = tempfile::tempdir().unwrap();
        let here = store(dir.path());
        if let Some(old) = old {
            here.save(old).unwrap();
            // Saved yesterday, so that this save goes through every step.
            here.remove_good_copies();
            age(&here.file(), 1);
        }
        let mut start = Files::new();
        read_files(dir.path(), dir.path(), &mut start);
        let steps = trace::record(|| here.save(new).unwrap());
        let base = fs::canonicalize(dir.path()).unwrap();
        let local = |p: &Path| {
            let p = p.strip_prefix(&base).or(p.strip_prefix(dir.path())).unwrap();
            // A folder itself is "", whose files have it as their parent.
            p.to_path_buf()
        };
        let steps: Vec<Op> = steps
            .iter()
            .map(|op| match op {
                Op::Write(p, b) => Op::Write(local(p), b.clone()),
                Op::Sync(p) => Op::Sync(local(p)),
                Op::Rename(a, b) => Op::Rename(local(a), local(b)),
                Op::SyncDir(d) => Op::SyncDir(local(d)),
                Op::Remove(p) => Op::Remove(local(p)),
            })
            .filter(|op| waits || !matches!(op, Op::Sync(_) | Op::SyncDir(_)))
            .collect();
        assert!(steps.len() >= 4, "{steps:?}");
        let mut found = Vec::new();
        for cut in 0..=steps.len() {
            for files in after_cut(&start, &steps[..cut]) {
                let dir = tempfile::tempdir().unwrap();
                for (name, bytes) in &files {
                    let path = dir.path().join(name);
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    fs::write(path, bytes).unwrap();
                }
                let (data, _) = store(dir.path()).load();
                found.push(data.tasks.iter().map(|t| t.title.clone()).collect());
            }
        }
        found
    }

    #[test]
    fn a_power_cut_at_any_step_of_a_save_loses_nothing() {
        let (old, new) = (with(&["Old"]), with(&["Old", "New"]));
        let found = cut_everywhere(Some(&old), &new, true);
        assert!(found.len() > 40);
        assert!(found.iter().all(|t| t == &["Old"] || t == &["Old", "New"]), "{found:?}");
        assert_eq!(found[0], ["Old"]);
        assert_eq!(found.last().unwrap(), &["Old", "New"]);
        // The very first save has nothing older to fall back on.
        let found = cut_everywhere(None, &new, true);
        assert!(found.iter().all(|t| t.is_empty() || t == &["Old", "New"]));
        assert_eq!(found.last().unwrap(), &["Old", "New"]);
    }

    #[test]
    fn the_power_cut_test_notices_a_save_that_does_not_wait() {
        // Without waiting for the disk the first save can be lost even when
        // it was reported as done.
        let found = cut_everywhere(None, &with(&["New"]), false);
        assert!(found[found.len() - 9..].iter().any(|t| t.is_empty()));
    }
}
