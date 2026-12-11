#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(feature = "cloud")]
pub mod cloud;
pub mod core;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod hotkey;
pub mod i18n;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod links;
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

// The web app uses stand-ins with the same names for the parts a browser
// cannot do (global shortcut, network sync).
#[cfg(target_arch = "wasm32")]
pub use web::{hotkey, net};

/// Whether this is the web app.
pub const WEB: bool = cfg!(target_arch = "wasm32");
