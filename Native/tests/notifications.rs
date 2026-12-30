//! Reminders as notifications of a Linux desktop, against a stand-in for
//! the desktop on a D-Bus of its own. Needs `dbus-daemon`; without it the
//! test says so and passes.
#![cfg(all(target_os = "linux", feature = "gui"))]

use dolisty::linuxnote::{Note, Response, Worker};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zbus::zvariant::OwnedValue;

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What a notification came with: id, title, body, actions, timeout.
type Shown = (u32, String, String, Vec<String>, i32);

#[derive(Clone, Default)]
struct Desktop {
    shown: Arc<Mutex<Vec<Shown>>>,
    closed: Arc<Mutex<Vec<u32>>>,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Desktop {
    fn get_capabilities(&self) -> Vec<String> {
        vec!["actions".into(), "body".into(), "body-markup".into()]
    }

    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        _app: String,
        replaces: u32,
        _icon: String,
        title: String,
        body: String,
        actions: Vec<String>,
        _hints: HashMap<String, OwnedValue>,
        timeout: i32,
    ) -> u32 {
        let mut shown = self.shown.lock().unwrap();
        let id = if replaces > 0 {
            replaces
        } else {
            shown.len() as u32 + 1
        };
        shown.push((id, title, body, actions, timeout));
        id
    }

    fn close_notification(&self, id: u32) {
        self.closed.lock().unwrap().push(id);
    }
}

fn wait_for<T>(what: &str, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = f() {
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{what}: no sign");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn note(task: &str, title: &str) -> Note {
    Note {
        task_id: task.into(),
        title: title.into(),
        body: "10:30 · R&D".into(),
        sticky: false,
        open: "Open".into(),
        done: "Done".into(),
        snooze_short: "Snooze 10 min".into(),
        snooze_long: "Snooze 1 hour".into(),
    }
}

#[test]
fn the_desktop_shows_reminders_and_answers() {
    let bus = Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address=1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let Ok(mut bus) = bus.map(Running) else {
        eprintln!("skipped: dbus-daemon is not installed");
        return;
    };
    let mut address = String::new();
    BufReader::new(bus.0.stdout.take().unwrap())
        .read_line(&mut address)
        .unwrap();
    // The only test in this program, so nothing else reads it meanwhile.
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", address.trim());
    let worker = Worker::start(|| {});

    // Nobody shows notifications yet: the window has to.
    worker.show(note("a", "Too early"));
    let failed = wait_for("the failure", || worker.take().pop());
    assert_eq!(failed, Response::Failed("a".into()));

    let desktop = Desktop::default();
    let server = zbus::blocking::connection::Builder::session()
        .unwrap()
        .serve_at("/org/freedesktop/Notifications", desktop.clone())
        .unwrap()
        .name("org.freedesktop.Notifications")
        .unwrap()
        .build()
        .unwrap();
    let press = |id: u32, action: &str| {
        server
            .emit_signal(
                None::<&str>,
                "/org/freedesktop/Notifications",
                "org.freedesktop.Notifications",
                "ActionInvoked",
                &(id, action),
            )
            .unwrap();
    };

    worker.show(note("a", "Call mum"));
    let (id, title, body, actions, timeout) =
        wait_for("the notification", || desktop.shown.lock().unwrap().pop());
    assert_eq!((title.as_str(), timeout), ("Call mum", 8000));
    assert_eq!(body, "10:30 · R&amp;D");
    assert_eq!(actions.len(), 8, "a click and three buttons: {actions:?}");

    // Another program's notification is none of ours.
    press(id + 70, "done");
    press(id, "snooze-10");
    let answer = wait_for("the answer", || worker.take().pop());
    assert_eq!(answer, Response::Snooze(10, "a".into()));

    // A task done elsewhere takes its notification with it.
    worker.show(note("b", "Buy milk"));
    let id = wait_for("the second", || desktop.shown.lock().unwrap().pop()).0;
    worker.keep(HashSet::from(["b".to_string()]));
    worker.keep(HashSet::new());
    let closed = wait_for("the closing", || desktop.closed.lock().unwrap().pop());
    assert_eq!(closed, id);
    assert!(desktop.closed.lock().unwrap().is_empty());
}
