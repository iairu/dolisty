//! Copying secrets, such as the sync code: marked so that clipboard
//! histories leave them out and they are not sent to other devices.
//!
//! Windows' clipboard history (Win+V) and its cloud clipboard honour the
//! mark, as do most clipboard managers on a Mac and Klipper on Linux. The
//! secret can still be pasted as any other text.

use eframe::egui;

/// Copy a secret. Where it cannot be marked (the web app, Wayland) it is
/// copied like other text, so the button always works.
pub fn copy_secret(ctx: &egui::Context, text: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    if marked(text).is_ok() {
        return;
    }
    ctx.copy_text(text.to_string());
}

#[cfg(windows)]
fn marked(text: &str) -> Result<(), arboard::Error> {
    use arboard::SetExtWindows;
    arboard::Clipboard::new()?
        .set()
        .exclude_from_monitoring()
        .exclude_from_cloud()
        .exclude_from_history()
        .text(text)
}

#[cfg(target_os = "macos")]
fn marked(text: &str) -> Result<(), arboard::Error> {
    use arboard::SetExtApple;
    arboard::Clipboard::new()?
        .set()
        .exclude_from_history()
        .text(text)
}

/// On Linux the program that copied hands the text out, for as long as its
/// clipboard is open: it is kept until Dolisty closes.
#[cfg(all(unix, not(target_os = "macos")))]
fn marked(text: &str) -> Result<(), arboard::Error> {
    use arboard::SetExtLinux;
    use std::sync::Mutex;
    static OPEN: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);
    // On Wayland the window's own clipboard (egui's) is the one that works.
    if std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()) {
        return Err(arboard::Error::ClipboardNotSupported);
    }
    let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
    if open.is_none() {
        *open = Some(arboard::Clipboard::new()?);
    }
    match open.as_mut() {
        Some(clipboard) => clipboard.set().exclude_from_history().text(text),
        None => Err(arboard::Error::ClipboardNotSupported),
    }
}
