//! The global quick-add shortcut, the tray icon (Windows) or menu bar icon
//! (Mac), and the Mac's menu bar (`crate::mac`). All live on the main
//! thread with the window and wake it when used.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// Whether this build has a tray icon (on a Mac, the menu bar icon and the
/// Dock) to close into.
pub const HAS_TRAY: bool = cfg!(any(windows, target_os = "macos"));
/// Whether this build can set a system-wide shortcut.
pub const AVAILABLE: bool = true;

/// Said under the shortcut in Settings.
pub const NOTE: &str = if cfg!(target_os = "linux") {
    crate::i18n::mark("Opens quick add from any app while Dolisty runs. On Linux this works in X11 sessions; under Wayland, bind the command dolisty --quick-add in the system's keyboard settings.")
} else {
    crate::i18n::mark("Opens quick add from any app while Dolisty runs.")
};

/// What the shortcut or the tray menu asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    QuickAdd,
    Show,
    Quit,
    /// From the Mac's menu bar.
    Menu(crate::ui::MenuCommand),
}

/// Read "Ctrl+Alt+Space" into a hotkey.
pub fn parse(spec: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut code = None;
    for part in spec.split('+').map(|p| p.trim().to_lowercase()) {
        match part.as_str() {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" | "option" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            "super" | "win" | "cmd" | "meta" => mods |= Modifiers::META,
            "space" => code = Some(Code::Space),
            "enter" | "return" => code = Some(Code::Enter),
            k if k.len() == 1 => {
                let c = k.chars().next()?;
                code = Some(match c {
                    'a' => Code::KeyA,
                    'd' => Code::KeyD,
                    'n' => Code::KeyN,
                    'q' => Code::KeyQ,
                    't' => Code::KeyT,
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    Some(HotKey::new(Some(mods).filter(|m| !m.is_empty()), code?))
}

pub struct Hotkeys {
    manager: Option<GlobalHotKeyManager>,
    current: Option<(String, HotKey)>,
    pub error: Option<String>,
    #[cfg(any(windows, target_os = "macos"))]
    tray: Option<tray::Tray>,
    #[cfg(target_os = "macos")]
    menubar: Option<crate::mac::MenuBar>,
    #[cfg(target_os = "macos")]
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
}

/// Menu items picked, in the tray menu or the menu bar, by id.
#[cfg(any(windows, target_os = "macos"))]
static MENU: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

impl Hotkeys {
    /// Must be called on the main thread. `wake` repaints the window.
    pub fn new(wake: impl Fn() + Send + Sync + Clone + 'static) -> Hotkeys {
        let w = wake.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
            PENDING.lock().unwrap().push(e);
            w();
        }));
        #[cfg(any(windows, target_os = "macos"))]
        {
            let w = wake.clone();
            tray_icon::menu::MenuEvent::set_event_handler(Some(std::sync::Arc::new(
                move |e: tray_icon::menu::MenuEvent| {
                    MENU.lock().unwrap().push(e.id.0.clone());
                    w();
                },
            )));
        }
        #[cfg(target_os = "macos")]
        crate::mac::watch_dock({
            let w = wake.clone();
            move || w()
        });
        let (manager, error) = match GlobalHotKeyManager::new() {
            Ok(m) => (Some(m), None),
            Err(e) => (
                None,
                Some(crate::i18n::tf!(
                    "The global shortcut is not available here: {error}",
                    error = e
                )),
            ),
        };
        Hotkeys {
            manager,
            current: None,
            error,
            #[cfg(windows)]
            tray: tray::Tray::new(wake),
            // On a Mac the menu bar icon is there only while Dolisty is
            // kept running with its window closed (see `keep_tray`).
            #[cfg(target_os = "macos")]
            tray: None,
            #[cfg(target_os = "macos")]
            menubar: crate::mac::MenuBar::install(),
            #[cfg(target_os = "macos")]
            wake: std::sync::Arc::new(wake),
        }
    }

    pub fn has_tray(&self) -> bool {
        #[cfg(windows)]
        return self.tray.is_some();
        // The Dock icon brings the window back even without the menu bar
        // icon.
        #[cfg(target_os = "macos")]
        return true;
        #[cfg(not(any(windows, target_os = "macos")))]
        false
    }

    /// Mac: show the menu bar icon while closing the window keeps Dolisty
    /// running (Settings), and take it away otherwise.
    pub fn keep_tray(&mut self, on: bool) {
        #[cfg(target_os = "macos")]
        if on != self.tray.is_some() {
            self.tray = if on {
                let wake = self.wake.clone();
                tray::Tray::new(move || wake())
            } else {
                None
            };
        }
        #[cfg(not(target_os = "macos"))]
        let _ = on;
    }

    /// Follow the shortcut chosen in Settings.
    pub fn set(&mut self, spec: &str) {
        if self.current.as_ref().map(|c| c.0.as_str()) == Some(spec)
            || (spec.is_empty() && self.current.is_none())
        {
            return;
        }
        let Some(manager) = &self.manager else {
            return;
        };
        if let Some((_, old)) = self.current.take() {
            let _ = manager.unregister(old);
        }
        if spec.is_empty() {
            return;
        }
        match parse(spec) {
            Some(key) => match manager.register(key) {
                Ok(()) => {
                    self.current = Some((spec.to_string(), key));
                    self.error = None;
                }
                Err(e) => {
                    // Remember the attempt so it is not retried every frame.
                    self.current = Some((spec.to_string(), key));
                    self.error = Some(crate::i18n::tf!(
                        "{shortcut} could not be taken: {error}",
                        shortcut = spec,
                        error = e
                    ));
                }
            },
            None => {
                self.error = Some(crate::i18n::tf!(
                    "{shortcut} is not a shortcut Dolisty knows",
                    shortcut = spec
                ))
            }
        }
    }

    /// What happened since the last frame.
    pub fn events(&mut self) -> Vec<Event> {
        let mut out: Vec<Event> = std::mem::take(&mut *PENDING.lock().unwrap())
            .into_iter()
            .filter(|e| {
                e.state == HotKeyState::Pressed
                    && self.current.as_ref().is_some_and(|c| c.1.id() == e.id)
            })
            .map(|_| Event::QuickAdd)
            .collect();
        #[cfg(any(windows, target_os = "macos"))]
        for id in std::mem::take(&mut *MENU.lock().unwrap()) {
            if let Some(event) = self.tray.as_ref().and_then(|t| t.event(&id)) {
                out.push(event);
            }
            #[cfg(target_os = "macos")]
            if let Some(command) = self.menubar.as_ref().and_then(|m| m.command(&id)) {
                out.push(Event::Menu(command));
            }
        }
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(tray) = &self.tray {
            out.extend(tray.clicks());
        }
        #[cfg(target_os = "macos")]
        if crate::mac::reopen_requested() {
            out.push(Event::Show);
        }
        out.dedup();
        out
    }
}

static PENDING: std::sync::Mutex<Vec<GlobalHotKeyEvent>> = std::sync::Mutex::new(Vec::new());

#[cfg(any(windows, target_os = "macos"))]
mod tray {
    use super::Event;
    use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

    static CLICKS: std::sync::Mutex<u32> = std::sync::Mutex::new(0);

    pub struct Tray {
        _icon: TrayIcon,
        quick: MenuItem,
        show: MenuItem,
        quit: MenuItem,
    }

    impl Tray {
        pub fn new(wake: impl Fn() + Send + Sync + Clone + 'static) -> Option<Tray> {
            // A Mac's menu bar shows a black-and-clear mark that it tints
            // itself (a "template").
            #[cfg(target_os = "macos")]
            let png = include_bytes!("../packaging/icons/menubar-template.png");
            #[cfg(not(target_os = "macos"))]
            let png = include_bytes!("../packaging/icons/32x32.png");
            let img = image::load_from_memory(png).ok()?.to_rgba8();
            let (w, h) = img.dimensions();
            let icon = tray_icon::Icon::from_rgba(img.into_raw(), w, h).ok()?;
            let quick = MenuItem::new(crate::i18n::t("Quick add"), true, None);
            let show = MenuItem::new(crate::i18n::t("Open Dolisty"), true, None);
            let quit = MenuItem::new(crate::i18n::t("Quit"), true, None);
            let menu = Menu::new();
            menu.append_items(&[&quick, &show, &PredefinedMenuItem::separator(), &quit])
                .ok()?;
            TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    ..
                } = e
                {
                    *CLICKS.lock().unwrap() += 1;
                    wake();
                }
            }));
            let builder = TrayIconBuilder::new();
            #[cfg(target_os = "macos")]
            let builder = builder.with_icon_templated(icon);
            #[cfg(not(target_os = "macos"))]
            let builder = builder.with_icon(icon);
            let icon = builder
                .with_tooltip("Dolisty")
                .with_menu(Box::new(menu))
                // A Mac opens the menu bar icon's menu on a click.
                .with_menu_on_left_click(cfg!(target_os = "macos"))
                .build()
                .ok()?;
            Some(Tray {
                _icon: icon,
                quick,
                show,
                quit,
            })
        }

        /// What the tray menu item `id` asks for, if it is one of its.
        pub fn event(&self, id: &str) -> Option<Event> {
            if id == self.quick.id().0 {
                Some(Event::QuickAdd)
            } else if id == self.show.id().0 {
                Some(Event::Show)
            } else if id == self.quit.id().0 {
                Some(Event::Quit)
            } else {
                None
            }
        }

        /// A click on the icon itself shows the window.
        pub fn clicks(&self) -> Vec<Event> {
            let mut out = Vec::new();
            let mut clicks = CLICKS.lock().unwrap();
            if *clicks > 0 {
                out.push(Event::Show);
                *clicks = 0;
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_read() {
        for spec in [
            "Ctrl+Alt+Space",
            "Ctrl+Shift+Space",
            "Ctrl+Alt+A",
            "Ctrl+Shift+A",
            "Alt+Shift+Q",
        ] {
            assert!(parse(spec).is_some(), "{spec}");
        }
        assert!(parse("Ctrl+Alt+F13").is_none());
        assert_eq!(parse("ctrl + alt + space"), parse("Ctrl+Alt+Space"));
    }
}
