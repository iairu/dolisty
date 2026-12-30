//! Ctrl+C in the terminal Dolisty was started from, right after a change:
//! the change is saved, the window closes and the program ends well. Needs
//! Xvfb and is skipped without it, as `covered.rs` is.
#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_for<T>(what: &str, seconds: u64, mut look: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed().as_secs() < seconds, "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn ctrl_c_saves_the_last_change_and_closes() {
    let server = Command::new("Xvfb")
        .args(["-displayfd", "1", "-screen", "0", "1240x800x24", "-nolisten", "tcp"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(server) = server else {
        eprintln!("skipped: Xvfb is not installed");
        return;
    };
    let mut server = Running(server);
    let mut number = String::new();
    BufReader::new(server.0.stdout.take().unwrap())
        .read_line(&mut number)
        .unwrap();
    for signal in ["INT", "HUP", "TERM"] {
        let home = tempfile::tempdir().unwrap();
        let mut app = Running(
            Command::new(env!("CARGO_BIN_EXE_dolisty"))
                .env("DISPLAY", format!(":{}", number.trim()))
                .env("DOLISTY_HOME", home.path())
                .env("XDG_DATA_HOME", home.path())
                .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
                .env("LIBGL_ALWAYS_SOFTWARE", "1")
                .env_remove("WAYLAND_DISPLAY")
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let socket = home.path().join("links.sock");
        let opened = wait_for("the first frame", 60, || {
            let ended = app.0.try_wait().unwrap().is_some();
            socket.exists().then_some(true).or(ended.then_some(false))
        });
        if !opened {
            eprintln!("skipped: no window can open here (libxkbcommon-x11 or OpenGL missing?)");
            return;
        }
        std::thread::sleep(Duration::from_secs(1));
        std::os::unix::net::UnixStream::connect(&socket)
            .unwrap()
            .write_all(b"dolisty:add?title=The%20last%20change")
            .unwrap();
        // Sooner than the usual save, which comes after 0.6 seconds.
        std::thread::sleep(Duration::from_millis(200));
        let sent = Command::new("kill")
            .args([&format!("-{signal}"), &app.0.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        let status = wait_for("the end", 30, || app.0.try_wait().unwrap());
        assert!(status.success(), "{signal}: {status}");
        let saved = std::fs::read_to_string(home.path().join("data.json")).unwrap();
        assert!(saved.contains("The last change"), "{signal}");
        assert!(!socket.exists(), "{signal}: a new Dolisty would talk to nobody");
    }
}
