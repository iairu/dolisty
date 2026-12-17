//! macOS only: reminders in Notification Centre, the Mac counterpart of
//! `crate::toast` (Windows notifications), with the same interface.
//!
//! The reminders of the next two weeks are handed to macOS ahead of time,
//! so they come even when Dolisty is closed. Each has the buttons Done,
//! Snooze 10 min and Snooze 1 hour; a click on the notification opens the
//! task. macOS starts Dolisty for a button when it is not running, and
//! hands the answer to [`responses`].
//!
//! Notification Centre needs Dolisty to run from its app bundle
//! (Dolisty.app, with a bundle identifier) and the person to allow it the
//! first time. When it cannot, [`Worker::failed`] is set and the window
//! shows its own reminders, as on Linux.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread};
use objc2_foundation::{NSArray, NSBundle, NSDateComponents, NSError, NSSet, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNCalendarNotificationTrigger, UNMutableNotificationContent,
    UNNotification, UNNotificationAction, UNNotificationActionOptions, UNNotificationCategory,
    UNNotificationCategoryOptions, UNNotificationPresentationOptions, UNNotificationRequest,
    UNNotificationResponse, UNNotificationSound, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};
use std::collections::HashSet;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

/// Requests handed over ahead of time: `r|<key>`.
const AHEAD: &str = "r|";
/// Snoozed reminders: `s|<task id>`.
const SNOOZED: &str = "s|";
/// Reminders shown at once: `n|<task id>`.
const NOW: &str = "n|";
/// The category whose notifications have Done and the snoozes.
const CATEGORY: &str = "task";
const DONE: &str = "done";
const SNOOZE_SHORT: &str = "snooze-10";
const SNOOZE_LONG: &str = "snooze-60";

/// One reminder, ready for Notification Centre.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Note {
    /// Names this one reminder (task and time); empty for one shown at once.
    pub key: String,
    /// Empty for the test reminder from Settings.
    pub task_id: String,
    pub title: String,
    pub body: String,
    /// When, in seconds since 1970 (UTC).
    pub at: i64,
}

/// How reminders sound, from Settings, with the button texts in the
/// language Settings pick. (Whether they stay on screen is the person's
/// choice in System Settings > Notifications on a Mac.)
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Style {
    pub sticky: bool,
    pub sound: bool,
    pub done: String,
    pub snooze_short: String,
    pub snooze_long: String,
}

impl Style {
    /// The style Settings ask for, in the current language.
    pub fn from_settings(s: &crate::core::model::Settings) -> Style {
        use crate::i18n::t;
        Style {
            sticky: s.notification_mode == "manual",
            sound: s.notification_sound,
            done: t("Done").into(),
            snooze_short: format!("{} {}", t("Snooze"), t("10 min")),
            snooze_long: format!("{} {}", t("Snooze"), t("1 hour")),
        }
    }
}

/// What the person did with a notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Response {
    Open(String),
    Done(String),
    Snooze(i64, String),
}

static RESPONSES: Mutex<Vec<Response>> = Mutex::new(Vec::new());
type Wake = Box<dyn Fn() + Send>;
static WAKE: Mutex<Option<Wake>> = Mutex::new(None);

/// The answers to notifications since the last call.
pub fn responses() -> Vec<Response> {
    RESPONSES
        .lock()
        .map(|mut r| std::mem::take(&mut *r))
        .unwrap_or_default()
}

/// Whether Notification Centre can be used: Dolisty runs from its bundle.
pub fn available() -> bool {
    NSBundle::mainBundle().bundleIdentifier().is_some()
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class
    // does not implement Drop.
    #[unsafe(super(NSObject))]
    #[name = "DolistyNotificationDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        // A reminder that comes while Dolisty is in front still shows.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            handler: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            handler.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            handler: &block2::DynBlock<dyn Fn()>,
        ) {
            let task = response
                .notification()
                .request()
                .content()
                .threadIdentifier()
                .to_string();
            let action = response.actionIdentifier().to_string();
            let answer = match action.as_str() {
                DONE if !task.is_empty() => Some(Response::Done(task)),
                SNOOZE_SHORT if !task.is_empty() => Some(Response::Snooze(10, task)),
                SNOOZE_LONG if !task.is_empty() => Some(Response::Snooze(60, task)),
                "com.apple.UNNotificationDismissActionIdentifier" => None,
                _ => Some(Response::Open(task)),
            };
            if let Some(answer) = answer {
                if let Ok(mut r) = RESPONSES.lock() {
                    r.push(answer);
                }
                if let Ok(w) = WAKE.lock() {
                    if let Some(wake) = w.as_ref() {
                        wake();
                    }
                }
            }
            handler.call(());
        }
    }
);

impl Delegate {
    fn new() -> Retained<Delegate> {
        let this = Delegate::alloc().set_ivars(());
        // SAFETY: NSObject's init.
        unsafe { msg_send![super(this), init] }
    }
}

/// Be Notification Centre's delegate. Call early in `main`, before the
/// window opens, so the answer that started Dolisty is not missed.
pub fn install() {
    if !available() {
        return;
    }
    let center = UNUserNotificationCenter::currentNotificationCenter();
    let delegate = Delegate::new();
    center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    // The centre keeps its delegate weakly: keep this one for good.
    std::mem::forget(delegate);
}

/// Repaint the window when an answer comes.
pub fn set_wake(wake: impl Fn() + Send + 'static) {
    if let Ok(mut w) = WAKE.lock() {
        *w = Some(Box::new(wake));
    }
}

fn ns(text: &str) -> Retained<NSString> {
    NSString::from_str(text)
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Ask once to show notifications. False when the person said no.
fn authorize(center: &UNUserNotificationCenter) -> bool {
    let (tx, rx) = mpsc::channel();
    let block = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
        let _ = tx.send(granted.as_bool());
    });
    center.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
        &block,
    );
    // The first time this waits for the person's answer.
    rx.recv_timeout(Duration::from_secs(600)).unwrap_or(false)
}

/// The buttons, in the current language.
fn set_categories(center: &UNUserNotificationCenter, style: &Style) {
    let action = |id: &str, title: &str| {
        UNNotificationAction::actionWithIdentifier_title_options(
            &ns(id),
            &ns(title),
            UNNotificationActionOptions::empty(),
        )
    };
    let actions = NSArray::from_retained_slice(&[
        action(DONE, &style.done),
        action(SNOOZE_SHORT, &style.snooze_short),
        action(SNOOZE_LONG, &style.snooze_long),
    ]);
    let category = UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
        &ns(CATEGORY),
        &actions,
        &NSArray::new(),
        UNNotificationCategoryOptions::empty(),
    );
    center.setNotificationCategories(&NSSet::from_retained_slice(&[category]));
}

/// Hand one reminder to Notification Centre, at `note.at` (or at once
/// when that is past).
fn add(center: &UNUserNotificationCenter, id: &str, note: &Note, style: &Style) {
    let content = UNMutableNotificationContent::new();
    content.setTitle(&ns(&note.title));
    if !note.body.is_empty() {
        content.setBody(&ns(&note.body));
    }
    // The task, for the buttons; it also groups a task's reminders.
    content.setThreadIdentifier(&ns(&note.task_id));
    if !note.task_id.is_empty() {
        content.setCategoryIdentifier(&ns(CATEGORY));
    }
    if style.sound {
        content.setSound(Some(&UNNotificationSound::defaultSound()));
    }
    let trigger = if note.at > unix_now() + 1 {
        use chrono::{Datelike, Local, TimeZone, Timelike};
        Local.timestamp_opt(note.at, 0).single().map(|when| {
            let parts = NSDateComponents::new();
            parts.setYear(when.year() as isize);
            parts.setMonth(when.month() as isize);
            parts.setDay(when.day() as isize);
            parts.setHour(when.hour() as isize);
            parts.setMinute(when.minute() as isize);
            parts.setSecond(when.second() as isize);
            UNCalendarNotificationTrigger::triggerWithDateMatchingComponents_repeats(&parts, false)
        })
    } else {
        None
    };
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &ns(id),
        &content,
        trigger.as_deref().map(|t| &**t),
    );
    let block = RcBlock::new(|error: *mut NSError| {
        if let Some(error) = unsafe { error.as_ref() } {
            eprintln!("Mac notifications: {}", error.localizedDescription());
        }
    });
    center.addNotificationRequest_withCompletionHandler(&request, Some(&block));
}

/// The identifiers of what is waiting to be shown.
fn pending(center: &UNUserNotificationCenter) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    let block = RcBlock::new(move |requests: NonNull<NSArray<UNNotificationRequest>>| {
        // SAFETY: macOS hands a valid array for the call.
        let requests = unsafe { requests.as_ref() };
        let ids: Vec<String> = requests
            .iter()
            .map(|r| r.identifier().to_string())
            .collect();
        let _ = tx.send(ids);
    });
    center.getPendingNotificationRequestsWithCompletionHandler(&block);
    rx.recv_timeout(Duration::from_secs(10)).unwrap_or_default()
}

/// The identifier and task of each notification already shown.
fn delivered(center: &UNUserNotificationCenter) -> Vec<(String, String)> {
    let (tx, rx) = mpsc::channel();
    let block = RcBlock::new(move |shown: NonNull<NSArray<UNNotification>>| {
        // SAFETY: macOS hands a valid array for the call.
        let shown = unsafe { shown.as_ref() };
        let list: Vec<(String, String)> = shown
            .iter()
            .map(|n| {
                let request = n.request();
                (
                    request.identifier().to_string(),
                    request.content().threadIdentifier().to_string(),
                )
            })
            .collect();
        let _ = tx.send(list);
    });
    center.getDeliveredNotificationsWithCompletionHandler(&block);
    rx.recv_timeout(Duration::from_secs(10)).unwrap_or_default()
}

fn remove_pending(center: &UNUserNotificationCenter, ids: &[String]) {
    if ids.is_empty() {
        return;
    }
    let ids: Vec<Retained<NSString>> = ids.iter().map(|i| ns(i)).collect();
    center.removePendingNotificationRequestsWithIdentifiers(&NSArray::from_retained_slice(&ids));
}

/// Make what macOS will show match `notes`: add the new ones, take out
/// the ones no longer wanted (with the snoozes of tasks no longer open),
/// and clear shown reminders of tasks that are done.
fn sync(
    center: &UNUserNotificationCenter,
    notes: &[Note],
    style: &Style,
    open: &HashSet<String>,
    restyle: bool,
) {
    let wanted: HashSet<String> = notes.iter().map(|n| format!("{AHEAD}{}", n.key)).collect();
    let have = pending(center);
    let stale: Vec<String> = have
        .iter()
        .filter(|id| {
            if id.starts_with(AHEAD) {
                restyle || !wanted.contains(*id)
            } else if let Some(task) = id.strip_prefix(SNOOZED) {
                !open.contains(task)
            } else {
                false
            }
        })
        .cloned()
        .collect();
    remove_pending(center, &stale);
    let kept: HashSet<&String> = have.iter().filter(|id| !stale.contains(id)).collect();
    let soon = unix_now() + 5;
    for note in notes {
        let id = format!("{AHEAD}{}", note.key);
        if !kept.contains(&id) && note.at > soon {
            add(center, &id, note, style);
        }
    }
    let done: Vec<Retained<NSString>> = delivered(center)
        .into_iter()
        .filter(|(_, task)| !task.is_empty() && !open.contains(task))
        .map(|(id, _)| ns(&id))
        .collect();
    if !done.is_empty() {
        center.removeDeliveredNotificationsWithIdentifiers(&NSArray::from_retained_slice(&done));
    }
}

/// Take the reminders of these tasks out of what macOS will show and out
/// of Notification Centre (tasks done or deleted outside the window).
pub fn forget(tasks: &HashSet<String>) {
    if !available() {
        return;
    }
    let center = UNUserNotificationCenter::currentNotificationCenter();
    let task_of_key = |key: &str| key.rsplit_once('@').map(|(id, _)| id.to_string());
    let stale: Vec<String> = pending(&center)
        .into_iter()
        .filter(|id| {
            let task = if let Some(key) = id.strip_prefix(AHEAD) {
                task_of_key(key)
            } else {
                id.strip_prefix(SNOOZED).map(str::to_string)
            };
            task.is_some_and(|t| tasks.contains(&t))
        })
        .collect();
    remove_pending(&center, &stale);
    let done: Vec<Retained<NSString>> = delivered(&center)
        .into_iter()
        .filter(|(_, task)| tasks.contains(task))
        .map(|(id, _)| ns(&id))
        .collect();
    if !done.is_empty() {
        center.removeDeliveredNotificationsWithIdentifiers(&NSArray::from_retained_slice(&done));
    }
}

/// A request to the thread that talks to Notification Centre.
enum Job {
    Sync {
        notes: Vec<Note>,
        style: Style,
        open: HashSet<String>,
        restyle: bool,
    },
    Show(Note, Style),
}

/// Talks to Notification Centre on a thread of its own, so the window
/// never waits.
pub struct Worker {
    tx: mpsc::Sender<Job>,
    /// Set when notifications cannot be shown (no bundle, or the person
    /// said no): the app then shows its own window.
    pub failed: Arc<AtomicBool>,
}

impl Worker {
    pub fn start() -> Worker {
        let (tx, rx) = mpsc::channel::<Job>();
        let failed = Arc::new(AtomicBool::new(!available()));
        let flag = failed.clone();
        if !flag.load(Ordering::Relaxed) {
            std::thread::Builder::new()
                .name("dolisty-notifications".into())
                .spawn(move || {
                    let center = UNUserNotificationCenter::currentNotificationCenter();
                    if !authorize(&center) {
                        eprintln!(
                            "Mac notifications: not allowed; Dolisty shows its own reminders"
                        );
                        flag.store(true, Ordering::Relaxed);
                        return;
                    }
                    let mut categories: Option<Style> = None;
                    while let Ok(mut job) = rx.recv() {
                        // Only the newest list matters.
                        while let Ok(next) = rx.try_recv() {
                            match next {
                                Job::Show(note, style) => show(&center, &note, &style),
                                next => job = next,
                            }
                        }
                        let style = match &job {
                            Job::Sync { style, .. } | Job::Show(_, style) => style.clone(),
                        };
                        if categories.as_ref() != Some(&style) {
                            set_categories(&center, &style);
                            categories = Some(style);
                        }
                        match job {
                            Job::Sync {
                                notes,
                                style,
                                open,
                                restyle,
                            } => sync(&center, &notes, &style, &open, restyle),
                            Job::Show(note, style) => show(&center, &note, &style),
                        }
                    }
                })
                .expect("notification thread");
        }
        Worker { tx, failed }
    }

    /// Hand these reminders to macOS (and only these). `restyle` hands
    /// over again the ones already there, after a change in Settings.
    pub fn sync(&self, notes: Vec<Note>, style: Style, open: HashSet<String>, restyle: bool) {
        let _ = self.tx.send(Job::Sync {
            notes,
            style,
            open,
            restyle,
        });
    }

    /// Show a reminder now, or at `note.at` if that is later (a snooze).
    pub fn show(&self, note: Note, style: Style) {
        let _ = self.tx.send(Job::Show(note, style));
    }
}

/// One per task: a newer one replaces it. A time ahead is a snooze.
fn show(center: &UNUserNotificationCenter, note: &Note, style: &Style) {
    let task = if note.task_id.is_empty() {
        "test"
    } else {
        note.task_id.as_str()
    };
    let id = if note.at > unix_now() + 1 {
        format!("{SNOOZED}{task}")
    } else {
        format!("{NOW}{task}")
    };
    add(center, &id, note, style);
}
