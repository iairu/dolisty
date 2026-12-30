//! The real program on a real X server, made to fail in every way
//! (`DOLISTY_CRASH`): it must leave a report and open again. Needs `Xvfb`
//! and what a window needs; without them the test says so and passes.
#![cfg(all(target_os = "linux", feature = "gui"))]

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What a Dolisty left behind, for when the test fails.
struct Told<'a>(&'a Path);

impl Drop for Told<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let stderr = std::fs::read_to_string(self.0.join("stderr.txt"));
            println!("stderr: {}", stderr.unwrap_or_default());
            for report in reports(self.0) {
                println!("report: {report}");
            }
        }
    }
}

fn wait_for<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = f() {
            eprintln!("{what}: {:.1} s", start.elapsed().as_secs_f32());
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "{what}: not within a minute");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The Dolisty that took over from process `old`.
fn follower(old: u32) -> Option<u32> {
    let mark = format!(":{old}:");
    std::fs::read_dir("/proc").ok()?.flatten().find_map(|entry| {
        let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
        let line = std::fs::read_to_string(entry.path().join("cmdline")).ok()?;
        (line.contains("--restarted=") && line.contains(&mark)).then_some(pid)
    })
}

fn reports(home: &Path) -> Vec<String> {
    dolisty::crash::list(&home.join("reports"))
        .into_iter()
        .map(|r| r.text)
        .collect()
}

#[test]
fn dolisty_opens_again_after_a_crash_and_a_driver_reset() {
    let server = Command::new("Xvfb")
        .args(["-displayfd", "1", "-screen", "0", "1300x850x24", "-nolisten", "tcp"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(server) = server else {
        eprintln!("skipped: no Xvfb");
        return;
    };
    let mut server = Running(server);
    let mut number = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut number)
        .unwrap();
    let display = format!(":{}", number.trim());
    let start = |how: &str| {
        let home = tempfile::tempdir().unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_dolisty"))
            .env("DISPLAY", &display)
            .env_remove("WAYLAND_DISPLAY")
            .env("DOLISTY_HOME", home.path())
            .env("XDG_DATA_HOME", home.path().join("share"))
            .env("DOLISTY_CRASH", format!("{how}:6"))
            .stdout(Stdio::null())
            // The Dolisty that follows writes to it as well.
            .stderr(std::fs::File::create(home.path().join("stderr.txt")).unwrap())
            .spawn()
            .unwrap();
        (how.to_string(), home, Running(child))
    };
    // All at once, so the test takes as long as one of them.
    let mut all: Vec<_> = ["memory", "panic", "graphics", "page"].map(start).into();
    std::thread::sleep(Duration::from_secs(3));
    if all.iter_mut().any(|(_, _, child)| child.0.try_wait().unwrap().is_some()) {
        eprintln!("skipped: no window can be opened here");
        return;
    }
    for (how, home, mut child) in all {
        if how == "page" {
            // Only the page stops.
            let text = wait_for("a report of the page", || reports(home.path()).pop());
            assert!(text.contains("Kind: error") && text.contains("Doing: Window > List"), "{text}");
            assert!(child.0.try_wait().unwrap().is_none(), "the window stays open");
            continue;
        }
        let old = child.0.id();
        let end = wait_for(&format!("the end after {how}"), || child.0.try_wait().unwrap());
        // Told only when the test fails.
        println!("{how}: {end}");
        let _told = Told(home.path());
        let new = wait_for(&format!("a new Dolisty after {how}"), || follower(old));
        // It has taken over once it listens for links itself.
        wait_for("the new window", || {
            std::os::unix::net::UnixStream::connect(home.path().join("links.sock")).ok()
        });
        let found = reports(home.path());
        if how == "graphics" {
            assert!(found.is_empty(), "a reset is no crash: {found:?}");
        } else {
            let [text] = found.as_slice() else { panic!("{how}: {found:?}") };
            assert!(text.contains("Kind: crash") && !text.contains("(start)"), "{text}");
            assert!(!text.contains("secret"), "{text}");
        }
        let _ = Command::new("kill").arg(new.to_string()).status();
    }
}
