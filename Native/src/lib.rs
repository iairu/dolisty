#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
/// Dated, encrypted backups and bringing them back.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod backup;
/// Copying secrets, kept out of clipboard histories.
#[cfg(feature = "gui")]
pub mod clipboard;
#[cfg(feature = "cloud")]
pub mod cloud;
pub mod core;
/// Settings → About: an AppImage in the applications menu.
#[cfg(all(target_os = "linux", feature = "gui"))]
pub mod appmenu;
/// Errors that stay in one place, and crash reports.
#[cfg(feature = "gui")]
pub mod crash;
/// Reports of a window that did not answer.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod freeze;
/// Which way the window is drawn (`--graphics`).
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod graphics;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod fonts;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod hotkey;
pub mod i18n;
#[cfg(all(feature = "gui", unix, not(target_arch = "wasm32")))]
pub mod interrupt;
/// The key of the saved sign-ins, in the system's credential store.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod keychain;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod links;
#[cfg(all(target_os = "linux", feature = "gui"))]
pub mod linuxnote;
#[cfg(all(target_os = "macos", feature = "gui"))]
pub mod mac;
#[cfg(all(target_os = "macos", feature = "gui"))]
pub mod macnote;
/// `dolisty mcp`: lets Claude read and manage tasks (off until turned on).
#[cfg(not(target_arch = "wasm32"))]
pub mod mcp;
#[cfg(not(target_arch = "wasm32"))]
pub mod net;
pub mod ollama;
/// Opening again after a crash or a graphics driver reset, and safe starts.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod relaunch;
#[cfg(feature = "gui")]
pub mod screen;
#[cfg(feature = "gui")]
pub mod sharpness;
#[cfg(feature = "gui")]
pub mod sound;
pub mod support;
/// Settings → Terminal command: put `dolisty` on the PATH.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod terminal;
#[cfg(all(windows, feature = "gui"))]
pub mod toast;
#[cfg(feature = "gui")]
pub mod ui;
/// The daily look for a new version, and the signature it must carry.
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod update;
#[cfg(target_arch = "wasm32")]
pub mod web;
#[cfg(all(windows, feature = "gui"))]
pub mod win;
/// Reminders handed to the system's notifications: Windows notifications or
/// the Mac's Notification Centre, with the same interface.
#[cfg(all(any(windows, target_os = "macos"), feature = "gui"))]
pub mod sysnote {
    #[cfg(target_os = "macos")]
    pub use crate::macnote::*;
    #[cfg(windows)]
    pub use crate::toast::*;
}

/// Take back from the system the reminders of tasks that a command outside
/// the window completed or deleted (the command line, a Windows
/// notification's Done button, the MCP server), so they do not come while
/// Dolisty is closed. `before` is [`core::model::AppData::reminding`] from
/// before the change. An open window does the same by itself.
#[cfg(not(target_arch = "wasm32"))]
pub fn take_back_reminders(
    before: &std::collections::HashSet<String>,
    data: &core::model::AppData,
) {
    let now = data.reminding();
    let gone: std::collections::HashSet<String> = before.difference(&now).cloned().collect();
    #[cfg(all(any(windows, target_os = "macos"), feature = "gui"))]
    if !gone.is_empty() {
        sysnote::forget(&gone);
    }
    #[cfg(not(all(any(windows, target_os = "macos"), feature = "gui")))]
    let _ = gone;
}

// The web app uses stand-ins with the same names for the parts a browser
// cannot do (global shortcut, network sync).
#[cfg(target_arch = "wasm32")]
pub use web::{hotkey, net};

/// Whether this is the web app.
pub const WEB: bool = cfg!(target_arch = "wasm32");
