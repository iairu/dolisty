//! Opening Dolisty again by itself: after the graphics driver was reset,
//! after a hard crash, and between a safe and a normal start. The new
//! Dolisty waits until the old one is gone and shows the same page.

use crate::core::store;
use crate::graphics::Drawing;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// `dolisty --safe`: without sync, calendars, email and webhooks, and
/// without the graphics card.
pub const SAFE_ARG: &str = "--safe";
/// How a new Dolisty learns which one it follows (not for people).
const FOLLOWS_ARG: &str = "--restarted=";

/// A window that has been up this long has started well.
pub const STARTED_WELL: Duration = Duration::from_secs(5);
/// After a crash Dolisty opens again once; a crash this soon after that
/// leaves it closed.
const ONCE_WITHIN: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The graphics driver was reset.
    Graphics,
    /// A crash.
    Crash,
    /// The person asked (from a safe start to a normal one).
    Asked,
    /// The person asked for a safe start.
    AskedSafe,
}

impl Why {
    const ALL: [(Why, &'static str); 4] = [
        (Why::Graphics, "graphics"),
        (Why::Crash, "crash"),
        (Why::Asked, "asked"),
        (Why::AskedSafe, "asked-safe"),
    ];
    fn id(self) -> &'static str {
        Why::ALL
            .iter()
            .find(|(w, _)| *w == self)
            .map_or("asked", |(_, id)| id)
    }
}

/// The Dolisty this one took over from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follows {
    pub why: Why,
    pub pid: u32,
    /// How many times in a row it happened, each soon after the last.
    pub times: u32,
}

/// What the command line says about how to start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub drawing: Drawing,
    pub safe: bool,
    pub follows: Option<Follows>,
}

impl Launch {
    /// Take the arguments about starting out of `args`, leaving the rest.
    /// Also gives what to tell about an argument that makes no sense.
    pub fn take(args: &mut Vec<String>) -> (Launch, Option<String>) {
        let mut launch = Launch::default();
        let mut trouble = None;
        let mut rest = Vec::new();
        let mut given = std::mem::take(args).into_iter();
        while let Some(arg) = given.next() {
            // What follows a command (a task's text) belongs to it.
            if !arg.starts_with("--") {
                rest.push(arg);
                rest.extend(given);
                break;
            }
            let value = if arg == crate::graphics::ARG {
                Some(given.next().unwrap_or_default())
            } else {
                arg.strip_prefix(crate::graphics::ARG)
                    .and_then(|v| v.strip_prefix('='))
                    .map(str::to_string)
            };
            if let Some(value) = value {
                match Drawing::from_id(&value) {
                    Some(drawing) => launch.drawing = drawing,
                    None => {
                        trouble = Some(format!(
                            "{} takes opengl, directx or software, not \"{value}\".",
                            crate::graphics::ARG
                        ))
                    }
                }
            } else if arg == SAFE_ARG {
                launch.safe = true;
            } else if let Some(follows) = arg.strip_prefix(FOLLOWS_ARG) {
                launch.follows = Follows::parse(follows);
            } else {
                rest.push(arg);
            }
        }
        if launch.safe && launch.drawing == Drawing::Auto {
            launch.drawing = Drawing::Software;
        }
        *args = rest;
        (launch, trouble)
    }

    /// The arguments for the Dolisty that takes over from this one.
    pub fn next_args(&self, why: Why) -> Vec<String> {
        let soon = uptime() < Duration::from_secs(60);
        let times = match self.follows {
            Some(f) if f.why == why && soon => f.times + 1,
            _ => 1,
        };
        let mut next = *self;
        match why {
            Why::Asked => next = Launch::default(),
            Why::AskedSafe => {
                next.safe = true;
                next.drawing = Drawing::Software;
            }
            Why::Graphics | Why::Crash => {}
        }
        // A driver that keeps failing is left alone.
        if why == Why::Graphics && times >= 3 {
            next.drawing = Drawing::Software;
        }
        let mut args = Vec::new();
        if next.drawing != Drawing::Auto {
            args.push(format!("{}={}", crate::graphics::ARG, next.drawing.id()));
        }
        if next.safe {
            args.push(SAFE_ARG.into());
        }
        args.push(format!(
            "{FOLLOWS_ARG}{}:{}:{times}",
            why.id(),
            std::process::id()
        ));
        args
    }

    /// Whether to open again after a crash now: a window that was up, and
    /// not twice in a short time.
    pub fn may_follow_crash(&self) -> bool {
        self.crash_wait() <= uptime()
    }

    /// How long after the start a crash opens Dolisty again.
    pub fn crash_wait(&self) -> Duration {
        match self.follows {
            Some(f) if f.why == Why::Crash => ONCE_WITHIN,
            _ => STARTED_WELL,
        }
    }
}

impl Follows {
    fn parse(text: &str) -> Option<Follows> {
        let mut parts = text.split(':');
        let id = parts.next()?;
        let why = Why::ALL.iter().find(|(_, i)| *i == id)?.0;
        let pid = parts.next()?.parse().ok()?;
        let times = parts.next().and_then(|n| n.parse().ok()).unwrap_or(1);
        Some(Follows { why, pid, times })
    }

    /// Wait until the old Dolisty has closed, so this one is not taken for
    /// a second copy of it.
    pub fn wait_for_it(&self) {
        #[cfg(unix)]
        {
            // The old one started this one: when it ends, this process gets
            // another parent.
            let end = Instant::now() + Duration::from_secs(20);
            // SAFETY: getppid has no preconditions.
            while unsafe { libc::getppid() } as u32 == self.pid && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(20));
            }
            // After a crash that can be a moment before its last threads
            // are gone, and with them the socket it listened on. Asked in
            // that moment, it would pass for a Dolisty that is running, and
            // this one would close again.
            let end = Instant::now() + Duration::from_secs(2);
            while crate::links::answers() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        #[cfg(windows)]
        // SAFETY: plain Win32 calls; the handle is closed again.
        unsafe {
            use windows_sys::Win32::Foundation::CloseHandle;
            use windows_sys::Win32::System::Threading::{
                OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
            };
            let old = OpenProcess(PROCESS_SYNCHRONIZE, 0, self.pid);
            if !old.is_null() {
                WaitForSingleObject(old, 20_000);
                CloseHandle(old);
            }
        }
    }
}

static ASKED: OnceLock<Why> = OnceLock::new();

/// Open again once the window has closed.
pub fn ask(why: Why) {
    let _ = ASKED.set(why);
}

pub fn asked() -> Option<Why> {
    ASKED.get().copied()
}

static BEGAN: OnceLock<Instant> = OnceLock::new();

/// Note when this Dolisty started.
pub fn begin() {
    BEGAN.get_or_init(Instant::now);
}

/// How long this Dolisty has been running.
pub fn uptime() -> Duration {
    BEGAN.get().map(Instant::elapsed).unwrap_or_default()
}

/// The program to start for a new Dolisty: the AppImage rather than the
/// file inside it, which goes away with the old one.
pub fn program() -> Option<PathBuf> {
    if let Some(image) = std::env::var_os("APPIMAGE").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(image));
    }
    let exe = std::env::current_exe().ok()?;
    // Linux names a program whose file was replaced by an update like this.
    let text = exe.to_string_lossy();
    Some(match text.strip_suffix(" (deleted)") {
        Some(path) if !exe.exists() => PathBuf::from(path),
        _ => exe.clone(),
    })
}

/// Start the Dolisty that takes over. The caller closes this one right after.
pub fn again(launch: &Launch, why: Why) -> bool {
    program().is_some_and(|p| Command::new(p).args(launch.next_args(why)).spawn().is_ok())
}

/// Where the window was, for the Dolisty that takes over. No text of the
/// person's own: ids and names of pages only.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Place {
    pub page: String,
    pub view: String,
    pub mode: String,
    pub task: Option<String>,
    /// Closed into the tray.
    pub hidden: bool,
}

fn place_file() -> PathBuf {
    store::data_dir().join("reopen.json")
}

pub fn keep_place(place: &Place) {
    if let Ok(text) = serde_json::to_string(place) {
        let _ = std::fs::write(place_file(), text);
    }
}

/// The place the old Dolisty left, once.
pub fn take_place() -> Option<Place> {
    let text = std::fs::read_to_string(place_file()).ok()?;
    let _ = std::fs::remove_file(place_file());
    serde_json::from_str(&text).ok()
}

fn start_file() -> PathBuf {
    store::data_dir().join("starting")
}

/// Note that a start is under way. True when the last one never got as far
/// as a working window.
pub fn starting() -> bool {
    let failed = start_file().exists();
    let _ = std::fs::create_dir_all(store::data_dir());
    let _ = std::fs::write(start_file(), env!("CARGO_PKG_VERSION"));
    failed
}

/// The window works, or Dolisty closed as it should.
pub fn started() {
    let _ = std::fs::remove_file(start_file());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(args: &[&str]) -> (Launch, Vec<String>, Option<String>) {
        let mut args = args.iter().map(|a| a.to_string()).collect();
        let (launch, trouble) = Launch::take(&mut args);
        (launch, args, trouble)
    }

    #[test]
    fn arguments_about_starting_are_taken_out() {
        let (l, rest, _) = take(&["--graphics=software", "--quick-add"]);
        assert_eq!(l.drawing, Drawing::Software);
        assert_eq!(rest, ["--quick-add"]);
        let (l, rest, _) = take(&["--graphics", "opengl", "dolisty:add?title=a"]);
        assert_eq!(l.drawing, Drawing::OpenGl);
        assert_eq!(rest, ["dolisty:add?title=a"]);
        let (l, _, trouble) = take(&["--graphics=vulkan"]);
        assert_eq!(l.drawing, Drawing::Auto);
        assert!(trouble.unwrap().contains("vulkan"));
        // The text of a new task is left as it is.
        let (l, rest, _) = take(&["add", "try", "--graphics=software", "--safe"]);
        assert_eq!(l, Launch::default());
        assert_eq!(rest.len(), 4);
    }

    #[test]
    fn a_safe_start_draws_without_the_card_unless_told_otherwise() {
        assert_eq!(take(&["--safe"]).0.drawing, Drawing::Software);
        let both = take(&["--safe", "--graphics=opengl"]).0;
        assert!(both.safe);
        assert_eq!(both.drawing, Drawing::OpenGl);
    }

    #[test]
    fn the_next_one_starts_the_same_way_and_a_safe_start_can_be_left() {
        let safe = take(&["--safe"]).0;
        let next: Vec<String> = safe.next_args(Why::Crash);
        let next: Vec<&str> = next.iter().map(String::as_str).collect();
        let (l, rest, _) = take(&next);
        assert!(l.safe && rest.is_empty());
        let f = l.follows.unwrap();
        assert_eq!((f.why, f.pid, f.times), (Why::Crash, std::process::id(), 1));
        let next = safe.next_args(Why::Asked);
        let next: Vec<&str> = next.iter().map(String::as_str).collect();
        let l = take(&next).0;
        assert!(!l.safe);
        assert_eq!(l.drawing, Drawing::Auto);
    }

    #[test]
    fn a_driver_that_keeps_failing_is_left_alone() {
        let l = Launch {
            follows: Some(Follows {
                why: Why::Graphics,
                pid: 1,
                times: 2,
            }),
            ..Launch::default()
        };
        assert!(l
            .next_args(Why::Graphics)
            .contains(&"--graphics=software".to_string()));
        assert_eq!(l.crash_wait(), STARTED_WELL);
    }
}
