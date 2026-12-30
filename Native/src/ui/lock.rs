//! App lock: the screen that asks for the passcode, and its settings.
//!
//! With a passcode set, the data file is encrypted with it (see
//! `core::lock`). Dolisty asks for it when it starts (the data cannot be
//! read before) and again after the window was left alone, or hidden, for
//! the minutes Settings give. Ctrl+Shift+L (⌘⇧L on a Mac) locks at once.

use super::app::App;
use super::pages::heading;
use super::theme;
use crate::core::lock::{self, LOCK_AFTER};
use crate::i18n::{t, tf, tn};
use eframe::egui::{self, vec2, Align, Id, Key, Layout, Modifiers, Rect, Ui};
use web_time::{Duration, Instant};

#[derive(Debug)]
pub struct LockState {
    /// The passcode is being asked for.
    pub locked: bool,
    /// Dolisty started with a locked data file that is not read yet: the
    /// passcode opens it.
    pub at_start: bool,
    /// What is typed on the lock screen.
    pub input: String,
    pub error: Option<String>,
    /// The last time the window was used.
    pub last_active: Instant,
    /// Put the cursor in the passcode field.
    pub focus: bool,
    /// Settings: the current passcode, and a new one typed twice.
    pub current: String,
    pub new_code: String,
    pub repeat: String,
    /// Settings: the form to change or turn off the passcode is open.
    pub changing: bool,
    /// Settings: what the last change did (an error when `true`).
    pub message: Option<(bool, String)>,
    /// What was added before the data file could be read and turned out to
    /// be locked (see `App::read_again`).
    pub made: Option<crate::core::model::AppData>,
}

impl LockState {
    pub fn new(at_start: bool) -> LockState {
        LockState {
            locked: at_start,
            at_start,
            input: String::new(),
            error: None,
            last_active: Instant::now(),
            focus: true,
            current: String::new(),
            new_code: String::new(),
            repeat: String::new(),
            changing: false,
            message: None,
            made: None,
        }
    }
}

/// "Immediately", "5 minutes", "1 hour".
pub fn after_label(minutes: u32) -> String {
    match minutes {
        0 => t("Immediately").into(),
        m if m % 60 == 0 => tn!("{n} hour", "{n} hours", m / 60),
        m => tn!("{n} minute", "{n} minutes", m),
    }
}

impl App {
    /// Whether the data file is locked with a passcode.
    pub fn lock_enabled(&self) -> bool {
        self.store.as_ref().is_some_and(|s| s.is_locked())
    }

    /// Whether the lock screen is up.
    pub fn is_locked(&self) -> bool {
        self.lock.locked
    }

    /// Ask for the passcode now.
    pub fn lock_now(&mut self) {
        if self.lock_enabled() {
            self.save_now();
            self.lock.locked = true;
            self.lock.input.clear();
            self.lock.error = None;
            self.lock.focus = true;
            self.detail = None;
        }
    }

    /// Lock when the window was left alone, or hidden, for long enough.
    /// Returns whether it is locked now.
    pub(crate) fn lock_if_away(&mut self, focused: bool) -> bool {
        if !self.lock.locked && self.lock_enabled() {
            let minutes = self.data.settings.lock_after_minutes;
            let away = self.hidden || !focused;
            let idle =
                self.lock.last_active.elapsed() >= Duration::from_secs(u64::from(minutes) * 60);
            if (minutes == 0 && away) || (minutes > 0 && idle) {
                self.lock_now();
            }
        }
        self.lock.locked
    }

    /// Locks when the window was left alone long enough, and draws the lock
    /// screen while locked. Returns whether it did (and nothing else should
    /// be drawn).
    pub(crate) fn lock_gate(&mut self, ui: &mut Ui) -> bool {
        let ctx = ui.ctx().clone();
        if !self.lock.locked && self.lock_enabled() {
            let (focused, used) = ctx.input(|i| {
                (
                    i.focused,
                    i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::Key { .. }
                                | egui::Event::Text(_)
                                | egui::Event::PointerButton { .. }
                                | egui::Event::PointerMoved(_)
                                | egui::Event::MouseWheel { .. }
                                | egui::Event::Touch { .. }
                        )
                    }),
                )
            });
            if focused && used && !self.hidden {
                self.lock.last_active = Instant::now();
            }
            let asked = ctx.input_mut(|i| {
                i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::L)
            });
            if asked {
                self.lock_now();
            } else if !self.lock_if_away(focused) {
                ctx.request_repaint_after(Duration::from_secs(15));
            }
        }
        if !self.lock.locked {
            return false;
        }
        // Reminders, sync and saving go on behind the lock screen
        // (`App::background`).
        self.looks_tick(&ctx);
        self.lock_screen(ui);
        true
    }

    fn lock_screen(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let p = self.pal;
        let full = ui.max_rect();
        let bar = self.chrome.then(|| {
            Rect::from_min_size(full.min, vec2(full.width(), super::chrome::TITLEBAR_H))
        });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| {
                let width = ui.available_width().min(320.0);
                ui.add_space((ui.available_height() * 0.28).max(24.0));
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.set_max_width(width);
                    let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::hover());
                    super::widgets::paint_mark(ui.painter(), rect, p.accent, p.accent, false);
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(t("Dolisty is locked")).font(theme::display(22.0)));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(t("Type your passcode to open your tasks."))
                            .font(theme::body(13.0))
                            .color(p.muted),
                    );
                    ui.add_space(12.0);
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut self.lock.input)
                            .password(true)
                            .hint_text(t("Passcode"))
                            .desired_width(width.min(260.0))
                            .id(Id::unique("lock-passcode")),
                    );
                    if self.lock.focus {
                        field.request_focus();
                        self.lock.focus = false;
                    }
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    ui.add_space(8.0);
                    let clicked = ui
                        .add_sized(vec2(width.min(260.0), 30.0), egui::Button::new(t("Unlock")))
                        .clicked();
                    if (enter || clicked) && !self.lock.input.is_empty() {
                        self.try_unlock();
                    } else if enter {
                        self.lock.focus = true;
                    }
                    if let Some(error) = &self.lock.error {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(error).color(p.accent_text));
                    }
                    ui.add_space(18.0);
                    ui.label(
                        egui::RichText::new(t("A forgotten passcode cannot be recovered: without it the data file cannot be read."))
                            .font(theme::body(11.5))
                            .color(p.muted),
                    );
                });
            });
        if let Some(bar) = bar {
            self.titlebar(&ctx, bar);
        }
        for cmd in std::mem::take(&mut self.window_cmd) {
            ctx.send_viewport_cmd(cmd);
        }
    }

    fn try_unlock(&mut self) {
        let code = std::mem::take(&mut self.lock.input);
        self.lock.focus = true;
        if self.lock.at_start {
            let Some(mut store) = self.store.take() else {
                return;
            };
            if !store.unlock(&code) {
                self.files = Some(super::app::attached_files(&store));
                self.store = Some(store);
                self.lock.error = Some(t("That is not the passcode.").into());
                return;
            }
            let (data, note) = store.load();
            let made = self.lock.made.take();
            self.reopen(data, store, note);
            if let Some(made) = made.filter(|_| !self.unread) {
                self.take_made(made);
            }
            return;
        }
        let right = self.store.as_ref().is_some_and(|s| s.check_passcode(&code));
        if right {
            self.lock.locked = false;
            self.lock.error = None;
            self.lock.last_active = Instant::now();
        } else {
            self.lock.error = Some(t("That is not the passcode.").into());
        }
    }

    /// Settings → App lock.
    pub(crate) fn settings_lock(&mut self, ui: &mut Ui) {
        let Some(_) = &self.store else {
            return;
        };
        let p = self.pal;
        heading(ui, t("App lock"));
        let enabled = self.lock_enabled();
        let muted = |ui: &mut Ui, text: &str| {
            ui.label(egui::RichText::new(text).font(theme::body(12.0)).color(p.muted));
        };
        let field = |ui: &mut Ui, value: &mut String, hint: &str| {
            ui.add(
                egui::TextEdit::singleline(value)
                    .password(true)
                    .hint_text(hint)
                    .desired_width(220.0),
            );
        };
        if !enabled {
            muted(ui, t("Lock Dolisty with a passcode. The data file is then encrypted with it, and Dolisty asks for it when it starts and after you have been away."));
            ui.horizontal_wrapped(|ui| {
                field(ui, &mut self.lock.new_code, t("New passcode"));
                field(ui, &mut self.lock.repeat, t("Repeat it"));
                if ui.button(t("Turn on app lock")).clicked() {
                    let (code, again) = (self.lock.new_code.clone(), self.lock.repeat.clone());
                    self.lock.message = Some(self.set_passcode(None, Some(&code), &again));
                }
            });
        } else {
            muted(ui, t("The data file on this device is encrypted with your passcode."));
            ui.horizontal(|ui| {
                ui.label(t("Ask again after"));
                let s = &mut self.data.settings;
                egui::ComboBox::from_id_salt("lock-after")
                    .selected_text(after_label(s.lock_after_minutes))
                    .show_ui(ui, |ui| {
                        for m in LOCK_AFTER {
                            ui.selectable_value(&mut s.lock_after_minutes, m, after_label(m));
                        }
                    });
                if ui
                    .button(t("Lock now"))
                    .on_hover_text(if cfg!(target_os = "macos") { "⌘⇧L" } else { "Ctrl+Shift+L" })
                    .clicked()
                {
                    self.lock_now();
                }
                if ui.button(t("Change or turn off…")).clicked() {
                    self.lock.changing = !self.lock.changing;
                    self.lock.message = None;
                }
            });
            if self.lock.changing {
                ui.horizontal_wrapped(|ui| {
                    field(ui, &mut self.lock.current, t("Current passcode"));
                    field(ui, &mut self.lock.new_code, t("New passcode"));
                    field(ui, &mut self.lock.repeat, t("Repeat it"));
                });
                ui.horizontal_wrapped(|ui| {
                    let current = self.lock.current.clone();
                    if ui.button(t("Change passcode")).clicked() {
                        let (code, again) = (self.lock.new_code.clone(), self.lock.repeat.clone());
                        self.lock.message = Some(self.set_passcode(Some(&current), Some(&code), &again));
                    }
                    if ui
                        .button(egui::RichText::new(t("Turn off app lock")).color(p.accent_text))
                        .clicked()
                    {
                        self.lock.message = Some(self.set_passcode(Some(&current), None, ""));
                    }
                });
            }
        }
        if let Some((error, text)) = &self.lock.message {
            ui.label(egui::RichText::new(text).color(if *error { p.accent_text } else { p.muted }));
        }
        muted(ui, t("A forgotten passcode cannot be recovered: without it the data file cannot be read. Exports, auto export, .ics copies and attached files are not encrypted."));
    }

    /// Turn the lock on, change its passcode or (`new` = `None`) turn it
    /// off. Returns whether it failed, and what to show.
    fn set_passcode(&mut self, current: Option<&str>, new: Option<&str>, repeat: &str) -> (bool, String) {
        // A save still on its way would be in the old passcode.
        self.finish_saves(Duration::from_secs(10));
        let Some(store) = &mut self.store else {
            return (true, String::new());
        };
        if let Some(current) = current {
            if !store.check_passcode(current) {
                return (true, t("That is not the passcode.").into());
            }
        }
        if let Some(code) = new {
            if !lock::valid_passcode(code) {
                return (
                    true,
                    tf!("A passcode needs at least {n} characters.", n = lock::MIN_LEN),
                );
            }
            if code != repeat {
                return (true, t("The two passcodes are not the same.").into());
            }
        }
        let was = store.is_locked();
        match store.set_passcode(new, &self.data) {
            Ok(()) => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    self.file_written = crate::core::saving::modified(store);
                }
                self.lock.current.clear();
                self.lock.new_code.clear();
                self.lock.repeat.clear();
                self.lock.changing = false;
                self.lock.last_active = Instant::now();
                let text = match (was, new.is_some()) {
                    (false, true) => t("App lock is on. The data file is encrypted."),
                    (true, true) => t("The passcode is changed."),
                    _ => t("App lock is off. The data file is plain JSON again."),
                };
                (false, text.into())
            }
            Err(e) => (true, tf!("Could not save: {error}", error = e)),
        }
    }
}
