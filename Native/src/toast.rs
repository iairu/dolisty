//! Windows only: reminders as Windows notifications, in the corner of the
//! screen and then in the notification centre.
//!
//! The reminders of the next two weeks are handed to Windows ahead of time
//! (scheduled toasts), so they come even when Dolisty is closed, like the
//! phone apps' reminders. Their buttons are `dolisty:` links: Windows starts
//! dolisty.exe with the link, and [`activate`] completes the task, snoozes
//! the reminder or opens the task, in the window that is already open if
//! there is one.
//!
//! Nothing here needs a server or an installer step: [`register`] writes the
//! app's notification name and icon and the `dolisty:` link handler under
//! HKEY_CURRENT_USER each time Dolisty starts.

use crate::core::store::{self, Store};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use windows::core::HSTRING;
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::UI::Notifications::{
    ScheduledToastNotification, ToastNotification, ToastNotificationManager, ToastNotifier,
};

/// The name Windows files Dolisty's notifications under (the window's
/// app id too).
pub const AUMID: &str = "app.dolisty.desktop";
/// The group of reminders handed over ahead of time.
const GROUP: &str = "dolisty";
/// The group of snoozed reminders and reminders shown at once.
const NOW_GROUP: &str = "now";
/// The link scheme of the buttons.
const SCHEME: &str = "dolisty:";
/// Windows keeps a tag to 64 characters.
const TAG_MAX: usize = 64;

/// One reminder, ready for Windows.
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

/// How reminders look and sound, from Settings, with the button texts in
/// the language Settings pick.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Style {
    /// Stay on screen until dismissed (`Keep until I close it`).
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

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' => {}
            c => out.push(c),
        }
    }
    out
}

/// A task id made safe for a link: letters, digits, `-` and `_` stay, the
/// rest becomes `%XX`.
fn encode(id: &str) -> String {
    let mut out = String::new();
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
            if let Some(b) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The toast's XML: title, body, and for a task, Done and two snoozes.
pub fn xml(note: &Note, style: &Style) -> String {
    let id = encode(&note.task_id);
    let mut x = format!(
        "<toast launch=\"{SCHEME}open/{id}\" activationType=\"protocol\"{}>",
        if style.sticky && !note.task_id.is_empty() {
            " scenario=\"reminder\""
        } else {
            ""
        }
    );
    x.push_str("<visual><binding template=\"ToastGeneric\">");
    x.push_str(&format!("<text>{}</text>", escape(&note.title)));
    if !note.body.is_empty() {
        x.push_str(&format!("<text>{}</text>", escape(&note.body)));
    }
    x.push_str("</binding></visual>");
    if !note.task_id.is_empty() {
        x.push_str("<actions>");
        for (label, link) in [
            (&style.done, format!("done/{id}")),
            (&style.snooze_short, format!("snooze/10/{id}")),
            (&style.snooze_long, format!("snooze/60/{id}")),
        ] {
            x.push_str(&format!(
                "<action content=\"{}\" arguments=\"{SCHEME}{link}\" activationType=\"protocol\"/>",
                escape(label)
            ));
        }
        x.push_str("</actions>");
    }
    if style.sound {
        x.push_str("<audio src=\"ms-winsoundevent:Notification.Reminder\"/>");
    } else {
        x.push_str("<audio silent=\"true\"/>");
    }
    x.push_str("</toast>");
    x
}

/// A tag Windows accepts: the key itself when it is short enough.
fn tag(key: &str) -> String {
    if key.len() <= TAG_MAX {
        return key.to_string();
    }
    use sha2::Digest;
    let hash = sha2::Sha256::digest(key.as_bytes());
    hash.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// The task a toast is about, from its `launch` link.
fn task_of(content: &XmlDocument) -> Option<String> {
    let launch = content
        .DocumentElement()
        .ok()?
        .GetAttribute(&HSTRING::from("launch"))
        .ok()?
        .to_string_lossy();
    let id = launch.strip_prefix(SCHEME)?.strip_prefix("open/")?;
    Some(decode(id))
}

fn notifier() -> windows::core::Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))
}

fn document(note: &Note, style: &Style) -> windows::core::Result<XmlDocument> {
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml(note, style)))?;
    Ok(doc)
}

/// Seconds since 1970 as a Windows time.
fn windows_time(unix: i64) -> DateTime {
    DateTime::from_unix_secs(unix)
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Show a reminder now. One per task: a newer one replaces it.
pub fn show(note: &Note, style: &Style) -> windows::core::Result<()> {
    let toast = ToastNotification::CreateToastNotification(&document(note, style)?)?;
    let key = if note.task_id.is_empty() {
        "test".to_string()
    } else {
        note.task_id.clone()
    };
    toast.SetTag(&HSTRING::from(tag(&key)))?;
    toast.SetGroup(&HSTRING::from(NOW_GROUP))?;
    notifier()?.Show(&toast)
}

/// Show a reminder at `note.at`, whether Dolisty is running then or not.
fn schedule(
    notifier: &ToastNotifier,
    note: &Note,
    style: &Style,
    group: &str,
) -> windows::core::Result<()> {
    let toast = ScheduledToastNotification::CreateScheduledToastNotification(
        &document(note, style)?,
        windows_time(note.at),
    )?;
    let key = if group == GROUP {
        note.key.as_str()
    } else {
        note.task_id.as_str()
    };
    toast.SetTag(&HSTRING::from(tag(key)))?;
    toast.SetGroup(&HSTRING::from(group))?;
    notifier.AddToSchedule(&toast)
}

/// Make what Windows has scheduled match `notes`: add the new ones, take
/// out the ones no longer wanted (with the snoozes of tasks that are no
/// longer open), and clear shown reminders of tasks that are done.
fn sync(notes: &[Note], style: &Style, open: &HashSet<String>) -> windows::core::Result<()> {
    let notifier = notifier()?;
    let wanted: HashSet<String> = notes.iter().map(|n| tag(&n.key)).collect();
    let mut have = HashSet::new();
    for scheduled in notifier.GetScheduledToastNotifications()? {
        let group = scheduled.Group()?.to_string_lossy();
        let keep = match group.as_str() {
            GROUP => {
                let t = scheduled.Tag()?.to_string_lossy();
                let keep = wanted.contains(&t) && !have.contains(&t);
                have.insert(t);
                keep
            }
            NOW_GROUP => task_of(&scheduled.Content()?).is_some_and(|id| open.contains(&id)),
            _ => false,
        };
        if !keep {
            notifier.RemoveFromSchedule(&scheduled)?;
        }
    }
    let soon = unix_now() + 5;
    for note in notes {
        // Ones already shown are no longer in the schedule; Windows
        // refuses times past.
        if !have.contains(&tag(&note.key)) && note.at > soon {
            if let Err(e) = schedule(&notifier, note, style, GROUP) {
                eprintln!("Windows notifications: could not schedule a reminder: {e}");
            }
        }
    }
    // Reminders already on screen or in the notification centre for
    // tasks that were done or deleted since.
    let history = ToastNotificationManager::History()?;
    let aumid = HSTRING::from(AUMID);
    if let Ok(shown) = history.GetHistoryWithId(&aumid) {
        for toast in shown {
            let Some(id) = task_of(&toast.Content()?) else {
                continue;
            };
            if !id.is_empty() && !open.contains(&id) {
                let _ = history.RemoveGroupedTagWithId(&toast.Tag()?, &toast.Group()?, &aumid);
            }
        }
    }
    Ok(())
}

/// Take the reminders of these tasks out of Windows' schedule and the
/// notification centre (tasks done or deleted outside the window).
pub fn forget(tasks: &HashSet<String>) {
    let result = (|| -> windows::core::Result<()> {
        let notifier = notifier()?;
        for scheduled in notifier.GetScheduledToastNotifications()? {
            if task_of(&scheduled.Content()?).is_some_and(|id| tasks.contains(&id)) {
                notifier.RemoveFromSchedule(&scheduled)?;
            }
        }
        let history = ToastNotificationManager::History()?;
        let aumid = HSTRING::from(AUMID);
        if let Ok(shown) = history.GetHistoryWithId(&aumid) {
            for toast in shown {
                if task_of(&toast.Content()?).is_some_and(|id| tasks.contains(&id)) {
                    let _ = history.RemoveGroupedTagWithId(&toast.Tag()?, &toast.Group()?, &aumid);
                }
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("Windows notifications: {e}");
    }
}

/// A request to the thread that talks to Windows.
enum Job {
    Sync {
        notes: Vec<Note>,
        style: Style,
        open: HashSet<String>,
        restyle: bool,
    },
    Show(Note, Style),
}

/// Talks to Windows on a thread of its own, so the window never waits.
pub struct Worker {
    tx: mpsc::Sender<Job>,
    /// Set when Windows refused: the app then shows its own window.
    pub failed: Arc<AtomicBool>,
}

impl Worker {
    pub fn start() -> Worker {
        let (tx, rx) = mpsc::channel::<Job>();
        let failed = Arc::new(AtomicBool::new(false));
        let flag = failed.clone();
        std::thread::Builder::new()
            .name("dolisty-notifications".into())
            .spawn(move || {
                register();
                while let Ok(mut job) = rx.recv() {
                    // Only the newest list matters.
                    while let Ok(next) = rx.try_recv() {
                        match (&job, next) {
                            (_, Job::Show(note, style)) => {
                                report(&flag, show(&note, &style));
                            }
                            (_, next) => job = next,
                        }
                    }
                    let result = match job {
                        Job::Sync {
                            notes,
                            style,
                            open,
                            restyle,
                        } => {
                            if restyle {
                                let _ = clear_scheduled();
                            }
                            sync(&notes, &style, &open)
                        }
                        Job::Show(note, style) => show(&note, &style),
                    };
                    report(&flag, result);
                }
            })
            .expect("notification thread");
        Worker { tx, failed }
    }

    /// Hand these reminders to Windows (and only these). `restyle` hands
    /// over again the ones already there, after a change in Settings.
    pub fn sync(&self, notes: Vec<Note>, style: Style, open: HashSet<String>, restyle: bool) {
        let _ = self.tx.send(Job::Sync {
            notes,
            style,
            open,
            restyle,
        });
    }

    /// Show a reminder now.
    pub fn show(&self, note: Note, style: Style) {
        let _ = self.tx.send(Job::Show(note, style));
    }
}

fn report(flag: &AtomicBool, result: windows::core::Result<()>) {
    match result {
        Ok(()) => flag.store(false, Ordering::Relaxed),
        Err(e) => {
            eprintln!("Windows notifications: {e}");
            flag.store(true, Ordering::Relaxed);
        }
    }
}

/// What Windows has scheduled for Dolisty, one line each: group, tag and
/// the task (`dolisty.exe --notifications-scheduled`, for the install
/// check).
pub fn scheduled() -> windows::core::Result<Vec<String>> {
    let mut out = Vec::new();
    for s in notifier()?.GetScheduledToastNotifications()? {
        out.push(format!(
            "{}\t{}\t{}",
            s.Group()?.to_string_lossy(),
            s.Tag()?.to_string_lossy(),
            task_of(&s.Content()?).unwrap_or_default()
        ));
    }
    Ok(out)
}

/// Register and show the test reminder (`dolisty.exe
/// --notifications-test`, for the install check).
pub fn show_test() -> windows::core::Result<()> {
    register();
    let store = Store::patient(store::data_dir(), store::PATIENCE);
    let (data, _) = store.load();
    crate::i18n::set(&data.settings.language);
    let note = Note {
        key: String::new(),
        task_id: String::new(),
        title: crate::i18n::t("This is how reminders look").into(),
        body: "Dolisty".into(),
        at: 0,
    };
    show(&note, &Style::from_settings(&data.settings))
}

/// Take every reminder Dolisty handed over out of Windows' schedule.
fn clear_scheduled() -> windows::core::Result<()> {
    let notifier = notifier()?;
    for scheduled in notifier.GetScheduledToastNotifications()? {
        if scheduled.Group()? == GROUP {
            notifier.RemoveFromSchedule(&scheduled)?;
        }
    }
    Ok(())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn set_value(key: &str, name: Option<&str>, value: &str) {
    use windows_sys::Win32::System::Registry::{RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
    let key = wide(key);
    let name = name.map(wide);
    let data = wide(value);
    // SAFETY: every pointer is to a NUL-terminated buffer that outlives
    // the call; the length is that of `data` in bytes.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr()),
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        );
    }
}

/// The icon Windows shows beside Dolisty's notifications.
fn icon_file() -> Option<PathBuf> {
    let path = store::data_dir().join("notification-icon.png");
    let png: &[u8] = include_bytes!("../packaging/icons/256x256.png");
    let same = std::fs::metadata(&path).is_ok_and(|m| m.len() == png.len() as u64);
    if !same {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, png).ok()?;
    }
    Some(path)
}

/// Tell Windows Dolisty's notification name and icon, and that `dolisty:`
/// links open in this dolisty.exe. Per user, no administrator needed; run
/// on every start so a moved or updated exe takes over.
pub fn register() {
    let base = format!("Software\\Classes\\AppUserModelId\\{AUMID}");
    set_value(&base, Some("DisplayName"), "Dolisty");
    if let Some(icon) = icon_file() {
        set_value(&base, Some("IconUri"), &icon.to_string_lossy());
    }
    set_value(&base, Some("IconBackgroundColor"), "FFE8321F");
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy();
    set_value("Software\\Classes\\dolisty", None, "URL:Dolisty");
    set_value("Software\\Classes\\dolisty", Some("URL Protocol"), "");
    set_value(
        "Software\\Classes\\dolisty\\DefaultIcon",
        None,
        &format!("\"{exe}\",0"),
    );
    set_value(
        "Software\\Classes\\dolisty\\shell\\open\\command",
        None,
        &format!("\"{exe}\" \"%1\""),
    );
}

/// What a `dolisty:` link asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    Open(String),
    Done(String),
    Snooze(i64, String),
}

/// Read a `dolisty:` link (Windows may add `//` or a trailing `/`).
pub fn parse(url: &str) -> Option<Link> {
    let rest = url.get(..SCHEME.len())?;
    if !rest.eq_ignore_ascii_case(SCHEME) {
        return None;
    }
    let rest = url[SCHEME.len()..]
        .trim_start_matches('/')
        .trim_end_matches('/');
    let mut parts = rest.splitn(3, '/');
    match parts.next()? {
        "open" => Some(Link::Open(decode(parts.next().unwrap_or("")))),
        "done" => Some(Link::Done(decode(parts.next()?))),
        "snooze" => {
            let minutes: i64 = parts.next()?.parse().ok()?;
            Some(Link::Snooze(
                minutes.clamp(1, 24 * 60),
                decode(parts.next()?),
            ))
        }
        _ => None,
    }
}

/// The file through which a second dolisty.exe asks the open window to
/// show a task.
pub fn open_request_file() -> PathBuf {
    store::data_dir().join("open-task.request")
}

/// What `main` should do after a link was handled.
pub enum Next {
    /// Nothing more: exit.
    Exit,
    /// Open the window (none was open), on this task if not empty.
    Window(String),
}

/// Act on a `dolisty:` link from a notification button.
pub fn activate(url: &str) -> Next {
    let Some(link) = parse(url) else {
        return Next::Window(String::new());
    };
    match link {
        Link::Done(id) => {
            // The same as `dolisty done <id>`; an open window takes the
            // change in from the file.
            crate::cli::main(&["done".to_string(), id]);
            Next::Exit
        }
        Link::Snooze(minutes, id) => {
            let store = Store::patient(store::data_dir(), store::PATIENCE);
            let (data, _) = store.load();
            crate::i18n::set(&data.settings.language);
            if let Some(task) = data.task(&id).filter(|t| !t.is_checked) {
                let note = Note {
                    key: String::new(),
                    task_id: id.clone(),
                    title: task.display_title().to_string(),
                    body: data.project_name(task.project_id.as_deref()),
                    at: unix_now() + minutes * 60,
                };
                let style = Style::from_settings(&data.settings);
                if let Ok(notifier) = notifier() {
                    let _ = schedule(&notifier, &note, &style, NOW_GROUP);
                }
            }
            Next::Exit
        }
        Link::Open(id) => {
            if let Some(window) = running_window() {
                let _ = std::fs::write(open_request_file(), &id);
                bring_forward(window);
                Next::Exit
            } else {
                Next::Window(id)
            }
        }
    }
}

/// The main window of a Dolisty that is already running (from this exe).
pub(crate) fn running_window() -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId,
    };
    struct Search {
        exe: String,
        me: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn each(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = &mut *(data as *mut Search);
        let mut title = [0u16; 64];
        let n = GetWindowTextW(hwnd, title.as_mut_ptr(), title.len() as i32);
        if String::from_utf16_lossy(&title[..n.max(0) as usize]) != "Dolisty" {
            return 1;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == search.me {
            return 1;
        }
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return 1;
        }
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        if ok != 0
            && String::from_utf16_lossy(&path[..len as usize]).eq_ignore_ascii_case(&search.exe)
        {
            search.found = Some(hwnd);
            return 0;
        }
        1
    }
    let exe = std::env::current_exe().ok()?.to_string_lossy().into_owned();
    let mut search = Search {
        exe,
        me: unsafe { GetCurrentProcessId() },
        found: None,
    };
    // SAFETY: the callback only runs during EnumWindows, while `search`
    // is alive.
    unsafe {
        EnumWindows(Some(each), &mut search as *mut Search as LPARAM);
    }
    search.found
}

pub(crate) fn bring_forward(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    // SAFETY: plain calls on a window handle; a stale handle fails quietly.
    unsafe {
        ShowWindow(hwnd, SW_SHOW);
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
        // A window that is in front already, or that Windows does not let
        // come forward, notices nothing of the above. It looks for what was
        // left for it when it draws, so have it draw.
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_round_trip() {
        let id = "a1b2-c3 & d/é";
        let note = Note {
            key: format!("{id}@202612101030"),
            task_id: id.into(),
            title: "Call <Anna> & \"Bob\"".into(),
            body: "10:30 · Work".into(),
            at: 0,
        };
        let style = Style {
            sticky: true,
            sound: false,
            done: "Done".into(),
            snooze_short: "Snooze 10 min".into(),
            snooze_long: "Snooze 1 hour".into(),
        };
        let x = xml(&note, &style);
        assert!(x.contains("scenario=\"reminder\""));
        assert!(x.contains("Call &lt;Anna&gt; &amp; &quot;Bob&quot;"));
        assert!(x.contains("<audio silent=\"true\"/>"));
        let enc = encode(id);
        assert_eq!(
            parse(&format!("dolisty:done/{enc}")),
            Some(Link::Done(id.into()))
        );
        assert_eq!(
            parse(&format!("dolisty://snooze/10/{enc}/")),
            Some(Link::Snooze(10, id.into()))
        );
        assert_eq!(parse("DOLISTY:open/"), Some(Link::Open(String::new())));
        assert_eq!(parse("https://example.com"), None);
        assert_eq!(tag(&"x".repeat(80)).len(), 32);
    }
}
