//! Notices when the window hangs. A second thread looks at it four times a
//! second; when one frame takes more than a second, a report says which part
//! of Dolisty took so long. Waiting for a file dialog does not count.

use crate::crash;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// A frame that takes longer than this is a freeze.
const LONG: Duration = Duration::from_millis(1000);
/// The driver may wait for the screen (a window that is covered, a monitor
/// that wakes up), so it gets longer.
const LONG_FOR_DRIVER: Duration = Duration::from_millis(4000);
/// Still frozen after this: write it down now, in case Dolisty is closed
/// by force.
const VERY_LONG: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_millis(250);

/// Odd while the window's thread works on a frame. One count per frame, so
/// two looks can tell whether it is still the same one.
static FRAME: AtomicU64 = AtomicU64::new(0);
static WAITING: AtomicU32 = AtomicU32::new(0);

/// The window's thread starts on a frame.
pub fn frame_begins() {
    let n = FRAME.load(Ordering::Relaxed);
    FRAME.store((n | 1) + if n & 1 == 1 { 2 } else { 0 }, Ordering::Release);
}

/// The frame is done.
pub fn frame_ends() {
    let n = FRAME.load(Ordering::Relaxed);
    if n & 1 == 1 {
        FRAME.store(n + 1, Ordering::Release);
    }
}

/// Until it is dropped, the window waits for the person (a file dialog).
struct Waiting(());

fn waiting() -> Waiting {
    WAITING.fetch_add(1, Ordering::Relaxed);
    Waiting(())
}

impl Drop for Waiting {
    fn drop(&mut self) {
        WAITING.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A file dialog. The time until the person has chosen is no freeze.
pub fn file_dialog() -> FileDialog {
    FileDialog(rfd::FileDialog::new())
}

/// `rfd::FileDialog`, whose time on screen does not count.
pub struct FileDialog(rfd::FileDialog);

impl FileDialog {
    pub fn add_filter(self, name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        FileDialog(self.0.add_filter(name, extensions))
    }
    pub fn set_file_name(self, name: impl Into<String>) -> Self {
        FileDialog(self.0.set_file_name(name))
    }
    pub fn set_title(self, title: impl Into<String>) -> Self {
        FileDialog(self.0.set_title(title))
    }
    pub fn pick_file(self) -> Option<std::path::PathBuf> {
        let _waiting = waiting();
        self.0.pick_file()
    }
    pub fn pick_files(self) -> Option<Vec<std::path::PathBuf>> {
        let _waiting = waiting();
        self.0.pick_files()
    }
    pub fn pick_folder(self) -> Option<std::path::PathBuf> {
        let _waiting = waiting();
        self.0.pick_folder()
    }
    pub fn save_file(self) -> Option<std::path::PathBuf> {
        let _waiting = waiting();
        self.0.save_file()
    }
}

/// What one look at the window shows.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    frame: u64,
    /// In a frame, or in the driver after it.
    busy: bool,
    driver: bool,
    waiting: bool,
    doing: String,
}

/// A freeze that is going on or over.
#[derive(Clone, Debug, PartialEq)]
struct Freeze {
    lasted: Duration,
    /// Parts and how many looks found the window there.
    seen: Vec<(String, u32)>,
}

impl Freeze {
    /// The part it was in most.
    fn part(&self) -> &str {
        self.seen
            .iter()
            .max_by_key(|(_, n)| *n)
            .map_or("", |(part, _)| part)
    }

    fn body(&self, over: bool) -> String {
        let looks: u32 = self.seen.iter().map(|(_, n)| n).sum();
        let mut text = format!(
            "Doing: {}\nError: the window did not answer for {:.1} s{}\n\nLooks at the window, {looks} in all:\n",
            self.part(),
            self.lasted.as_secs_f32(),
            if over { "" } else { " and longer" },
        );
        for (part, n) in &self.seen {
            text.push_str(&format!("  {n} x {part}\n"));
        }
        text
    }
}

#[derive(Debug, PartialEq)]
enum Found {
    Nothing,
    /// Frozen for very long, and still going on.
    StillFrozen(Freeze),
    Over(Freeze),
}

#[derive(Default)]
struct Watch {
    last: Option<(Look, Instant)>,
    since: Option<Instant>,
    seen: Vec<(String, u32)>,
    long_for: Option<Duration>,
    told: bool,
}

impl Watch {
    fn look(&mut self, look: Look, now: Instant) -> Found {
        let before = self.last.replace((look.clone(), now));
        let same = before.as_ref().is_some_and(|(b, at)| {
            b.frame == look.frame
                && b.busy
                && look.busy
                && !look.waiting
                && !b.waiting
                // This thread did not get to run either: the computer slept
                // or is overloaded.
                && now.duration_since(*at) < LONG
        });
        if same {
            let since = *self
                .since
                .get_or_insert(before.map_or(now, |(_, at)| at));
            match self.seen.iter_mut().find(|(d, _)| *d == look.doing) {
                Some((_, n)) => *n += 1,
                None => self.seen.push((look.doing, 1)),
            }
            let lasted = now.duration_since(since);
            let limit = if look.driver { LONG_FOR_DRIVER } else { LONG };
            if lasted >= limit {
                self.long_for = Some(lasted);
            }
            if lasted >= VERY_LONG && !self.told {
                self.told = true;
                return Found::StillFrozen(Freeze {
                    lasted,
                    seen: self.seen.clone(),
                });
            }
            return Found::Nothing;
        }
        self.since = None;
        self.told = false;
        let seen = std::mem::take(&mut self.seen);
        match self.long_for.take() {
            Some(lasted) => Found::Over(Freeze { lasted, seen }),
            None => Found::Nothing,
        }
    }
}

/// Watch the window from now on.
pub fn watch() {
    let _ = std::thread::Builder::new()
        .name("dolisty-freeze".into())
        .spawn(|| {
            let mut watch = Watch::default();
            let mut early: Option<std::path::PathBuf> = None;
            loop {
                std::thread::sleep(LOOK);
                let frame = FRAME.load(Ordering::Acquire);
                let driver = eframe::graphics::at_work();
                let look = Look {
                    frame,
                    busy: frame & 1 == 1 || driver,
                    driver,
                    // The first frames read fonts and tasks from the disk.
                    waiting: WAITING.load(Ordering::Relaxed) > 0
                        || crate::relaunch::uptime() < crate::relaunch::STARTED_WELL,
                    doing: if driver {
                        "Graphics driver".into()
                    } else {
                        crash::chain()
                    },
                };
                match watch.look(look, Instant::now()) {
                    Found::Nothing => {}
                    Found::StillFrozen(freeze) => {
                        let place = format!("{} (long)", freeze.part());
                        early = crash::write(crash::FREEZE, &place, &freeze.body(false), true);
                    }
                    Found::Over(freeze) => {
                        // It came back, so there is nothing to tell at the
                        // next start.
                        if let Some(file) = early.take() {
                            crash::set_unread(&crash::dir(), None);
                            let _ = std::fs::remove_file(file);
                        }
                        crash::write(crash::FREEZE, freeze.part(), &freeze.body(true), false);
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look(frame: u64, doing: &str) -> Look {
        Look {
            frame,
            busy: frame & 1 == 1,
            driver: false,
            waiting: false,
            doing: doing.into(),
        }
    }

    /// Look every 250 ms for as long as `looks` has something to see.
    fn run(looks: impl IntoIterator<Item = Look>) -> Vec<Found> {
        let mut watch = Watch::default();
        let start = Instant::now();
        looks
            .into_iter()
            .enumerate()
            .map(|(i, l)| watch.look(l, start + LOOK * i as u32))
            .filter(|f| *f != Found::Nothing)
            .collect()
    }

    #[test]
    fn a_long_frame_is_found_with_the_part_it_was_in() {
        let mut looks = vec![look(1, "Search"); 3];
        looks.extend(vec![look(1, "Calendar"); 5]);
        looks.push(look(2, ""));
        let found = run(looks);
        let [Found::Over(freeze)] = found.as_slice() else {
            panic!("{found:?}")
        };
        assert_eq!(freeze.part(), "Calendar");
        assert!(freeze.lasted >= LONG);
        assert!(freeze.body(true).contains("5 x Calendar"));
    }

    #[test]
    fn busy_but_answering_is_no_freeze() {
        assert_eq!(run((0..40).map(|i| look(i * 2 + 1, "Board"))), []);
        assert_eq!(run(vec![look(2, ""); 40]), []);
    }

    #[test]
    fn waiting_for_the_person_is_no_freeze() {
        let mut l = look(1, "Import");
        l.waiting = true;
        assert_eq!(run(vec![l; 40]), []);
    }

    #[test]
    fn the_driver_gets_more_time() {
        let mut l = look(1, "Graphics driver");
        l.driver = true;
        let mut looks = vec![l; 8];
        looks.push(look(2, ""));
        assert_eq!(run(looks), []);
    }

    #[test]
    fn a_freeze_without_end_is_told_while_it_lasts() {
        let found = run(vec![look(1, "Sync"); 60]);
        assert!(matches!(found.as_slice(), [Found::StillFrozen(_)]));
    }

    #[test]
    fn a_computer_that_slept_did_not_freeze() {
        let mut watch = Watch::default();
        let start = Instant::now();
        watch.look(look(1, "Board"), start);
        watch.look(look(1, "Board"), start + LOOK);
        let after = start + Duration::from_secs(3600);
        assert_eq!(watch.look(look(1, "Board"), after), Found::Nothing);
        assert_eq!(watch.look(look(2, ""), after + LOOK), Found::Nothing);
    }

    #[test]
    fn frames_are_counted() {
        frame_begins();
        let a = FRAME.load(Ordering::Relaxed);
        frame_begins();
        let b = FRAME.load(Ordering::Relaxed);
        assert!(a & 1 == 1 && b & 1 == 1 && a != b);
        frame_ends();
        assert_eq!(FRAME.load(Ordering::Relaxed) & 1, 0);
        frame_ends();
        assert_eq!(FRAME.load(Ordering::Relaxed) & 1, 0);
    }
}
