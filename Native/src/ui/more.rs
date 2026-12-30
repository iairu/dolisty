//! The pages added for planning and habits: Logbook, Statistics,
//! Templates, Habits and Focus, the focus timer itself, and the Settings
//! sections for sync, calendars and the global shortcut.

use super::settings_search::Named;
use super::app::{Action, App, Export, Page};
use super::pages::{heading, page_frame};
use super::theme;
use super::widgets;
use crate::core::model::{FocusSession, Habit};
use crate::core::{karma, ops, stats};
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf, tn};
use crate::net;
use chrono::{Datelike, Duration, Local, NaiveDate, Utc};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, Sense, Stroke, Ui,
};
use web_time::Instant;

/// Work or a break.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Work,
    Break,
}

/// The focus timer. It keeps running while other pages are open.
#[derive(Default)]
pub struct FocusTimer {
    pub phase: Phase,
    /// Running since, with the seconds that ran before the last pause.
    pub started: Option<Instant>,
    pub banked: f64,
    pub task_id: Option<String>,
    /// When the current period began, for the session record.
    pub began_at: Option<chrono::DateTime<Utc>>,
}

impl FocusTimer {
    pub fn elapsed(&self) -> f64 {
        self.banked
            + self
                .started
                .map(|s| s.elapsed().as_secs_f64())
                .unwrap_or(0.0)
    }
    pub fn running(&self) -> bool {
        self.started.is_some()
    }
}

/// The new habit being typed on the Habits page.
#[derive(Default)]
pub struct HabitDraft {
    pub name: String,
    pub days: Vec<u8>,
}

fn mmss(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

impl App {
    fn focus_length(&self) -> f64 {
        let s = &self.data.settings;
        60.0 * match self.focus.phase {
            Phase::Work => s.focus_minutes.max(1),
            Phase::Break => s.break_minutes.max(1),
        } as f64
    }

    /// Start, pause or carry on the timer.
    pub fn focus_toggle(&mut self) {
        if let Some(started) = self.focus.started.take() {
            self.focus.banked += started.elapsed().as_secs_f64();
        } else {
            if self.focus.began_at.is_none() {
                self.focus.began_at = Some(Utc::now());
            }
            self.focus.started = Some(Instant::now());
        }
    }

    pub fn focus_reset(&mut self) {
        self.focus.started = None;
        self.focus.banked = 0.0;
        self.focus.began_at = None;
    }

    /// Start focusing on a task, from its menu.
    pub fn focus_on(&mut self, id: &str) {
        self.focus.task_id = Some(id.to_string());
        self.focus.phase = Phase::Work;
        self.focus_reset();
        self.focus_toggle();
        self.act(Action::GoPage(Page::Focus));
    }

    /// Once per frame: finish the period when its time is up.
    pub(crate) fn focus_tick(&mut self, ctx: &egui::Context) {
        if !self.focus.running() {
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        if self.focus.elapsed() < self.focus_length() {
            return;
        }
        let finished = self.focus.phase;
        let minutes = (self.focus_length() / 60.0).round() as u32;
        self.focus_reset();
        if self.fixed_now.is_none() && self.data.settings.notification_sound {
            crate::sound::play(crate::sound::Sound::Reminder);
        }
        match finished {
            Phase::Work => {
                let task = self.focus.task_id.clone();
                let name = task
                    .as_deref()
                    .and_then(|id| self.data.task(id))
                    .map(|t| t.display_title().to_string())
                    .unwrap_or_default();
                let started_at = Utc::now() - Duration::minutes(minutes as i64);
                self.checkpoint(t("Focus"));
                self.data.focus_sessions.push(FocusSession {
                    task_id: task,
                    task_name: name,
                    started_at,
                    minutes,
                    ..FocusSession::default()
                });
                self.touch();
                self.focus.phase = Phase::Break;
                self.toast(if self.data.settings.game_mode {
                    tf!(
                        "Focus done: {minutes} minutes, +{karma} karma. Time for a break.",
                        minutes = minutes,
                        karma = karma::POINTS_PER_FOCUS
                    )
                } else {
                    tf!(
                        "Focus done: {minutes} minutes. Time for a break.",
                        minutes = minutes
                    )
                });
            }
            Phase::Break => {
                self.focus.phase = Phase::Work;
                self.toast(t("Break over. Ready for the next focus period."));
            }
        }
    }

    /// The small timer line in the sidebar while it runs.
    pub(crate) fn focus_badge(&self) -> Option<String> {
        if !self.focus.running() && self.focus.banked == 0.0 {
            return None;
        }
        let left = self.focus_length() - self.focus.elapsed();
        Some(format!(
            "{} {}{}",
            if self.focus.phase == Phase::Work {
                t("Focus")
            } else {
                t("Break")
            },
            mmss(left),
            if self.focus.running() {
                ""
            } else {
                t(" (paused)")
            }
        ))
    }

    pub(crate) fn focus_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let length = self.focus_length();
        let elapsed = self.focus.elapsed();
        let running = self.focus.running();
        let open: Vec<(String, String)> = self
            .data
            .tasks
            .iter()
            .filter(|t| !t.is_checked && !t.is_note())
            .filter(|t| t.due_date.is_some_and(|d| d <= today) || t.priority <= 2)
            .take(60)
            .map(|t| (t.id.clone(), t.display_title().to_string()))
            .collect();
        let sessions: Vec<(String, u32, String)> = self
            .data
            .focus_sessions
            .iter()
            .rev()
            .filter(|s| s.started_at.with_timezone(&Local).date_naive() == today)
            .map(|s| {
                (
                    s.started_at
                        .with_timezone(&Local)
                        .format("%H:%M")
                        .to_string(),
                    s.minutes,
                    s.task_name.clone(),
                )
            })
            .collect();
        let mut toggle = false;
        let mut reset = false;
        let mut skip = false;
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Focus")).font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(tf!(
                    "Work for {work} minutes, then rest for {rest}. Each finished period earns karma.",
                    work = self.data.settings.focus_minutes,
                    rest = self.data.settings.break_minutes
                ))
                .color(p.muted),
            );
            // The dial.
            let size = ui.available_width().clamp(200.0, 300.0);
            let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
            let painter = ui.painter();
            let centre = rect.center();
            let radius = size / 2.0 - 12.0;
            let colour = if self.focus.phase == Phase::Work {
                p.accent
            } else {
                p.p3
            };
            painter.circle_stroke(centre, radius, Stroke::new(10.0, p.line));
            let fraction = (elapsed / length).clamp(0.0, 1.0) as f32;
            if fraction > 0.0 {
                let steps = (fraction * 120.0).ceil().max(2.0) as usize;
                let points: Vec<egui::Pos2> = (0..=steps)
                    .map(|i| {
                        let a = -std::f32::consts::FRAC_PI_2
                            + std::f32::consts::TAU * fraction * i as f32 / steps as f32;
                        centre + vec2(a.cos(), a.sin()) * radius
                    })
                    .collect();
                painter.add(egui::Shape::line(points, Stroke::new(10.0, colour)));
            }
            painter.text(
                centre - vec2(0.0, 10.0),
                Align2::CENTER_CENTER,
                mmss(length - elapsed),
                theme::display(44.0),
                p.text,
            );
            painter.text(
                centre + vec2(0.0, 28.0),
                Align2::CENTER_CENTER,
                if self.focus.phase == Phase::Work {
                    t("Focus")
                } else {
                    t("Break")
                },
                theme::mono(12.0),
                colour,
            );
            ui.horizontal(|ui| {
                toggle = widgets::primary_button(
                    ui,
                    &p,
                    if running {
                        t("Pause")
                    } else if elapsed > 0.0 {
                        t("Carry on")
                    } else {
                        t("Start")
                    },
                )
                .clicked();
                reset = widgets::quiet_button(ui, &p, t("Reset")).clicked();
                skip = widgets::quiet_button(
                    ui,
                    &p,
                    if self.focus.phase == Phase::Work {
                        t("Skip to break")
                    } else {
                        t("Skip break")
                    },
                )
                .clicked();
            });
            heading(ui, t("Working on"));
            let current = self
                .focus
                .task_id
                .as_deref()
                .and_then(|id| self.data.task(id))
                .map(|t| t.display_title().to_string())
                .unwrap_or_else(|| t("No task").into());
            egui::ComboBox::from_id_salt("focus-task")
                .selected_text(current)
                .width(ui.available_width().min(420.0))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(self.focus.task_id.is_none(), t("No task"))
                        .clicked()
                    {
                        self.focus.task_id = None;
                    }
                    for (id, title) in &open {
                        if ui
                            .selectable_label(self.focus.task_id.as_deref() == Some(id), title)
                            .clicked()
                        {
                            self.focus.task_id = Some(id.clone());
                        }
                    }
                })
                .response
                .widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::accesskit::Role::ComboBox,
                        true,
                        t("Working on"),
                    )
                });
            ui.label(
                egui::RichText::new(t("Lists tasks due today, overdue ones and P1 or P2. Any task can be picked from its menu: Focus on this."))
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            heading(ui, t("Today"));
            if sessions.is_empty() {
                ui.label(egui::RichText::new(t("No focus periods yet today.")).color(p.muted));
            } else {
                let total: u32 = sessions.iter().map(|s| s.1).sum();
                ui.label(tn!(
                    "{n} period, {minutes} minutes",
                    "{n} periods, {minutes} minutes",
                    sessions.len(),
                    minutes = total
                ));
                for (at, minutes, name) in &sessions {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  {}{}",
                            at,
                            tf!("{minutes} min", minutes = minutes),
                            if name.is_empty() {
                                String::new()
                            } else {
                                format!("  {name}")
                            }
                        ))
                        .color(p.muted),
                    );
                }
            }
        });
        if toggle {
            self.focus_toggle();
        }
        if reset {
            self.focus_reset();
        }
        if skip {
            self.focus_reset();
            self.focus.phase = if self.focus.phase == Phase::Work {
                Phase::Break
            } else {
                Phase::Work
            };
        }
        if running {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    pub(crate) fn habits_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        const WEEKS: i64 = 6;
        let first_dow = self.data.settings.first_day_of_week;
        let start = super::tasks::week_start(today, first_dow) - Duration::days(7 * (WEEKS - 1));
        let habits: Vec<Habit> = {
            let mut h: Vec<Habit> = self
                .data
                .habits
                .iter()
                .filter(|h| !h.archived)
                .cloned()
                .collect();
            h.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
            h
        };
        let mut toggles: Vec<(String, NaiveDate)> = Vec::new();
        let mut delete: Option<String> = None;
        let mut add = false;
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Habits")).font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(tf!(
                    "Tick a day off by clicking it. Every tick earns {karma} karma.",
                    karma = karma::POINTS_PER_HABIT
                ))
                .color(p.muted),
            );
            if habits.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(t(t(
                        "No habits yet. Add one below, such as \"Read 20 pages\".",
                    )))
                    .color(p.muted),
                );
            }
            for h in &habits {
                ui.add_space(10.0);
                let colour = theme::parse_hex(&h.color).unwrap_or(p.p3);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&h.name).font(theme::semi(15.0)));
                    let streak = h.streak(today);
                    ui.label(
                        egui::RichText::new(tn!(
                            "{n}-day streak · {rate}% of the last 30 days",
                            "{n}-day streak · {rate}% of the last 30 days",
                            streak,
                            rate = format!("{:.0}", h.rate(today, 30) * 100.0)
                        ))
                        .font(theme::body(12.0))
                        .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, t("Delete")).clicked() {
                            delete = Some(h.id.clone());
                        }
                        let done = h.done_on(today);
                        if h.planned_on(today)
                            && widgets::quiet_button(
                                ui,
                                &p,
                                if done {
                                    t("Done today")
                                } else {
                                    t("Mark today")
                                },
                            )
                            .clicked()
                        {
                            toggles.push((h.id.clone(), today));
                        }
                    });
                });
                // Weeks as columns, weekdays as rows, like a contribution grid.
                let cell = 22.0;
                let gap = 4.0;
                let (rect, _) = ui.allocate_exact_size(
                    vec2(44.0 + WEEKS as f32 * (cell + gap), 7.0 * (cell + gap)),
                    Sense::hover(),
                );
                for (row, name) in widgets::weekday_names(first_dow).iter().enumerate() {
                    ui.painter().text(
                        pos2(
                            rect.left(),
                            rect.top() + row as f32 * (cell + gap) + cell / 2.0,
                        ),
                        Align2::LEFT_CENTER,
                        name,
                        theme::mono(10.0),
                        p.muted,
                    );
                }
                for w in 0..WEEKS {
                    for d in 0..7 {
                        let day = start + Duration::days(w * 7 + d);
                        let r = Rect::from_min_size(
                            pos2(
                                rect.left() + 44.0 + w as f32 * (cell + gap),
                                rect.top() + d as f32 * (cell + gap),
                            ),
                            vec2(cell, cell),
                        );
                        let response =
                            ui.interact(r, Id::unique(("habit-cell", &h.id, day)), Sense::click());
                        let planned = h.planned_on(day);
                        let done = h.done_on(day);
                        let future = day > today;
                        let fill = if done {
                            colour
                        } else if !planned || future {
                            Color32::TRANSPARENT
                        } else {
                            p.line.gamma_multiply(0.6)
                        };
                        let painter = ui.painter();
                        painter.rect_filled(r, CornerRadius::same(5), fill);
                        if day == today {
                            painter.rect_stroke(
                                r,
                                CornerRadius::same(5),
                                Stroke::new(1.5, p.accent),
                                egui::StrokeKind::Outside,
                            );
                        } else if !done && (planned && !future) {
                        } else if !done {
                            painter.rect_stroke(
                                r,
                                CornerRadius::same(5),
                                Stroke::new(1.0, p.line),
                                egui::StrokeKind::Inside,
                            );
                        }
                        let response = response.on_hover_text(format!(
                            "{}{}",
                            day.lformat(t("%A %-d %B")),
                            if done { t(": done") } else { "" }
                        ));
                        if response.clicked() && !future {
                            toggles.push((h.id.clone(), day));
                        }
                    }
                }
            }
            heading(ui, t("New habit"));
            ui.horizontal_wrapped(|ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.habit_draft.name)
                        .hint_text(t("Read 20 pages"))
                        .desired_width(240.0)
                        .id(Id::unique("habit-name")),
                );
                add = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                for (i, name) in [
                    t("Su"),
                    t("Mo"),
                    t("Tu"),
                    t("We"),
                    t("Th"),
                    t("Fr"),
                    t("Sa"),
                ]
                .iter()
                .enumerate()
                {
                    let i = i as u8;
                    let on = self.habit_draft.days.contains(&i);
                    if ui.selectable_label(on, *name).clicked() {
                        if on {
                            self.habit_draft.days.retain(|d| *d != i);
                        } else {
                            self.habit_draft.days.push(i);
                        }
                    }
                }
                add |= widgets::primary_button(ui, &p, t("Add habit")).clicked();
            });
            ui.label(
                egui::RichText::new(t(t(
                    "Pick days for a habit that is not every day; none picked means every day.",
                )))
                .font(theme::body(12.0))
                .color(p.muted),
            );
        });
        if add && !self.habit_draft.name.trim().is_empty() {
            let days = std::mem::take(&mut self.habit_draft.days);
            let name = self.habit_draft.name.clone();
            self.habit_draft.name.clear();
            self.checkpoint(t("Add habit"));
            self.data.new_habit(&name, None, &days);
            self.touch();
        }
        if !toggles.is_empty() {
            self.checkpoint(t("Tick habit"));
            for (id, day) in toggles {
                if let Some(h) = self.data.habits.iter_mut().find(|h| h.id == id) {
                    h.toggle(day);
                }
            }
            self.touch();
        }
        if let Some(id) = delete {
            self.checkpoint(t("Delete habit"));
            self.data.habits.retain(|h| h.id != id);
            self.touch();
            self.toast(t("Habit deleted. Ctrl+Z brings it back."));
        }
    }

    pub(crate) fn logbook_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let needle = self.logbook_search.trim().to_lowercase();
        let mut done: Vec<(NaiveDate, String, String, String, bool)> = self
            .data
            .tasks
            .iter()
            .filter(|t| t.is_checked)
            .filter(|t| {
                needle.is_empty()
                    || t.title.to_lowercase().contains(&needle)
                    || t.notes.to_lowercase().contains(&needle)
            })
            .map(|t| {
                (
                    t.completed_at
                        .unwrap_or(t.updated_at)
                        .with_timezone(&Local)
                        .date_naive(),
                    t.id.clone(),
                    t.display_title().to_string(),
                    self.data.project_name(t.project_id.as_deref()),
                    t.cancelled,
                )
            })
            .collect();
        done.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.cmp(&b.2)));
        let total = done.len();
        let mut reopen: Option<String> = None;
        let mut open: Option<String> = None;
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Logbook")).font(theme::display(22.0)));
            ui.add(
                egui::TextEdit::singleline(&mut self.logbook_search)
                    .hint_text(t("Search finished tasks"))
                    .desired_width(320.0)
                    .id(Id::unique("logbook-search")),
            );
            if done.is_empty() {
                ui.label(
                    egui::RichText::new(if needle.is_empty() {
                        t("Finished tasks show up here, by the day they were done.")
                    } else {
                        t("No finished task matches.")
                    })
                    .color(p.muted),
                );
            }
            let mut last: Option<NaiveDate> = None;
            for (day, id, title, project, cancelled) in done.iter().take(self.logbook_rows) {
                if last != Some(*day) {
                    heading(ui, &ops::day_label(*day, today));
                    last = Some(*day);
                }
                ui.horizontal(|ui| {
                    if ui
                        .small_button(t("Reopen"))
                        .on_hover_text(t("Mark as not done"))
                        .clicked()
                    {
                        reopen = Some(id.clone());
                    }
                    if ui
                        .add(
                            egui::Label::new(egui::RichText::new(title).strikethrough())
                                .sense(Sense::click()),
                        )
                        .on_hover_text(t("Open"))
                        .clicked()
                    {
                        open = Some(id.clone());
                    }
                    if *cancelled {
                        widgets::chip(ui, t("Won't do"), p.muted, p.muted.gamma_multiply(0.14));
                    }
                    ui.label(
                        egui::RichText::new(project)
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
            }
            if total > self.logbook_rows && ui.button(t("Show more")).clicked() {
                self.logbook_rows += 100;
            }
        });
        if let Some(id) = reopen {
            self.act(Action::Toggle(id, None));
        }
        if let Some(id) = open {
            self.act(Action::Open(id));
        }
    }

    pub(crate) fn stats_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let days = self.stats_days;
        let s = stats::stats(&self.data, today, days);
        page_frame(ui, |ui| {
            if self.narrow() {
                // On a phone the period switch goes under the title.
                ui.label(egui::RichText::new(t("Statistics")).font(theme::display(22.0)));
                ui.horizontal(|ui| {
                    for (n, label) in [(14, t("14 days")), (30, t("30 days")), (90, t("90 days"))] {
                        ui.selectable_value(&mut self.stats_days, n, label);
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t("Statistics")).font(theme::display(22.0)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        for (n, label) in
                            [(90, t("90 days")), (30, t("30 days")), (14, t("14 days"))]
                        {
                            ui.selectable_value(&mut self.stats_days, n, label);
                        }
                    });
                });
            }
            ui.horizontal_wrapped(|ui| {
                let avg = s.completed as f32 / days as f32;
                self.stat_tile(ui, t("COMPLETED"), &s.completed.to_string(), None);
                self.stat_tile(ui, t("PER DAY"), &format!("{avg:.1}"), None);
                self.stat_tile(ui, t("ADDED"), &s.created.to_string(), None);
                if s.cancelled > 0 {
                    self.stat_tile(ui, t("WON'T DO"), &s.cancelled.to_string(), None);
                }
                let on_time = if s.on_time.1 == 0 {
                    "–".to_string()
                } else {
                    format!("{:.0}%", 100.0 * s.on_time.0 as f32 / s.on_time.1 as f32)
                };
                self.stat_tile(ui, t("ON TIME"), &on_time, None);
                self.stat_tile(
                    ui,
                    t("OPEN"),
                    &tf!("{open} ({late} late)", open = s.open, late = s.overdue),
                    None,
                );
                self.stat_tile(
                    ui,
                    t("FOCUS"),
                    &crate::core::parser::format_duration(s.focus_minutes),
                    None,
                );
            });
            heading(ui, t("Completed per day"));
            self.bar_chart(ui, &s.per_day, p.accent);
            if s.focus_minutes > 0 {
                heading(ui, t("Focus minutes per day"));
                self.bar_chart(ui, &s.focus_per_day, p.p3);
            }
            if let Some(best) = s.best_weekday {
                let names = [
                    t("Sundays"),
                    t("Mondays"),
                    t("Tuesdays"),
                    t("Wednesdays"),
                    t("Thursdays"),
                    t("Fridays"),
                    t("Saturdays"),
                ];
                ui.label(
                    egui::RichText::new(tf!(
                        "You finish the most on {days}.",
                        days = names[best as usize]
                    ))
                    .color(p.muted),
                );
            }
            if !s.per_project.is_empty() {
                heading(ui, t("By project"));
                let top = s.per_project.first().map(|x| x.1).unwrap_or(1).max(1) as f32;
                let width = ui.available_width().min(560.0);
                for (name, n) in s.per_project.iter().take(12) {
                    let (rect, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
                    let painter = ui.painter();
                    let label_w = 150.0;
                    let galley = widgets::fit(
                        painter,
                        name,
                        theme::body(12.5),
                        p.text,
                        label_w - 8.0,
                        false,
                    );
                    painter.galley(
                        pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
                        galley,
                        p.text,
                    );
                    let bar_w = (rect.width() - label_w - 40.0) * (*n as f32 / top);
                    painter.rect_filled(
                        Rect::from_min_size(
                            pos2(rect.left() + label_w, rect.top() + 4.0),
                            vec2(bar_w.max(2.0), 14.0),
                        ),
                        CornerRadius::same(3),
                        p.accent.gamma_multiply(0.8),
                    );
                    painter.text(
                        pos2(rect.left() + label_w + bar_w + 6.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        n.to_string(),
                        theme::body(12.0),
                        p.muted,
                    );
                }
            }
        });
    }

    fn bar_chart(&self, ui: &mut Ui, values: &[(NaiveDate, u32)], colour: Color32) {
        let p = self.pal;
        let width = ui.available_width().min(760.0);
        let (rect, response) = ui.allocate_exact_size(vec2(width, 140.0), Sense::hover());
        let painter = ui.painter();
        let top = values.iter().map(|v| v.1).max().unwrap_or(0).max(1) as f32;
        let base = rect.bottom() - 18.0;
        let slot = rect.width() / values.len().max(1) as f32;
        painter.hline(rect.x_range(), base, Stroke::new(1.0, p.line));
        painter.text(
            pos2(rect.left(), rect.top()),
            Align2::LEFT_TOP,
            format!("{}", top as u32),
            theme::body(10.5),
            p.muted,
        );
        let mut hovered = None;
        for (i, (day, n)) in values.iter().enumerate() {
            let h = (base - rect.top() - 16.0) * (*n as f32 / top);
            let x = rect.left() + slot * i as f32;
            let bar =
                Rect::from_min_max(pos2(x + slot * 0.18, base - h), pos2(x + slot * 0.82, base));
            if *n > 0 {
                painter.rect_filled(bar, CornerRadius::same(2), colour);
            }
            if day.weekday().num_days_from_monday() == 0 || values.len() <= 14 {
                painter.text(
                    pos2(x + slot / 2.0, base + 3.0),
                    Align2::CENTER_TOP,
                    day.format(if values.len() <= 14 { "%a" } else { "%-d.%-m." })
                        .to_string(),
                    theme::body(10.0),
                    p.muted,
                );
            }
            if response
                .hover_pos()
                .is_some_and(|pos| pos.x >= x && pos.x < x + slot)
            {
                hovered = Some((*day, *n));
            }
        }
        if let Some((day, n)) = hovered {
            response.on_hover_text(format!("{}: {n}", day.lformat(crate::i18n::t("%A %-d %B"))));
        }
    }

    pub(crate) fn templates_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let templates: Vec<(String, String, String, usize)> = self
            .data
            .templates
            .iter()
            .map(|t| {
                fn count(v: &[crate::core::model::TemplateTask]) -> usize {
                    v.iter().map(|t| 1 + count(&t.children)).sum()
                }
                (
                    t.id.clone(),
                    t.name.clone(),
                    t.kind.clone(),
                    count(&t.tasks),
                )
            })
            .collect();
        let target = match &self.view {
            ops::View::Project(id) => Some(id.clone()),
            _ => None,
        };
        let target_name = self.data.project_name(target.as_deref());
        let mut use_it: Option<String> = None;
        let mut delete: Option<String> = None;
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Templates")).font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(t("Save a task with its subtasks, or a whole project, from its right-click menu. Dates are kept relative to the day you use the template."))
                    .color(p.muted),
            );
            if templates.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(t("No templates yet.")).color(p.muted));
            }
            for (id, name, kind, n) in &templates {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(name).font(theme::semi(14.5)));
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {}",
                            if kind == "project" {
                                t("Project")
                            } else {
                                t("Task")
                            },
                            tn!("{n} task", "{n} tasks", *n)
                        ))
                        .font(theme::body(12.0))
                        .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::quiet_button(ui, &p, t("Delete")).clicked() {
                            delete = Some(id.clone());
                        }
                        let label = if kind == "project" {
                            t("Make a project").to_string()
                        } else {
                            tf!("Add to {project}", project = target_name)
                        };
                        if widgets::primary_button(ui, &p, &label).clicked() {
                            use_it = Some(id.clone());
                        }
                    });
                });
            }
        });
        if let Some(id) = use_it {
            let today = self.today();
            let mut result = (None, Vec::new());
            self.checkpoint(t("Use template"));
            result = {
                let r = self.data.use_template(&id, today, target.clone());
                if r.1.is_empty() {
                    result
                } else {
                    r
                }
            };
            self.touch();
            let (project, made) = result;
            self.toast(tn!(
                "Made {n} task from the template.",
                "Made {n} tasks from the template.",
                made.len()
            ));
            match project.or(target) {
                Some(pid) => self.act(Action::Go(ops::View::Project(pid))),
                None => self.act(Action::Go(ops::View::Inbox)),
            }
        }
        if let Some(id) = delete {
            self.checkpoint(t("Delete template"));
            self.data.templates.retain(|t| t.id != id);
            self.touch();
        }
    }

    /// Save a task or project as a template.
    pub fn save_template(&mut self, task: Option<&str>, project: Option<&str>) {
        let tpl = match (task, project) {
            (Some(id), _) => self.data.template_of_task(id),
            (None, Some(id)) => self.data.template_of_project(id),
            _ => None,
        };
        if let Some(tpl) = tpl {
            let name = tpl.name.clone();
            self.checkpoint(t("Save template"));
            self.data.templates.push(tpl);
            self.touch();
            self.toast(tf!(
                "Saved \"{name}\" as a template. Find it under Templates.",
                name = name
            ));
        }
    }

    /// Sync, calendars, the global shortcut, reminders and focus lengths.
    pub(crate) fn settings_more(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let status = self.sync.as_ref().map(|s| s.status());
        let mut export_ics = false;
        let mut reload = false;
        let s = &mut self.data.settings;

        heading(ui, t("Reminders and focus"));
        egui::Grid::new("settings-more-reminders")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                #[cfg(target_arch = "wasm32")]
                {
                    ui.label(t("In the background"));
                    ui.vertical(|ui| {
                        let state = crate::web::notification_state();
                        if state == "default" && ui.button(t("Allow notifications")).clicked() {
                            crate::web::ask_notifications();
                        }
                        ui.label(
                            egui::RichText::new(match state {
                                "granted" => t("Reminders also show as notifications while this tab is in the background. They need the tab to stay open."),
                                "denied" => t("Notifications are blocked for this site in the browser's settings. Reminders show only inside the app."),
                                "unsupported" => t("This browser has no notifications for web pages. Reminders show inside the app. On iPhone, add the app to the Home Screen first."),
                                _ => t("Let reminders show as notifications while this tab is in the background."),
                            })
                            .font(theme::body(12.0))
                            .color(p.muted),
                        );
                    });
                    ui.end_row();
                }
                ui.label(t("Tasks with only a date")).named("Tasks with only a date");
                ui.vertical(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut s.default_reminder_time)
                            .hint_text("9am")
                            .desired_width(100.0)
                            .id(Id::unique("default-reminder-time")),
                    );
                    ui.label(
                        egui::RichText::new(t(t(
                            "Remind at this time on the day. Empty: no reminder.",
                        )))
                        .font(theme::body(12.0))
                        .color(p.muted),
                    );
                });
                ui.end_row();
                ui.label(t("Focus timer")).named("Focus timer");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut s.focus_minutes)
                            .range(5..=180)
                            .suffix(t(" min work")),
                    );
                    ui.add(
                        egui::DragValue::new(&mut s.break_minutes)
                            .range(1..=60)
                            .suffix(t(" min break")),
                    );
                });
                ui.end_row();
                ui.label(t("Planning")).named("Planning");
                ui.checkbox(
                    &mut s.plan_day_prompt,
                    t("Offer \"Plan my day\" on the first start of each day"),
                );
                ui.end_row();
            });

        if net::AVAILABLE {
            heading(ui, t("Sync between computers"));
            ui.label(
            egui::RichText::new(t("Computers on the same network with the same sync code keep the same tasks. Nothing goes through a server: they talk to each other directly, encrypted with the code."))
                .font(theme::body(12.5))
                .color(p.muted),
        );
            ui.checkbox(&mut s.sync.enabled, t("Sync with my other computers"))
                .named("Sync with my other computers");
            egui::Grid::new("settings-sync")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Sync code")).named("Sync code");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut s.sync.code)
                            .hint_text(t("Type the same code on each computer"))
                            .desired_width(240.0)
                            .id(Id::unique("sync-code")),
                    );
                    if ui.button(t("New code")).clicked() {
                        s.sync.code = net::new_code();
                    }
                    if !s.sync.code.is_empty() && ui.button(t("Copy")).clicked() {
                        crate::clipboard::copy_secret(ui.ctx(), &s.sync.code);
                    }
                });
                ui.end_row();
                ui.label(t("This computer's name")).named("This computer's name");
                ui.add(
                    egui::TextEdit::singleline(&mut s.sync.device_name)
                        .desired_width(240.0)
                        .id(Id::unique("sync-name")),
                );
                ui.end_row();
                ui.label(t("Other computers")).named("Other computers");
                ui.vertical(|ui| {
                    let mut text = s.sync.peers.join(", ");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut text)
                                .hint_text(t("Found by themselves; or type addresses"))
                                .desired_width(320.0)
                                .id(Id::unique("sync-peers")),
                        )
                        .changed()
                    {
                        s.sync.peers = text
                            .split([',', ' '])
                            .map(str::trim)
                            .filter(|x| !x.is_empty())
                            .map(str::to_string)
                            .collect();
                    }
                    ui.label(
                        egui::RichText::new(t("Only needed where the network blocks discovery, such as some office or guest networks. Example: 192.168.1.20"))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
                ui.end_row();
            });
            if s.sync.enabled && net::normalise_code(&s.sync.code).len() < 8 {
                ui.label(
                    egui::RichText::new(t(t(
                        "Use a code of at least 8 letters or digits; New code makes a strong one.",
                    )))
                    .color(p.accent_text),
                );
            }
            if let Some(status) = status {
                if let Some(e) = &status.error {
                    ui.label(egui::RichText::new(e).color(p.accent_text));
                }
                ui.label(
                egui::RichText::new(match status.port {
                    Some(port) => match net::local_address() {
                        // A phone on the same Wi-Fi types this address in.
                        Some(ip) => tf!("Listening at {address}. Phones add this address in their sync settings. Allow Dolisty through the firewall if the system asks.", address = if port == net::PORT { ip.to_string() } else { format!("{ip}:{port}") }),
                        None => tf!("Listening on port {port}. Allow Dolisty through the firewall if the system asks.", port = port),
                    },
                    None => t("Not listening.").into(),
                })
                .font(theme::body(12.0))
                .color(p.muted),
            );
                if status.peers.is_empty() {
                    ui.label(egui::RichText::new(t("Looking for other computers…")).color(p.muted));
                }
                for peer in &status.peers {
                    let name = if peer.name.is_empty() {
                        &peer.addr
                    } else {
                        &peer.name
                    };
                    let state = match (&peer.last_sync, &peer.error) {
                        (_, Some(e)) => tf!("not synced: {error}", error = e),
                        (Some(at), None) => tf!("synced {time}", time = at.format("%H:%M:%S")),
                        (None, None) => t("found").into(),
                    };
                    ui.label(format!("{name} ({})  {state}", peer.addr));
                }
            }
        }
        heading(ui, t("Calendars"));
        egui::Grid::new("settings-calendars")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                if !crate::WEB {
                ui.label(t("Keep an .ics copy")).named("Keep an .ics copy");
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(if s.ics_export.is_empty() {
                            t("Off").to_string()
                        } else {
                            s.ics_export.clone()
                        });
                        #[cfg(not(target_arch = "wasm32"))]
                        if ui.button(t("Choose file…")).clicked() {
                            if let Some(path) = crate::freeze::file_dialog()
                                .set_file_name("dolisty.ics")
                                .add_filter(t("Calendar"), &["ics"])
                                .save_file()
                            {
                                s.ics_export = path.display().to_string();
                            }
                        }
                        if !s.ics_export.is_empty() && ui.button(t("Stop")).clicked() {
                            s.ics_export.clear();
                        }
                    });
                    ui.label(
                        egui::RichText::new(t("Dated tasks, rewritten after every change. Subscribe to the file from Outlook, Thunderbird or Apple Calendar, or keep it in a synced folder."))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
                ui.end_row();
                }
                ui.label(t("Show events from")).named("Show events from");
                ui.vertical(|ui| {
                    let mut remove = None;
                    for (i, path) in s.calendar_files.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if super::integrations::is_address(path) {
                                ui.label(super::integrations::feeds::short(path))
                                    .on_hover_text(t("Followed by its address"));
                            } else {
                                ui.label(path.trim_start_matches("browser:"));
                            }
                            if ui.small_button(t("Remove")).clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        s.calendar_files.remove(i);
                    }
                    ui.horizontal(|ui| {
                        #[cfg(target_arch = "wasm32")]
                        if ui.button(t("Add .ics file…")).clicked() {
                            crate::web::pick_files(crate::web::Purpose::Calendar, ".ics,text/calendar", true);
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        if ui.button(t("Add .ics file…")).clicked() {
                            if let Some(paths) = crate::freeze::file_dialog()
                                .add_filter(t("Calendar"), &["ics"])
                                .pick_files()
                            {
                                for path in paths {
                                    let path = path.display().to_string();
                                    if !s.calendar_files.contains(&path) {
                                        s.calendar_files.push(path);
                                    }
                                }
                            }
                        }
                        if !s.calendar_files.is_empty() && ui.button(t("Read again")).clicked() {
                            reload = true;
                        }
                    });
                    ui.label(
                        egui::RichText::new(t("Events show greyed in the calendar views, read again every 10 minutes. Export a calendar as .ics from Google, Outlook or Apple Calendar."))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                    // A calendar followed by its address (Google's secret
                    // iCal address, a published Outlook calendar). Not in
                    // the browser: calendar servers do not let pages read them.
                    if !crate::WEB {
                    ui.horizontal(|ui| {
                        let id = ui.scope_id().with("calendar-address");
                        let mut address = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_default();
                        ui.add(
                            egui::TextEdit::singleline(&mut address)
                                .hint_text(t("https://… or webcal://… address"))
                                .desired_width(260.0),
                        );
                        let ok = super::integrations::is_address(&address);
                        if ui.add_enabled(ok, egui::Button::new(t("Follow"))).clicked() {
                            let address = address.trim().to_string();
                            if !s.calendar_files.contains(&address) {
                                s.calendar_files.push(address);
                            }
                            ui.data_mut(|d| d.remove::<String>(id));
                        } else {
                            ui.data_mut(|d| d.insert_temp(id, address));
                        }
                    });
                    ui.label(
                        egui::RichText::new(t("Or follow a calendar by its address, kept up to date: in Google Calendar, its settings show a secret address in iCal format; in Outlook, publish a calendar and copy its ICS link."))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                    }
                });
                ui.end_row();
            });
        if ui.button(t("Export dated tasks as .ics…")).clicked() {
            export_ics = true;
        }

        self.settings_caldav(ui);
        let s = &mut self.data.settings;

        if crate::hotkey::AVAILABLE {
            heading(ui, t("Quick add from anywhere"));
            // Room for the notes beside the labels: a grid's cells do not
            // wrap text at the page's edge on their own.
            let room = (ui.available_width() - 180.0).max(160.0);
            egui::Grid::new("settings-hotkey")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Shortcut"));
                ui.vertical(|ui| {
                    ui.set_max_width(room);
                    egui::ComboBox::from_id_salt("global-hotkey")
                        .selected_text(if s.global_hotkey.is_empty() {
                            t("Off")
                        } else {
                            s.global_hotkey.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for key in ["Ctrl+Alt+Space", "Ctrl+Shift+Space", "Ctrl+Alt+A", "Ctrl+Shift+A", "Alt+Shift+Q"] {
                                ui.selectable_value(&mut s.global_hotkey, key.to_string(), key);
                            }
                            ui.selectable_value(&mut s.global_hotkey, String::new(), t("Off"));
                        });
                    ui.label(
                        egui::RichText::new(t(crate::hotkey::NOTE))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
                ui.end_row();
                if crate::hotkey::HAS_TRAY && crate::hotkey::tray_available() {
                    ui.label(t("Closing the window"));
                    ui.checkbox(&mut s.close_to_tray, t("Keep Dolisty running in the tray, for reminders, sync and the shortcut"));
                    ui.end_row();
                }
                ui.label(t("Command line")).named("Command line");
                ui.vertical(|ui| {
                    ui.set_max_width(room);
                    ui.label(
                        egui::RichText::new(t("dolisty add \"Buy milk tmrw p1\", dolisty list today, dolisty done <id>, dolisty import <file>. A running Dolisty picks the changes up."))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                });
                ui.end_row();
            });
        }
        if export_ics {
            self.actions.push(Action::Export(Export::Ics));
        }
        if reload {
            self.reload_calendars();
        }
    }
}
