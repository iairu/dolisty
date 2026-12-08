//! The egui front end. `App::draw` paints the whole window into one `Ui`,
//! so the same code runs in the real window and in the headless UI tests.

pub mod app;
mod chrome;
pub mod demo;
mod detail;
mod integrations;
mod pages;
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
}

impl Window {
    pub fn new(app: App, screenshot: Option<PathBuf>) -> Window {
        Window {
            app,
            screenshot,
            frames: 0,
            shot_done: Default::default(),
        }
    }
}

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.app.maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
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
