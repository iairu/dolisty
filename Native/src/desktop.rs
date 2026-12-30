// The desktop app's entry point (see main.rs).

use dolisty::core::ops::{self, View};
use dolisty::core::store::{self, Store};
use dolisty::crash;
use dolisty::graphics::{self, Drawing, Way};
use dolisty::relaunch::{self, Launch, Why};
use dolisty::ui::place::{self, Keeper, Place};
use dolisty::ui::{demo, theme, zoom, App, Window};
use std::sync::Arc;

/// Environment switches used by the tests, screenshots and packaging checks.
const DEMO_ENV: &str = "DOLISTY_DEMO";
const SHOT_ENV: &str = "DOLISTY_SCREENSHOT";
const PAGE_ENV: &str = "DOLISTY_PAGE";
const THEME_ENV: &str = "DOLISTY_THEME";
const SIZE_ENV: &str = "DOLISTY_SIZE";
const CRASH_ENV: &str = "DOLISTY_CRASH";

/// The window icon. On Windows it is set from the exe's icon resource
/// instead (see `dolisty::win`), in exactly the sizes Windows asks for, and
/// on a Mac the Dock shows the app bundle's icon (Dolisty.icns); an empty
/// icon here stops eframe from putting its own scaled copy over either.
#[cfg(any(windows, target_os = "macos"))]
fn icon() -> eframe::egui::IconData {
    eframe::egui::IconData::default()
}

#[cfg(not(any(windows, target_os = "macos")))]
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

fn main() -> eframe::Result<()> {
    // Before anything loads a library while running.
    #[cfg(windows)]
    dolisty::win::only_system_libraries();
    relaunch::begin();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let (mut launch, trouble) = Launch::take(&mut args);
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("dolisty {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    // The MCP server for Claude and other AI apps (Integrations → AI apps): JSON-RPC over the pipes
    // Claude opened, so no console is borrowed.
    if args.first().is_some_and(|a| a == "mcp") {
        std::process::exit(dolisty::mcp::main());
    }
    if dolisty::cli::wants(&args) {
        // A release build on Windows has no console of its own; borrow the
        // terminal it was started from so the output shows up there. Not
        // when dolisty.com started it: that passes the output on itself.
        #[cfg(windows)]
        if std::env::var_os("DOLISTY_CONSOLE").is_none() {
            unsafe {
                use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
                AttachConsole(ATTACH_PARENT_PROCESS);
            }
        }
        std::process::exit(dolisty::cli::main(&args));
    }
    for trouble in trouble.as_deref().into_iter().chain(launch.drawing.missing()) {
        eprintln!("{trouble}");
    }
    // Taking over from a Dolisty that is just closing: let it finish.
    if let Some(follows) = launch.follows {
        follows.wait_for_it();
    }
    // Checks of Windows notifications for the installer test
    // (packaging/windows/verify-install.ps1).
    #[cfg(windows)]
    if let Some(check) = args
        .first()
        .filter(|a| *a == "--notifications-scheduled" || *a == "--notifications-test")
    {
        if std::env::var_os("DOLISTY_CONSOLE").is_none() {
            unsafe {
                use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
                AttachConsole(ATTACH_PARENT_PROCESS);
            }
        }
        let result = if check == "--notifications-test" {
            dolisty::toast::show_test()
        } else {
            dolisty::toast::scheduled().map(|lines| {
                for line in lines {
                    println!("{line}");
                }
            })
        };
        if let Err(e) = result {
            eprintln!("Windows notifications failed: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // A page or text sent with a `dolisty:add` link (the "Save to Dolisty"
    // bookmarklet): to the window that is open, or to a new one.
    let capture = args
        .first()
        .filter(|a| dolisty::core::capture::Capture::from_link(a).is_some())
        .cloned();
    if let Some(link) = &capture {
        if dolisty::links::send(link) {
            return Ok(());
        }
    }
    // A button or a click on a reminder notification (Windows starts
    // dolisty.exe with a `dolisty:` link): complete, snooze or open.
    #[cfg(windows)]
    let open_task = match args
        .first()
        .filter(|a| capture.is_none() && a.to_ascii_lowercase().starts_with("dolisty:"))
    {
        Some(link) => match dolisty::toast::activate(link) {
            dolisty::toast::Next::Exit => return Ok(()),
            dolisty::toast::Next::Window(id) => Some(id),
        },
        None => None,
    };
    #[cfg(not(windows))]
    let open_task: Option<String> = None;
    let demo = std::env::var(DEMO_ENV)
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false);
    let screenshot = std::env::var(SHOT_ENV)
        .ok()
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from);
    // `dolisty --quick-add`, bound to a key in the desktop's settings:
    // quick add in the window that is open, or in a new one.
    let quick_add = args.first().is_some_and(|a| a == dolisty::links::QUICK_ADD_ARG);
    if quick_add && !demo && screenshot.is_none() && dolisty::links::send(dolisty::links::QUICK_ADD) {
        return Ok(());
    }
    // One Dolisty at a time: started again (from the Start menu, the Dock,
    // a shortcut or `dolisty` in a terminal) while it runs, perhaps closed
    // into the tray, it brings that window forward and exits. Demo data and
    // screenshots run on their own.
    if !demo && screenshot.is_none() && dolisty::links::show_running() {
        return Ok(());
    }
    let supervised = !demo && screenshot.is_none();
    if supervised {
        // The last start never got as far as a working window.
        if relaunch::starting() && launch.follows.is_none() && !launch.safe && start_safely() {
            launch.safe = true;
            launch.drawing = Drawing::Software;
        }
        crash::install(crash::dir(), &launch);
        dolisty::freeze::watch();
    }
    graphics::prepare(launch.drawing);
    // Answers to reminders reach Notification Centre's delegate, also the
    // one that started Dolisty: be it before the window opens.
    #[cfg(target_os = "macos")]
    dolisty::macnote::install();
    // On a Mac `dolisty:` links, emails opened with Dolisty and the
    // Services menu come as Apple Events, also the one that started it.
    #[cfg(target_os = "macos")]
    dolisty::mac::install_opener();
    // Clear icons Windows cached for an older install at the same path.
    #[cfg(windows)]
    dolisty::win::refresh_shell_icons(
        &store::data_dir().join(format!(".icons-refreshed-{}", env!("CARGO_PKG_VERSION"))),
    );

    let start = Start {
        open_task,
        capture,
        quick_add,
        launch,
        supervised,
    };
    // An error of the window system itself, which no part of Dolisty could
    // contain: the report is written, so open again.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        open(demo, screenshot, &start)
    }));
    let result = match result {
        Ok(result) => result,
        Err(panic) => {
            if supervised && launch.may_follow_crash() {
                relaunch::again(&launch, Why::Crash);
                std::process::exit(101);
            }
            std::panic::resume_unwind(panic);
        }
    };
    // The window has saved everything and started the Dolisty that follows.
    if supervised && eframe::graphics::lost() {
        return Ok(());
    }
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

/// Open the window, in the first way of drawing that works.
///
/// Windows machines without an OpenGL 2 driver (virtual machines, remote
/// desktop, old graphics drivers) cannot start the first one; the second
/// draws through Direct3D, in software if it has to.
fn open(demo: bool, screenshot: Option<std::path::PathBuf>, start: &Start) -> eframe::Result<()> {
    // A driver that was just reset or replaced can take a while to answer.
    let patient = start.launch.follows.is_some_and(|f| f.why == Why::Graphics);
    let end = relaunch::uptime() + std::time::Duration::from_secs(if patient { 20 } else { 0 });
    let ways = start.launch.drawing.ways();
    loop {
        let mut failed = None;
        for (i, way) in ways.iter().enumerate() {
            // While the driver may still come back, wait for the best way.
            if i > 0 && relaunch::uptime() < end {
                break;
            }
            let first = match run(*way, demo, screenshot.clone(), start.clone()) {
                // It was open, so there is no point in another way.
                Err(error) if !eframe::graphics::lost() => error,
                result => return result,
            };
            eprintln!("Drawing with {way:?} failed: {first}");
            failed = Some(first);
        }
        match failed {
            Some(error) if relaunch::uptime() >= end => return Err(error),
            _ => std::thread::sleep(std::time::Duration::from_secs(1)),
        }
    }
}

/// Ask whether to start safely. The window may be what fails, so this is a
/// dialog of the system. Where none can be shown, the safe start is taken:
/// it has a button for the normal one.
fn start_safely() -> bool {
    use dolisty::i18n::t;
    dolisty::i18n::set(&dolisty::i18n::resolve("system"));
    let answer = rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Warning)
        .set_title("Dolisty")
        .set_description(t("Dolisty did not start properly last time. Start safely now?\n\nA safe start leaves out sync, calendars, email and webhooks, and draws without the graphics card. Your tasks are all there."))
        .set_buttons(rfd::MessageButtons::YesNo)
        .show();
    answer != rfd::MessageDialogResult::No
}

/// What the window opens on.
#[derive(Clone, Default)]
struct Start {
    /// A task, from a reminder notification.
    open_task: Option<String>,
    /// A `dolisty:add` link to add as a task.
    capture: Option<String>,
    /// Started with `--quick-add`.
    quick_add: bool,
    launch: Launch,
    /// Not demo data or a screenshot: opens again after a crash.
    supervised: bool,
}

/// What the window shows: the saved tasks, or the demo set.
fn load(demo: bool, start: Start) -> App {
    let mut app = if demo {
        let now = ops::now();
        let mut app = App::new(demo::data(now), None);
        app.fixed_now = Some(now);
        app.view = View::Today;
        app
    } else {
        // One that was just closed may still save its last changes.
        dolisty::core::saving::wait_for_closing(&store::data_dir(), dolisty::core::saving::LAST_SAVE);
        // An antivirus or a sync program can hold the file for a moment.
        let store = Store::patient(store::data_dir(), std::time::Duration::from_secs(1));
        // A first start asks for the main choices; not under the packaging
        // checks, which look at an empty window.
        let first = store.is_new() && std::env::var_os(SHOT_ENV).is_none();
        let (data, note) = store.load();
        let mut app = App::new(data, Some(store));
        app.load_note = note;
        app.take_up_history();
        app.updates.start(&store::data_dir());
        #[cfg(target_os = "linux")]
        dolisty::appmenu::follow();
        // The sign-ins' key is kept by the system. Not for a folder named
        // with DOLISTY_HOME: that one may move to another computer, whose
        // system does not have the key.
        if std::env::var_os("DOLISTY_HOME").is_none_or(|v| v.is_empty()) {
            app.vault.source = Some(Arc::new(dolisty::keychain::key));
        }
        if first {
            app.start_setup();
        }
        app
    };
    app.system_frame = cfg!(target_os = "macos");
    if let Ok(theme) = std::env::var(THEME_ENV) {
        app.data.settings.theme = theme;
    }
    if let Ok(page) = std::env::var(PAGE_ENV) {
        dolisty::ui::open_page(&mut app, &page);
    }
    // Started from a reminder notification: that task.
    if let Some(id) = start.open_task.filter(|id| !id.is_empty()) {
        app.open_detail(&id);
    }
    if let Some(link) = start.capture.filter(|_| !demo) {
        app.capture_link(&link);
    }
    if start.quick_add {
        app.open_quick_add();
    }
    if start.supervised {
        app.safe = start.launch.safe;
        if let Some(crash) = crash::take_unread(&crash::dir()) {
            app.open_reports(Some(crash));
        }
        if let Some(follows) = start.launch.follows {
            if let Some(place) = relaunch::take_place() {
                app.go_to(&place);
            }
            if follows.why == Why::Graphics {
                app.toast(dolisty::i18n::t(
                    "The graphics driver was reset, so Dolisty opened its window again.",
                ));
            }
        }
    }
    app
}

fn run(
    way: Way,
    demo: bool,
    screenshot: Option<std::path::PathBuf>,
    start: Start,
) -> eframe::Result<()> {
    let launch = start.launch;
    let supervised = start.supervised;
    let app = load(demo, start);
    #[cfg(windows)]
    dolisty::win::aware_thread();
    if !app.hidden {
        let settings = app.data.settings.clone();
        graphics::show_early(move |dark| {
            let s = &settings;
            theme::palette_with(&s.theme, dark, &s.last_light_theme, &s.last_dark_theme).bg
        });
    }
    // DOLISTY_SIZE=WIDTHxHEIGHT opens the window at that size (screenshots).
    let size = std::env::var(SIZE_ENV)
        .ok()
        .and_then(|v| {
            v.split_once('x').and_then(|(w, h)| {
                Some([w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?])
            })
        })
        .map(eframe::egui::Vec2::from);
    // Demo data and screenshots open at the first size and leave no trace.
    let own = !demo && screenshot.is_none() && size.is_none();
    let kept_in = own.then(|| store::data_dir().join(place::FILE));
    let kept = kept_in.as_deref().and_then(Place::read);
    let first = kept.map_or(place::FIRST_SIZE, |p| p.size.into());
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Dolisty")
        .with_app_id("app.dolisty.desktop")
        .with_resizable(true)
        .with_min_inner_size(place::MIN_SIZE)
        .with_inner_size(size.unwrap_or(first))
        .with_icon(Arc::new(icon()));
    // Dolisty draws its own title bar (ui/chrome.rs). On a Mac the system
    // keeps its window buttons, edges, corners and shadow, drawn over the
    // top of Dolisty's bar, as Mac apps do.
    let viewport = match kept {
        Some(Place {
            pos: Some((x, y)),
            scale,
            ..
        }) => viewport.with_position([x as f32 / scale, y as f32 / scale]),
        _ => viewport,
    };
    let viewport = if cfg!(target_os = "linux") {
        viewport.with_maximized(kept.is_some_and(|p| p.maximized))
    } else {
        viewport
    };
    let viewport = if cfg!(target_os = "macos") {
        viewport
            .with_decorations(true)
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    };
    let mut options = eframe::NativeOptions {
        viewport,
        // Dolisty looks for them itself, without holding up the start
        // (`dolisty::fonts`).
        system_font_fallback: false,
        ..Default::default()
    };
    graphics::options(way, &mut options);
    let left = dolisty::ui::Left::default();
    let leaving = left.clone();
    let result = eframe::run_native(
        "dolisty",
        options,
        Box::new(move |cc| {
            graphics::loaded(launch.drawing);
            theme::install_fonts(&cc.egui_ctx);
            dolisty::fonts::install(
                &cc.egui_ctx,
                own.then(|| store::data_dir().join("interface-font.json")),
            );
            // Before the first frame, so that nothing jumps.
            cc.egui_ctx
                .set_zoom_factor(zoom::factor(&app.data.settings));
            #[cfg(windows)]
            dolisty::win::decorate(cc);
            #[cfg(target_os = "macos")]
            dolisty::mac::title::install(cc, {
                let ctx = cc.egui_ctx.clone();
                move || ctx.request_repaint()
            });
            let mut window = Window::new(app, screenshot).leaving_to(leaving);
            if own {
                if let Some(w) = cc.winit_window() {
                    place::restore(w, kept.as_ref());
                }
                window.place = Some(Keeper::new(kept_in, kept));
            }
            if supervised {
                window.launch = Some(launch);
                if let Some(how) = std::env::var(CRASH_ENV)
                    .ok()
                    .filter(|_| launch.follows.is_none())
                {
                    window.crash_on_purpose(&how);
                }
            }
            Ok(Box::new(window))
        }),
    );
    // The window is gone by now; its last changes are saved without it.
    dolisty::ui::finish(&left);
    result
}
