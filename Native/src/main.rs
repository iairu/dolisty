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

fn icon() -> eframe::egui::IconData {
    // The same mark the installers use.
    let png = include_bytes!("../packaging/icons/128x128.png");
    match image::load_from_memory(png) {
        Ok(img) => {
            let img = img.to_rgba8();
            let (width, height) = img.dimensions();
            eframe::egui::IconData { rgba: img.into_raw(), width, height }
        }
        Err(_) => eframe::egui::IconData::default(),
    }
}

/// `DOLISTY_PAGE`: `today`, `upcoming`, `board`, `calendar`, `karma`,
/// `history`, `tags`, `settings` or `task` (the first open task's details).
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
        "task" => {
            app.view = View::Today;
            let first = app.data.tasks.iter().find(|t| !t.is_checked && !t.notes.is_empty()).map(|t| t.id.clone());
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
    let demo = std::env::var(DEMO_ENV).map(|v| !v.is_empty() && v != "0").unwrap_or(false);
    let screenshot = std::env::var(SHOT_ENV).ok().filter(|v| !v.is_empty()).map(std::path::PathBuf::from);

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

    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Dolisty")
        .with_app_id("app.dolisty.desktop")
        // Dolisty draws its own title bar (ui/chrome.rs).
        .with_decorations(false)
        .with_resizable(true)
        .with_min_inner_size([760.0, 520.0])
        .with_inner_size([1240.0, 800.0])
        .with_icon(Arc::new(icon()));
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "dolisty",
        options,
        Box::new(move |cc| {
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(Window::new(app, screenshot)))
        }),
    )
}
