//! The egui front end. `App::draw` paints the whole window into one `Ui`,
//! so the same code runs in the real window and in the headless UI tests.
//! `App::background` does the work that goes on while nothing is drawn.

pub mod a11y;
pub mod app;
pub mod assistant;
pub mod assistant_changes;
pub mod backdrop;
pub mod caldav;
mod capture;
mod chrome;
#[cfg(not(target_arch = "wasm32"))]
mod claude;
pub mod cloud;
pub mod connect;
pub mod demo;
pub mod commands;
mod detail;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod backups;
mod flow;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod fontlist;
#[cfg(not(target_arch = "wasm32"))]
mod going_back;
mod integrations;
mod lock;
mod mailbox;
mod mirror;
mod more;
mod motion;
mod notify;
mod pages;
#[cfg(not(target_arch = "wasm32"))]
pub mod place;
pub mod palette;
mod places;
mod planning;
pub mod preview;
mod profiles;
mod reports;
pub mod reminder;
mod review;
mod setup;
pub mod share;
pub mod settings_search;
mod shortcut_editor;
mod sidebar;
#[cfg(not(target_arch = "wasm32"))]
mod speed;
mod syncing;
mod tasks;
mod trash;
pub mod vault;
#[cfg(not(target_arch = "wasm32"))]
mod terminal;
pub mod theme;
pub mod updates;
pub mod webhooks;
pub mod widgets;
pub mod zoom;

pub use app::{App, Page};

/// What an item of the Mac's menu bar asks for (see `crate::mac`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    Settings,
    Quit,
    NewTask,
    NewProject,
    Import,
    ExportJson,
    ExportViewCsv,
    CloseWindow,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    Inbox,
    Today,
    Upcoming,
    List,
    Board,
    Calendar,
    Matrix,
    Timeline,
    Sidebar,
    Completed,
    Assistant,
    Shortcuts,
    Website,
    GetHelp,
    Feedback,
}

use eframe::egui::{self, Ui};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// The real window around [`App`]: fonts, saving on exit, and the
/// screenshot switch the packaging checks use.
pub struct Window {
    pub app: App,
    screenshot: Option<PathBuf>,
    frames: u32,
    shot_done: Arc<AtomicBool>,
    hotkeys: Option<crate::hotkey::Hotkeys>,
    quitting: bool,
    /// Where the window is, for the next start.
    #[cfg(not(target_arch = "wasm32"))]
    pub place: Option<place::Keeper>,
    /// Input for egui from the Mac's Edit menu, handed over next frame.
    inject: Vec<egui::Event>,
    /// The check of everyday clicks in the real window (`DOLISTY_FLOW`).
    flow: Option<flow::Flow>,
    /// The speed test (`DOLISTY_SPEED`).
    #[cfg(not(target_arch = "wasm32"))]
    speed: Option<speed::Speed>,
    /// `dolisty:add` links handed over by a second Dolisty (see `crate::links`).
    #[cfg(all(unix, not(target_arch = "wasm32")))]
    links: Option<crate::links::Inbox>,
    /// Ctrl+C and the like (see `crate::interrupt`).
    #[cfg(all(unix, not(target_arch = "wasm32")))]
    interrupt: Option<crate::interrupt::Interrupt>,
    /// Closed by the window's own doing, so the program goes on after it.
    #[cfg(not(target_arch = "wasm32"))]
    closing: bool,
    #[cfg(not(target_arch = "wasm32"))]
    left: Option<Left>,
    /// How this Dolisty was started. Without it (demo data, screenshots,
    /// tests) it does not open again by itself.
    #[cfg(not(target_arch = "wasm32"))]
    pub launch: Option<crate::relaunch::Launch>,
    #[cfg(not(target_arch = "wasm32"))]
    watch: Watch,
}

/// Where a closed window leaves its app, for [`finish`] to save the last
/// changes with nothing on the screen any more.
#[cfg(not(target_arch = "wasm32"))]
pub type Left = std::rc::Rc<std::cell::RefCell<Option<Leaving>>>;

/// An app without its window, and the sign that it is still saving.
#[cfg(not(target_arch = "wasm32"))]
pub struct Leaving {
    app: App,
    _closing: Option<crate::core::saving::Closing>,
}

/// After the window is gone: send what waits and save the last changes.
#[cfg(not(target_arch = "wasm32"))]
pub fn finish(left: &Left) {
    if let Some(mut leaving) = left.borrow_mut().take() {
        leaving.app.shutdown();
    }
}

/// For crashes: whether the start went well, and where the window is.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Watch {
    started: bool,
    kept: Option<crate::relaunch::Place>,
    looked: Option<std::time::Instant>,
    /// `DOLISTY_CRASH=how:seconds`, to try what happens after a crash.
    on_purpose: Option<(String, u64)>,
}

impl Window {
    pub fn new(app: App, screenshot: Option<PathBuf>) -> Window {
        Window {
            app,
            screenshot,
            frames: 0,
            shot_done: Default::default(),
            hotkeys: None,
            quitting: false,
            #[cfg(not(target_arch = "wasm32"))]
            place: None,
            inject: Vec::new(),
            flow: flow::Flow::from_env(),
            #[cfg(not(target_arch = "wasm32"))]
            speed: speed::Speed::from_env(),
            #[cfg(all(unix, not(target_arch = "wasm32")))]
            links: None,
            #[cfg(all(unix, not(target_arch = "wasm32")))]
            interrupt: None,
            #[cfg(not(target_arch = "wasm32"))]
            closing: false,
            #[cfg(not(target_arch = "wasm32"))]
            left: None,
            #[cfg(not(target_arch = "wasm32"))]
            launch: None,
            #[cfg(not(target_arch = "wasm32"))]
            watch: Watch::default(),
        }
    }

    /// Leave the app here when the window closes, for [`finish`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn leaving_to(mut self, left: Left) -> Window {
        self.left = Some(left);
        self
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Window {
    /// Be ready for a crash: note that the start went well, and where the
    /// window is, so that the next Dolisty shows the same page.
    fn watch(&mut self, ctx: &egui::Context) {
        use std::time::Duration;
        if self.launch.is_none() {
            return;
        }
        if !self.watch.started {
            if crate::relaunch::uptime() < crate::relaunch::STARTED_WELL {
                ctx.request_repaint_after(Duration::from_secs(1));
            } else {
                self.watch.started = true;
                crate::relaunch::started();
            }
        }
        let second = Duration::from_secs(1);
        if self.watch.looked.is_none_or(|at| at.elapsed() >= second) {
            self.watch.looked = Some(std::time::Instant::now());
            let place = self.app.place();
            if self.watch.kept.as_ref() != Some(&place) {
                crate::relaunch::keep_place(&place);
                self.watch.kept = Some(place);
            }
        }
        let due = |(_, after): &mut (String, u64)| crate::relaunch::uptime().as_secs() >= *after;
        if let Some((how, _)) = self.watch.on_purpose.take_if(due) {
            match how.as_str() {
                "graphics" => {
                    eframe::graphics::set_lost();
                    ctx.request_repaint();
                }
                "page" => self.app.break_page(),
                how => crate::crash::on_purpose(how),
            }
        }
        if self.watch.on_purpose.is_some() {
            ctx.request_repaint_after(second);
        }
    }

    /// Try what happens after a crash: `DOLISTY_CRASH=memory:8` crashes
    /// after 8 seconds (`memory`, `abort`, `panic`, `page`, `freeze`,
    /// `graphics`). Not in a Dolisty that followed a crash.
    pub fn crash_on_purpose(&mut self, asked: &str) {
        let (how, after) = asked.split_once(':').unwrap_or((asked, "8"));
        self.watch.on_purpose = Some((how.into(), after.parse().unwrap_or(8)));
    }
}

impl Window {
    /// The global shortcut, the tray icon, and closing into the tray.
    fn desktop(&mut self, ctx: &egui::Context) {
        // Demo data and screenshots leave the system alone, but a Mac
        // still gets its menu bar.
        let demo = self.screenshot.is_some() || self.app.fixed_now.is_some();
        if demo && !cfg!(target_os = "macos") {
            return;
        }
        // Pages and text sent with `dolisty:add` links while this window is open.
        #[cfg(all(unix, not(target_arch = "wasm32")))]
        if !demo {
            let inbox = self
                .links
                .get_or_insert_with(|| crate::links::Inbox::listen(ctx.clone()));
            let links = inbox.take();
            if !links.is_empty() {
                self.take_links(ctx, links);
            }
        }
        #[cfg(all(unix, not(target_arch = "wasm32")))]
        if !demo {
            let interrupt = self
                .interrupt
                .get_or_insert_with(|| crate::interrupt::Interrupt::listen(ctx.clone()));
            if interrupt.asked() && !self.quitting {
                self.quitting = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        // On a Mac: `dolisty:` links, emails opened with Dolisty and text
        // from the Services menu (see `crate::mac`).
        #[cfg(target_os = "macos")]
        {
            let opened = crate::mac::take_opened();
            if !opened.is_empty() && !demo {
                self.app.take_opened(opened);
                self.show(ctx);
            }
        }
        #[cfg(windows)]
        if !demo {
            let links = crate::links::take_requests();
            if !links.is_empty() {
                self.take_links(ctx, links);
            }
        }
        let hotkeys = self.hotkeys.get_or_insert_with(|| {
            #[cfg(target_os = "macos")]
            crate::macnote::set_wake({
                let wake = ctx.clone();
                move || wake.request_repaint()
            });
            let wake = ctx.clone();
            crate::hotkey::Hotkeys::new(move || wake.request_repaint())
        });
        if !demo {
            hotkeys.set(&self.app.data.settings.global_hotkey);
            hotkeys.keep_tray(self.app.data.settings.close_to_tray);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if crate::relaunch::asked().is_some() {
            self.quitting = true;
        }
        let tray = hotkeys.has_tray();
        for event in hotkeys.events() {
            let minimised = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            match event {
                crate::hotkey::Event::QuickAdd => self.quick_add(ctx, minimised),
                crate::hotkey::Event::Show => self.show(ctx),
                crate::hotkey::Event::Quit | crate::hotkey::Event::Menu(MenuCommand::Quit) => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                crate::hotkey::Event::Menu(MenuCommand::CloseWindow) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                crate::hotkey::Event::Menu(MenuCommand::Paste) => {
                    if let Some(text) = clipboard_text() {
                        self.inject.push(egui::Event::Paste(text));
                    }
                }
                crate::hotkey::Event::Menu(command) => {
                    let typing = ctx.egui_wants_keyboard_input();
                    let input = self.app.menu_command(command, typing);
                    self.inject.extend(input);
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && tray
            && self.app.data.settings.close_to_tray
            && !self.quitting
            && !demo
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(crate::hotkey::hide_command());
            self.app.hidden = true;
            self.app.save_now();
        }
        if self.app.hidden {
            // Keep reminders, sync and the timer going while hidden.
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
        }
    }

    /// Quick add over whatever is in front, going back out of sight after.
    fn quick_add(&mut self, ctx: &egui::Context, minimised: bool) {
        if self.app.hidden || minimised {
            self.app.quick_return = Some(self.app.hidden);
        }
        self.app.open_quick_add();
        self.show(ctx);
    }

    /// Links a second Dolisty handed over: pages and text to add, quick
    /// add (`dolisty --quick-add`), or only a wish to see the window.
    #[cfg(not(target_arch = "wasm32"))]
    fn take_links(&mut self, ctx: &egui::Context, links: Vec<String>) {
        let mut quick = false;
        for link in links {
            if link == crate::links::QUICK_ADD {
                quick = true;
            } else {
                self.app.capture_link(&link);
            }
        }
        if quick {
            let minimised = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            self.quick_add(ctx, minimised);
        } else {
            self.show(ctx);
        }
    }

    /// Hand what the app asked of its window to the system.
    fn window_commands(&mut self, ctx: &egui::Context) {
        for cmd in self.app.window_cmd.drain(..) {
            ctx.send_viewport_cmd(cmd);
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.app.show_window();
        self.window_commands(ctx);
    }
}

/// Over the window while files are dragged onto it.
fn drop_hint(ctx: &egui::Context, pal: &theme::Pal) {
    let rect = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("drop-hint"),
    ));
    painter.rect_filled(rect, 0.0, pal.bg.gamma_multiply(0.86));
    painter.rect_stroke(
        rect.shrink(10.0),
        12.0,
        egui::Stroke::new(2.0, pal.accent),
        egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        crate::i18n::t("Drop emails to add them as tasks, or exports to import them"),
        egui::FontId::proportional(18.0),
        pal.text,
    );
}

/// The clipboard's text, for the Mac's Edit > Paste.
fn clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    return arboard::Clipboard::new().ok()?.get_text().ok();
    #[cfg(not(target_os = "macos"))]
    None
}

/// Open the web addresses the frame asked for (links in settings and notes)
/// in the system browser: the window itself has no browser to hand them to.
/// In the web app the browser opens them itself.
#[cfg(target_arch = "wasm32")]
fn open_links(_ctx: &egui::Context) {}

#[cfg(not(target_arch = "wasm32"))]
fn open_links(ctx: &egui::Context) {
    let urls: Vec<String> = ctx.output_mut(|o| {
        let mut urls = Vec::new();
        o.commands.retain(|c| match c {
            egui::OutputCommand::OpenUrl(open) => {
                urls.push(open.url.clone());
                false
            }
            _ => true,
        });
        urls
    });
    for url in urls {
        if let Err(e) = open::that_detached(&url) {
            eprintln!("could not open {url}: {e}");
        }
    }
}

impl eframe::App for Window {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        raw_input.events.append(&mut self.inject);
        if let Some(flow) = &mut self.flow {
            flow.input(ctx, &mut self.app, raw_input);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(speed) = &mut self.speed {
            speed.input(ctx, &mut self.app, raw_input);
        }
    }

    /// Before each frame, and also while the window is minimized or covered,
    /// when `ui` is not called: whatever must not wait for the window to be
    /// seen again belongs here, and nothing that draws.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        crate::freeze::frame_begins();
        let _doing = crate::crash::doing(&"Window");
        self.desktop(ctx);
        self.app.background(ctx);
        self.window_commands(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.closing = ctx.input(|i| i.viewport().close_requested()) && !self.app.hidden;
            self.watch(ctx);
            crate::freeze::frame_ends();
        }
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        crate::freeze::frame_begins();
        let _doing = crate::crash::doing(&"Window");
        let ctx = ui.ctx().clone();
        #[cfg(target_os = "macos")]
        if crate::mac::title::pressed() {
            // egui did not see the press: give it a click there.
            let pos = egui::pos2(ctx.content_rect().center().x, 4.0);
            self.inject.push(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                self.inject.push(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
        }
        #[cfg(windows)]
        if self.frames == 30 && self.screenshot.is_none() {
            self.app.tell_stretched();
        }
        self.app.maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(place) = self.place.as_mut().filter(|_| !self.app.hidden) {
            place.tick(&ctx);
        }
        // Emails, exports and lists dropped on the window.
        let dropped = capture::dropped_files(&ctx);
        if !dropped.is_empty() && self.screenshot.is_none() {
            self.app.take_dropped(dropped);
        }
        if self.app.reminder_opens() {
            self.app.work_area = crate::screen::WorkArea::of(frame);
        }
        self.app.paint(ui);
        open_links(&ctx);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            drop_hint(&ctx, &self.app.pal);
        }
        self.window_commands(&ctx);
        if !self.inject.is_empty() {
            ctx.request_repaint();
        }
        if let Some(flow) = &mut self.flow {
            flow.after_frame(&ctx, &mut self.app);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(speed) = &mut self.speed {
            speed.after_frame(&ctx, &self.app, frame.info().cpu_usage);
        }
        self.frames += 1;
        if let Some(path) = self.screenshot.clone() {
            ctx.request_repaint();
            // Give the fonts and the layout a moment, then capture and quit.
            if self.frames == 40 {
                let done = self.shot_done.clone();
                let ctx2 = ctx.clone();
                ctx.request_screenshot(move |image| {
                    let [w, h] = image.resolution();
                    let bytes: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
                    if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                        let _ = buf.save(&path);
                    }
                    done.store(true, Ordering::Relaxed);
                    ctx2.request_repaint();
                });
            }
            if self.shot_done.load(Ordering::Relaxed) {
                self.screenshot = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        crate::freeze::frame_ends();
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.app.pal.bg.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(place) = &mut self.place {
            place.keep();
        }
        #[cfg(target_arch = "wasm32")]
        self.app.shutdown();
        #[cfg(not(target_arch = "wasm32"))]
        {
            // Before the window goes: a Dolisty started from now on waits
            // for the last changes instead of handing its links to this one.
            let closing = self
                .app
                .store
                .as_ref()
                .and_then(|s| crate::core::saving::Closing::begin(&s.dir));
            #[cfg(unix)]
            if let Some(links) = self.links.take() {
                for link in links.close() {
                    self.app.capture_link(&link);
                }
            }
            let place = self.app.place();
            if let Some(left) = self.left.as_ref().filter(|_| self.closing) {
                let empty = App::new(Default::default(), None);
                *left.borrow_mut() = Some(Leaving {
                    app: std::mem::replace(&mut self.app, empty),
                    _closing: closing,
                });
            } else {
                // The driver was reset, or the system ends the program
                // itself (a Mac shutting down): there is no later.
                self.app.shutdown();
                drop(closing);
            }
            if let Some(launch) = &self.launch {
                use crate::relaunch::{self, Why};
                relaunch::started();
                let why = if eframe::graphics::lost() {
                    Some(Why::Graphics)
                } else {
                    relaunch::asked()
                };
                // The next one waits until this one has saved and ended.
                if let Some(why) = why {
                    relaunch::keep_place(&place);
                    relaunch::again(launch, why);
                }
            }
        }
    }
}

/// `DOLISTY_PAGE`: `today`, `upcoming`, `board`, `calendar`, `karma`,
/// `history`, `tags`, `settings`, `restore` (a backup), `palette`, `shortcuts`, `matrix`, `timeline`, `stats`, `habits`,
/// `focus`, `setup` (the first start's window), `logbook`, `templates`, `integrations` (`integrations-ai`, `integrations-webhooks`), `plan`, `reminder` (a test reminder) or `task`
/// (the first open task's details).
pub fn open_page(app: &mut App, page: &str) {
    match page {
        "today" => app.view = crate::core::ops::View::Today,
        "upcoming" => app.view = crate::core::ops::View::Upcoming,
        "board" => {
            app.view = crate::core::ops::View::Today;
            app.mode = crate::ui::app::Mode::Board;
        }
        "calendar" => {
            app.view = crate::core::ops::View::Upcoming;
            app.mode = crate::ui::app::Mode::Calendar;
        }
        "karma" => app.page = crate::ui::Page::Karma,
        "history" => app.page = crate::ui::Page::History,
        "tags" => app.page = crate::ui::Page::Labels,
        "settings" => app.page = crate::ui::Page::Settings,
        "palette" => app.toggle_palette(),
        "shortcuts" => app.dialog = crate::ui::app::Dialog::Cheatsheet,
        "reminder" => app.test_reminder(),
        "setup" => app.start_setup(),
        #[cfg(not(target_arch = "wasm32"))]
        "restore" => app.open_restore(None),
        "matrix" => {
            app.view = crate::core::ops::View::Upcoming;
            app.mode = crate::ui::app::Mode::Matrix;
        }
        "timeline" => {
            app.view = crate::core::ops::View::Upcoming;
            app.mode = crate::ui::app::Mode::Timeline;
        }
        "stats" => app.page = crate::ui::Page::Stats,
        "habits" => app.page = crate::ui::Page::Habits,
        "review" => app.page = crate::ui::Page::Review,
        "focus" => app.page = crate::ui::Page::Focus,
        "logbook" => app.page = crate::ui::Page::Logbook,
        "trash" => app.page = crate::ui::Page::Trash,
        "templates" => app.page = crate::ui::Page::Templates,
        "integrations" => app.page = crate::ui::Page::Integrations,
        "integrations-ai" => {
            app.page = crate::ui::Page::Integrations;
            app.data.settings.mcp.enabled = true;
        }
        "integrations-email" => {
            app.page = crate::ui::Page::Integrations;
            app.integration = connect::Integration::Capture;
            let m = &mut app.data.settings.mail_inbox;
            m.enabled = true;
            m.user = "you@gmail.com".into();
            m.password = "abcd efgh ijkl mnop".into();
        }
        "integrations-webhooks" => {
            use crate::core::webhook::{self, Webhook};
            app.page = crate::ui::Page::Integrations;
            app.integration = connect::Integration::Webhooks;
            app.data.settings.webhooks = vec![
                Webhook {
                    name: "Zapier: done tasks to Google Sheets".into(),
                    url: "https://hooks.zapier.com/hooks/catch/1234567/abcdefg/".into(),
                    events: vec![webhook::COMPLETED.into()],
                    ..Default::default()
                },
                Webhook {
                    name: "Team channel".into(),
                    url: "https://hooks.slack.com/services/T0000/B0000/XXXXXXXX".into(),
                    events: vec![webhook::ADDED.into(), webhook::COMPLETED.into()],
                    project_id: app
                        .data
                        .projects
                        .iter()
                        .find(|p| p.name == "Launch")
                        .map(|p| p.id.clone()),
                    ..Default::default()
                },
            ];
        }
        "plan" => {
            app.view = crate::core::ops::View::Today;
            app.act(crate::ui::app::Action::PlanDay);
        }
        "week" => {
            app.view = crate::core::ops::View::Upcoming;
            app.mode = crate::ui::app::Mode::Calendar;
            app.week_view = true;
            app.month = crate::core::ops::today();
        }
        "task" => {
            app.view = crate::core::ops::View::Today;
            // The open task with the most subtasks shows the most of the page.
            let first = app
                .data
                .tasks
                .iter()
                .filter(|t| !t.is_checked)
                .max_by_key(|t| (app.data.children(&t.id).len(), !t.notes.is_empty()))
                .map(|t| t.id.clone());
            if let Some(id) = first {
                app.open_detail(&id);
            }
        }
        _ => {}
    }
}
