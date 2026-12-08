//! The egui front end. `App::draw` paints the whole window into one `Ui`,
//! so the same code runs in the real window and in the headless UI tests.

pub mod app;
pub mod assistant;
mod chrome;
pub mod demo;
mod detail;
mod integrations;
mod more;
mod pages;
mod planning;
mod preview;
pub mod reminder;
mod sidebar;
mod syncing;
mod tasks;
pub mod theme;
pub mod widgets;

pub use app::{App, Page};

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
        }
    }
}

impl Window {
    /// The global shortcut, the tray icon, and closing into the tray.
    fn desktop(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some() || self.app.fixed_now.is_some() {
            return;
        }
        let hotkeys = self.hotkeys.get_or_insert_with(|| {
            let wake = ctx.clone();
            crate::hotkey::Hotkeys::new(move || wake.request_repaint())
        });
        hotkeys.set(&self.app.data.settings.global_hotkey);
        let tray = hotkeys.has_tray();
        for event in hotkeys.events() {
            let minimised = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
            match event {
                crate::hotkey::Event::QuickAdd => {
                    if self.app.hidden || minimised {
                        self.app.quick_return = Some(self.app.hidden);
                    }
                    self.app.open_quick_add();
                    self.show(ctx);
                }
                crate::hotkey::Event::Show => self.show(ctx),
                crate::hotkey::Event::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && tray
            && self.app.data.settings.close_to_tray
            && !self.quitting
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.app.hidden = true;
            self.app.save_now();
        }
        if self.app.hidden {
            // Keep reminders, sync and the timer going while hidden.
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
        }
    }

    fn show(&mut self, ctx: &egui::Context) {
        self.app.hidden = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.app.maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        self.desktop(&ctx);
        self.app.draw(ui);
        for cmd in self.app.window_cmd.drain(..) {
            ctx.send_viewport_cmd(cmd);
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
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.app.pal.bg.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.shutdown();
    }
}
