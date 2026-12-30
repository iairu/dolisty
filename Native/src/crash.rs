//! Errors that stay in one place, and reports of the ones that did not.
//!
//! [`contained`] runs one part of the window or one background job: a panic
//! in it stops only that part. Every panic, and every hard crash (a bad
//! memory access, mostly in a graphics driver), leaves a report in
//! `reports/` beside the data file: version, system, what Dolisty was doing
//! and the call stack. The person's own text is never in it (see
//! [`without_text`]), and nothing is sent anywhere.

use std::cell::Cell;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

/// A part's name: a `&'static &'static str`, so that one pointer holds it
/// and a crash handler can read it at any moment.
pub type Part = &'static &'static str;

const DEEP: usize = 8;
static PARTS: [AtomicPtr<&'static str>; DEEP] =
    [const { AtomicPtr::new(std::ptr::null_mut()) }; DEEP];
static DEPTH: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// This is the window's thread of an app that keeps reports. Tests are
    /// not: there a panic goes on to the test.
    static WATCHED: Cell<bool> = const { Cell::new(false) };
    static CONTAINED: Cell<u32> = const { Cell::new(0) };
}

/// Until it is dropped, Dolisty is busy with this part.
pub struct Doing(bool);

/// Say what the window's thread is doing, for reports.
pub fn doing(part: Part) -> Doing {
    if !WATCHED.with(Cell::get) {
        return Doing(false);
    }
    let depth = DEPTH.load(Ordering::Relaxed);
    if let Some(slot) = PARTS.get(depth) {
        slot.store(std::ptr::from_ref(part).cast_mut(), Ordering::Relaxed);
    }
    DEPTH.store(depth + 1, Ordering::Release);
    Doing(true)
}

impl Drop for Doing {
    fn drop(&mut self) {
        if self.0 {
            DEPTH.fetch_sub(1, Ordering::Release);
        }
    }
}

/// What the window's thread is doing, the outermost part first. Safe to
/// call from another thread and from a crash handler.
pub fn parts() -> impl Iterator<Item = &'static str> {
    let depth = DEPTH.load(Ordering::Acquire).min(DEEP);
    PARTS[..depth].iter().filter_map(|slot| {
        let part = slot.load(Ordering::Relaxed);
        // SAFETY: only `doing` writes here, always a `&'static`.
        unsafe { part.as_ref() }.copied()
    })
}

/// Run one part. `None` when it panicked: the report is written, and the
/// rest of Dolisty goes on.
pub fn contained<R>(part: Part, f: impl FnOnce() -> R) -> Option<R> {
    let _doing = doing(part);
    if !WATCHED.with(Cell::get) {
        return Some(f());
    }
    CONTAINED.with(|c| c.set(c.get() + 1));
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    CONTAINED.with(|c| c.set(c.get() - 1));
    result.ok()
}

/// Whether panics on this thread are caught and reported.
pub fn watched() -> bool {
    WATCHED.with(Cell::get)
}

/// Treat this thread as the window's, as [`contained`] needs (tests).
pub fn watch_this_thread(on: bool) {
    WATCHED.with(|w| w.set(on));
}

/// A panic's message without text that could be the person's own. Rust
/// quotes the values it puts into a message ("byte index 1 is not a char
/// boundary; it is inside 'é' … of `Café with Eva`"), so everything between
/// the first and the last quotation mark goes, and so does what follows a
/// failed `unwrap` or `expect`.
pub fn without_text(message: &str) -> String {
    for known in [
        "called `Option::unwrap()` on a `None` value",
        "called `Result::unwrap()` on an `Err` value",
    ] {
        if message.starts_with(known) {
            return known.to_string();
        }
    }
    let quote = |c: char| matches!(c, '"' | '\'' | '`' | '“' | '”' | '‘' | '’');
    let mut clean = match (message.find(quote), message.rfind(quote)) {
        (Some(first), Some(last)) => {
            let after = message[last..].chars().next().map_or(0, char::len_utf8);
            // An odd quotation mark could be inside the text: drop the rest.
            let tail = if first == last { "" } else { &message[last + after..] };
            format!("{}…{tail}", &message[..first])
        }
        _ => message.to_string(),
    };
    if let Some(line) = clean.find('\n') {
        clean.truncate(line);
        clean.push('…');
    }
    if clean.chars().count() > 300 {
        clean = clean.chars().take(300).collect();
        clean.push('…');
    }
    clean
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use crate::relaunch::Launch;
    use std::collections::HashSet;
    use std::fmt::Write as _;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, OnceLock};

    /// How many reports are kept.
    const KEPT: usize = 20;
    /// How many one run writes at most.
    const PER_RUN: usize = 10;

    const TIME: &str = "%Y-%m-%d %H:%M:%S %:z";
    /// Marks the time of the start, where that of the crash is not known.
    const START_TIME: &str = "(start)";

    struct Keeper {
        dir: PathBuf,
        /// The lines every report begins with.
        about: String,
        seen: Mutex<HashSet<String>>,
    }

    static KEEPER: OnceLock<Keeper> = OnceLock::new();

    /// The kinds of report, as their file names begin.
    pub const CRASH: &str = "crash";
    /// An error that stayed in one part.
    pub const ERROR: &str = "error";
    pub const FREEZE: &str = "freeze";

    /// Keep reports in `dir` from now on, for this thread as the window's.
    pub fn install(dir: PathBuf, launch: &Launch) {
        let about = format!(
            "Dolisty {} on {} ({})\nStarted: {}{}\nDrawing: {}\n",
            env!("CARGO_PKG_VERSION"),
            system(),
            std::env::consts::ARCH,
            if launch.safe { "safely" } else { "normally" },
            match launch.follows {
                Some(f) => format!(", by itself ({:?})", f.why).to_lowercase(),
                None => String::new(),
            },
            launch.drawing.id(),
        );
        let first = KEEPER
            .set(Keeper {
                dir,
                about,
                seen: Mutex::default(),
            })
            .is_ok();
        watch_this_thread(true);
        if !first {
            return;
        }
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            before(info);
            on_panic(info);
        }));
        hard::install(launch);
    }

    fn on_panic(info: &std::panic::PanicHookInfo<'_>) {
        let thread = std::thread::current();
        let window = watched();
        let contained = CONTAINED.with(Cell::get) > 0;
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".into());
        let place = info.location().map_or_else(String::new, |l| {
            format!("{}:{}:{}", short_path(l.file()), l.line(), l.column())
        });
        let mut body = String::new();
        if window {
            let _ = writeln!(body, "Doing: {}", chain());
            let _ = writeln!(body, "Graphics driver at work: {}", yes(eframe::graphics::at_work()));
        } else {
            let _ = writeln!(
                body,
                "Doing: background work ({})",
                thread.name().unwrap_or("unnamed")
            );
        }
        let _ = writeln!(body, "Error: {}", without_text(&message));
        let _ = writeln!(body, "Where: {place}");
        let _ = writeln!(body, "\nCall stack:\n{}", stack());
        let fatal = window && !contained;
        write(if fatal { CRASH } else { ERROR }, &place, &body, fatal);
    }

    fn yes(on: bool) -> &'static str {
        if on {
            "yes"
        } else {
            "no"
        }
    }

    /// "window > calendar" as reports write it.
    pub fn chain() -> String {
        let parts: Vec<&str> = parts().collect();
        if parts.is_empty() {
            "the window system".into()
        } else {
            parts.join(" > ")
        }
    }

    /// Write a report. The same `place` is reported once in a run. An
    /// `unread` one is shown at the next start.
    pub fn write(kind: &str, place: &str, body: &str, unread: bool) -> Option<PathBuf> {
        let keeper = KEEPER.get()?;
        {
            let mut seen = keeper.seen.lock().unwrap_or_else(|e| e.into_inner());
            if !unread && (seen.len() >= PER_RUN || !seen.insert(format!("{kind} {place}"))) {
                return None;
            }
        }
        let now = chrono::Local::now();
        let text = format!(
            "{}Kind: {kind}\nWhen: {}\nRunning for: {} s\n{body}",
            keeper.about,
            now.format(TIME),
            crate::relaunch::uptime().as_secs(),
        );
        std::fs::create_dir_all(&keeper.dir).ok()?;
        let stamp = now.format("%Y%m%d-%H%M%S");
        let mut file = keeper.dir.join(format!("{kind}-{stamp}.txt"));
        let mut n = 2;
        while file.exists() {
            file = keeper.dir.join(format!("{kind}-{stamp}-{n}.txt"));
            n += 1;
        }
        std::fs::write(&file, text).ok()?;
        if unread {
            set_unread(&keeper.dir, Some(&file));
        }
        tidy(&keeper.dir);
        Some(file)
    }

    /// Remember which report to show at the next start, or none.
    pub fn set_unread(dir: &Path, file: Option<&Path>) {
        let mark = dir.join(UNREAD);
        match file.and_then(Path::file_name) {
            Some(name) => {
                let _ = std::fs::write(mark, name.to_string_lossy().as_bytes());
            }
            None => {
                let _ = std::fs::remove_file(mark);
            }
        }
    }
    const UNREAD: &str = "unread";

    /// The report of a crash the person has not been told about, once.
    pub fn take_unread(dir: &Path) -> Option<Report> {
        let name = std::fs::read_to_string(dir.join(UNREAD)).ok()?;
        set_unread(dir, None);
        let name = Path::new(name.trim()).file_name()?.to_owned();
        Report::read(&dir.join(name))
    }

    pub fn dir() -> PathBuf {
        crate::core::store::data_dir().join("reports")
    }

    fn tidy(dir: &Path) {
        for old in list(dir).into_iter().skip(KEPT) {
            let _ = std::fs::remove_file(old.file);
        }
    }

    /// A path from a panic without the folders of the computer it was
    /// built on.
    fn short_path(path: &str) -> String {
        let path = path.replace('\\', "/");
        for (mark, skip) in [("/registry/src/", 1), ("/rustc/", 1), ("/library/", 0)] {
            if let Some(at) = path.rfind(mark) {
                let rest = &path[at + mark.len()..];
                return rest
                    .splitn(skip + 1, '/')
                    .last()
                    .unwrap_or(rest)
                    .to_string();
            }
        }
        match path.rfind("/Native/") {
            Some(at) => path[at + "/Native/".len()..].to_string(),
            None if path.starts_with('/') || path.contains(':') => {
                path.rsplit('/').next().unwrap_or_default().to_string()
            }
            None => path,
        }
    }

    /// The call stack: names where the program has them, otherwise places
    /// in the program file. Without paths of this or the build computer.
    #[cfg(not(windows))]
    fn stack() -> String {
        let all = std::backtrace::Backtrace::force_capture().to_string();
        let names: Vec<&str> = all
            .lines()
            .map(str::trim)
            .filter(|l| !l.starts_with("at "))
            .filter_map(|l| l.split_once(": ").map(|(_, name)| name))
            .collect();
        // From the panic itself on.
        let start = names
            .iter()
            .rposition(|n| {
                n.contains("panicking::") || n.contains("begin_panic") || n.contains("panic_fmt")
            })
            .map_or(0, |i| i + 1);
        let mut out = String::new();
        for name in names[start..].iter().take(60) {
            // Generic names can be longer than the rest of the report.
            let name: String = name.chars().take(120).collect();
            let _ = writeln!(out, "  {name}");
        }
        out
    }

    #[cfg(windows)]
    fn stack() -> String {
        use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
        let mut frames = [std::ptr::null_mut(); 62];
        // SAFETY: the buffer holds as many addresses as is said.
        let n = unsafe {
            RtlCaptureStackBackTrace(0, 62, frames.as_mut_ptr(), std::ptr::null_mut())
        };
        let mut out = String::new();
        for frame in &frames[..usize::from(n)] {
            let (module, offset) = hard::module_of(*frame as usize);
            let _ = writeln!(out, "  {module}+{offset:#x}");
        }
        out
    }

    /// The system's name and version.
    fn system() -> String {
        let version = version_of_system().unwrap_or_default();
        let name = crate::support::platform();
        if version.is_empty() {
            name.into()
        } else if version.contains(name) {
            version
        } else {
            format!("{name} {version}")
        }
    }

    #[cfg(target_os = "linux")]
    fn version_of_system() -> Option<String> {
        let text = std::fs::read_to_string("/etc/os-release").ok()?;
        let name = text
            .lines()
            .find_map(|l| l.strip_prefix("PRETTY_NAME="))?
            .trim_matches('"');
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        Some(format!("{name}, {}", if wayland { "Wayland" } else { "X11" }))
    }

    #[cfg(target_os = "macos")]
    fn version_of_system() -> Option<String> {
        let text =
            std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
        let after = &text[text.find("ProductVersion")?..];
        let from = after.find("<string>")? + "<string>".len();
        Some(after[from..].split('<').next()?.to_string())
    }

    #[cfg(windows)]
    fn version_of_system() -> Option<String> {
        // "Microsoft Windows [Version 10.0.26100.1]"
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = std::process::Command::new("cmd")
            .args(["/c", "ver"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&out.stdout);
        let number = text.split(['[', ']']).nth(1)?.rsplit(' ').next()?;
        Some(number.to_string())
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    fn version_of_system() -> Option<String> {
        None
    }

    /// What most likely made Dolisty crash.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Cause {
        /// The graphics driver, with the file that failed when it is known.
        Graphics(Option<String>),
        /// Code of another program inside Dolisty.
        Foreign(String),
        /// A part of Dolisty, by its name.
        Part(String),
        Unknown,
    }

    /// A report on disk.
    #[derive(Clone, Debug)]
    pub struct Report {
        pub file: PathBuf,
        pub text: String,
    }

    impl Report {
        pub fn read(file: &Path) -> Option<Report> {
            let mut text = std::fs::read_to_string(file).ok()?;
            // A hard crash cannot tell the time: its file does.
            if let Some(line) = text.lines().find(|l| l.ends_with(START_TIME)) {
                let written = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
                let at = chrono::DateTime::<chrono::Local>::from(written);
                text = text.replacen(line, &format!("When: {}", at.format(TIME)), 1);
            }
            Some(Report {
                file: file.to_path_buf(),
                text,
            })
        }

        /// The value of a line such as `Where: src/ui/app.rs:1:2`.
        pub fn field(&self, name: &str) -> Option<&str> {
            self.text
                .lines()
                .find_map(|l| l.strip_prefix(name)?.strip_prefix(": "))
                .map(str::trim)
                .filter(|v| !v.is_empty())
        }

        pub fn kind(&self) -> &'static str {
            let name = self.file.file_name().unwrap_or_default().to_string_lossy();
            [CRASH, FREEZE]
                .into_iter()
                .find(|k| name.starts_with(k))
                .unwrap_or(ERROR)
        }

        pub fn when(&self) -> &str {
            self.field("When").and_then(|w| w.get(..16)).unwrap_or("")
        }

        /// The innermost part named in the report.
        pub fn part(&self) -> Option<&str> {
            self.field("Doing")?.rsplit(" > ").next()
        }

        pub fn cause(&self) -> Cause {
            let module = self.field("In").map(str::to_string);
            let driver = module.as_deref().is_some_and(is_graphics_driver);
            if driver {
                return Cause::Graphics(module);
            }
            if self.field("Graphics driver at work") == Some("yes") {
                return Cause::Graphics(None);
            }
            match module {
                Some(m) if !is_ours_or_system(&m) => Cause::Foreign(m),
                _ => match self.part() {
                    Some(part) => Cause::Part(part.to_string()),
                    None => Cause::Unknown,
                },
            }
        }

        /// A new GitHub issue with the report filled in. Long call stacks
        /// are cut: browsers and GitHub limit an address's length.
        pub fn issue_url(&self) -> String {
            let title = format!(
                "{}: {}",
                match self.kind() {
                    CRASH => "Crash",
                    FREEZE => "Freeze",
                    _ => "Error",
                },
                self.field("Where")
                    .or(self.field("In"))
                    .or(self.part())
                    .unwrap_or("unknown place")
            );
            let mut text: String = self.text.chars().take(3500).collect();
            if text.len() < self.text.len() {
                text.push_str("\n(cut)");
            }
            let body = format!(
                "What were you doing when it happened?\n\n\n\nThe report Dolisty wrote:\n\n```text\n{}\n```\n",
                text.trim_end()
            );
            format!(
                "{}/issues/new?title={}&body={}",
                crate::support::REPO,
                escape(&title),
                escape(&body)
            )
        }
    }

    fn escape(text: &str) -> String {
        let mut out = String::new();
        for b in text.bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                out.push(char::from(b));
            } else {
                let _ = write!(out, "%{b:02X}");
            }
        }
        out
    }

    fn is_graphics_driver(module: &str) -> bool {
        let m = module.to_ascii_lowercase();
        [
            // Windows
            "nvoglv", "nvwgf", "nvd3d", "nvldumd", "atio", "atig", "atidxx", "amdxx", "amdxc",
            "amdvlk", "ig4icd", "ig7icd", "ig8icd", "ig9icd", "igxel", "igd1", "igc64", "igdumd",
            "igdext", "opengl32", "d3d1", "dxgi", "dxcore", "vk_swiftshader", "qcdx", "qcgl",
            // Linux
            "libnvidia", "libgl", "libegl", "libgallium", "_dri.so", "libvulkan", "libdrm",
            // macOS
            "gldriver", "glengine", "mtldriver", "opengl", "agxmetal", "libgfx",
        ]
        .iter()
        .any(|d| m.contains(d))
    }

    fn is_ours_or_system(module: &str) -> bool {
        let m = module.to_ascii_lowercase();
        m.starts_with("dolisty")
            || [
                "ntdll", "kernel32", "kernelbase", "user32", "gdi32", "win32u", "ucrtbase",
                "msvcrt", "vcruntime", "combase", "ole32", "libc.so", "libc-", "libm.so",
                "libpthread", "ld-linux", "libgcc", "libsystem", "libdyld", "libobjc", "appkit",
                "corefoundation", "foundation", "libx11", "libxcb", "libwayland", "quartzcore",
                "coregraphics", "linux-vdso",
            ]
            .iter()
            .any(|s| m.starts_with(s))
    }

    /// The reports in `dir`, the newest first.
    pub fn list(dir: &Path) -> Vec<Report> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "txt"))
            .collect();
        // By the time in the name, not by the kind before it.
        files.sort_by_key(|p| {
            let name = p.file_stem().unwrap_or_default().to_string_lossy();
            name.split_once('-').map(|(_, at)| at.to_string())
        });
        files.iter().rev().filter_map(|f| Report::read(f)).collect()
    }

    #[cfg(unix)]
    #[path = "unix.rs"]
    pub(super) mod hard;
    #[cfg(windows)]
    #[path = "windows.rs"]
    pub(super) mod hard;
    #[cfg(not(any(unix, windows)))]
    pub(super) mod hard {
        pub fn install(_: &crate::relaunch::Launch) {}
    }

    /// The parts of a hard crash's report that are known beforehand.
    #[cfg(unix)]
    fn hard_head() -> String {
        let keeper = KEEPER.get();
        format!(
            "{}Kind: {CRASH}\nWhen: {} {START_TIME}\n",
            keeper.map_or("", |k| k.about.as_str()),
            chrono::Local::now().format(TIME)
        )
    }

    /// Crash Dolisty on purpose, to try all of this (`DOLISTY_CRASH`).
    pub fn on_purpose(how: &str) {
        match how {
            "panic" => panic!("byte index 1 is inside 'é' of `secret text`"),
            "freeze" => std::thread::sleep(std::time::Duration::from_secs(3)),
            "memory" => {
                // SAFETY: none, that is the point.
                unsafe { std::ptr::null_mut::<u8>().write_volatile(1) }
            }
            "abort" => std::process::abort(),
            _ => {}
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn report(name: &str, text: &str) -> Report {
            Report {
                file: PathBuf::from(name),
                text: text.into(),
            }
        }

        #[test]
        fn the_likely_cause_is_named() {
            let r = report("crash-1.txt", "In: nvoglv64.dll\nDoing: Calendar\n");
            assert_eq!(r.cause(), Cause::Graphics(Some("nvoglv64.dll".into())));
            let r = report("crash-1.txt", "In: libc.so.6\nGraphics driver at work: yes\n");
            assert_eq!(r.cause(), Cause::Graphics(None));
            let r = report("crash-1.txt", "In: overlay64.dll\n");
            assert_eq!(r.cause(), Cause::Foreign("overlay64.dll".into()));
            let r = report("crash-1.txt", "In: dolisty.exe\nDoing: Window > Calendar\n");
            assert_eq!(r.cause(), Cause::Part("Calendar".into()));
            assert_eq!(report("crash-1.txt", "").cause(), Cause::Unknown);
        }

        #[test]
        fn paths_of_the_build_computer_are_left_out() {
            assert_eq!(
                short_path("/home/me/dolisty/Native/src/ui/app.rs"),
                "src/ui/app.rs"
            );
            assert_eq!(
                short_path("C:\\Users\\me\\.cargo\\registry\\src\\index.crates.io-1\\egui-0.38.0\\src\\ui.rs"),
                "egui-0.38.0/src/ui.rs"
            );
            assert_eq!(short_path("/home/me/other/x.rs"), "x.rs");
            assert_eq!(short_path("src/core/ops.rs"), "src/core/ops.rs");
        }

        #[test]
        fn reports_are_listed_newest_first_and_the_crash_is_told_once() {
            let dir = tempfile::tempdir().unwrap();
            for name in ["crash-20260101-100000", "error-20260301-100000", "freeze-20260201-100000"] {
                std::fs::write(dir.path().join(format!("{name}.txt")), "Doing: A\n").unwrap();
            }
            let kinds: Vec<_> = list(dir.path()).iter().map(Report::kind).collect();
            assert_eq!(kinds, [ERROR, FREEZE, CRASH]);
            set_unread(dir.path(), Some(&dir.path().join("crash-20260101-100000.txt")));
            assert_eq!(take_unread(dir.path()).unwrap().kind(), CRASH);
            assert!(take_unread(dir.path()).is_none());
        }

        #[test]
        fn an_issue_holds_the_report() {
            let r = report("crash-1.txt", &format!("Where: src/a.rs:1:2\n{}", "é".repeat(9000)));
            let url = r.issue_url();
            assert!(url.starts_with(&format!("{}/issues/new?title=Crash%3A%20src", crate::support::REPO)));
            assert!(url.contains("%28cut%29") && !url.contains(' '));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_kept_without_the_persons_text() {
        for (from, to) in [
            (
                "index out of bounds: the len is 3 but the index is 5",
                "index out of bounds: the len is 3 but the index is 5",
            ),
            (
                "byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2) of `Dinner with Eva's `mum``",
                "byte index 1 is not a char boundary; it is inside …",
            ),
            (
                "called `Result::unwrap()` on an `Err` value: Bad(\"Dinner\")",
                "called `Result::unwrap()` on an `Err` value",
            ),
            ("no task \"Dinner\nwith Eva\" here", "no task … here"),
            ("lost Eva's dinner", "lost Eva…"),
        ] {
            assert_eq!(without_text(from), to);
        }
        assert!(without_text(&"x".repeat(1000)).chars().count() <= 301);
    }

    #[test]
    fn a_panic_stays_in_its_part() {
        watch_this_thread(true);
        assert_eq!(contained(&"One", || 1), Some(1));
        let mut inside = Vec::new();
        assert!(contained(&"Outer", || {
            assert_eq!(
                contained(&"Inner", || {
                    inside = parts().collect();
                    if inside.len() > 1 {
                        panic!("on purpose");
                    }
                }),
                None
            );
            true
        })
        .unwrap());
        assert_eq!(inside, ["Outer", "Inner"]);
        assert_eq!(parts().count(), 0);
        watch_this_thread(false);
    }

    #[test]
    fn a_test_still_sees_the_panic() {
        assert!(std::panic::catch_unwind(|| contained(&"Part", || panic!("on purpose"))).is_err());
    }
}
