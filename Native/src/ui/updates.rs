//! The "New version" note above the lists, and Settings → About with the
//! daily check behind it (see `crate::update`). Not in the web app, which is
//! always the newest version.

#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use super::app::App;
use super::pages::heading;
use super::settings_search::Named;
use super::theme;
use crate::i18n::{t, tf};
use eframe::egui::{self, vec2, Ui};
use serde::{Deserialize, Serialize};

/// What this computer remembers between starts, in `updates.json` beside
/// the data: it says nothing about the tasks, so it is not in the data file.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Memory {
    /// When the releases were last looked at, in seconds since 1970.
    pub checked: i64,
    /// The newest version seen then; empty when this one was.
    pub version: String,
    /// The version whose note was closed.
    pub closed: String,
}

/// The update check of this window. Does nothing until [`Updates::start`],
/// so demo data, screenshots and tests stay off the network.
#[derive(Default)]
pub struct Updates {
    file: Option<std::path::PathBuf>,
    pub memory: Memory,
    #[cfg(not(target_arch = "wasm32"))]
    waiting: Option<std::sync::mpsc::Receiver<Result<crate::update::Found, String>>>,
    /// Not before this moment: a little after the start, and an hour after
    /// a check that failed.
    not_before: Option<web_time::Instant>,
    asked: bool,
    /// What the last check said, for Settings.
    pub status: Option<String>,
}

const DAY: i64 = 24 * 60 * 60;

/// Whether a day went by, or the clock was set back.
fn due(checked: i64, now: i64) -> bool {
    !(checked..checked + DAY).contains(&now)
}

impl Updates {
    /// Remember in this folder, and check from now on.
    pub fn start(&mut self, folder: &std::path::Path) {
        let file = folder.join("updates.json");
        self.memory = std::fs::read(&file)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        self.file = Some(file);
        self.not_before = Some(web_time::Instant::now() + std::time::Duration::from_secs(10));
    }

    fn save(&self) {
        if let (Some(file), Ok(text)) = (&self.file, serde_json::to_string(&self.memory)) {
            let _ = std::fs::write(file, text);
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl App {
    pub(crate) fn update_tick(&mut self, _ctx: &egui::Context) {}
    pub(crate) fn update_note(&mut self, _ui: &mut Ui) {}
    pub(crate) fn settings_about(&mut self, ui: &mut Ui) {
        heading(ui, t("About"));
        self.version_lines(ui);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
    /// The version to tell about, if a newer one is known.
    pub fn new_version(&self) -> Option<String> {
        let version = &self.updates.memory.version;
        (self.data.settings.check_updates && crate::update::newer(version, crate::update::CURRENT))
            .then(|| version.clone())
    }

    /// Take in a finished check, and start one when a day went by.
    pub(crate) fn update_tick(&mut self, ctx: &egui::Context) {
        use std::sync::mpsc::TryRecvError;
        if let Some(rx) = &self.updates.waiting {
            match rx.try_recv() {
                Ok(found) => {
                    self.updates.waiting = None;
                    self.update_take(found);
                }
                Err(TryRecvError::Disconnected) => self.updates.waiting = None,
                Err(TryRecvError::Empty) => {}
            }
            return;
        }
        let u = &self.updates;
        if u.file.is_none() {
            return;
        }
        let daily = self.data.settings.check_updates
            && due(u.memory.checked, chrono::Utc::now().timestamp())
            && u.not_before.is_none_or(|at| web_time::Instant::now() >= at);
        if !daily && !u.asked {
            return;
        }
        self.updates.asked = false;
        self.updates.not_before =
            Some(web_time::Instant::now() + std::time::Duration::from_secs(60 * 60));
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        let started = std::thread::Builder::new()
            .name("dolisty-update-check".into())
            .spawn(move || {
                let _ = tx.send(crate::update::check());
                wake.request_repaint();
            });
        if started.is_ok() {
            self.updates.waiting = Some(rx);
        }
    }

    /// What a check found. A failed one is only told in Settings: the next
    /// try comes by itself.
    pub fn update_take(&mut self, found: Result<crate::update::Found, String>) {
        use crate::update::Found;
        let u = &mut self.updates;
        let (version, status) = match found {
            Ok(Found::Newest) => (String::new(), t("This is the newest version.").to_string()),
            Ok(Found::Newer(v)) => {
                let text = tf!("Version {version} is available.", version = v);
                (v, text)
            }
            Ok(Found::Unsigned(v)) => (
                String::new(),
                tf!("Version {version} is out, but its signature is missing or wrong. Do not install it yet; Dolisty looks again tomorrow.", version = v),
            ),
            Err(e) => {
                u.status = Some(tf!("Could not look for a new version: {error}", error = e));
                return;
            }
        };
        u.memory.version = version;
        u.memory.checked = chrono::Utc::now().timestamp();
        u.status = Some(status);
        u.save();
    }

    /// The note at the top of the sidebar, until it is closed.
    pub(crate) fn update_note(&mut self, ui: &mut Ui) {
        let Some(version) = self.new_version() else {
            return;
        };
        if self.updates.memory.closed == version {
            return;
        }
        let p = self.pal;
        let mut close = false;
        egui::Frame::new()
            .fill(p.bg)
            .stroke(p.line_stroke())
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let x = ui.add(egui::Button::new("×").frame(false));
                        x.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::accesskit::Role::Button,
                                true,
                                t("Hide until the next version"),
                            )
                        });
                        close = x.on_hover_text(t("Hide until the next version")).clicked();
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(
                                egui::Hyperlink::from_label_and_url(
                                    egui::RichText::new(tf!(
                                        "New version {version}",
                                        version = version
                                    ))
                                    .font(theme::body(13.5))
                                    .color(p.accent_text),
                                    crate::update::page(&version),
                                )
                                .open_in_new_tab(true),
                            )
                            .on_hover_text(t("See what is new and download it"));
                        });
                    });
                });
            });
        ui.add_space(8.0);
        if close {
            self.updates.memory.closed = version;
            self.updates.save();
        }
    }

    /// Settings → About: the version, and the check for a new one.
    pub(crate) fn settings_about(&mut self, ui: &mut Ui) {
        let p = self.pal;
        heading(ui, t("About"));
        self.version_lines(ui);
        ui.checkbox(
            &mut self.data.settings.check_updates,
            t("Look for a new version once a day"),
        )
        .named("Look for a new version once a day");
        ui.label(
            egui::RichText::new(t("Dolisty asks GitHub which version is the newest. Nothing about you or your tasks is sent, and nothing is installed by itself."))
                .font(theme::body(12.0))
                .color(p.muted),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 6.0);
            let ready = self.updates.file.is_some() && self.updates.waiting.is_none();
            if ui
                .add_enabled(ready, egui::Button::new(t("Look now")))
                .clicked()
            {
                self.updates.asked = true;
                self.updates.status = None;
                ui.ctx().request_repaint();
            }
            if let Some(version) = self.new_version() {
                ui.add(
                    egui::Hyperlink::from_label_and_url(
                        tf!("New version {version}", version = version),
                        crate::update::page(&version),
                    )
                    .open_in_new_tab(true),
                );
            }
            if let Some(status) = &self.updates.status {
                ui.label(egui::RichText::new(status).color(p.muted));
            }
        });
        #[cfg(target_os = "linux")]
        self.settings_app_menu(ui);
    }

    /// An AppImage can add itself to the applications menu.
    #[cfg(target_os = "linux")]
    fn settings_app_menu(&mut self, ui: &mut Ui) {
        use crate::appmenu;
        if appmenu::appimage().is_none() {
            return;
        }
        ui.add_space(6.0);
        let added = appmenu::added();
        let label = if added {
            t("Remove from the applications menu")
        } else {
            t("Add to the applications menu")
        };
        if ui.button(label).clicked() {
            let done = if added {
                appmenu::remove().map(|_| t("Dolisty is no longer in the applications menu."))
            } else {
                appmenu::add().map(|_| t("Dolisty is in the applications menu."))
            };
            match done {
                Ok(text) => self.toast(text.to_string()),
                Err(e) => self.toast(tf!(
                    "The applications menu could not be changed: {error}",
                    error = e
                )),
            }
        }
    }
}

impl App {
    /// The version and how the window is drawn, for a problem report.
    fn version_lines(&self, ui: &mut Ui) {
        ui.label(format!("Dolisty {}", env!("CARGO_PKG_VERSION")));
        let zoom = super::zoom::percent(&self.data.settings);
        let size = ui.ctx().content_rect().size() * ui.ctx().zoom_factor();
        ui.label(
            egui::RichText::new(crate::sharpness::line(
                ui.ctx().native_pixels_per_point().unwrap_or(1.0),
                zoom,
                size.into(),
            ))
            .font(theme::mono(11.0))
            .color(self.pal.muted),
        );
        if crate::sharpness::read().is_some_and(|s| s.stretched()) {
            ui.label(t(super::app::STRETCHED));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_is_due_after_a_day_or_a_clock_set_back() {
        assert!(due(0, 1_800_000_000));
        assert!(!due(1_800_000_000, 1_800_000_000));
        assert!(!due(1_800_000_000, 1_800_000_000 + DAY - 1));
        assert!(due(1_800_000_000, 1_800_000_000 + DAY));
        assert!(due(1_800_000_000, 1_700_000_000));
    }
}
