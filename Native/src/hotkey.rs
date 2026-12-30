//! The global quick-add shortcut, the tray icon (Windows and Linux) or menu
//! bar icon (Mac), and the Mac's menu bar (`crate::mac`). All live on the
//! main thread with the window and wake it when used; the Linux tray talks
//! D-Bus from a thread of its own and hands its clicks over the same way.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// Whether this build has a tray icon (on a Mac, the menu bar icon and the
/// Dock) to close into. On Linux it also takes a desktop that shows tray
/// icons: see [`tray_available`].
pub const HAS_TRAY: bool = cfg!(any(windows, target_os = "macos", target_os = "linux"));

/// How long a shortcut another app holds, or a tray the desktop did not
/// take yet, waits before it is tried again.
const RETRY: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether closing the window can keep Dolisty running in the tray now:
/// always on a Mac (the Dock brings it back), on Windows once the tray icon
/// exists, and on Linux while the desktop shows it.
pub fn tray_available() -> bool {
    #[cfg(target_os = "macos")]
    return true;
    #[cfg(not(target_os = "macos"))]
    TRAY_UP.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(target_os = "macos"))]
static TRAY_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the window lives in a Wayland session, where a program can
/// neither hide its window nor bring it back from minimised itself.
pub fn wayland() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

/// What takes the window out of sight when it closes into the tray: hidden,
/// or minimised under Wayland, which cannot hide a window.
pub fn hide_command() -> eframe::egui::ViewportCommand {
    if wayland() {
        eframe::egui::ViewportCommand::Minimized(true)
    } else {
        eframe::egui::ViewportCommand::Visible(false)
    }
}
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
    /// When the shortcut in `current` could not be taken, for trying again.
    failed: Option<std::time::Instant>,
    pub error: Option<String>,
    #[cfg(any(windows, target_os = "macos"))]
    tray: Option<tray::Tray>,
    /// Windows: when the tray icon could not be made, for trying again.
    #[cfg(windows)]
    tray_failed: Option<std::time::Instant>,
    #[cfg(windows)]
    wake: std::sync::Arc<dyn Fn() + Send + Sync>,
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
        // Linux: the tray icon, on a thread of its own, once the desktop
        // takes it.
        #[cfg(target_os = "linux")]
        linux_tray::start(wake.clone());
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
        #[cfg(windows)]
        let tray = tray::Tray::new(wake.clone());
        #[cfg(windows)]
        TRAY_UP.store(tray.is_some(), std::sync::atomic::Ordering::Relaxed);
        Hotkeys {
            manager,
            current: None,
            failed: None,
            error,
            #[cfg(windows)]
            tray_failed: tray.is_none().then(std::time::Instant::now),
            #[cfg(windows)]
            tray,
            #[cfg(windows)]
            wake: std::sync::Arc::new(wake),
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
        // The Dock icon brings the window back on a Mac even without the
        // menu bar icon.
        tray_available()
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
        let same = self.current.as_ref().map(|c| c.0.as_str()) == Some(spec);
        // A shortcut another app held is tried again now and then: that app
        // may have let it go, or started first at sign-in.
        let retry = same && self.failed.is_some_and(|at| at.elapsed() >= RETRY);
        if (same && !retry) || (spec.is_empty() && self.current.is_none()) {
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
                    self.failed = None;
                    self.error = None;
                }
                Err(e) => {
                    // Remember the attempt so it is not retried every frame.
                    self.current = Some((spec.to_string(), key));
                    self.failed = Some(std::time::Instant::now());
                    self.error = Some(crate::i18n::tf!(
                        "{shortcut} could not be taken: {error}",
                        shortcut = spec,
                        error = e
                    ));
                }
            },
            None => {
                self.failed = None;
                self.error = Some(crate::i18n::tf!(
                    "{shortcut} is not a shortcut Dolisty knows",
                    shortcut = spec
                ))
            }
        }
    }

    /// What happened since the last frame.
    pub fn events(&mut self) -> Vec<Event> {
        // Windows: a tray icon that could not be made at start is tried
        // again (the system itself re-adds one Explorer lost).
        #[cfg(windows)]
        if self.tray.is_none() && self.tray_failed.is_some_and(|at| at.elapsed() >= RETRY) {
            let wake = self.wake.clone();
            self.tray = tray::Tray::new(move || wake());
            self.tray_failed = self.tray.is_none().then(std::time::Instant::now);
            TRAY_UP.store(self.tray.is_some(), std::sync::atomic::Ordering::Relaxed);
        }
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
        #[cfg(target_os = "linux")]
        out.extend(linux_tray::take());
        out.dedup();
        out
    }
}

static PENDING: std::sync::Mutex<Vec<GlobalHotKeyEvent>> = std::sync::Mutex::new(Vec::new());

#[cfg(any(windows, target_os = "macos"))]
mod tray {
    use super::Event;
    use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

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
                // One click is a press and a release: count the release
                // alone, so the window is not shown twice.
                let shows = matches!(
                    e,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    }
                );
                if shows {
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

/// The tray icon on Linux: a StatusNotifierItem on the session D-Bus, which
/// KDE, Xfce, Cinnamon, MATE, LXQt, Budgie and GNOME with the AppIndicator
/// extension (on by default in Ubuntu) show. It runs on a thread of its own
/// and leaves what was asked for in `ASKED` for the window's next frame.
#[cfg(target_os = "linux")]
mod linux_tray {
    use super::{Event, RETRY, TRAY_UP};
    use ksni::blocking::TrayMethods;
    use std::sync::atomic::Ordering;
    use std::sync::{Arc, Mutex};

    type Wake = Arc<dyn Fn() + Send + Sync>;

    static ASKED: Mutex<Vec<Event>> = Mutex::new(Vec::new());

    /// How often a desktop without a tray yet (still starting at sign-in,
    /// or its tray extension switched off) is asked again: ten minutes.
    const TRIES: u32 = 20;

    struct Tray {
        wake: Wake,
        icons: Vec<ksni::Icon>,
    }

    impl Tray {
        fn ask(&self, event: Event) {
            if let Ok(mut asked) = ASKED.lock() {
                asked.push(event);
            }
            (self.wake)();
        }
    }

    impl ksni::Tray for Tray {
        fn id(&self) -> String {
            "dolisty".into()
        }
        fn title(&self) -> String {
            "Dolisty".into()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icons.clone()
        }
        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip {
                title: "Dolisty".into(),
                ..Default::default()
            }
        }
        /// A click on the icon shows the window.
        fn activate(&mut self, _x: i32, _y: i32, _token: Option<String>) {
            self.ask(Event::Show);
        }
        /// A middle click opens quick add.
        fn secondary_activate(&mut self, _x: i32, _y: i32, _token: Option<String>) {
            self.ask(Event::QuickAdd);
        }
        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::StandardItem;
            let item = |label: &str, event: Event| -> ksni::MenuItem<Self> {
                StandardItem {
                    label: label.to_string(),
                    activate: Box::new(move |tray: &mut Self, _token| tray.ask(event)),
                    ..Default::default()
                }
                .into()
            };
            vec![
                item(crate::i18n::t("Quick add"), Event::QuickAdd),
                item(crate::i18n::t("Open Dolisty"), Event::Show),
                ksni::MenuItem::Separator,
                item(crate::i18n::t("Quit"), Event::Quit),
            ]
        }
        fn tray_available(&self) {
            TRAY_UP.store(true, Ordering::Relaxed);
            (self.wake)();
        }
        fn tray_unavailable(&self, _reason: ksni::Error) -> bool {
            // The desktop's tray went away (its panel restarted, say):
            // closing the window quits again until it is back.
            TRAY_UP.store(false, Ordering::Relaxed);
            (self.wake)();
            true
        }
    }

    /// The icon in the sizes panels ask for, as ARGB in network order.
    fn icons() -> Vec<ksni::Icon> {
        let pngs: [&[u8]; 2] = [
            include_bytes!("../packaging/icons/32x32.png"),
            include_bytes!("../packaging/icons/128x128.png"),
        ];
        pngs.iter()
            .filter_map(|png| image::load_from_memory(png).ok())
            .map(|img| {
                let img = img.to_rgba8();
                let (width, height) = img.dimensions();
                let mut data = img.into_raw();
                // RGBA to ARGB.
                for px in data.as_chunks_mut::<4>().0 {
                    px.rotate_right(1);
                }
                ksni::Icon {
                    width: width as i32,
                    height: height as i32,
                    data,
                }
            })
            .collect()
    }

    /// Put the icon in the tray, trying again for a while if the desktop
    /// shows none yet. The tray then lives as long as Dolisty.
    pub fn start(wake: impl Fn() + Send + Sync + 'static) {
        let wake: Wake = Arc::new(wake);
        let _ = std::thread::Builder::new()
            .name("dolisty-tray".into())
            .spawn(move || {
                let icons = icons();
                for _ in 0..TRIES {
                    let tray = Tray {
                        wake: wake.clone(),
                        icons: icons.clone(),
                    };
                    // Inside Flatpak and similar sandboxes the bus refuses
                    // the item's own name; the tray works without it.
                    let sandboxed = std::path::Path::new("/.flatpak-info").exists();
                    match tray.disable_dbus_name(sandboxed).spawn() {
                        Ok(handle) => {
                            TRAY_UP.store(true, Ordering::Relaxed);
                            wake();
                            // Keep the handle: dropping it would not end the
                            // tray, but this thread has nothing else to do.
                            std::mem::forget(handle);
                            return;
                        }
                        Err(e) => {
                            eprintln!("No tray icon yet: {e}");
                            std::thread::sleep(RETRY);
                        }
                    }
                }
            });
    }

    /// What the tray asked for since the last frame.
    pub fn take() -> Vec<Event> {
        ASKED
            .lock()
            .map(|mut asked| std::mem::take(&mut *asked))
            .unwrap_or_default()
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
