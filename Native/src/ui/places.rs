//! Location reminders on the computer and in the web app, and voice
//! capture in the web app.
//!
//! The task pane can set, change or remove the place a task reminds at
//! (the phone apps set the same `Task::location`, and sync carries it). A
//! computer cannot tell where it is, so it only keeps and shows the place.
//! The web app, open on a phone, also follows where the phone is while the
//! page is open and reminds on arriving or leaving; browsers give no way to
//! do that with the page closed.

use super::app::App;
use super::theme;
use super::widgets;
use crate::core::model::{LocationReminder, Task};
use crate::i18n::t;
use eframe::egui::{self, Id, Ui};
use std::cell::RefCell;

/// The place being picked in the task pane.
#[derive(Clone, Debug, Default)]
struct Editing {
    task_id: String,
    name: String,
    latitude: String,
    longitude: String,
    radius: f32,
    on_leave: bool,
    /// Waiting for "Use my location" (web app).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    locating: bool,
}

thread_local! {
    static EDITING: RefCell<Option<Editing>> = const { RefCell::new(None) };
    /// Whether the phone was inside each place at the last position, by task id.
    #[cfg(target_arch = "wasm32")]
    static INSIDE: RefCell<std::collections::HashMap<String, bool>> = RefCell::new(Default::default());
    #[cfg(target_arch = "wasm32")]
    static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn parse(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse().ok()
}

impl Editing {
    fn place(&self) -> Option<LocationReminder> {
        let latitude = parse(&self.latitude)?;
        let longitude = parse(&self.longitude)?;
        if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
            return None;
        }
        Some(LocationReminder {
            name: self.name.trim().to_string(),
            latitude,
            longitude,
            radius: self.radius.clamp(50.0, 5000.0) as f64,
            on_leave: self.on_leave,
        })
    }
}

impl App {
    /// The "Location" field of the task pane.
    pub(super) fn location_field(&mut self, ui: &mut Ui, task: &Task, width: f32) {
        let p = self.pal;
        let editing = EDITING
            .with(|e| e.borrow().clone())
            .filter(|e| e.task_id == task.id);
        let Some(mut e) = editing else {
            ui.horizontal_wrapped(|ui| match &task.location {
                Some(place) => {
                    if widgets::chip(ui, &place.describe(), p.p3, p.p3.gamma_multiply(0.14))
                        .on_hover_text(t("Change the place"))
                        .clicked()
                    {
                        self.start_place(task);
                    }
                    if widgets::quiet_button(ui, &p, t("Remove")).clicked() {
                        self.edit_task(&task.id, "location", |t| t.location = None);
                    }
                }
                None => {
                    if widgets::quiet_button(ui, &p, t("Remind me at a place")).clicked() {
                        self.start_place(task);
                    }
                }
            });
            return;
        };

        #[cfg(target_arch = "wasm32")]
        for got in crate::web::geo::take_located() {
            e.locating = false;
            match got {
                Ok(fix) => {
                    e.latitude = format!("{:.6}", fix.latitude);
                    e.longitude = format!("{:.6}", fix.longitude);
                }
                Err(_) if crate::web::geo::denied() => self.toast(t(
                    "Location access is off. Allow it for this site in the browser's settings.",
                )),
                Err(_) => self.toast(t("Could not find where you are. Is location on?")),
            }
        }

        let mut close = false;
        let mut save = false;
        egui::Frame::new()
            .fill(p.bg)
            .stroke(egui::Stroke::new(1.0, p.line))
            .corner_radius(8)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(width - 22.0);
                ui.horizontal(|ui| {
                    ui.radio_value(&mut e.on_leave, false, t("When arriving"));
                    ui.radio_value(&mut e.on_leave, true, t("When leaving"));
                });
                ui.add(
                    egui::TextEdit::singleline(&mut e.name)
                        .hint_text(t("Place: Home, Office, an address"))
                        .desired_width(f32::INFINITY)
                        .id(Id::unique("place-name")),
                );
                if crate::WEB {
                    #[cfg(target_arch = "wasm32")]
                    if crate::web::geo::supported() {
                        let label = if e.locating { t("Finding you…") } else { t("Use my location") };
                        if widgets::quiet_button(ui, &p, label).clicked() && !e.locating {
                            // The browser asks for location access here, the
                            // first time a location reminder is set.
                            e.locating = true;
                            crate::web::geo::locate();
                        }
                    }
                } else {
                    ui.label(
                        egui::RichText::new(t("A computer cannot tell where it is: type the place's coordinates, or set it on the phone."))
                            .font(theme::body(11.5))
                            .color(p.muted),
                    );
                }
                ui.horizontal(|ui| {
                    let half = (ui.available_width() - 8.0) / 2.0;
                    ui.add(egui::TextEdit::singleline(&mut e.latitude).hint_text(t("Latitude")).desired_width(half));
                    ui.add(egui::TextEdit::singleline(&mut e.longitude).hint_text(t("Longitude")).desired_width(half));
                });
                ui.add(
                    egui::Slider::new(&mut e.radius, 50.0..=1000.0)
                        .step_by(25.0)
                        .text(t("metres")),
                );
                ui.horizontal(|ui| {
                    let ready = e.place().is_some();
                    if ui.add_enabled(ready, egui::Button::new(t("Save"))).clicked() {
                        save = true;
                    }
                    if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                        close = true;
                    }
                });
                if crate::WEB {
                    ui.label(
                        egui::RichText::new(t("The web app can only remind you of places while it is open."))
                            .font(theme::body(11.0))
                            .color(p.muted),
                    );
                }
            });
        if save {
            if let Some(place) = e.place() {
                self.edit_task(&task.id, "location", |t| t.location = Some(place));
                #[cfg(target_arch = "wasm32")]
                crate::web::geo::watch();
            }
            close = true;
        }
        EDITING.with(|slot| *slot.borrow_mut() = if close { None } else { Some(e) });
    }

    fn start_place(&mut self, task: &Task) {
        let place = task.location.clone().unwrap_or_default();
        let known = task.location.is_some();
        EDITING.with(|e| {
            *e.borrow_mut() = Some(Editing {
                task_id: task.id.clone(),
                name: place.name.clone(),
                latitude: if known {
                    place.latitude.to_string()
                } else {
                    String::new()
                },
                longitude: if known {
                    place.longitude.to_string()
                } else {
                    String::new()
                },
                radius: place.radius as f32,
                on_leave: place.on_leave,
                locating: false,
            })
        });
    }

    /// Each frame in the web app: follow the phone while some open task has
    /// a place, and remind on crossing into or out of it.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn places_tick(&mut self) {
        use crate::web::geo;
        let places: Vec<(String, LocationReminder)> = self
            .data
            .tasks
            .iter()
            .filter(|t| !t.is_checked)
            .filter_map(|t| Some((t.id.clone(), t.location.clone()?)))
            .collect();
        if places.is_empty() {
            geo::unwatch();
            return;
        }
        if !geo::watching() && !ASKED.with(|a| a.replace(true)) {
            geo::watch_if_allowed();
        }
        let Some(fix) = geo::take_fix() else {
            return;
        };
        // A position this rough cannot tell inside from outside.
        if fix.accuracy > 1000.0 {
            return;
        }
        let slack = fix.accuracy.min(100.0);
        let mut due = Vec::new();
        INSIDE.with(|inside| {
            let mut inside = inside.borrow_mut();
            inside.retain(|id, _| places.iter().any(|(p, _)| p == id));
            for (id, place) in &places {
                let d = place.distance_to(fix.latitude, fix.longitude);
                let now = if d <= place.radius {
                    true
                } else if d > place.radius + slack {
                    false
                } else {
                    // Too close to the edge to tell: no change.
                    continue;
                };
                // The first position only says where the phone is.
                if let Some(before) = inside.insert(id.clone(), now) {
                    if before != now && now != place.on_leave {
                        due.push((id.clone(), place.describe()));
                    }
                }
            }
        });
        for (id, what) in due {
            if let Some(mut reminder) = self.reminder_for(&id) {
                reminder.project = what;
                reminder.time.clear();
                self.remind(reminder);
            }
        }
    }

    /// The microphone button next to quick add, where the browser can
    /// recognise speech. What is heard goes into `text`, cleaned up for
    /// quick add ("priority one" becomes p1).
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn voice_button(&mut self, ui: &mut Ui, field: Id, text: &mut String) {
        use crate::web::speech::{self, Heard};
        if !speech::supported() {
            return;
        }
        let p = self.pal;
        let listening = speech::listening();
        let base = ui.data(|d| d.get_temp::<String>(field)).unwrap_or_default();
        for heard in speech::take() {
            let join = |said: &str| {
                [base.trim(), said.trim()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            match heard {
                Heard::Partial(said) => *text = join(&said),
                Heard::Final(said) => *text = join(&crate::core::voice::normalise_spoken(&said)),
                Heard::Failed(code) => self.toast(match code.as_str() {
                    "not-allowed" | "service-not-allowed" => t("The microphone is off for this site. You can still use the keyboard's dictation key."),
                    "no-speech" => t("Did not catch that. Try again."),
                    _ => t("Speech recognition does not work here. Use the keyboard's dictation key instead."),
                }),
            }
        }
        // A drawn microphone: the app's fonts have no emoji.
        let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 34.0), egui::Sense::click());
        let response = response.on_hover_text(if listening {
            t("Stop listening")
        } else {
            t("Speak a task")
        });
        let painter = ui.painter();
        let colour = if listening { p.on_accent } else { p.text };
        painter.rect_filled(
            rect,
            8.0,
            if listening {
                p.accent
            } else if response.hovered() {
                p.hover
            } else {
                p.sidebar
            },
        );
        let c = rect.center();
        if listening {
            painter.rect_filled(
                egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0)),
                2.0,
                colour,
            );
        } else {
            let stroke = egui::Stroke::new(1.6, colour);
            painter.rect_filled(
                egui::Rect::from_center_size(c - egui::vec2(0.0, 3.0), egui::vec2(7.0, 12.0)),
                3.5,
                colour,
            );
            let arc: Vec<egui::Pos2> = (0..=12)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 12.0);
                    c + egui::vec2(-6.0 * a.cos(), 6.0 * a.sin() - 3.0 + 2.0)
                })
                .collect();
            painter.add(egui::Shape::line(arc, stroke));
            painter.line_segment([c + egui::vec2(0.0, 5.0), c + egui::vec2(0.0, 8.0)], stroke);
        }
        if response.clicked() {
            if listening {
                speech::stop();
            } else {
                ui.data_mut(|d| d.insert_temp(field, text.clone()));
                let lang = crate::i18n::current().code;
                speech::start(if lang == "en" { "" } else { lang });
            }
        }
        if listening {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}
