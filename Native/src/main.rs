//! Dolisty: a native to-do list. Tasks live in one JSON file in the
//! user's data folder; nothing leaves the machine.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use dolisty::core::ops::{self, View};
use dolisty::core::store::{self, Store};
use dolisty::ui::app::Mode;
use dolisty::ui::{demo, theme, App, Page, Window};
use std::sync::Arc;

/// Environment switches used by the tests, screenshots and packaging checks.
const DEMO_ENV: &str = "DOLISTY_DEMO";
const SHOT_ENV: &str = "DOLISTY_SCREENSHOT";
const PAGE_ENV: &str = "DOLISTY_PAGE";
const THEME_ENV: &str = "DOLISTY_THEME";
const SIZE_ENV: &str = "DOLISTY_SIZE";

/// The window icon. On Windows it is set from the exe's icon resource
/// instead (see `dolisty::win`), in exactly the sizes Windows asks for; an
/// empty icon here stops eframe from putting its own scaled copy over it.
#[cfg(windows)]
fn icon() -> eframe::egui::IconData {
    eframe::egui::IconData::default()
}

#[cfg(not(windows))]
fn icon() -> eframe::egui::IconData {
    // The same mark the installers use.
    let png = include_bytes!("../packaging/icons/256x256.png");
    match image::load_from_memory(png) {
        Ok(img) => {
            let img = img.to_rgba8();
            let (width, height) = img.dimensions();
            eframe::egui::IconData {
                rgba: img.into_raw(),
                width,
                height,
            }
        }
        Err(_) => eframe::egui::IconData::default(),
    }
}

/// `DOLISTY_PAGE`: `today`, `upcoming`, `board`, `calendar`, `karma`,
/// `history`, `tags`, `settings`, `matrix`, `timeline`, `stats`, `habits`,
/// `focus`, `logbook`, `templates`, `plan`, `reminder` (a test reminder) or `task`
/// (the first open task's details).
fn open_page(app: &mut App, page: &str) {
    match page {
        "today" => app.view = View::Today,
        "upcoming" => app.view = View::Upcoming,
        "board" => {
            app.view = View::Today;
            app.mode = Mode::Board;
        }
        "calendar" => {
            app.view = View::Upcoming;
            app.mode = Mode::Calendar;
        }
        "karma" => app.page = Page::Karma,
        "history" => app.page = Page::History,
        "tags" => app.page = Page::Labels,
        "settings" => app.page = Page::Settings,
        "reminder" => app.test_reminder(),
        "matrix" => {
            app.view = View::Upcoming;
            app.mode = Mode::Matrix;
        }
        "timeline" => {
            app.view = View::Upcoming;
            app.mode = Mode::Timeline;
        }
        "stats" => app.page = Page::Stats,
        "habits" => app.page = Page::Habits,
        "focus" => app.page = Page::Focus,
        "logbook" => app.page = Page::Logbook,
        "templates" => app.page = Page::Templates,
        "plan" => {
            app.view = View::Today;
            app.act(dolisty::ui::app::Action::PlanDay);
        }
        "week" => {
            app.view = View::Upcoming;
            app.mode = Mode::Calendar;
            app.week_view = true;
            app.month = ops::today();
        }
        "task" => {
            app.view = View::Today;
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

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("dolisty {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if dolisty::cli::wants(&args) {
        // A release build on Windows has no console of its own; borrow the
        // terminal it was started from so the output shows up there.
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
        std::process::exit(dolisty::cli::main(&args));
    }
    // Clear icons Windows cached for an older install at the same path.
    #[cfg(windows)]
    dolisty::win::refresh_shell_icons(
        &store::data_dir().join(format!(".icons-refreshed-{}", env!("CARGO_PKG_VERSION"))),
    );
    let demo = std::env::var(DEMO_ENV)
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false);
    let screenshot = std::env::var(SHOT_ENV)
        .ok()
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from);

    // Windows machines without an OpenGL 2 driver (virtual machines, remote
    // desktop, old graphics drivers) cannot start the first renderer; the
    // second one draws through Direct3D, in software if it has to.
    let result = run(eframe::Renderer::Glow, demo, screenshot.clone());
    #[cfg(windows)]
    let result = result.or_else(|first| {
        eprintln!("OpenGL start failed ({first}); trying Direct3D");
        run(eframe::Renderer::Wgpu, demo, screenshot)
    });
    if let Err(error) = &result {
        // A release build on Windows has no console, so say it in a dialog.
        eprintln!("Dolisty could not open its window: {error}");
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(dolisty::i18n::t("Dolisty could not start"))
            .set_description(dolisty::i18n::tf!("Dolisty could not open its window.\n\n{error}\n\nUpdating the graphics driver usually fixes this. Your tasks are untouched.", error = error))
            .show();
    }
    result
}

/// What the window shows: the saved tasks, or the demo set.
fn load(demo: bool) -> App {
    let mut app = if demo {
        let now = ops::now();
        let mut app = App::new(demo::data(now), None);
        app.fixed_now = Some(now);
        app.view = View::Today;
        app
    } else {
        let store = Store::new(store::data_dir());
        let (data, note) = store.load();
        let mut app = App::new(data, Some(store));
        app.load_note = note;
        app
    };
    if let Ok(theme) = std::env::var(THEME_ENV) {
        app.data.settings.theme = theme;
    }
    if let Ok(page) = std::env::var(PAGE_ENV) {
        open_page(&mut app, &page);
    }
    app
}

fn run(
    renderer: eframe::Renderer,
    demo: bool,
    screenshot: Option<std::path::PathBuf>,
) -> eframe::Result<()> {
    let app = load(demo);
    // DOLISTY_SIZE=WIDTHxHEIGHT opens the window at that size (screenshots).
    let size = std::env::var(SIZE_ENV)
        .ok()
        .and_then(|v| {
            v.split_once('x').and_then(|(w, h)| {
                Some([w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?])
            })
        })
        .unwrap_or([1240.0, 800.0]);
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Dolisty")
        .with_app_id("app.dolisty.desktop")
        // Dolisty draws its own title bar (ui/chrome.rs).
        .with_decorations(false)
        .with_resizable(true)
        .with_min_inner_size([400.0, 480.0])
        .with_inner_size(size)
        .with_icon(Arc::new(icon()));
    let options = eframe::NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };
    eframe::run_native(
        "dolisty",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            #[cfg(windows)]
            dolisty::win::decorate(cc);
            Ok(Box::new(Window::new(app, screenshot)))
        }),
    )
}
