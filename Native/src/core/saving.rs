//! Saving on a thread of its own, so that a slow disk or folder never holds
//! up the window. The window hands over a copy of the data; while one save
//! is being written only the newest one after it waits.

use super::ics;
use super::model::AppData;
use super::safe_write;
use super::store::Store;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime};

/// One save, with all it takes.
pub struct Job {
    pub store: Store,
    pub data: AppData,
    /// The undo steps that go with this data (see `core::undofile`).
    pub undo: Vec<u8>,
    /// When the file was last changed, as far as the window knows. A file
    /// changed since then by another program is not written over.
    pub seen: Option<SystemTime>,
    /// Where the .ics copy goes, if there is one.
    pub ics: Option<PathBuf>,
}

/// How a save went.
#[derive(Debug)]
pub enum Saved {
    /// Written, and the time the file has now.
    Done(Option<SystemTime>),
    /// Another program changed the file: take that in first.
    ChangedOutside,
    Failed(String),
    /// The data is saved, but not the .ics copy.
    NoCalendar { path: PathBuf, error: String },
}

type Wake = Box<dyn Fn() + Send>;

#[derive(Default)]
struct State {
    waiting: Option<Box<Job>>,
    writing: bool,
    results: Vec<Saved>,
    wake: Option<Wake>,
    started: bool,
    /// The window is gone: finish what waits and end.
    ended: bool,
    /// What the thread itself wrote last: the file's time and .ics text.
    wrote: Option<SystemTime>,
    ics: Option<(PathBuf, String)>,
}

type Shared = Arc<(Mutex<State>, Condvar)>;

/// Hands saves to the thread, which starts with the first one.
#[derive(Default)]
pub struct Saver {
    shared: Shared,
}

fn lock(shared: &Shared) -> MutexGuard<'_, State> {
    shared.0.lock().unwrap_or_else(|e| e.into_inner())
}

impl Saver {
    /// Save this next. It takes the place of one that still waits.
    pub fn save(&self, job: Job) {
        let mut state = lock(&self.shared);
        state.waiting = Some(Box::new(job));
        if !state.started {
            let shared = self.shared.clone();
            state.started = std::thread::Builder::new()
                .name("dolisty-save".into())
                .spawn(move || work(&shared))
                .is_ok();
        }
        if !state.started {
            // No thread to be had: here, then.
            drop(state);
            step(&self.shared);
            return;
        }
        self.shared.1.notify_all();
    }

    /// Called after each save, to have the window look at how it went.
    pub fn on_saved(&self, wake: impl Fn() + Send + 'static) {
        let mut state = lock(&self.shared);
        if state.wake.is_none() {
            state.wake = Some(Box::new(wake));
        }
    }

    /// Whether a save waits, is being written, or was not looked at yet.
    pub fn busy(&self) -> bool {
        let state = lock(&self.shared);
        state.writing || state.waiting.is_some() || !state.results.is_empty()
    }

    /// How the saves since the last call went, in order.
    pub fn results(&self) -> Vec<Saved> {
        std::mem::take(&mut lock(&self.shared).results)
    }

    /// Wait until everything handed over is written. False when that took
    /// longer than `limit`.
    pub fn wait(&self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        let mut state = lock(&self.shared);
        while state.writing || state.waiting.is_some() {
            let Some(left) = end.checked_duration_since(Instant::now()) else {
                return false;
            };
            state = match self.shared.1.wait_timeout(state, left) {
                Ok((state, _)) => state,
                Err(e) => e.into_inner().0,
            };
        }
        true
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        lock(&self.shared).ended = true;
        self.shared.1.notify_all();
    }
}

fn work(shared: &Shared) {
    loop {
        {
            let mut state = lock(shared);
            while state.waiting.is_none() {
                if state.ended {
                    return;
                }
                state = shared.1.wait(state).unwrap_or_else(|e| e.into_inner());
            }
        }
        step(shared);
    }
}

/// Write the save that waits.
fn step(shared: &Shared) {
    let (job, wrote, last_ics) = {
        let mut state = lock(shared);
        let Some(job) = state.waiting.take() else {
            return;
        };
        state.writing = true;
        (job, state.wrote, state.ics.take())
    };
    // A bug in here must not leave the window waiting for ever.
    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        write(&job, wrote, last_ics)
    }));
    let mut state = lock(shared);
    state.writing = false;
    match done {
        Ok((results, ics)) => {
            for r in &results {
                if let Saved::Done(at) = r {
                    state.wrote = *at;
                }
            }
            state.ics = ics;
            state.results.extend(results);
        }
        Err(_) => state.results.push(Saved::Failed("internal error".into())),
    }
    if let Some(wake) = &state.wake {
        wake();
    }
    drop(state);
    shared.1.notify_all();
}

type Ics = Option<(PathBuf, String)>;

fn write(job: &Job, wrote: Option<SystemTime>, last_ics: Ics) -> (Vec<Saved>, Ics) {
    let now = modified(&job.store);
    if job.seen.is_some() && now.is_some() && now != job.seen && now != wrote {
        return (vec![Saved::ChangedOutside], last_ics);
    }
    if let Err(e) = job.store.save(&job.data) {
        return (vec![Saved::Failed(e.to_string())], last_ics);
    }
    job.store.write_history(&job.undo);
    let mut results = vec![Saved::Done(modified(&job.store))];
    let Some(path) = &job.ics else {
        return (results, None);
    };
    let copy = Some((path.clone(), ics::export(&job.data)));
    if copy != last_ics {
        if let Some((path, text)) = &copy {
            if let Err(e) = safe_write::write_export(path, text.as_bytes()) {
                results.push(Saved::NoCalendar {
                    path: path.clone(),
                    error: e.to_string(),
                });
            }
        }
    }
    (results, copy)
}

/// When the data file was last changed.
pub fn modified(store: &Store) -> Option<SystemTime> {
    std::fs::metadata(store.file())
        .and_then(|m| m.modified())
        .ok()
}

// ---------------------------------------------------------------- closing

/// Held from before the window goes until its last changes are saved, so
/// that a Dolisty started meanwhile does not read the file too early. The
/// system lets go of it when the program ends, however it ends.
pub struct Closing(#[allow(dead_code)] File);

fn closing_file(dir: &Path) -> PathBuf {
    dir.join(".closing")
}

impl Closing {
    pub fn begin(dir: &Path) -> Option<Closing> {
        let file = File::create(closing_file(dir)).ok()?;
        file.try_lock().ok()?;
        Some(Closing(file))
    }
}

/// Wait while another Dolisty saves its last changes, at most for `limit`.
pub fn wait_for_closing(dir: &Path, limit: Duration) {
    let Ok(file) = File::open(closing_file(dir)) else {
        return;
    };
    let start = Instant::now();
    while matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock))
        && start.elapsed() < limit
    {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// How long the last changes may take when the window is closed.
pub const LAST_SAVE: Duration = Duration::from_secs(20);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Task;

    fn with(titles: &[&str]) -> AppData {
        AppData {
            tasks: titles.iter().map(|t| Task::new(t)).collect(),
            ..AppData::default()
        }
    }

    fn job(dir: &Path, titles: &[&str]) -> Job {
        Job {
            store: Store::new(dir.to_path_buf()),
            data: with(titles),
            undo: Vec::new(),
            seen: None,
            ics: None,
        }
    }

    fn saved(dir: &Path) -> Vec<String> {
        let (data, note) = Store::new(dir.to_path_buf()).load();
        assert_eq!(note, None);
        data.tasks.into_iter().map(|t| t.title).collect()
    }

    const LONG: Duration = Duration::from_secs(30);

    #[test]
    fn only_the_newest_waiting_save_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let saver = Saver::default();
        // As if a save were being written to a slow disk.
        lock(&saver.shared).writing = true;
        lock(&saver.shared).started = true;
        for n in 1..=50 {
            saver.save(job(dir.path(), &[&format!("Save {n}")]));
        }
        assert!(saver.busy());
        assert!(!saver.wait(Duration::from_millis(20)));
        assert!(!dir.path().join("data.json").exists());
        step(&saver.shared);
        assert!(saver.wait(LONG));
        assert_eq!(saved(dir.path()), ["Save 50"]);
        assert_eq!(saver.results().len(), 1);
        assert!(!saver.busy());
    }

    #[test]
    fn a_change_from_outside_is_not_written_over() {
        let dir = tempfile::tempdir().unwrap();
        let saver = Saver::default();
        let store = Store::new(dir.path().to_path_buf());
        store.save(&with(&["Start"])).unwrap();
        let seen = modified(&store);
        // Two saves of ours: the second knows only the time before the first.
        for title in ["One", "Two"] {
            saver.save(Job {
                seen,
                ..job(dir.path(), &[title])
            });
            assert!(saver.wait(LONG));
            assert!(matches!(saver.results()[..], [Saved::Done(Some(_))]));
        }
        std::thread::sleep(Duration::from_millis(20));
        store.save(&with(&["From the command line"])).unwrap();
        saver.save(Job {
            seen,
            ..job(dir.path(), &["Three"])
        });
        assert!(saver.wait(LONG));
        assert!(matches!(saver.results()[..], [Saved::ChangedOutside]));
        assert_eq!(saved(dir.path()), ["From the command line"]);
    }

    #[test]
    fn writes_the_calendar_copy_when_it_changed_and_says_when_it_cannot() {
        let dir = tempfile::tempdir().unwrap();
        let saver = Saver::default();
        let ics = dir.path().join("tasks.ics");
        let mut data = with(&["Dentist"]);
        data.tasks[0].due_date = chrono::NaiveDate::from_ymd_opt(2027, 1, 4);
        let send = |data: &AppData, ics: &Path| {
            saver.save(Job {
                data: data.clone(),
                ics: Some(ics.into()),
                ..job(dir.path(), &[])
            });
            assert!(saver.wait(LONG));
            saver.results()
        };
        assert_eq!(send(&data, &ics).len(), 1);
        assert!(std::fs::read_to_string(&ics).unwrap().contains("Dentist"));
        // Not written again while nothing in it changed.
        std::fs::write(&ics, "theirs").unwrap();
        send(&data, &ics);
        assert_eq!(std::fs::read_to_string(&ics).unwrap(), "theirs");
        let results = send(&data, &dir.path().join("gone/tasks.ics"));
        assert!(matches!(results[..], [Saved::Done(_), Saved::NoCalendar { .. }]));
    }

    #[test]
    fn a_closed_window_still_saves_what_waits() {
        let dir = tempfile::tempdir().unwrap();
        let saver = Saver::default();
        let shared = saver.shared.clone();
        saver.save(job(dir.path(), &["Last words"]));
        drop(saver);
        let start = Instant::now();
        while lock(&shared).results.is_empty() && start.elapsed() < LONG {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(saved(dir.path()), ["Last words"]);
    }

    #[test]
    fn a_second_dolisty_waits_for_the_first_to_finish() {
        let dir = tempfile::tempdir().unwrap();
        wait_for_closing(dir.path(), LONG);
        let first = Closing::begin(dir.path()).unwrap();
        let start = Instant::now();
        wait_for_closing(dir.path(), Duration::from_millis(200));
        assert!(start.elapsed() >= Duration::from_millis(200));
        let end = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            drop(first);
        });
        wait_for_closing(dir.path(), LONG);
        assert!(start.elapsed() < LONG);
        end.join().unwrap();
    }
}
