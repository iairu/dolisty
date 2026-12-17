//! The browser has no global shortcut or tray; this stands in for
//! `crate::hotkey` so the interface code stays the same.

pub const HAS_TRAY: bool = false;
pub fn tray_available() -> bool {
    false
}
pub fn wayland() -> bool {
    false
}
pub fn hide_command() -> eframe::egui::ViewportCommand {
    eframe::egui::ViewportCommand::Visible(false)
}
pub const NOTE: &str = "";
/// Whether this build can set a system-wide shortcut.
pub const AVAILABLE: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    QuickAdd,
    Show,
    Quit,
    Menu(crate::ui::MenuCommand),
}

pub struct Hotkeys;

impl Hotkeys {
    pub fn new(_wake: impl Fn() + 'static) -> Hotkeys {
        Hotkeys
    }
    pub fn has_tray(&self) -> bool {
        false
    }
    pub fn set(&mut self, _spec: &str) {}
    pub fn keep_tray(&mut self, _on: bool) {}
    pub fn events(&mut self) -> Vec<Event> {
        Vec::new()
    }
}
