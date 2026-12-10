//! macOS only: the menu bar at the top of the screen and a click on the
//! Dock icon. The menus carry the Mac's usual shortcuts (⌘N, ⌘, ⌘Z ⇧⌘Z,
//! ⌘C ⌘V, ⌘W, ⌘Q…); what they ask for reaches the window as
//! [`MenuCommand`]s, in the same queue as the tray menu (see
//! `crate::hotkey`).

use crate::i18n::t;
use crate::ui::MenuCommand;
use tray_icon::menu::accelerator::{Accelerator, Code, Modifiers};
use tray_icon::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};

/// The menu bar, and which item asks for what.
pub struct MenuBar {
    _menu: Menu,
    items: Vec<(String, MenuCommand)>,
}

fn key(mods: Modifiers, code: Code) -> Option<Accelerator> {
    Some(Accelerator::new(mods, code))
}

impl MenuBar {
    /// Put Dolisty's menus in the menu bar. On the main thread, once the
    /// window is up.
    pub fn install() -> Option<MenuBar> {
        use MenuCommand as C;
        let cmd = Modifiers::META;
        let shift_cmd = Modifiers::META | Modifiers::SHIFT;
        let mut items: Vec<(String, MenuCommand)> = Vec::new();
        let mut item = |text: &str, command: MenuCommand, accel: Option<Accelerator>| {
            let i = MenuItem::new(text, true, accel);
            items.push((i.id().0.clone(), command));
            i
        };

        let about = PredefinedMenuItem::about(
            Some(&crate::i18n::tf!("About {app}", app = "Dolisty")),
            Some(AboutMetadata {
                name: Some("Dolisty".into()),
                version: Some(env!("CARGO_PKG_VERSION").into()),
                copyright: Some("MIT License".into()),
                website: Some("https://dolisty.app".into()),
                ..Default::default()
            }),
        );
        let settings = item(&dots(t("Settings")), C::Settings, key(cmd, Code::Comma));
        let quit = item(
            &crate::i18n::tf!("Quit {app}", app = "Dolisty"),
            C::Quit,
            key(cmd, Code::KeyQ),
        );
        let app_menu = Submenu::with_items(
            "Dolisty",
            true,
            &[
                &about,
                &PredefinedMenuItem::separator(),
                &settings,
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::services(Some(t("Services"))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::hide(Some(&crate::i18n::tf!("Hide {app}", app = "Dolisty"))),
                &PredefinedMenuItem::hide_others(Some(t("Hide Others"))),
                &PredefinedMenuItem::show_all(Some(t("Show All"))),
                &PredefinedMenuItem::separator(),
                &quit,
            ],
        )
        .ok()?;

        let new_task = item(&dots(t("New task")), C::NewTask, key(cmd, Code::KeyN));
        let new_project = item(&dots(t("New project")), C::NewProject, None);
        let import = item(&dots(t("Import")), C::Import, key(cmd, Code::KeyO));
        let export = item(
            &dots(t("Export JSON")),
            C::ExportJson,
            key(shift_cmd, Code::KeyE),
        );
        let close = item(t("Close window"), C::CloseWindow, key(cmd, Code::KeyW));
        let file = Submenu::with_items(
            t("File"),
            true,
            &[
                &new_task,
                &new_project,
                &PredefinedMenuItem::separator(),
                &import,
                &export,
                &PredefinedMenuItem::separator(),
                &close,
            ],
        )
        .ok()?;

        // The text fields are drawn by Dolisty, not by macOS, so these are
        // Dolisty's own items: each hands the window the same input the
        // keys would have.
        let undo = item(t("Undo"), C::Undo, key(cmd, Code::KeyZ));
        let redo = item(t("Redo"), C::Redo, key(shift_cmd, Code::KeyZ));
        let cut = item(t("Cut"), C::Cut, key(cmd, Code::KeyX));
        let copy = item(t("Copy"), C::Copy, key(cmd, Code::KeyC));
        let paste = item(t("Paste"), C::Paste, key(cmd, Code::KeyV));
        let select_all = item(t("Select All"), C::SelectAll, key(cmd, Code::KeyA));
        let find = item(t("Search"), C::Find, key(cmd, Code::KeyF));
        let edit = Submenu::with_items(
            t("Edit"),
            true,
            &[
                &undo,
                &redo,
                &PredefinedMenuItem::separator(),
                &cut,
                &copy,
                &paste,
                &select_all,
                &PredefinedMenuItem::separator(),
                &find,
            ],
        )
        .ok()?;

        let inbox = item(t("Inbox"), C::Inbox, key(cmd, Code::Digit1));
        let today = item(t("Today"), C::Today, key(cmd, Code::Digit2));
        let upcoming = item(t("Upcoming"), C::Upcoming, key(cmd, Code::Digit3));
        let list = item(
            t("List view"),
            C::List,
            key(Modifiers::META | Modifiers::ALT, Code::Digit1),
        );
        let board = item(
            t("Board view"),
            C::Board,
            key(Modifiers::META | Modifiers::ALT, Code::Digit2),
        );
        let calendar = item(
            t("Calendar view"),
            C::Calendar,
            key(Modifiers::META | Modifiers::ALT, Code::Digit3),
        );
        let matrix = item(
            t("Priority matrix"),
            C::Matrix,
            key(Modifiers::META | Modifiers::ALT, Code::Digit4),
        );
        let timeline = item(
            t("Timeline"),
            C::Timeline,
            key(Modifiers::META | Modifiers::ALT, Code::Digit5),
        );
        let sidebar = item(
            t("Show or hide the sidebar"),
            C::Sidebar,
            key(Modifiers::META | Modifiers::CONTROL, Code::KeyS),
        );
        let completed = item(
            t("Show or hide completed tasks"),
            C::Completed,
            key(shift_cmd, Code::KeyH),
        );
        let assistant = item(t("Show or hide the assistant"), C::Assistant, None);
        let view = Submenu::with_items(
            t("View"),
            true,
            &[
                &inbox,
                &today,
                &upcoming,
                &PredefinedMenuItem::separator(),
                &list,
                &board,
                &calendar,
                &matrix,
                &timeline,
                &PredefinedMenuItem::separator(),
                &sidebar,
                &completed,
                &assistant,
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::fullscreen(Some(t("Enter Full Screen"))),
            ],
        )
        .ok()?;

        let window = Submenu::with_items(
            t("Window"),
            true,
            &[
                &PredefinedMenuItem::minimize(Some(t("Minimize"))),
                &PredefinedMenuItem::maximize(Some(t("Zoom"))),
                &PredefinedMenuItem::separator(),
                &PredefinedMenuItem::bring_all_to_front(Some(t("Bring All to Front"))),
            ],
        )
        .ok()?;

        let shortcuts = item(
            t("Keyboard shortcuts"),
            C::Shortcuts,
            key(shift_cmd, Code::Slash),
        );
        let website = item(
            &crate::i18n::tf!("{app} website", app = "Dolisty"),
            C::Website,
            None,
        );
        let help = Submenu::with_items(t("Help"), true, &[&shortcuts, &website]).ok()?;

        let menu = Menu::new();
        menu.append_items(&[&app_menu, &file, &edit, &view, &window, &help])
            .ok()?;
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();
        Some(MenuBar { _menu: menu, items })
    }

    /// What the menu item `id` asks for, if it is one of these menus'.
    pub fn command(&self, id: &str) -> Option<MenuCommand> {
        self.items.iter().find(|(i, _)| i == id).map(|(_, c)| *c)
    }
}

/// "Settings…": an item that opens a window or a dialog.
fn dots(text: &str) -> String {
    format!("{text}…")
}

static REOPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static WAKE: std::sync::Mutex<Option<Box<dyn Fn() + Send>>> = std::sync::Mutex::new(None);

/// A click on the Dock icon (or opening Dolisty from Finder again) while
/// the window is hidden: true once, then false until the next click.
pub fn reopen_requested() -> bool {
    REOPEN.swap(false, std::sync::atomic::Ordering::Relaxed)
}

/// Listen for a click on the Dock icon, which macOS reports to the app's
/// delegate (winit's) as `applicationShouldHandleReopen:hasVisibleWindows:`.
/// winit does not ask for it, so the method is added to its delegate.
pub fn watch_dock(wake: impl Fn() + Send + 'static) {
    use objc2::runtime::{AnyClass, AnyObject, Bool, Sel};
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;

    if let Ok(mut w) = WAKE.lock() {
        *w = Some(Box::new(wake));
    }
    unsafe extern "C-unwind" fn reopen(
        _this: *mut AnyObject,
        _cmd: Sel,
        _app: *mut AnyObject,
        _visible: Bool,
    ) -> Bool {
        REOPEN.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Ok(w) = WAKE.lock() {
            if let Some(wake) = w.as_ref() {
                wake();
            }
        }
        Bool::YES
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let Some(delegate) = app.delegate() else {
        return;
    };
    let object: &AnyObject = delegate.as_ref();
    let class: *const AnyClass = object.class();
    let selector = objc2::sel!(applicationShouldHandleReopen:hasVisibleWindows:);
    // SAFETY: the function has the method's signature (BOOL, with the
    // receiver, the selector, the application and a BOOL); the type string
    // says the same. Adding a method that is already there does nothing.
    unsafe {
        let imp: objc2::runtime::Imp = std::mem::transmute(
            reopen
                as unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, Bool) -> Bool,
        );
        objc2::ffi::class_addMethod(class as *mut AnyClass, selector, imp, c"B@:@B".as_ptr());
    }
}
