pub mod cli;
pub mod core;
#[cfg(feature = "gui")]
pub mod hotkey;
pub mod i18n;
pub mod net;
pub mod ollama;
#[cfg(feature = "gui")]
pub mod sound;
#[cfg(feature = "gui")]
pub mod ui;
#[cfg(all(windows, feature = "gui"))]
pub mod win;
