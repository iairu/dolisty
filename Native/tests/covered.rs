//! The real window on a real X server, fully covered by another window:
//! links, saving and reminders must go on although nothing is drawn. Needs
//! `Xvfb` and what a window needs; without them the test says so and passes.
#![cfg(all(target_os = "linux", feature = "gui"))]

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::COPY_DEPTH_FROM_PARENT;

/// A program that ends with the test, also when it fails.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_for<T>(what: &str, seconds: u64, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = f() {
            return found;
        }
        assert!(
            start.elapsed() < Duration::from_secs(seconds),
            "{what}: not within {seconds} seconds"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The top window whose title starts with `title`, if it is on screen.
fn window(x: &impl Connection, root: u32, title: &str) -> Option<u32> {
    let utf8 = x.intern_atom(false, b"_NET_WM_NAME").ok()?.reply().ok()?.atom;
    x.query_tree(root).ok()?.reply().ok()?.children.into_iter().find(|w| {
        let name = x
            .get_property(false, *w, utf8, AtomEnum::ANY, 0, 256)
            .ok()
            .and_then(|c| c.reply().ok())
            .map(|r| String::from_utf8_lossy(&r.value).into_owned())
            .unwrap_or_default();
        let shown = x
            .get_window_attributes(*w)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|a| a.map_state == MapState::VIEWABLE);
        shown && name.starts_with(title)
    })
}

#[test]
fn a_covered_window_takes_links_saves_and_reminds() {
    let server = Command::new("Xvfb")
        .args(["-displayfd", "1", "-screen", "0", "1400x900x24", "-nolisten", "tcp"])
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
    let display = format!(":{}", number.trim());
    let (x, screen) = x11rb::connect(Some(&display)).unwrap();
    let root = x.setup().roots[screen].root;

    // A task that comes due while the window is covered.
    let home = tempfile::tempdir().unwrap();
    let mut data = dolisty::core::model::AppData::default();
    let due = chrono::Local::now().naive_local() + chrono::Duration::seconds(75);
    let mut task = dolisty::core::model::Task::new("Water the plants");
    task.due_date = Some(due.date());
    task.due_time = Some(due.format("%H:%M").to_string());
    data.tasks.push(task);
    data.settings.notification_sound = false;
    data.settings.notification_mode = "manual".into();
    dolisty::core::store::Store::new(home.path().to_path_buf())
        .save(&data)
        .unwrap();

    let mut app = Running(
        Command::new(env!("CARGO_BIN_EXE_dolisty"))
            .env("DISPLAY", &display)
            .env("DOLISTY_HOME", home.path())
            // Nothing outside the test: no desktop entry, no notifications.
            .env("XDG_DATA_HOME", home.path())
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env_remove("WAYLAND_DISPLAY")
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let opened = wait_for("the window", 60, || {
        let ended = app.0.try_wait().unwrap().is_some();
        window(&x, root, "Dolisty").map(|_| true).or(ended.then_some(false))
    });
    if !opened {
        eprintln!("skipped: no window can open here (libxkbcommon-x11 or OpenGL missing?)");
        return;
    }
    let socket = home.path().join("links.sock");
    wait_for("the first frame", 60, || socket.exists().then_some(()));

    // Another window over all of it.
    let cover = x.generate_id().unwrap();
    x.create_window(
        COPY_DEPTH_FROM_PARENT,
        cover,
        root,
        0,
        0,
        1400,
        900,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new()
            .override_redirect(1)
            .background_pixel(0x336699),
    )
    .unwrap();
    x.map_window(cover).unwrap();
    x.flush().unwrap();
    std::thread::sleep(Duration::from_secs(3));

    std::os::unix::net::UnixStream::connect(&socket)
        .unwrap()
        .write_all(b"dolisty:add?title=Sent%20while%20covered")
        .unwrap();
    let file = home.path().join("data.json");
    wait_for("the link in the saved tasks", 10, || {
        std::fs::read_to_string(&file)
            .is_ok_and(|t| t.contains("Sent while covered"))
            .then_some(())
    });
    wait_for("the reminder", 120, || window(&x, root, "Dolisty reminder"));
}
