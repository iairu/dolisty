//! App lock and the weekly review for the phone apps, with the same rules
//! as the desktop (`dolisty::core::lock`, `dolisty::core::review`).
//!
//! App lock: the data file is encrypted with a key made from the passcode.
//! The phone apps keep the passcode in the system's keychain (Keychain on
//! iPhone, a Keystore key on Android) so reminders and widgets can open the
//! data, and ask for the passcode, Face ID or a fingerprint before showing
//! the screens.

use super::*;
use dolisty::core::lock;
use dolisty::core::review::{self, Kind, DAYS};

/// Whether the data file in `dir` is locked with a passcode.
#[uniffi::export]
pub fn data_locked(dir: String) -> bool {
    Store::new(PathBuf::from(dir)).file_locked()
}

/// Open a locked data file with its passcode. `None`: the passcode is wrong.
#[uniffi::export]
pub fn open_locked(
    dir: String,
    device_name: String,
    discovery: bool,
    passcode: String,
) -> Option<Arc<Dolisty>> {
    let mut store = Store::new(PathBuf::from(dir));
    if !store.unlock(&passcode) {
        return None;
    }
    Some(Dolisty::open_store(store, device_name, discovery))
}

/// A project as the review's projects step shows it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ReviewProject {
    pub id: String,
    pub name: String,
    pub color: String,
    pub open: u32,
    pub overdue: u32,
    /// The next step's title; `None`: the project has no next step.
    pub next: Option<String>,
}

/// One step of the weekly review.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ReviewStep {
    /// `inbox`, `done`, `overdue`, `upcoming`, `projects`, `someday`, `finish`.
    pub id: String,
    pub title: String,
    pub hint: String,
    /// What to show when the step holds nothing.
    pub empty: String,
    /// The step's tasks, each with its subtasks under it.
    pub tasks: Vec<TaskRow>,
    pub projects: Vec<ReviewProject>,
    /// Top-level tasks or projects in it.
    pub count: u32,
}

/// The weekly review as it stands today.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ReviewInfo {
    /// Its day has come and it is not done yet.
    pub due: bool,
    /// "Last done Monday" or "Not done yet."
    pub last_done: String,
    /// 0 = Sunday … 6 = Saturday.
    pub review_day: u8,
    /// The seven day names, Sunday first, for picking the review day.
    pub day_names: Vec<String>,
    pub steps: Vec<ReviewStep>,
}

#[uniffi::export]
impl Dolisty {
    // -- App lock -----------------------------------------------------------

    /// The data file is locked with a passcode.
    pub fn lock_enabled(&self) -> bool {
        self.lock().store.is_locked()
    }

    /// Whether a passcode is the one the data is locked with.
    pub fn check_passcode(&self, passcode: String) -> bool {
        self.lock().store.check_passcode(&passcode)
    }

    /// Turn the lock on (`current` empty), change its passcode, or turn it
    /// off (`passcode` = `None`). Returns what went wrong, or `None` when it
    /// is done.
    pub fn set_passcode(&self, current: Option<String>, passcode: Option<String>) -> Option<String> {
        let mut s = self.lock();
        if s.store.is_locked() && !s.store.check_passcode(current.as_deref().unwrap_or("")) {
            return Some(text("That is not the passcode.").into());
        }
        if let Some(code) = &passcode {
            if !lock::valid_passcode(code) {
                return Some(tf!(
                    "A passcode needs at least {n} characters.",
                    n = lock::MIN_LEN
                ));
            }
        }
        let s = &mut *s;
        s.store
            .set_passcode(passcode.as_deref(), &s.data)
            .err()
            .map(|e| tf!("Could not save: {error}", error = e))
    }

    /// Minutes in the background before the passcode is asked for again.
    pub fn lock_after_minutes(&self) -> u32 {
        self.lock().data.settings.lock_after_minutes
    }

    pub fn set_lock_after_minutes(&self, minutes: u32) {
        let mut s = self.lock();
        s.data.settings.lock_after_minutes = minutes;
        s.commit();
    }

    /// The choices for [`Self::set_lock_after_minutes`].
    pub fn lock_after_choices(&self) -> Vec<u32> {
        lock::LOCK_AFTER.to_vec()
    }

    // -- Weekly review ------------------------------------------------------

    pub fn review(&self) -> ReviewInfo {
        let s = self.lock();
        let today = ops::today();
        let steps = review::steps(&s.data, today)
            .into_iter()
            .map(|step| {
                let mut tasks = Vec::new();
                let mut seen = HashSet::new();
                let show_done = step.kind == Kind::Done;
                for id in &step.tasks {
                    if let Some(t) = s.data.task(id) {
                        s.rows_with_children(t, 0, None, today, show_done, &mut tasks, &mut seen);
                    }
                }
                ReviewStep {
                    id: step.kind.id().into(),
                    title: text(step.kind.title()).into(),
                    hint: text(step.kind.hint()).into(),
                    empty: text(step.kind.empty()).into(),
                    count: step.count() as u32,
                    tasks,
                    projects: step
                        .projects
                        .iter()
                        .map(|p| ReviewProject {
                            id: p.id.clone(),
                            name: p.name.clone(),
                            color: p.color.clone(),
                            open: p.open as u32,
                            overdue: p.overdue as u32,
                            next: p.next.clone(),
                        })
                        .collect(),
                }
            })
            .collect();
        ReviewInfo {
            due: review::due(&s.data, today),
            last_done: match review::last(&s.data) {
                Some(day) => tf!("Last done {date}.", date = ops::day_label(day, today)),
                None => text("Not done yet.").into(),
            },
            review_day: s.data.settings.review_day.min(6),
            day_names: DAYS.iter().map(|d| text(d).to_string()).collect(),
            steps,
        }
    }

    /// The weekly review's day has come and it is not done yet.
    pub fn review_due(&self) -> bool {
        review::due(&self.lock().data, ops::today())
    }

    pub fn set_review_day(&self, day: u8) {
        let mut s = self.lock();
        s.data.settings.review_day = day.min(6);
        s.data.settings.updated_at = Some(chrono::Utc::now());
        s.commit();
    }

    /// Mark the week reviewed. Returns the line to show.
    pub fn finish_review(&self) -> String {
        let mut s = self.lock();
        review::finish(&mut s.data, ops::today());
        s.commit();
        let day = DAYS[usize::from(s.data.settings.review_day.min(6))];
        tf!("Week reviewed. The next review is on {day}.", day = text(day))
    }
}
