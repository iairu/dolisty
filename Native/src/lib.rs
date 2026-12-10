#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
#[cfg(feature = "cloud")]
pub mod cloud;
pub mod core;
#[cfg(all(feature = "gui", not(target_arch = "wasm32")))]
pub mod hotkey;
pub mod i18n;
#[cfg(not(target_arch = "wasm32"))]
pub mod net;
pub mod ollama;
#[cfg(feature = "gui")]
pub mod sound;
#[cfg(feature = "gui")]
pub mod ui;
#[cfg(target_arch = "wasm32")]
pub mod web;
#[cfg(all(windows, feature = "gui"))]
pub mod toast;
#[cfg(all(windows, feature = "gui"))]
pub mod win;

// The web app uses stand-ins with the same names for the parts a browser
// cannot do (global shortcut, network sync).
#[cfg(target_arch = "wasm32")]
pub use web::{hotkey, net};

/// Whether this is the web app.
pub const WEB: bool = cfg!(target_arch = "wasm32");
