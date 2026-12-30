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
        let export_view = item(&dots(t("Export view to CSV")), C::ExportViewCsv, None);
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
                &export_view,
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
        let get_help = item(t("Get help on GitHub"), C::GetHelp, None);
        let feedback = item(t("Submit feedback…"), C::Feedback, None);
        let help = Submenu::with_items(
            t("Help"),
            true,
            &[
                &shortcuts,
                &website,
                &PredefinedMenuItem::separator(),
                &get_help,
                &feedback,
            ],
        )
        .ok()?;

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

// ---------------------------------------------------------------------
// Links, files and text that macOS hands to Dolisty.
//
// macOS does not start a second Dolisty with a `dolisty:` link on its
// command line, as Windows and Linux do: it sends the running app (after
// starting it, if need be) an Apple Event. The same goes for an email
// opened with Dolisty from Finder or dropped on its Dock icon, and for the
// "Save to Dolisty" item in the Services menu of other apps. All of them
// wait here until the window takes them (`take_opened`).

/// Something macOS handed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Opened {
    /// A `dolisty:` link: the "Save to Dolisty" bookmark, a script.
    Link(String),
    /// A file opened with Dolisty: an email (.eml, .emlx) or an export.
    File(std::path::PathBuf),
    /// Text, and the link it came with, from another app's Services menu.
    Text { text: String, url: Option<String> },
}

static OPENED: std::sync::Mutex<Vec<Opened>> = std::sync::Mutex::new(Vec::new());

/// What macOS handed over since the last call.
pub fn take_opened() -> Vec<Opened> {
    OPENED
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

fn opened(item: Opened) {
    if let Ok(mut v) = OPENED.lock() {
        v.push(item);
    }
    if let Ok(w) = WAKE.lock() {
        if let Some(wake) = w.as_ref() {
            wake();
        }
    }
}

/// `'GURL'`: both the class and the id of the "open this address" event.
const GET_URL: u32 = u32::from_be_bytes(*b"GURL");
/// `'----'`: the event's direct object, here the address.
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

mod opener {
    use super::{opened, Opened, DIRECT_OBJECT, GET_URL};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, NSObject, Sel};
    use objc2::{define_class, msg_send, sel, AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSPasteboard, NSPasteboardTypeString};
    use objc2_foundation::{NSArray, NSString, NSURL};

    define_class!(
        // SAFETY: NSObject has no subclassing requirements, and the class
        // does not implement Drop.
        #[unsafe(super(NSObject))]
        #[name = "DolistyOpener"]
        pub struct Opener;

        impl Opener {
            /// AppKit is about to finish launching and has put its own
            /// Apple Event handlers in place: add Dolisty's, before the
            /// event that started it (a link, an email) is handed out.
            #[unsafe(method(willFinishLaunching:))]
            fn will_finish_launching(&self, _note: &AnyObject) {
                self.take_over();
            }

            /// A `dolisty:` link (`'GURL'` Apple Event).
            #[unsafe(method(handleGetURL:withReplyEvent:))]
            fn handle_get_url(&self, event: &AnyObject, _reply: &AnyObject) {
                // SAFETY: an NSAppleEventDescriptor's methods, with an
                // AEKeyword (a four-character code).
                let link: Option<Retained<NSString>> = unsafe {
                    let param: Option<Retained<AnyObject>> =
                        msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT];
                    match param {
                        Some(p) => msg_send![&*p, stringValue],
                        None => None,
                    }
                };
                if let Some(link) = link {
                    super::receive_link(&link.to_string());
                }
            }

            /// "Save to Dolisty" in the Services menu of another app (see
            /// NSServices in Info.plist): the text selected there.
            #[unsafe(method(saveToDolisty:userData:error:))]
            fn save_to_dolisty(
                &self,
                pasteboard: &NSPasteboard,
                _data: Option<&NSString>,
                _error: *mut *mut NSString,
            ) {
                let read = |kind: &NSString| {
                    pasteboard
                        .stringForType(kind)
                        .map(|s| s.to_string())
                        .filter(|s| !s.trim().is_empty())
                };
                // SAFETY: a constant AppKit defines.
                let text = read(unsafe { NSPasteboardTypeString });
                let url = read(&NSString::from_str("public.url"));
                match (text, url) {
                    (Some(text), url) => opened(Opened::Text { text, url }),
                    (None, Some(url)) => opened(Opened::Text {
                        text: String::new(),
                        url: Some(url),
                    }),
                    (None, None) => {}
                }
            }
        }
    );

    impl Opener {
        fn new() -> Retained<Opener> {
            let this = Opener::alloc().set_ivars(());
            // SAFETY: NSObject's init.
            unsafe { msg_send![super(this), init] }
        }

        /// Handle `dolisty:` links, files opened with Dolisty and the
        /// Services menu item. Again later does no harm.
        fn take_over(&self) {
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            // SAFETY: NSAppleEventManager's documented method; the selector
            // names a method of this class with the signature it asks for
            // (the event and the reply, both NSAppleEventDescriptor).
            unsafe {
                let manager: Retained<AnyObject> =
                    msg_send![objc2::class!(NSAppleEventManager), sharedAppleEventManager];
                let _: () = msg_send![
                    &*manager,
                    setEventHandler: self,
                    andSelector: sel!(handleGetURL:withReplyEvent:),
                    forEventClass: GET_URL,
                    andEventID: GET_URL
                ];
            }
            let app = NSApplication::sharedApplication(mtm);
            // SAFETY: this object has the method Info.plist's NSServices
            // names (saveToDolisty:userData:error:).
            unsafe { app.setServicesProvider(Some(self)) };
            // Files opened with Dolisty (an email from Finder, or dropped
            // on the Dock icon) reach the app's delegate, winit's, as
            // `application:openURLs:`, which winit does not ask for.
            if let Some(delegate) = app.delegate() {
                let object: &AnyObject = delegate.as_ref();
                let class: *const AnyClass = object.class();
                // SAFETY: the function has the method's signature (void,
                // with the receiver, the selector, the application and an
                // NSArray of NSURL); the type string says the same. Adding
                // a method that is already there does nothing.
                unsafe {
                    let imp: objc2::runtime::Imp = std::mem::transmute(
                        open_urls
                            as unsafe extern "C-unwind" fn(
                                *mut AnyObject,
                                Sel,
                                *mut AnyObject,
                                *mut NSArray<NSURL>,
                            ),
                    );
                    objc2::ffi::class_addMethod(
                        class as *mut AnyClass,
                        sel!(application:openURLs:),
                        imp,
                        c"v@:@@".as_ptr(),
                    );
                }
            }
        }
    }

    /// `application:openURLs:`: files opened with Dolisty, and links if
    /// AppKit hands them here rather than to `handleGetURL:`.
    unsafe extern "C-unwind" fn open_urls(
        _this: *mut AnyObject,
        _cmd: Sel,
        _app: *mut AnyObject,
        urls: *mut NSArray<NSURL>,
    ) {
        // SAFETY: AppKit passes an NSArray of NSURL.
        let Some(urls) = (unsafe { urls.as_ref() }) else {
            return;
        };
        for url in urls.iter() {
            if url.isFileURL() {
                if let Some(path) = url.path() {
                    opened(Opened::File(path.to_string().into()));
                }
            } else if let Some(link) = url.absoluteString() {
                super::receive_link(&link.to_string());
            }
        }
    }

    /// Wait for AppKit's launch, then take over (see `will_finish_launching`).
    pub fn install() {
        let opener = Opener::new();
        let center: Retained<AnyObject> =
            unsafe { msg_send![objc2::class!(NSNotificationCenter), defaultCenter] };
        let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
        // SAFETY: NSNotificationCenter's documented method; the selector
        // names a method of this class that takes the notification.
        unsafe {
            let _: () = msg_send![
                &*center,
                addObserver: &*opener,
                selector: sel!(willFinishLaunching:),
                name: &*name,
                object: std::ptr::null::<AnyObject>()
            ];
        }
        // The notification centre, the Apple Event manager and the app
        // keep their observer, handler and services provider without
        // owning it: keep this one for good.
        std::mem::forget(opener);
    }
}

fn receive_link(link: &str) {
    let link = link.trim();
    if !link.is_empty() {
        opened(Opened::Link(link.to_string()));
    }
}

/// Take `dolisty:` links, files opened with Dolisty and the Services menu
/// item. Call early in `main`, before the window opens, so the link or
/// email that started Dolisty is not missed.
pub fn install_opener() {
    if objc2::MainThreadMarker::new().is_some() {
        opener::install();
    }
}

/// Moving the window by Dolisty's own title bar.
///
/// macOS moves a window from the mouse press itself. egui asks one frame
/// later, when another event may be the current one, and macOS then
/// sometimes does nothing. So the press is taken before winit sees it.
pub mod title {
    use eframe::egui::Rect;
    use objc2::rc::Retained;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSEvent, NSEventMask, NSView, NSWindow};
    use objc2_foundation::{NSString, NSUserDefaults};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    /// Where a press moves the window, and the buttons in there, in macOS'
    /// points from the top left of the window.
    static ZONE: Mutex<Option<(Rect, Vec<Rect>)>> = Mutex::new(None);
    static PRESSED: AtomicBool = AtomicBool::new(false);

    /// The title bar as it was drawn, once per frame.
    pub fn set_zone(bar: Rect, buttons: Vec<Rect>) {
        if let Ok(mut zone) = ZONE.lock() {
            *zone = Some((bar, buttons));
        }
    }

    /// Whether the title bar was pressed since the last call: open menus
    /// close then, as with a press anywhere else.
    pub fn pressed() -> bool {
        PRESSED.swap(false, Ordering::Relaxed)
    }

    /// Listen for presses in the title bar of this window. On the main
    /// thread.
    pub fn install(window: &impl HasWindowHandle, wake: impl Fn() + 'static) {
        let Some(own) = window_of(window) else {
            return;
        };
        let handler = block2::RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: macOS hands over a live event for this call.
            let e = unsafe { event.as_ref() };
            if in_title_bar(e, &own) {
                if e.clickCount() == 2 {
                    double_click(&own);
                } else {
                    own.performWindowDragWithEvent(e);
                }
                PRESSED.store(true, Ordering::Relaxed);
                wake();
                return std::ptr::null_mut();
            }
            event.as_ptr()
        });
        // SAFETY: the block lives as long as the monitor, which is never
        // taken away.
        let monitor = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(
                NSEventMask::LeftMouseDown,
                &handler,
            )
        };
        std::mem::forget(monitor);
    }

    fn window_of(window: &impl HasWindowHandle) -> Option<Retained<NSWindow>> {
        MainThreadMarker::new()?;
        let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: winit's view, alive as long as the handle.
        let view: &NSView = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        view.window()
    }

    fn in_title_bar(event: &NSEvent, own: &NSWindow) -> bool {
        if event.windowNumber() != own.windowNumber() {
            return false;
        }
        let at = event.locationInWindow();
        // macOS counts from the bottom.
        let point = eframe::egui::pos2(at.x as f32, (own.frame().size.height - at.y) as f32);
        ZONE.lock().is_ok_and(|zone| {
            zone.as_ref().is_some_and(|(bar, buttons)| {
                bar.contains(point) && !buttons.iter().any(|b| b.contains(point))
            })
        })
    }

    /// What System Settings > Desktop & Dock says about a double click on a
    /// title bar.
    fn double_click(window: &NSWindow) {
        let key = NSString::from_str("AppleActionOnDoubleClick");
        let action = NSUserDefaults::standardUserDefaults()
            .stringForKey(&key)
            .map(|s| s.to_string())
            .unwrap_or_default();
        match action.as_str() {
            "None" => {}
            "Minimize" => window.miniaturize(None),
            // "Maximize" and "Fill", and nothing set.
            _ => window.zoom(None),
        }
    }
}
