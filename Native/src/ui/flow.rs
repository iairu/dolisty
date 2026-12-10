//! `DOLISTY_FLOW=<folder>`: a check of the everyday clicks in the real
//! window, for the Mac build in CI. It moves the pointer and clicks the way
//! the system would (through the same input egui gets from the window), and
//! writes one line per step to `<folder>/flow-check.txt` (`name: ok` or
//! `name: FAILED …`), a screenshot of each step beside it, then `done`, and
//! closes the window.
//!
//! The steps: a click on a task in the list opens its Edit details, Escape
//! closes them, a click on a card on the board opens them too, the menu
//! bar's commands switch views and open Settings, and the window looks
//! right in the dark theme.

use super::app::{App, Mode};
use super::MenuCommand;
use eframe::egui::{self, Pos2};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const FLOW_ENV: &str = "DOLISTY_FLOW";

pub struct Flow {
    dir: PathBuf,
    step: usize,
    /// Frames left before the current step runs.
    wait: u32,
    /// Pointer input still to hand over, one event per frame.
    input: Vec<egui::Event>,
    lines: Vec<String>,
    shots_pending: Arc<AtomicUsize>,
    failed: bool,
}

impl Flow {
    pub fn from_env() -> Option<Flow> {
        let dir = PathBuf::from(std::env::var(FLOW_ENV).ok().filter(|v| !v.is_empty())?);
        let _ = std::fs::create_dir_all(&dir);
        Some(Flow {
            dir,
            step: 0,
            wait: 45,
            input: Vec::new(),
            lines: Vec::new(),
            shots_pending: Arc::new(AtomicUsize::new(0)),
            failed: false,
        })
    }

    /// Hand the next queued pointer event to egui.
    pub fn input(&mut self, _ctx: &egui::Context, app: &mut App, raw: &mut egui::RawInput) {
        if app.drawn_rows.is_none() {
            app.drawn_rows = Some(Vec::new());
        }
        if !self.input.is_empty() {
            raw.events.push(self.input.remove(0));
        }
    }

    fn click(&mut self, at: Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.input = vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerMoved(at),
            button(true),
            button(false),
            // Off the row again, so hover does not change the picture.
            egui::Event::PointerGone,
        ];
    }

    fn key(&mut self, key: egui::Key) {
        self.input = vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }];
    }

    fn log(&mut self, name: &str, ok: bool, why: &str) {
        let line = if ok {
            format!("{name}: ok")
        } else {
            self.failed = true;
            format!("{name}: FAILED {why}")
        };
        println!("{line}");
        self.lines.push(line);
        self.save(false);
    }

    fn save(&self, done: bool) {
        let mut text = self.lines.join("\n");
        text.push('\n');
        if done {
            text.push_str("done\n");
        }
        let _ = std::fs::write(self.dir.join("flow-check.txt"), text);
    }

    fn shot(&self, ctx: &egui::Context, name: &str) {
        let path = self.dir.join(format!("{name}.png"));
        let pending = self.shots_pending.clone();
        pending.fetch_add(1, Ordering::Relaxed);
        ctx.request_screenshot(move |image| {
            let [w, h] = image.resolution();
            let bytes: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                let _ = buf.save(&path);
            }
            pending.fetch_sub(1, Ordering::Relaxed);
        });
    }

    /// The first task row (`list`) or card (`board`) drawn last frame: a
    /// point on it away from its tick box.
    fn row(app: &App, kind: &str) -> Option<(String, Pos2)> {
        let rows = app.drawn_rows.as_ref()?;
        let (_, id, rect) = rows
            .iter()
            .find(|(k, _, r)| *k == kind && r.width() > 80.0)?;
        Some((
            id.clone(),
            egui::pos2(rect.left() + rect.width() * 0.6, rect.center().y),
        ))
    }

    fn title(app: &App, id: &str) -> String {
        app.data
            .task(id)
            .map(|t| t.display_title().to_string())
            .unwrap_or_default()
    }

    /// After each frame: run the next step once its wait is over.
    pub fn after_frame(&mut self, ctx: &egui::Context, app: &mut App) {
        ctx.request_repaint();
        if !self.input.is_empty() {
            return;
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = 20;
        let step = self.step;
        self.step += 1;
        match step {
            0 => {
                app.view = crate::core::ops::View::Today;
                app.mode = Mode::List;
                app.close_detail();
                self.wait = 15;
            }
            1 => {
                self.shot(ctx, "01-list");
                match Self::row(app, "list") {
                    Some((id, at)) => {
                        println!("clicking the list row of {}", Self::title(app, &id));
                        self.click(at);
                    }
                    None => self.log("list-click-opens-details", false, "no task row on screen"),
                }
            }
            2 => {
                let open = app.detail.is_some();
                self.log(
                    "list-click-opens-details",
                    open,
                    "a click on a task in the list did not open Edit details",
                );
                self.shot(ctx, "02-list-details");
            }
            3 => {
                self.key(egui::Key::Escape);
            }
            4 => {
                self.log(
                    "escape-closes-details",
                    app.detail.is_none(),
                    "Escape left Edit details open",
                );
                app.close_detail();
                app.menu_command(MenuCommand::Board, false);
            }
            5 => {
                self.log(
                    "menu-board-view",
                    app.mode == Mode::Board,
                    "View > Board view did not switch",
                );
                self.shot(ctx, "03-board");
                match Self::row(app, "board") {
                    Some((id, at)) => {
                        println!("clicking the board card of {}", Self::title(app, &id));
                        self.click(at);
                    }
                    None => self.log("board-click-opens-details", false, "no card on the board"),
                }
            }
            6 => {
                self.log(
                    "board-click-opens-details",
                    app.detail.is_some(),
                    "a click on a card on the board did not open Edit details",
                );
                self.shot(ctx, "04-board-details");
            }
            7 => {
                app.close_detail();
                app.menu_command(MenuCommand::List, false);
                app.menu_command(MenuCommand::Upcoming, false);
            }
            8 => {
                self.log(
                    "menu-list-view",
                    app.mode == Mode::List && app.view == crate::core::ops::View::Upcoming,
                    "View > Upcoming and List view did not switch",
                );
                // Upcoming, as a list: click a task here too.
                match Self::row(app, "list") {
                    Some((_, at)) => self.click(at),
                    None => self.log(
                        "upcoming-click-opens-details",
                        false,
                        "no task row on screen",
                    ),
                }
            }
            9 => {
                self.log(
                    "upcoming-click-opens-details",
                    app.detail.is_some(),
                    "a click on a task in Upcoming did not open Edit details",
                );
                self.shot(ctx, "05-upcoming-details");
                app.close_detail();
                app.menu_command(MenuCommand::Settings, false);
            }
            10 => {
                self.log(
                    "menu-settings",
                    app.page == super::Page::Settings,
                    "Dolisty > Settings did not open Settings",
                );
                self.shot(ctx, "06-settings");
            }
            11 => {
                app.page = super::Page::Tasks;
                app.view = crate::core::ops::View::Today;
                app.data.settings.theme = "dark".into();
                app.settings_changed();
                app.dialog = super::app::Dialog::Cheatsheet;
            }
            12 => {
                self.shot(ctx, "07-dark-shortcuts");
            }
            _ => {
                if self.shots_pending.load(Ordering::Relaxed) > 0 && step < 40 {
                    self.wait = 5;
                    return;
                }
                self.save(true);
                if self.failed {
                    eprintln!("flow check: some steps FAILED");
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                self.step = usize::MAX / 2;
                self.wait = u32::MAX;
            }
        }
    }
}
