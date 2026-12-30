//! Linux only: reminders as notifications of the desktop (GNOME, KDE,
//! Xfce, …), with buttons to complete or snooze the task. A click opens it.
//!
//! The desktop shows them where it shows all others, also under Wayland,
//! which does not let Dolisty put a window of its own in the corner. It
//! takes no reminders ahead of time, so they come while Dolisty runs. Where
//! no notification service answers, or one without buttons, the reminder
//! goes back to the window, which shows its own (see [`Worker::take`]).
//!
//! The interface is the desktop notifications specification:
//! <https://specifications.freedesktop.org/notification-spec/latest/>

use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use zbus::export::futures_core::Stream;
use zbus::{block_on, connection, Connection, Message, Proxy, Variant};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
/// The action a click on the notification itself stands for.
const OPEN: &str = "default";
const DONE: &str = "done";
const SNOOZE_SHORT: &str = "snooze-10";
const SNOOZE_LONG: &str = "snooze-60";

/// One reminder to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// Empty for the test reminder from Settings.
    pub task_id: String,
    pub title: String,
    pub body: String,
    /// Stay until dismissed.
    pub sticky: bool,
    /// The texts of the buttons, in the current language.
    pub open: String,
    pub done: String,
    pub snooze_short: String,
    pub snooze_long: String,
}

/// What came back from the desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Open(String),
    Done(String),
    Snooze(i64, String),
    /// It could not be shown: the window shows its own instead.
    Failed(String),
}

enum Order {
    Show(Box<Note>),
    /// Take away the reminders of all other tasks.
    Keep(HashSet<String>),
}

type Wake = Arc<dyn Fn() + Send + Sync>;

/// What the threads share. The window only ever waits for `responses`,
/// never for the desktop.
#[derive(Default)]
struct Shared {
    /// The task of each notification on screen.
    shown: Mutex<HashMap<u32, String>>,
    responses: Mutex<Vec<Response>>,
}

impl Shared {
    fn answer(&self, response: Response) {
        if let Ok(mut r) = self.responses.lock() {
            r.push(response);
        }
    }
}

/// Talks to the desktop on a thread of its own.
pub struct Worker {
    orders: mpsc::Sender<Order>,
    shared: Arc<Shared>,
}

impl Worker {
    pub fn start(wake: impl Fn() + Send + Sync + 'static) -> Worker {
        let (orders, rx) = mpsc::channel();
        let shared: Arc<Shared> = Arc::default();
        let wake: Wake = Arc::new(wake);
        let ours = shared.clone();
        let _ = std::thread::Builder::new()
            .name("dolisty-notifications".into())
            .spawn(move || work(rx, ours, wake));
        Worker { orders, shared }
    }

    pub fn show(&self, note: Note) {
        let id = note.task_id.clone();
        if self.orders.send(Order::Show(Box::new(note))).is_err() {
            self.shared.answer(Response::Failed(id));
        }
    }

    /// Only the reminders of these tasks may stay on screen.
    pub fn keep(&self, open: HashSet<String>) {
        let _ = self.orders.send(Order::Keep(open));
    }

    /// What people did since the last call, and what could not be shown.
    pub fn take(&self) -> Vec<Response> {
        self.shared
            .responses
            .lock()
            .map(|mut r| std::mem::take(&mut *r))
            .unwrap_or_default()
    }
}

fn work(orders: mpsc::Receiver<Order>, shared: Arc<Shared>, wake: Wake) {
    let mut desktop: Option<Desktop> = None;
    for order in orders {
        match order {
            Order::Show(note) => {
                // A service that was not there, or went away, is looked for
                // again with each reminder.
                let mut result = Err(zbus::Error::Unsupported);
                for _ in 0..2 {
                    if desktop.is_none() {
                        desktop = Desktop::connect(shared.clone(), wake.clone()).ok();
                    }
                    let Some(d) = &desktop else { break };
                    result = d.show(&note, &shared);
                    if result.is_ok() {
                        break;
                    }
                    desktop = None;
                }
                if let Err(e) = result {
                    eprintln!("Desktop notifications: {e}");
                    shared.answer(Response::Failed(note.task_id));
                    wake();
                }
            }
            Order::Keep(open) => {
                let gone: Vec<u32> = match shared.shown.lock() {
                    Ok(shown) => shown
                        .iter()
                        .filter(|(_, task)| !task.is_empty() && !open.contains(*task))
                        .map(|(id, _)| *id)
                        .collect(),
                    Err(_) => return,
                };
                for id in gone {
                    if let Some(d) = &desktop {
                        let _ = block_on(d.proxy.call_method("CloseNotification", &(id,)));
                    }
                    if let Ok(mut shown) = shared.shown.lock() {
                        shown.remove(&id);
                    }
                }
            }
        }
    }
}

/// The connection to the desktop's notification service.
struct Desktop {
    proxy: Proxy<'static>,
    markup: bool,
    icon: String,
}

impl Desktop {
    fn connect(shared: Arc<Shared>, wake: Wake) -> zbus::Result<Desktop> {
        let (proxy, can) = block_on(async {
            let connection = connection::Builder::session()
                .method_timeout(Duration::from_secs(10))
                .build()
                .await?;
            let proxy = service(&connection).await?;
            let can: Vec<String> = proxy.call("GetCapabilities", &()).await?;
            zbus::Result::Ok((proxy, can))
        })?;
        // Without buttons Dolisty's own window does more, unless Wayland
        // keeps it from the corner.
        if !can.iter().any(|c| c == "actions") && !crate::hotkey::wayland() {
            return Err(zbus::Error::Unsupported);
        }
        let mut signals = block_on(proxy.receive_all_signals())?;
        std::thread::Builder::new()
            .name("dolisty-notification-answers".into())
            .spawn(move || {
                // Every thread's calls share one runtime, so nothing may wait
                // for the lock inside `block_on`: only the next signal does.
                while let Some(signal) = block_on(next(&mut signals)) {
                    let name = signal.header().member().map(|m| m.to_string());
                    let Ok(mut shown) = shared.shown.lock() else {
                        return;
                    };
                    match name.as_deref() {
                        Some("ActionInvoked") => {
                            let Ok((id, action)) = signal.body().deserialize::<(u32, String)>()
                            else {
                                continue;
                            };
                            // Every program's answers come by here: only ours count.
                            let Some(task) = shown.remove(&id) else {
                                continue;
                            };
                            if let Some(answer) = response(&action, task) {
                                shared.answer(answer);
                                wake();
                            }
                        }
                        Some("NotificationClosed") => {
                            if let Ok((id, _)) = signal.body().deserialize::<(u32, u32)>() {
                                shown.remove(&id);
                            }
                        }
                        _ => {}
                    }
                }
            })
            .map_err(|e| zbus::Error::InputOutput(Arc::new(e)))?;
        Ok(Desktop {
            proxy,
            markup: can.iter().any(|c| c == "body-markup"),
            icon: icon().unwrap_or_else(|| "dolisty".into()),
        })
    }

    fn show(&self, note: &Note, shared: &Shared) -> zbus::Result<()> {
        // A newer reminder of the same task takes the older one's place.
        let old = shared.shown.lock().ok().and_then(|shown| {
            shown
                .iter()
                .find(|(_, task)| **task == note.task_id)
                .map(|(id, _)| *id)
        });
        let body = if self.markup {
            escape(&note.body)
        } else {
            note.body.clone()
        };
        let mut actions = vec![OPEN, note.open.as_str()];
        if !note.task_id.is_empty() {
            actions.extend([
                DONE,
                note.done.as_str(),
                SNOOZE_SHORT,
                note.snooze_short.as_str(),
                SNOOZE_LONG,
                note.snooze_long.as_str(),
            ]);
        }
        let hints: HashMap<&str, Variant> = HashMap::from([
            ("desktop-entry", Variant::from("dolisty")),
            ("category", Variant::from("x-dolisty.reminder")),
            // GNOME and KDE leave only critical ones up until dismissed.
            (
                "urgency",
                Variant::from(if note.sticky { 2u8 } else { 1u8 }),
            ),
            // Dolisty plays its own tone, when Settings ask for one.
            ("suppress-sound", Variant::from(true)),
        ]);
        let stay: i32 = if note.sticky { 0 } else { 8000 };
        // Answers wait for the lock, so none comes before the id is known.
        let mut shown = shared.shown.lock().map_err(|_| zbus::Error::Unsupported)?;
        let id: u32 = block_on(self.proxy.call(
            "Notify",
            &(
                "Dolisty",
                old.unwrap_or(0),
                self.icon.as_str(),
                note.title.as_str(),
                body.as_str(),
                actions,
                hints,
                stay,
            ),
        ))?;
        shown.insert(id, note.task_id.clone());
        Ok(())
    }
}

async fn service(connection: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(connection, SERVICE, PATH, SERVICE).await
}

/// The next signal, or `None` once the connection is gone.
async fn next(signals: &mut (impl Stream<Item = Message> + Unpin)) -> Option<Message> {
    std::future::poll_fn(|cx| std::pin::Pin::new(&mut *signals).poll_next(cx)).await
}

/// What a click or a button asks for.
fn response(action: &str, task: String) -> Option<Response> {
    match action {
        OPEN => Some(Response::Open(task)),
        DONE if !task.is_empty() => Some(Response::Done(task)),
        SNOOZE_SHORT if !task.is_empty() => Some(Response::Snooze(10, task)),
        SNOOZE_LONG if !task.is_empty() => Some(Response::Snooze(60, task)),
        _ => None,
    }
}

/// The body can hold simple markup, so what is typed must not look like it.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Dolisty's mark as a file: an AppImage has no icon the desktop knows.
fn icon() -> Option<String> {
    let dir = dirs::cache_dir()?.join("dolisty");
    let file = dir.join("notification.png");
    let png: &[u8] = include_bytes!("../packaging/icons/128x128.png");
    if std::fs::metadata(&file).map(|m| m.len()).ok() != Some(png.len() as u64) {
        std::fs::create_dir_all(&dir).ok()?;
        std::fs::write(&file, png).ok()?;
    }
    Some(file.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_and_markup() {
        assert_eq!(response(DONE, "a".into()), Some(Response::Done("a".into())));
        assert_eq!(
            response(SNOOZE_LONG, "a".into()),
            Some(Response::Snooze(60, "a".into()))
        );
        // The test reminder has no task to complete.
        assert_eq!(response(DONE, String::new()), None);
        assert_eq!(
            response(OPEN, String::new()),
            Some(Response::Open(String::new()))
        );
        assert_eq!(escape("R&D <b>now</b>"), "R&amp;D &lt;b&gt;now&lt;/b&gt;");
    }
}
