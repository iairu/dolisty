//! `dolisty:add?…` links (see `core::capture`): the "Save to Dolisty"
//! bookmarklet and scripts open them, the system starts a second dolisty
//! with the link, and that one hands it to the window already open, or
//! opens the window itself.
//!
//! On Windows the `dolisty:` scheme is registered with the notifications
//! (`toast::register`); on Linux `register` below adds it to the desktop.

#[cfg(unix)]
use std::sync::{Arc, Mutex};

/// Where an open window listens for links (Linux and Mac).
#[cfg(unix)]
fn socket_path() -> std::path::PathBuf {
    crate::core::store::data_dir().join("links.sock")
}

/// Whether a window listens for links, without telling it anything.
#[cfg(unix)]
pub fn answers() -> bool {
    std::os::unix::net::UnixStream::connect(socket_path()).is_ok()
}

/// The file a second dolisty.exe leaves links in (Windows).
#[cfg(windows)]
fn request_file() -> std::path::PathBuf {
    crate::core::store::data_dir().join("capture.request")
}

/// Hand a link to the window that is open. False when none is.
#[cfg(unix)]
pub fn send(link: &str) -> bool {
    use std::io::Write;
    std::os::unix::net::UnixStream::connect(socket_path())
        .and_then(|mut s| s.write_all(link.as_bytes()))
        .is_ok()
}

#[cfg(windows)]
pub fn send(link: &str) -> bool {
    use std::io::Write;
    let Some(window) = crate::toast::running_window() else {
        return false;
    };
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(request_file())
        .and_then(|mut f| writeln!(f, "{}", link.replace(['\r', '\n'], " ")));
    if written.is_err() {
        return false;
    }
    crate::toast::bring_forward(window);
    true
}

#[cfg(not(any(unix, windows)))]
pub fn send(_link: &str) -> bool {
    false
}

/// What a second Dolisty sends to ask the open window to show itself.
pub const SHOW: &str = "dolisty:show";

/// What `dolisty --quick-add` sends to ask the open window for quick add:
/// the shortcut to bind in the desktop's own keyboard settings where
/// Dolisty cannot take one itself (Wayland).
pub const QUICK_ADD: &str = "dolisty:quick-add";

/// The argument that opens quick add.
pub const QUICK_ADD_ARG: &str = "--quick-add";

/// Dolisty was started again while it already runs (its window open, or
/// closed into the tray): bring that window forward instead of starting a
/// second copy. False when no Dolisty is running.
#[cfg(unix)]
pub fn show_running() -> bool {
    // The window shows itself after any message (see `ui::Window::desktop`);
    // `SHOW` is no capture link, so nothing is added.
    send(SHOW)
}

#[cfg(windows)]
pub fn show_running() -> bool {
    let Some(window) = crate::toast::running_window() else {
        return false;
    };
    // An empty request asks the window to show itself and come forward
    // (`App::open_requests`), which also marks it as no longer hidden in
    // the tray. One already left (a task from a notification) says the same.
    let file = crate::toast::open_request_file();
    if !file.exists() {
        let _ = std::fs::write(&file, "");
    }
    crate::toast::bring_forward(window);
    true
}

#[cfg(not(any(unix, windows)))]
pub fn show_running() -> bool {
    false
}

/// Links left for this window by a second dolisty.exe.
#[cfg(windows)]
pub fn take_requests() -> Vec<String> {
    let file = request_file();
    let Ok(text) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let _ = std::fs::remove_file(&file);
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// The links that reached the open window.
#[cfg(unix)]
pub struct Inbox {
    got: Arc<Mutex<Vec<String>>>,
    /// This window listens, not one opened before it.
    ours: bool,
}

#[cfg(unix)]
impl Inbox {
    /// Listen for links, waking the window when one arrives.
    pub fn listen(ctx: eframe::egui::Context) -> Inbox {
        #[cfg(not(target_os = "macos"))]
        register();
        let got: Arc<Mutex<Vec<String>>> = Arc::default();
        let path = socket_path();
        let mut ours = false;
        // Another window already listens: leave it be. Otherwise the socket
        // is left over from a window that did not close cleanly.
        if std::os::unix::net::UnixStream::connect(&path).is_err() {
            let _ = std::fs::remove_file(&path);
            if let Ok(listener) = std::os::unix::net::UnixListener::bind(&path) {
                ours = true;
                let inbox = got.clone();
                let _ = std::thread::Builder::new()
                    .name("dolisty-links".into())
                    .spawn(move || {
                        use std::io::Read;
                        for stream in listener.incoming().flatten() {
                            let mut text = String::new();
                            if stream.take(64 * 1024).read_to_string(&mut text).is_ok()
                                && !text.trim().is_empty()
                            {
                                if let Ok(mut v) = inbox.lock() {
                                    v.push(text.trim().to_string());
                                }
                                ctx.request_repaint();
                            }
                        }
                    });
            }
        }
        Inbox { got, ours }
    }

    /// The window closes: from here on a Dolisty started again opens a
    /// window of its own.
    pub fn close(self) -> Vec<String> {
        if self.ours {
            let _ = std::fs::remove_file(socket_path());
        }
        self.take()
    }

    pub fn take(&self) -> Vec<String> {
        self.got
            .lock()
            .map(|mut v| std::mem::take(&mut *v))
            .unwrap_or_default()
    }
}

/// Tell the desktop that `dolisty:` links open in this Dolisty, per user.
/// Written again only when the app has moved (an AppImage in a new place,
/// an update to another path).
#[cfg(all(unix, not(target_os = "macos")))]
pub fn register() {
    let exe = std::env::var_os("APPIMAGE")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    let (Some(exe), Some(data)) = (exe, dirs::data_dir()) else {
        return;
    };
    let dir = data.join("applications");
    let file = dir.join("app.dolisty.links.desktop");
    let body = format!(
        "[Desktop Entry]\nType=Application\nName=Dolisty\nComment=Save pages and text to Dolisty\nExec=\"{}\" %u\nIcon=app.dolisty.desktop\nNoDisplay=true\nTerminal=false\nMimeType=x-scheme-handler/dolisty;\n",
        exe.display().to_string().replace('"', "\\\"")
    );
    if std::fs::read_to_string(&file).ok().as_deref() == Some(body.as_str()) {
        return;
    }
    if std::fs::create_dir_all(&dir).is_err() || std::fs::write(&file, body).is_err() {
        return;
    }
    let quiet = |cmd: &mut std::process::Command| {
        let _ = cmd
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    };
    quiet(std::process::Command::new("xdg-mime").args([
        "default",
        "app.dolisty.links.desktop",
        "x-scheme-handler/dolisty",
    ]));
    quiet(std::process::Command::new("update-desktop-database").arg(&dir));
}
