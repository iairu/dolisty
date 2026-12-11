//! Settings → Terminal command: whether `dolisty` works in a terminal
//! (PowerShell, Terminal, a shell), and a button that registers or repairs
//! it for this user (see `crate::terminal`).

use super::pages::heading;
use super::theme;
use super::App;
use crate::i18n::{t, tf};
use crate::terminal::{self, Status};
use eframe::egui::{self, Ui};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The last status check, so the registry or disk is not read every frame.
static CHECKED: Mutex<Option<(Instant, Status)>> = Mutex::new(None);
/// A registration running off the window's thread (a Mac may ask for a
/// password), and then its result.
static RUNNING: Mutex<Option<Option<Result<String, String>>>> = Mutex::new(None);

fn status() -> Status {
    let mut checked = CHECKED.lock().unwrap_or_else(|e| e.into_inner());
    match &*checked {
        Some((at, status)) if at.elapsed() < Duration::from_secs(3) => status.clone(),
        _ => {
            let status = terminal::status();
            *checked = Some((Instant::now(), status.clone()));
            status
        }
    }
}

fn start(ctx: egui::Context) {
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(None);
    std::thread::spawn(move || {
        let result = terminal::register();
        *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Some(result));
        *CHECKED.lock().unwrap_or_else(|e| e.into_inner()) = None;
        ctx.request_repaint();
    });
}

impl App {
    pub(crate) fn settings_terminal(&mut self, ui: &mut Ui) {
        let p = self.pal;
        heading(ui, t("Terminal command"));
        ui.label(
            egui::RichText::new(t("Type dolisty in PowerShell, Terminal or a shell to add, list and finish tasks, or to run the Claude (MCP) server: dolisty add \"Call Anna tomorrow 3pm\", dolisty list, dolisty help."))
                .font(theme::body(12.0))
                .color(p.muted),
        );

        // A finished registration: say how it went.
        let finished = {
            let mut running = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
            match &*running {
                Some(Some(_)) => running.take().flatten(),
                _ => None,
            }
        };
        match finished {
            Some(Ok(text)) => self.toast(text),
            Some(Err(e)) => self.toast(tf!("The command could not be added: {error}", error = e)),
            None => {}
        }
        let busy = RUNNING.lock().map(|r| r.is_some()).unwrap_or(false);

        let status = status();
        let (text, color) = match &status {
            Status::Ready => (
                t("Ready: a new terminal runs this copy of Dolisty.").to_string(),
                p.text,
            ),
            Status::Other(path) => (
                tf!(
                    "A terminal runs another copy of Dolisty: {path}",
                    path = path.display()
                ),
                p.muted,
            ),
            Status::Missing => (
                t("Not set up: a terminal does not find dolisty yet.").to_string(),
                p.muted,
            ),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(text).color(color));
            let label = if status == Status::Ready {
                t("Repair")
            } else {
                t("Add the dolisty command")
            };
            let button = ui.add_enabled(!busy, egui::Button::new(label));
            let hover = if cfg!(windows) {
                t("Adds Dolisty's folder to your PATH. No administrator rights needed.")
            } else if cfg!(target_os = "macos") {
                t("Adds a link in /usr/local/bin. macOS may ask for your password.")
            } else {
                t("Adds a link in ~/.local/bin.")
            };
            if button.on_hover_text(hover).clicked() {
                start(ui.ctx().clone());
            }
        });
    }
}
