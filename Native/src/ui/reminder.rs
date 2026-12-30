//! The reminder window: a small themed window in the corner of the screen
//! when a task with a time comes due. It shows the task's title, project,
//! time and priority, and can complete the task, snooze it for 10, 30 or 60
//! minutes, or open it. It closes after 8 seconds (paused while the pointer
//! is over it) or stays until closed, as Settings say.

use super::app::{Action, App};
use super::theme;
use super::widgets;
use crate::i18n::{t, tf};
use crate::screen::WorkArea;
use crate::sound::{self, Sound};
use chrono::{Duration, NaiveDateTime};
use eframe::egui::{
    self, pos2, vec2, CornerRadius, Id, Sense, Stroke, Ui, ViewportBuilder, ViewportClass,
    ViewportCommand, ViewportId,
};

/// Seconds a reminder stays up in the `timeout` mode.
pub const TIMEOUT: f64 = 8.0;
const SIZE: egui::Vec2 = vec2(380.0, 172.0);
/// Between the window and the edges of the screen's free part.
const MARGIN: f32 = 16.0;

/// The corner a reminder window opens in, kept while it is open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// As asked for when the window is made, in the main window's points.
    at: egui::Pos2,
    /// How often it was moved since.
    moves: u8,
}

/// One reminder: what the task looked like when it came due.
#[derive(Clone, Debug, PartialEq)]
pub struct Reminder {
    /// Empty for the test reminder from Settings.
    pub task_id: String,
    pub title: String,
    pub project: String,
    pub time: String,
    pub priority: u8,
    /// When the window appeared, in egui seconds; restarts on hover.
    pub shown_at: Option<f64>,
}

/// What the person did with the reminder.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Outcome {
    Close,
    Complete,
    Snooze(i64),
    Open,
}

impl Spot {
    /// Screens can have different scales, and which one counts is only
    /// known once the window is there: put it right then. A few times at
    /// most, in case the window manager has other plans.
    fn settle(&mut self, ctx: &egui::Context, area: WorkArea) {
        let (native, outer) = ctx.input(|i| {
            let v = i.viewport();
            (v.native_pixels_per_point, v.outer_rect)
        });
        let (Some(native), Some(outer)) = (native, outer) else {
            return;
        };
        let units = WorkArea::units(native, ctx.zoom_factor());
        let want = area.corner(outer.size() * units, MARGIN * units);
        let away = (want - outer.min * units).abs();
        if self.moves < 3 && away.max_elem() > 2.0 {
            self.moves += 1;
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(want / units));
        }
    }
}

impl App {
    /// Queue a reminder for a task, with a tone if Settings ask for one.
    pub(crate) fn remind(&mut self, reminder: Reminder) {
        if self
            .reminders
            .iter()
            .any(|r| r.task_id == reminder.task_id && !r.task_id.is_empty())
        {
            return;
        }
        // The system's notifications, when Settings ask for them.
        if self.remind_by_system(&reminder) {
            return;
        }
        if self.data.settings.notification_sound && self.fixed_now.is_none() {
            sound::play(Sound::Reminder);
        }
        // A browser tab in the background cannot show its own window.
        #[cfg(target_arch = "wasm32")]
        if crate::web::page_hidden() {
            let mut body = reminder.project.clone();
            if !reminder.time.is_empty() {
                body = format!("{} · {body}", reminder.time);
            }
            crate::web::notify(&reminder.title, &body);
        }
        self.reminders.push_back(reminder);
    }

    /// The reminder for a task, as it is now.
    pub(crate) fn reminder_for(&self, id: &str) -> Option<Reminder> {
        let task = self.data.task(id)?;
        Some(Reminder {
            task_id: id.to_string(),
            title: task.display_title().to_string(),
            project: self.data.project_name(task.project_id.as_deref()),
            time: task.due_time.clone().unwrap_or_default(),
            priority: task.priority,
            shown_at: None,
        })
    }

    /// A sample reminder, from the button in Settings.
    pub fn test_reminder(&mut self) {
        let reminder = self.sample_reminder();
        self.remind(reminder);
    }

    pub(crate) fn sample_reminder(&self) -> Reminder {
        Reminder {
            task_id: String::new(),
            title: t("This is how reminders look").into(),
            project: t("Dolisty").into(),
            time: self.now().format("%H:%M").to_string(),
            priority: 1,
            shown_at: None,
        }
    }

    /// Remind of a task again in some minutes.
    pub(crate) fn snooze(&mut self, id: String, minutes: i64) {
        let until = self.now() + Duration::minutes(minutes);
        self.snoozed.push((id, until));
        self.toast(tf!("Snoozed until {time}.", time = until.format("%H:%M")));
    }

    /// Snoozed reminders whose time has come go back in the queue.
    pub(crate) fn wake_snoozed(&mut self, now: NaiveDateTime) {
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.snoozed)
            .into_iter()
            .partition(|(_, until)| *until <= now);
        self.snoozed = later;
        for (id, _) in due {
            let open = self.data.task(&id).is_some_and(|t| self.data.reminds(t));
            if open {
                if let Some(r) = self.reminder_for(&id) {
                    self.remind(r);
                }
            }
        }
    }

    /// Whether the next frame opens a reminder window, which needs to know
    /// where the screen has room.
    pub(crate) fn reminder_opens(&self) -> bool {
        !self.reminders.is_empty() && self.reminder_spot.is_none()
    }

    /// The first guess at the corner, in the main window's points.
    fn reminder_corner(&self, ctx: &egui::Context) -> egui::Pos2 {
        let (native, monitor) = ctx.input(|i| {
            let v = i.viewport();
            (v.native_pixels_per_point.unwrap_or(1.0), v.monitor_size)
        });
        match self.work_area {
            Some(area) => {
                let units = WorkArea::units(native, ctx.zoom_factor());
                (area.corner(SIZE * units, MARGIN * units).to_vec2() / units).to_pos2()
            }
            None => {
                let monitor = monitor.unwrap_or(vec2(1280.0, 800.0));
                pos2(monitor.x - SIZE.x - MARGIN, monitor.y - SIZE.y - 64.0)
            }
        }
    }

    /// Show the first queued reminder in its own window (or, where the
    /// platform has no extra windows, over the app).
    pub(crate) fn reminder_window(&mut self, ctx: &egui::Context) {
        // Tasks completed (or deleted) while their reminder waited its turn.
        let data = &self.data;
        self.reminders.retain(|r| {
            r.task_id.is_empty() || data.task(&r.task_id).is_some_and(|t| data.reminds(t))
        });
        let Some(mut reminder) = self.reminders.front().cloned() else {
            self.reminder_spot = None;
            return;
        };
        let now = ctx.input(|i| i.time);
        let new = reminder.shown_at.is_none();
        let shown_at = *reminder.shown_at.get_or_insert(now);
        let mut spot = self.reminder_spot.unwrap_or_else(|| Spot {
            at: self.reminder_corner(ctx),
            moves: 0,
        });
        let area = self.work_area;
        let builder = ViewportBuilder::default()
            .with_title(tf!("Dolisty reminder: {title}", title = reminder.title))
            .with_inner_size(SIZE)
            .with_position(spot.at)
            .with_decorations(false)
            .with_resizable(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_active(false);
        // Finding the buttons takes longer than 8 seconds when they are read
        // out one by one.
        let timeout = self.data.settings.notification_mode != "manual" && !self.a11y.reader;
        let mut outcome = None;
        let mut hovered = false;
        let p = self.pal;
        if new {
            let text = tf!("Dolisty reminder: {title}", title = reminder.title);
            self.say(text);
        }
        // egui passes only the main window on to screen readers: while one
        // runs, the reminder is drawn in there, unless nobody would see it.
        let inside = self.a11y.reader
            && !self.hidden
            && !ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        let embedded = ctx.embed_viewports();
        ctx.set_embed_viewports(embedded || inside);
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("dolisty-reminder"),
            builder,
            |ctx, class| {
                if let Some(area) = area.filter(|_| class != ViewportClass::EmbeddedWindow) {
                    spot.settle(ctx, area);
                }
                if ctx.input(|i| i.viewport().close_requested()) {
                    outcome = Some(Outcome::Close);
                }
                let left = if timeout {
                    Some((1.0 - (now - shown_at) / TIMEOUT).clamp(0.0, 1.0) as f32)
                } else {
                    None
                };
                let mut body = |ui: &mut Ui| {
                    hovered = ui.rect_contains_pointer(ui.max_rect());
                    if let Some(o) = self.reminder_ui(ui, &reminder, left) {
                        outcome = Some(o);
                    }
                };
                if class == ViewportClass::EmbeddedWindow {
                    egui::Window::new(t("Reminder"))
                        .id(Id::unique("reminder-embedded"))
                        .title_bar(false)
                        .resizable(false)
                        .fixed_size(SIZE - vec2(24.0, 24.0))
                        .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0))
                        .show(ctx, |ui| body(ui));
                } else {
                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::new()
                                .fill(p.bg)
                                .stroke(Stroke::new(1.0, p.line))
                                .inner_margin(egui::Margin::same(12)),
                        )
                        .show(ctx, |ui| body(ui));
                }
            },
        );
        self.reminder_spot = Some(spot);
        ctx.set_embed_viewports(embedded);
        if hovered {
            // Reading it: start the countdown again.
            reminder.shown_at = Some(now);
        } else if timeout && now - shown_at >= TIMEOUT && outcome.is_none() {
            outcome = Some(Outcome::Close);
        }
        if let Some(front) = self.reminders.front_mut() {
            *front = reminder.clone();
        }
        if timeout {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let Some(outcome) = outcome else {
            return;
        };
        self.reminders.pop_front();
        let id = reminder.task_id;
        if id.is_empty() {
            return;
        }
        match outcome {
            Outcome::Close => {}
            Outcome::Complete => {
                if self.data.task(&id).is_some_and(|t| !t.is_checked) {
                    self.act(Action::Toggle(id, None));
                }
            }
            Outcome::Snooze(minutes) => self.snooze(id, minutes),
            Outcome::Open => {
                self.show_window();
                self.open_detail(&id);
            }
        }
    }

    fn reminder_ui(&mut self, ui: &mut Ui, r: &Reminder, left: Option<f32>) -> Option<Outcome> {
        let p = self.pal;
        let mut outcome = None;
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        // Header: the mark, "Reminder", the time, and close.
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            widgets::paint_mark(ui.painter(), mark, p.accent, p.accent, true);
            ui.label(
                egui::RichText::new(t("Reminder"))
                    .font(theme::semi(12.5))
                    .color(p.muted),
            );
            if !r.time.is_empty() {
                ui.label(
                    egui::RichText::new(tf!("· due {time}", time = r.time))
                        .font(theme::body(12.5))
                        .color(p.muted),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::quiet_button(ui, &p, t("Dismiss"))
                    .on_hover_text(t("Close the reminder"))
                    .clicked()
                {
                    outcome = Some(Outcome::Close);
                }
            });
        });
        // The task: complete it right here.
        ui.horizontal(|ui| {
            let check = widgets::checkbox(
                ui,
                &p,
                false,
                r.priority,
                &tf!("Complete {title}", title = r.title),
            );
            if check.clicked() {
                outcome = Some(Outcome::Complete);
            }
            let title = widgets::fit(
                ui.painter(),
                &r.title,
                theme::semi(15.0),
                p.text,
                ui.available_width(),
                false,
            );
            let (rect, _) = ui.allocate_exact_size(title.size(), Sense::hover());
            ui.painter().galley(rect.min, title, p.text);
        });
        ui.horizontal(|ui| {
            ui.add_space(30.0);
            if !r.project.is_empty() {
                ui.label(
                    egui::RichText::new(&r.project)
                        .font(theme::body(12.5))
                        .color(p.muted),
                );
            }
            if r.priority < 4 {
                widgets::chip(
                    ui,
                    &format!("P{}", r.priority),
                    p.priority(r.priority),
                    p.priority(r.priority).gamma_multiply(0.14),
                );
            }
        });
        // Snooze and open.
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            ui.label(
                egui::RichText::new(t("Snooze"))
                    .font(theme::body(12.5))
                    .color(p.muted),
            );
            for (label, minutes) in [(t("10 min"), 10), (t("30 min"), 30), (t("1 hour"), 60)] {
                if ui
                    .button(label)
                    .on_hover_text(tf!("Remind me again in {time}", time = label))
                    .clicked()
                {
                    outcome = Some(Outcome::Snooze(minutes));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !r.task_id.is_empty() && widgets::primary_button(ui, &p, t("Open")).clicked() {
                    outcome = Some(Outcome::Open);
                }
            });
        });
        // Time left before it closes by itself.
        if let Some(left) = left {
            ui.add_space(2.0);
            let (track, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 3.0), Sense::hover());
            ui.painter()
                .rect_filled(track, CornerRadius::same(1), p.line);
            let mut bar = track;
            bar.set_width(track.width() * left);
            ui.painter()
                .rect_filled(bar, CornerRadius::same(1), p.accent);
        }
        outcome
    }
}
