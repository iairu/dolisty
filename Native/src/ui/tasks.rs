//! The task views: header and quick add, then the list, the board or the
//! calendar, and the bar that appears when several tasks are selected.

use super::app::{Action, App, Dialog, Export, Layout, Mode, Prompt, TaskDrag};
use super::theme;
use super::widgets;
use crate::core::model::Task;
use crate::core::ops::{self, AddContext, Group, GroupBy, Index, SortBy, Target, View};
use crate::core::{parser, recurrence, store};
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf, tn};
use chrono::{Datelike, Duration, NaiveDate, Timelike};
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo,
};
use std::collections::BTreeMap;

/// What one line of the list shows, copied out of the data for the frame.
#[derive(Clone)]
pub(crate) struct Row {
    pub id: String,
    pub title: String,
    pub checked: bool,
    pub note: bool,
    pub priority: u8,
    pub due: Option<NaiveDate>,
    pub time: Option<String>,
    pub repeat: Option<String>,
    pub tags: Vec<String>,
    /// Who it is for, shown as `+Anna`.
    pub assignee: Option<String>,
    pub depth: usize,
    pub kids: bool,
    pub collapsed: bool,
    pub progress: (usize, usize),
    pub project: String,
    pub comments: usize,
    pub files: usize,
    pub has_notes: bool,
    pub has_parent: bool,
    pub deadline: Option<NaiveDate>,
    pub duration: Option<u32>,
    /// Time spent ("40m of 1h"), when any was.
    pub spent: Option<String>,
    /// More time spent than estimated.
    pub over: bool,
    /// Its timer runs.
    pub timing: bool,
    /// The project's colour; `None` outside any project.
    pub project_colour: Option<Color32>,
    /// Closed as "won't do".
    pub cancelled: bool,
    /// The open tasks it waits on, by title.
    pub blocked_by: Vec<String>,
    /// The day it starts, while that is still ahead.
    pub starts: Option<NaiveDate>,
}

impl App {
    pub(crate) fn row_of(&self, t: &Task, depth: usize, index: &Index) -> Row {
        let progress = index.subtask_progress(&t.id);
        Row {
            id: t.id.clone(),
            title: t.display_title().to_string(),
            checked: t.is_checked,
            note: t.is_note(),
            priority: t.priority,
            due: t.due_date,
            time: t.due_time.clone(),
            repeat: t
                .recurrence_rule
                .as_ref()
                .filter(|_| t.is_recurring)
                .map(recurrence::describe),
            tags: t.tags.clone(),
            assignee: t.assignee.clone(),
            depth,
            kids: progress.1 > 0,
            collapsed: t.collapsed,
            progress,
            project: self.data.project_name(t.project_id.as_deref()),
            comments: t.comments.len(),
            files: t.attachments.len(),
            has_notes: !t.notes.trim().is_empty(),
            has_parent: t.parent_id.is_some(),
            deadline: t.deadline,
            duration: t.duration,
            spent: self.data.spent_label(t, chrono::Utc::now()),
            over: self.data.over_estimate(t, chrono::Utc::now()),
            timing: t.timer_started.is_some(),
            project_colour: t
                .project_id
                .as_deref()
                .and_then(|id| self.data.project(id))
                .and_then(|pr| theme::parse_hex(&pr.color)),
            cancelled: t.cancelled,
            blocked_by: index
                .blockers(t)
                .iter()
                .map(|b| b.display_title().to_string())
                .collect(),
            starts: t.start_date.filter(|_| t.not_started(self.today())),
        }
    }

    /// The chips every task shows for the features beside its dates: won't
    /// do, blocked, and a start date still ahead.
    pub(crate) fn state_chips(&self, row: &Row) -> Vec<(String, Color32)> {
        let p = self.pal;
        let mut chips = Vec::new();
        if row.cancelled {
            chips.push((t("Won't do").to_string(), p.muted));
        }
        if !row.blocked_by.is_empty() {
            chips.push((t("Blocked").to_string(), p.p2));
        }
        if let Some(day) = row.starts {
            chips.push((
                tf!(
                    "Starts {day}",
                    day = ops::day_label(day, self.today()).to_lowercase()
                ),
                p.p3,
            ));
        }
        chips
    }

    /// "Waits on: Get the quote, Sign the contract".
    pub(crate) fn blocked_hint(row: &Row) -> String {
        tf!("Waits on: {tasks}", tasks = row.blocked_by.join(", "))
    }

    /// Time spent shows in the accent colour while the timer runs or once
    /// it is over the estimate.
    fn spent_colour(&self, row: &Row) -> Color32 {
        if row.timing || row.over {
            self.pal.accent_text
        } else {
            self.pal.muted
        }
    }

    /// Whether tasks are coloured by priority rather than by project, as
    /// chosen with the colour switch (shared by every task view).
    pub(crate) fn colour_by_priority(&self) -> bool {
        self.data.settings.colour_for(&self.view.sync_id()) == "priority"
    }

    /// Colour the open page's tasks by priority or by project.
    pub(crate) fn set_colour_by_priority(&mut self, by_priority: bool) {
        if by_priority != self.colour_by_priority() {
            let key = self.view.sync_id();
            self.data.settings.view_prefs_mut(&key).colour =
                Some(if by_priority { "priority" } else { "project" }.into());
            self.settings_changed();
        }
    }

    /// A task's colour in the calendar and on the timeline: its project's
    /// (grey outside any project) or its priority's, as chosen.
    pub(crate) fn calendar_colour(&self, row: &Row) -> Color32 {
        self.task_colour(row.priority, row.project_colour)
    }

    pub(crate) fn task_colour(&self, priority: u8, project: Option<Color32>) -> Color32 {
        if self.colour_by_priority() {
            self.pal.priority(priority)
        } else {
            project.unwrap_or(self.pal.muted)
        }
    }

    /// The checkbox ring's colour in the list, on the board and in the
    /// matrix: none (grey) outside any project, or without a priority.
    fn check_colour(&self, row: &Row) -> Option<Color32> {
        if self.colour_by_priority() {
            (row.priority < 4).then(|| self.pal.priority(row.priority))
        } else {
            row.project_colour
        }
    }

    /// Priority or Project: what colours the open page's tasks.
    pub(crate) fn colour_switch(&mut self, ui: &mut Ui) {
        let mut by_priority = self.colour_by_priority();
        ui.selectable_value(&mut by_priority, true, t("Priority"))
            .on_hover_text(t("Color tasks by priority"));
        ui.selectable_value(&mut by_priority, false, t("Project"))
            .on_hover_text(t("Color tasks by project"));
        self.set_colour_by_priority(by_priority);
    }

    /// The colour switch as a small menu beside Sort and Group (the header
    /// has little room left).
    fn colour_menu(&mut self, ui: &mut Ui) {
        let by_priority = self.colour_by_priority();
        let mut pick = by_priority;
        let response = ui
            .menu_button(t("Color"), |ui| {
                ui.set_min_width(150.0);
                if ui
                    .selectable_value(&mut pick, false, t("Color tasks by project"))
                    .clicked()
                    || ui
                        .selectable_value(&mut pick, true, t("Color tasks by priority"))
                        .clicked()
                {
                    ui.close();
                }
            })
            .response;
        response
            .on_hover_text(if by_priority {
                t("Color tasks by priority")
            } else {
                t("Color tasks by project")
            })
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, t("Color by")));
        self.set_colour_by_priority(pick);
    }

    /// The rows of some tasks and of what is unfolded below them.
    pub(crate) fn rows_of(&self, ids: &[String], index: &Index) -> Vec<Row> {
        let mut rows = Vec::new();
        for id in ids {
            self.rows_under(id, 0, index, &mut rows);
        }
        rows
    }

    /// A task and, unless folded, its subtasks below it.
    fn rows_under(&self, id: &str, depth: usize, index: &Index, out: &mut Vec<Row>) {
        let Some(task) = index.task(id) else {
            return;
        };
        out.push(self.row_of(task, depth, index));
        if task.collapsed || depth > 12 {
            return;
        }
        for child in index.children(id) {
            if child.is_checked && !self.show_completed() {
                continue;
            }
            self.rows_under(&child.id, depth + 1, index, out);
        }
    }

    fn due_text(
        &self,
        due: Option<NaiveDate>,
        time: Option<&str>,
        checked: bool,
    ) -> Option<(String, Color32)> {
        let today = self.today();
        let p = self.pal;
        let due = due?;
        let mut text = ops::day_label(due, today);
        if let Some(time) = time {
            text = format!("{text} {}", recurrence::format_time(time));
        }
        let colour = if checked {
            p.muted
        } else if due < today {
            p.accent_text
        } else if due == today {
            p.p3
        } else {
            p.muted
        };
        Some((text, colour))
    }

    /// "Deadline Fri", red when it is today or past.
    pub(crate) fn deadline_chip(&self, row: &Row) -> Option<(String, Color32)> {
        let deadline = row.deadline?;
        let today = self.today();
        let colour = if row.checked {
            self.pal.muted
        } else if deadline <= today {
            self.pal.accent_text
        } else {
            self.pal.p2
        };
        Some((
            tf!(
                "Deadline {day}",
                day = ops::day_label(deadline, today).to_lowercase()
            ),
            colour,
        ))
    }

    pub(crate) fn tasks_page(&mut self, ui: &mut Ui) {
        self.header(ui);
        self.quick_add(ui);
        if let Some(note) = self.load_note.clone() {
            ui.horizontal(|ui| {
                ui.add_space(20.0);
                ui.label(egui::RichText::new(note).color(self.pal.accent_text));
                if widgets::quiet_button(ui, &self.pal, t("Dismiss")).clicked() {
                    self.load_note = None;
                }
            });
        }
        if let View::Project(id) = self.view.clone() {
            if self.data.is_archived(Some(&id)) {
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.label(
                        egui::RichText::new(t(
                            "This project is archived: its tasks stay out of the other lists and do not remind.",
                        ))
                        .color(self.pal.muted),
                    );
                    if widgets::quiet_button(ui, &self.pal, t("Unarchive project")).clicked() {
                        self.act(Action::ArchiveProject(id.clone(), false));
                    }
                });
            }
        }
        if !self.selected.is_empty() {
            self.bulk_bar(ui);
        }
        match self.mode {
            Mode::List => self.list(ui),
            Mode::Board => self.board(ui),
            Mode::Calendar => self.calendar(ui),
            Mode::Matrix => self.matrix(ui),
            Mode::Timeline => self.timeline(ui),
        }
    }

    fn header(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let hints = self.hints();
        let narrow = self.narrow();
        let margin = if narrow { 12 } else { 20 };
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: margin,
                right: margin - 4,
                top: if narrow { 10 } else { 14 },
                bottom: 6,
            })
            .show(ui, |ui| {
                let full = ui.available_width();
                if narrow || full < self.header_row_needs {
                    // Two rows: the title, then the view switch and its options.
                    ui.horizontal(|ui| {
                        self.header_title(ui, 19.0);
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        self.mode_switch(ui, false, true);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            self.view_options_menu(ui)
                        });
                    });
                    return;
                }
                let wide = self.layout == Layout::Wide && full >= self.wide_header_needs;
                ui.horizontal(|ui| {
                    self.header_title(ui, 22.0);
                    let title_end = ui.min_rect().right();
                    let right =
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !self.data.settings.assistant.open
                                && widgets::quiet_button(ui, &p, t("Assistant"))
                                    .on_hover_text(self.with_keys(
                                        t("Ask a local Ollama model about your tasks (A)"),
                                        "assistant",
                                    ))
                                    .clicked()
                            {
                                self.toggle_assistant();
                            }
                            if wide {
                                let dark = p.dark;
                                if widgets::quiet_button(
                                    ui,
                                    &p,
                                    if dark { t("Light") } else { t("Dark") },
                                )
                                .on_hover_text(t("Switch between the light and dark theme"))
                                .clicked()
                                {
                                    self.flip_theme();
                                }
                                let mut show = self.show_completed();
                                if ui
                                    .checkbox(&mut show, t("Completed"))
                                    .on_hover_text(self.with_keys(
                                        t("Show completed tasks (H)"),
                                        "completed",
                                    ))
                                    .changed()
                                {
                                    self.set_show_completed(show);
                                }
                                if matches!(self.mode, Mode::List | Mode::Board) {
                                    self.sort_combo(ui);
                                    self.group_combo(ui);
                                }
                                // The calendar has the switch in its own bar.
                                if self.mode != Mode::Calendar {
                                    self.colour_menu(ui);
                                }
                            } else {
                                self.view_options_menu(ui);
                            }
                            ui.add_space(6.0);
                            self.mode_switch(ui, hints, false);
                            ui.min_rect().left()
                        });
                    let overlap = title_end - right.inner;
                    if wide && overlap > 0.0 {
                        self.wide_header_needs = full + overlap;
                        ui.ctx().request_repaint();
                    } else if !wide && overlap > 0.0 {
                        // Even the short header does not fit beside the
                        // title: use two rows until there is room again.
                        self.header_row_needs = full + overlap + 8.0;
                        ui.ctx().request_repaint();
                    }
                });
            });
    }

    fn header_title(&mut self, ui: &mut Ui, size: f32) {
        let p = self.pal;
        if !self.chrome
            && !self.data.settings.sidebar_open
            && widgets::quiet_button(ui, &p, t("Menu"))
                .on_hover_text(self.with_keys(t("Show the sidebar (M)"), "sidebar"))
                .clicked()
        {
            self.toggle_sidebar();
        }
        ui.add(
            egui::Label::new(egui::RichText::new(self.view_title()).font(theme::display(size)))
                .truncate(),
        );
        self.plan_day_button(ui);
        if let View::Project(id) = self.view.clone() {
            if widgets::quiet_button(ui, &p, t("+ Section")).clicked() {
                self.act(Action::Ask(Prompt::NewSection(id.clone()), String::new()));
            }
            let members = self
                .data
                .projects
                .iter()
                .find(|pr| pr.id == id)
                .map(|pr| pr.members.clone())
                .unwrap_or_default();
            let shared = self.is_shared(&id);
            let label = if shared {
                tf!("Shared · {n}", n = members.len().max(1))
            } else {
                t("Share").to_string()
            };
            let button = widgets::quiet_button(ui, &p, &label);
            let button = if members.is_empty() {
                button.on_hover_text(t("Share this project with others"))
            } else {
                button.on_hover_text(members.join(", "))
            };
            if button.clicked() {
                self.open_share(&id);
            }
        }
    }

    /// List, Board, Calendar. `left_to_right` for the narrow header row;
    /// the wide header adds them from the right.
    fn mode_switch(&mut self, ui: &mut Ui, hints: bool, left_to_right: bool) {
        let p = self.pal;
        let mut modes = [
            (Mode::List, t("List"), self.keys_of("list")),
            (Mode::Board, t("Board"), self.keys_of("board")),
            (Mode::Calendar, t("Calendar"), self.keys_of("calendar")),
        ];
        if !left_to_right {
            self.more_modes(ui);
            modes.reverse();
        }
        for (mode, label, keys) in modes {
            if let Some(keys) = keys.filter(|_| hints && !left_to_right) {
                widgets::keycap(ui, &p, &keys);
            }
            let active = self.mode == mode;
            let text = egui::RichText::new(label)
                .color(if active { p.on_accent } else { p.text })
                .font(if active {
                    theme::semi(13.0)
                } else {
                    theme::body(13.0)
                });
            let button = egui::Button::new(text)
                .fill(if active { p.accent } else { p.sidebar })
                .stroke(Stroke::NONE)
                .selected(active);
            if ui.add(button).clicked() {
                self.act(Action::SetMode(mode));
            }
        }
        if left_to_right {
            self.more_modes(ui);
        }
    }

    /// The matrix and the timeline, in one menu so the header stays narrow.
    fn more_modes(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let current = match self.mode {
            Mode::Matrix => Some(t("Matrix")),
            Mode::Timeline => Some(t("Timeline")),
            _ => None,
        };
        let text = egui::RichText::new(current.unwrap_or(t("More"))).color(if current.is_some() {
            p.on_accent
        } else {
            p.text
        });
        let button = egui::Button::new(text)
            .fill(if current.is_some() {
                p.accent
            } else {
                p.sidebar
            })
            .stroke(Stroke::NONE);
        egui::containers::menu::MenuButton::from_button(button).ui(ui, |ui| {
            for (mode, label) in [
                (Mode::Matrix, self.with_keys(t("Priority matrix  (V M)"), "matrix")),
                (Mode::Timeline, self.with_keys(t("Timeline  (V T)"), "timeline")),
            ] {
                if ui.selectable_label(self.mode == mode, label).clicked() {
                    self.act(Action::SetMode(mode));
                    ui.close();
                }
            }
        });
    }

    fn sort_combo(&mut self, ui: &mut Ui) {
        egui::ComboBox::from_id_salt("sort-by")
            .selected_text(tf!("Sort: {sort}", sort = self.sort().label()))
            .width(118.0)
            .show_ui(ui, |ui| {
                let mut sort = self.sort();
                for s in SortBy::ALL {
                    ui.selectable_value(&mut sort, s, s.label());
                }
                self.set_sort(sort);
            })
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Sort by")));
    }

    fn group_combo(&mut self, ui: &mut Ui) {
        egui::ComboBox::from_id_salt("group-by")
            .selected_text(tf!("Group: {group}", group = self.group().label()))
            .width(128.0)
            .show_ui(ui, |ui| {
                let mut group = self.group();
                for g in GroupBy::ALL {
                    ui.selectable_value(&mut group, g, g.label());
                }
                self.set_group(group);
            })
            .response
            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Group by")));
    }

    /// Grouping, sorting, completed tasks and the theme switch, in one menu
    /// for windows too small to show them side by side.
    fn view_options_menu(&mut self, ui: &mut Ui) {
        let p = self.pal;
        // On the smallest phones the full name does not fit beside the
        // view switch; the shorter one does.
        let font = egui::TextStyle::Button.resolve(ui.style());
        let fits = |text: &str| {
            ui.painter()
                .layout_no_wrap(text.to_string(), font.clone(), p.text)
                .size()
                .x
                + ui.spacing().button_padding.x * 2.0
                <= ui.available_width()
        };
        let label = if fits(t("View options")) {
            t("View options")
        } else if fits(t("Options")) {
            t("Options")
        } else {
            "•••"
        };
        ui.menu_button(label, |ui| {
            ui.set_min_width(190.0);
            if matches!(self.mode, Mode::List | Mode::Board) {
                ui.label(
                    egui::RichText::new(t("Group by"))
                        .font(theme::mono(10.5))
                        .color(p.muted),
                );
                let mut group = self.group();
                for g in GroupBy::ALL {
                    ui.selectable_value(&mut group, g, g.label());
                }
                self.set_group(group);
                ui.separator();
                ui.label(
                    egui::RichText::new(t("Sort by"))
                        .font(theme::mono(10.5))
                        .color(p.muted),
                );
                let mut sort = self.sort();
                for s in SortBy::ALL {
                    ui.selectable_value(&mut sort, s, s.label());
                }
                self.set_sort(sort);
                ui.separator();
            }
            if self.mode != Mode::Calendar {
                ui.label(
                    egui::RichText::new(t("Color by"))
                        .font(theme::mono(10.5))
                        .color(p.muted),
                );
                ui.horizontal(|ui| self.colour_switch(ui));
                ui.separator();
            }
            let mut show = self.show_completed();
            if ui.checkbox(&mut show, t("Show completed")).changed() {
                self.set_show_completed(show);
            }
            let export = if self.selected.is_empty() {
                t("Export view to CSV")
            } else {
                t("Export selected to CSV")
            };
            if ui
                .button(export)
                .on_hover_text(t(
                    "Save the tasks of this view, or only the selected ones, as a CSV file in the order shown",
                ))
                .clicked()
            {
                self.act(Action::Export(Export::ViewCsv));
                ui.close();
            }
            if ui
                .button(t("Print or save as PDF…"))
                .on_hover_text(self.with_keys(
                    t("Print this list as it is shown, or save it as a PDF (Ctrl+P)"),
                    "print",
                ))
                .clicked()
            {
                self.act(Action::Print);
                ui.close();
            }
            let dark = p.dark;
            if ui
                .button(if dark {
                    t("Light theme")
                } else {
                    t("Dark theme")
                })
                .clicked()
            {
                self.flip_theme();
                ui.close();
            }
            if ui.button(crate::i18n::t("Assistant")).clicked() {
                self.toggle_assistant();
                ui.close();
            }
        });
    }

    fn quick_add(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let side = if self.narrow() { 12 } else { 20 };
        egui::Frame::new()
            .inner_margin(egui::Margin {
                left: side,
                right: side,
                top: 2,
                bottom: 8,
            })
            .show(ui, |ui| {
                let hint = if self.narrow() {
                    t("Add a task")
                } else {
                    t("Add a task, e.g. \"Buy milk tmrw p1 #Personal\"")
                };
                if let Some(text) = super::app::pasted_outline(ui.ctx(), Id::unique("quick-input"))
                {
                    let ctx = self.add_context();
                    self.act(Action::AddOutline(text, ctx));
                }
                // The web app has a microphone button where the browser
                // can recognise speech.
                #[cfg(target_arch = "wasm32")]
                let mic = crate::web::speech::supported();
                #[cfg(not(target_arch = "wasm32"))]
                let mic = false;
                let edit = ui
                    .horizontal(|ui| {
                        let edit = ui.add(
                            egui::TextEdit::singleline(&mut self.quick)
                                .hint_text(hint)
                                .desired_width(if mic {
                                    ui.available_width() - 44.0
                                } else {
                                    f32::INFINITY
                                })
                                .margin(egui::Margin::symmetric(10, 8))
                                .id(Id::unique("quick-input")),
                        );
                        #[cfg(target_arch = "wasm32")]
                        if mic {
                            let mut text = std::mem::take(&mut self.quick);
                            self.voice_button(ui, Id::unique("quick-voice"), &mut text);
                            self.quick = text;
                        }
                        edit
                    })
                    .inner;
                super::a11y::field(&edit, t("Add task"));
                if self.focus_quick {
                    edit.request_focus();
                    self.focus_quick = false;
                }
                if edit.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && !self.quick.trim().is_empty()
                {
                    let text = std::mem::take(&mut self.quick);
                    let ctx = self.add_context();
                    self.act(Action::Add(text, ctx));
                    self.focus_quick = true;
                }
                // Show what the text will become while it is typed.
                if !self.quick.trim().is_empty() {
                    let parsed =
                        parser::parse_in(&self.quick, self.now(), &self.data.project_names());
                    let mut parts: Vec<(String, Color32)> = Vec::new();
                    if let Some(pr) = parsed.priority {
                        parts.push((format!("p{pr}"), p.priority(pr)));
                    }
                    if let Some((text, _)) =
                        self.due_text(parsed.due_date, parsed.due_time.as_deref(), false)
                    {
                        parts.push((text, p.p3));
                    }
                    if let Some(rule) = &parsed.rule {
                        parts.push((recurrence::describe(rule), p.p3));
                    }
                    if let Some(project) = &parsed.project {
                        let known = self.data.project_by_name(project).is_some();
                        parts.push((
                            if known {
                                format!("#{project}")
                            } else {
                                tf!("#{project} (new project)", project = project)
                            },
                            p.muted,
                        ));
                    }
                    for tag in &parsed.tags {
                        parts.push((format!("@{tag}"), p.p2));
                    }
                    if let Some(name) = &parsed.assignee {
                        parts.push((format!("+{}", self.data.member_name(name)), p.p3));
                    }
                    if !parts.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(format!("\"{}\"", parsed.title))
                                    .font(theme::body(12.0))
                                    .color(p.muted),
                            );
                            for (text, colour) in parts {
                                widgets::chip(ui, &text, colour, colour.gamma_multiply(0.14));
                            }
                        });
                    }
                }
            });
    }

    /// A click on a task's line or card: Ctrl (Cmd) adds it to the
    /// selection or takes it out, Shift selects every task shown between
    /// the last one clicked and this one, and a plain click opens it (or,
    /// while tasks are selected, adds it to them).
    pub(crate) fn click_task(&mut self, ui: &Ui, id: &str) {
        let (command, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
        if shift {
            self.act(Action::SelectRange(id.to_string()));
        } else if command || !self.selected.is_empty() {
            self.act(Action::Select(id.to_string()));
        } else {
            self.act(Action::Open(id.to_string()));
        }
    }

    fn bulk_bar(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let ids: Vec<String> = self.selected.iter().cloned().collect();
        egui::Frame::new()
            .fill(p.sidebar)
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 6))
            .outer_margin(egui::Margin {
                left: 20,
                right: 20,
                top: 0,
                bottom: 6,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tf!("{n} selected", n = ids.len()))
                            .font(theme::semi(13.0)),
                    );
                    if ui.button(t("Complete")).clicked() {
                        self.act(Action::Complete(ids.clone()));
                    }
                    ui.menu_button(t("Priority"), |ui| self.priority_menu(ui, &ids));
                    ui.menu_button(t("Date"), |ui| self.date_menu(ui, &ids));
                    ui.menu_button(t("Move to"), |ui| self.move_menu(ui, &ids));
                    if ui.button(t("Delete")).clicked() {
                        self.act(Action::AskDelete(ids.clone()));
                    }
                    if ui
                        .button(t("Export CSV"))
                        .on_hover_text(t("Save the selected tasks as a CSV file"))
                        .clicked()
                    {
                        self.act(Action::Export(Export::ViewCsv));
                    }
                    if widgets::quiet_button(ui, &p, t("Clear")).clicked() {
                        self.act(Action::ClearSelection);
                    }
                });
            });
    }

    fn priority_menu(&mut self, ui: &mut Ui, ids: &[String]) {
        for (pr, label) in [
            (1u8, t("Priority 1")),
            (2, t("Priority 2")),
            (3, t("Priority 3")),
            (4, t("No priority")),
        ] {
            if ui
                .button(egui::RichText::new(label).color(self.pal.priority(pr).gamma_multiply(1.0)))
                .clicked()
            {
                self.act(Action::Priority(ids.to_vec(), pr));
                ui.close();
            }
        }
    }

    fn date_menu(&mut self, ui: &mut Ui, ids: &[String]) {
        let today = self.today();
        for (label, date) in [
            (t("Today"), Some(today)),
            (t("Tomorrow"), Some(today + Duration::days(1))),
            (t("Next week"), Some(today + Duration::days(7))),
            (t("No date"), None),
        ] {
            if ui.button(label).clicked() {
                self.act(Action::Due(ids.to_vec(), date));
                ui.close();
            }
        }
    }

    fn move_menu(&mut self, ui: &mut Ui, ids: &[String]) {
        if ui.button(t("Inbox")).clicked() {
            self.act(Action::Move(ids.to_vec(), None, None));
            ui.close();
        }
        let projects: Vec<(String, String)> = self
            .data
            .projects
            .iter()
            .map(|pr| (pr.id.clone(), pr.name.clone()))
            .collect();
        for (id, name) in projects {
            let sections: Vec<(String, String)> = self
                .data
                .sections_of(&id)
                .into_iter()
                .map(|s| (s.id.clone(), s.name.clone()))
                .collect();
            if sections.is_empty() {
                if ui.button(&name).clicked() {
                    self.act(Action::Move(ids.to_vec(), Some(id.clone()), None));
                    ui.close();
                }
            } else {
                ui.menu_button(&name, |ui| {
                    if ui.button(t("No section")).clicked() {
                        self.act(Action::Move(ids.to_vec(), Some(id.clone()), None));
                        ui.close();
                    }
                    for (sid, sname) in sections {
                        if ui.button(sname).clicked() {
                            self.act(Action::Move(ids.to_vec(), Some(id.clone()), Some(sid)));
                            ui.close();
                        }
                    }
                });
            }
        }
    }

    pub(crate) fn task_menu(&mut self, ui: &mut Ui, row: &Row) {
        if row.id.starts_with("event:") {
            ui.label(tf!("An event from {calendar}", calendar = row.project));
            return;
        }
        let ids = if self.selected.contains(&row.id) && self.selected.len() > 1 {
            self.selected.iter().cloned().collect()
        } else {
            vec![row.id.clone()]
        };
        if ui.button(t("Open")).clicked() {
            self.act(Action::Open(row.id.clone()));
            ui.close();
        }
        if !row.note
            && ui
                .button(if row.checked {
                    t("Mark as not done")
                } else {
                    t("Complete")
                })
                .clicked()
        {
            self.act(Action::Toggle(row.id.clone(), None));
            ui.close();
        }
        if !row.note
            && !row.checked
            && ui
                .button(t("Won't do"))
                .on_hover_text(t(
                    "Close it without doing it: no karma, not counted as done",
                ))
                .clicked()
        {
            self.act(Action::Cancel(ids.clone()));
            ui.close();
        }
        ui.menu_button(t("Priority"), |ui| self.priority_menu(ui, &ids));
        ui.menu_button(t("Date"), |ui| self.date_menu(ui, &ids));
        ui.menu_button(t("Move to"), |ui| self.move_menu(ui, &ids));
        if row.has_parent && ui.button(t("Make a top-level task")).clicked() {
            self.act(Action::SetParent(row.id.clone(), None));
            ui.close();
        }
        if ui.button(t("Duplicate")).clicked() {
            self.act(Action::Duplicate(row.id.clone()));
            ui.close();
        }
        let someday = self.data.task(&row.id).is_some_and(|t| t.someday);
        if ui
            .button(if someday {
                t("Back from Someday")
            } else {
                t("Someday")
            })
            .on_hover_text(t("Park it out of the Inbox until you plan it"))
            .clicked()
        {
            self.act(Action::Someday(ids.clone(), !someday));
            ui.close();
        }
        if !row.checked && !row.note && ui.button(t("Focus on this")).clicked() {
            self.act(Action::FocusOn(row.id.clone()));
            ui.close();
        }
        let export = if self.selected.is_empty() {
            t("Export view to CSV")
        } else {
            t("Export selected to CSV")
        };
        if ui.button(export).clicked() {
            self.act(Action::Export(Export::ViewCsv));
            ui.close();
        }
        if ui.button(t("Save as template")).clicked() {
            self.act(Action::SaveTemplate(Some(row.id.clone()), None));
            ui.close();
        }
        if ui
            .button(if self.selected.contains(&row.id) {
                t("Deselect")
            } else {
                t("Select")
            })
            .clicked()
        {
            self.act(Action::Select(row.id.clone()));
            ui.close();
        }
        ui.separator();
        if ui
            .button(egui::RichText::new(t("Delete")).color(self.pal.accent_text))
            .clicked()
        {
            self.act(Action::AskDelete(ids));
            ui.close();
        }
    }

    fn group_header(&mut self, ui: &mut Ui, group: &Group) {
        if group.label.is_empty() {
            return;
        }
        let p = self.pal;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
        {
            let label = group.label.clone();
            response.widget_info(move || WidgetInfo::labeled(Role::Heading, true, &label));
        }
        let painter = ui.painter();
        let colour = if group.overdue { p.accent_text } else { p.text };
        let side = if self.narrow() { 12.0 } else { 20.0 };
        let r = painter.text(
            pos2(rect.left() + side, rect.bottom() - 9.0),
            Align2::LEFT_BOTTOM,
            &group.label,
            theme::semi(14.0),
            colour,
        );
        painter.text(
            pos2(r.right() + 8.0, rect.bottom() - 10.0),
            Align2::LEFT_BOTTOM,
            group.task_ids.len().to_string(),
            theme::body(12.0),
            p.muted,
        );
        painter.hline(
            (rect.left() + side)..=(rect.right() - side),
            rect.bottom() - 1.0,
            p.line_stroke(),
        );
        // A heading takes a task dragged onto it: to its date, priority or
        // section, and a subtask out of its parent as a task of its own.
        let takes = |d: &TaskDrag| group.target != Target::Nothing || self.is_subtask(&d.0);
        if response
            .dnd_hover_payload::<TaskDrag>()
            .is_some_and(|d| takes(&d))
        {
            painter.rect_stroke(
                rect.shrink2(vec2(16.0, 2.0)),
                CornerRadius::same(6),
                Stroke::new(1.5, p.accent),
                StrokeKind::Inside,
            );
        }
        if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
            if takes(&drag) {
                self.act(Action::DropOut(drag.0.clone(), group.target.clone()));
            }
        }
        if let Target::Section(Some(section)) = &group.target {
            let (section, label) = (section.clone(), group.label.clone());
            response.context_menu(|ui| {
                if ui.button(t("Rename section")).clicked() {
                    self.act(Action::Ask(
                        Prompt::RenameSection(section.clone()),
                        label.clone(),
                    ));
                    ui.close();
                }
                if ui
                    .button(t("Delete section"))
                    .on_hover_text(t("Its tasks stay in the project"))
                    .clicked()
                {
                    self.act(Action::DeleteSection(section.clone()));
                    ui.close();
                }
            });
        }
    }

    fn list(&mut self, ui: &mut Ui) {
        let today = self.today();
        let groups = self.data.grouped(
            &self.view,
            self.group(),
            self.sort(),
            today,
            self.show_completed(),
        );
        let empty = groups.iter().all(|g| g.task_ids.is_empty());
        let rows: Vec<Vec<Row>> = {
            let index = self.data.index();
            let rows = |g: &Group| self.rows_of(&g.task_ids, &index);
            groups.iter().map(rows).collect()
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt("task-list")
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if empty {
                    self.empty_state(ui);
                }
                for (group, rows) in groups.iter().zip(&rows) {
                    if group.task_ids.is_empty()
                        && !matches!(group.target, Target::Section(Some(_)))
                    {
                        continue;
                    }
                    self.group_header(ui, group);
                    for row in rows {
                        self.task_row(ui, row, true);
                    }
                }
                self.drop_out_zone(ui);
            });
    }

    /// Whether a task sits under another one.
    fn is_subtask(&self, id: &str) -> bool {
        self.data.task(id).is_some_and(|t| t.parent_id.is_some())
    }

    /// The room under the list's rows. A subtask dragged here comes out of
    /// its parent as a task of its own.
    fn drop_out_zone(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let height = ui.available_height().max(40.0);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let subtask = |app: &Self, d: &TaskDrag| app.is_subtask(&d.0);
        let dragging =
            egui::DragAndDrop::payload::<TaskDrag>(ui.ctx()).is_some_and(|d| subtask(self, &d));
        if dragging {
            let side = if self.narrow() { 10.0 } else { 20.0 };
            let zone = Rect::from_min_size(
                rect.min + vec2(side, 6.0),
                vec2(rect.width() - 2.0 * side, 40.0_f32.min(rect.height() - 8.0)),
            );
            let hot = response.dnd_hover_payload::<TaskDrag>().is_some();
            let painter = ui.painter();
            if hot {
                painter.rect_filled(zone, CornerRadius::same(6), p.accent.gamma_multiply(0.08));
            }
            painter.rect_stroke(
                zone,
                CornerRadius::same(6),
                Stroke::new(
                    if hot { 1.5 } else { 1.0 },
                    if hot { p.accent } else { p.line },
                ),
                StrokeKind::Inside,
            );
            painter.text(
                zone.center(),
                Align2::CENTER_CENTER,
                t("Drop here to make it a task of its own"),
                theme::body(13.0),
                if hot { p.accent_text } else { p.muted },
            );
        }
        if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
            if subtask(self, &drag) {
                self.act(Action::DropOut(drag.0.clone(), Target::Nothing));
            }
        }
    }

    fn empty_state(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let filter_error = match &self.view {
            View::Filter(id) => self
                .data
                .filters
                .iter()
                .find(|f| f.id == *id)
                .and_then(|f| crate::core::filter::parse(&f.query, self.today()).err()),
            _ => None,
        };
        let text = match &self.view {
            View::Filter(_) if filter_error.is_some() => filter_error.as_deref().unwrap_or(""),
            View::Filter(_) => t("No task matches this filter."),
            View::Someday => {
                t("Nothing parked for some day. Right-click a task and choose Someday.")
            }
            View::Inbox => t("The Inbox is empty. Type a task above and press Enter."),
            View::Today => t("Nothing due today."),
            View::Upcoming => {
                t("Nothing scheduled. Add a date to a task, e.g. \"friday\" or \"12.12.\"")
            }
            View::Project(_) => t("No tasks in this project yet."),
            View::Tag(_) => t("No open tasks carry this tag."),
            View::Search(_) => t("No task matches that search."),
        };
        ui.add_space(48.0);
        ui.vertical_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover());
            widgets::paint_mark(ui.painter(), rect, p.line, p.line, false);
            ui.add_space(8.0);
            ui.label(egui::RichText::new(text).color(p.muted));
        });
    }

    /// One line of the list. `switched` colours the checkbox as the colour
    /// switch says (the list and the matrix); otherwise by priority (the
    /// open task's subtasks, beside its own checkbox).
    pub(crate) fn task_row(&mut self, ui: &mut Ui, row: &Row, switched: bool) {
        let p = self.pal;
        let check_colour = if switched {
            self.check_colour(row)
        } else {
            (row.priority < 4).then(|| p.priority(row.priority))
        };
        let compact = self.compact();
        let height = if compact { 32.0 } else { 44.0 };
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click_and_drag());
        self.note_row("list", &row.id, rect, ui);
        // The same task can be on screen twice: in the list and in the open task's subtasks.
        let id = ui.scope_id().with(("task-row", &row.id));
        let narrow = self.narrow();
        let side = if narrow { 10.0 } else { 20.0 };
        let indent = side + row.depth as f32 * if narrow { 18.0 } else { 24.0 };
        let arrow_rect = Rect::from_center_size(
            pos2(rect.left() + indent + 6.0, rect.center().y),
            vec2(18.0, 22.0),
        );
        let check_rect = Rect::from_center_size(
            pos2(arrow_rect.right() + 13.0, rect.center().y),
            vec2(24.0, 24.0),
        );
        let arrow = row
            .kids
            .then(|| ui.interact(arrow_rect, id.with("fold"), Sense::click()));
        let check = (!row.note).then(|| ui.interact(check_rect, id.with("check"), Sense::click()));
        {
            let title = row.title.clone();
            response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &title));
            if let Some(check) = &check {
                let (label, checked) = (tf!("Complete {title}", title = row.title), row.checked);
                check.widget_info(move || {
                    WidgetInfo::selected(Role::CheckBox, true, checked, &label)
                });
            }
            if let Some(arrow) = &arrow {
                let label = if row.collapsed {
                    tf!("Show subtasks of {title}", title = row.title)
                } else {
                    tf!("Hide subtasks of {title}", title = row.title)
                };
                arrow.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
            }
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let selected = self.selected.contains(&row.id);
            let nesting = response
                .dnd_hover_payload::<TaskDrag>()
                .is_some_and(|d| d.0 != row.id);
            if selected {
                painter.rect_filled(
                    rect.shrink2(vec2(12.0, 1.0)),
                    CornerRadius::same(6),
                    p.accent.gamma_multiply(if p.dark { 0.2 } else { 0.1 }),
                );
            } else {
                // Hover: a fill that fades in, with a glassy sheen that
                // follows the pointer when animations are on.
                let animate = self.animate();
                let hot = response.hovered() || nesting;
                let t = if animate {
                    ui.ctx().animate_bool_with_time(id.with("glass"), hot, 0.18)
                } else if hot {
                    1.0
                } else {
                    0.0
                };
                if t > 0.0 {
                    let r = rect.shrink2(vec2(12.0, 1.0));
                    painter.rect_filled(r, CornerRadius::same(6), p.sidebar.gamma_multiply(t));
                    if animate {
                        if let Some(pos) = response.hover_pos() {
                            let band = 160.0_f32.min(r.width() / 2.0);
                            let cx = pos.x.clamp(r.left() + band / 2.0, r.right() - band / 2.0);
                            let sheen = if p.dark {
                                Color32::from_white_alpha(12)
                            } else {
                                Color32::from_white_alpha(150)
                            }
                            .gamma_multiply(t);
                            let inner = r.shrink2(vec2(0.0, 1.0));
                            theme::paint_gradient(
                                painter,
                                Rect::from_x_y_ranges(cx - band / 2.0..=cx, inner.y_range()),
                                Color32::TRANSPARENT,
                                sheen,
                                true,
                            );
                            theme::paint_gradient(
                                painter,
                                Rect::from_x_y_ranges(cx..=cx + band / 2.0, inner.y_range()),
                                sheen,
                                Color32::TRANSPARENT,
                                true,
                            );
                        }
                        painter.hline(
                            (r.left() + 6.0)..=(r.right() - 6.0),
                            r.top() + 0.5,
                            Stroke::new(
                                1.0,
                                Color32::from_white_alpha(if p.dark { 18 } else { 200 })
                                    .gamma_multiply(t),
                            ),
                        );
                    }
                }
            }
            if nesting {
                painter.rect_stroke(
                    rect.shrink2(vec2(12.0, 1.0)),
                    CornerRadius::same(6),
                    Stroke::new(1.5, p.accent),
                    StrokeKind::Inside,
                );
            }
            painter.hline(
                (rect.left() + indent)..=(rect.right() - side),
                rect.bottom(),
                Stroke::new(1.0, p.line.gamma_multiply(0.7)),
            );
            if row.kids {
                widgets::paint_arrow(painter, arrow_rect.center(), row.collapsed, p.muted);
            }
            if let Some(check) = &check {
                widgets::paint_checkbox_in(
                    painter,
                    &p,
                    check_rect.center(),
                    row.checked,
                    check_colour,
                    check.hovered(),
                );
            } else {
                painter.text(
                    check_rect.center(),
                    Align2::CENTER_CENTER,
                    "¶",
                    theme::body(13.0),
                    p.muted,
                );
            }

            // Right side: date, then the small counts.
            let mut right = rect.right() - side;
            if let Some((text, colour)) = self.due_text(row.due, row.time.as_deref(), row.checked) {
                let r = painter.text(
                    pos2(right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    text,
                    theme::body(12.0),
                    colour,
                );
                right = r.left() - 12.0;
            }
            if !narrow
                && !matches!(self.view, View::Project(_))
                && row.project != t("Inbox")
                && row.depth == 0
            {
                let r = painter.text(
                    pos2(right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    &row.project,
                    theme::body(12.0),
                    p.muted,
                );
                right = r.left() - 12.0;
            }
            let mut marks = Vec::new();
            if row.has_notes {
                marks.push(t("Notes").to_string());
            }
            if row.comments > 0 {
                marks.push(tn!("{n} comment", "{n} comments", row.comments));
            }
            if row.files > 0 {
                marks.push(tn!("{n} file", "{n} files", row.files));
            }
            if !marks.is_empty() && !narrow {
                let r = painter.text(
                    pos2(right, rect.center().y),
                    Align2::RIGHT_CENTER,
                    marks.join(" · "),
                    theme::body(11.5),
                    p.muted,
                );
                right = r.left() - 12.0;
            }

            // Left side: title, then chips while there is room.
            let mut x = check_rect.right() + 6.0;
            let colour = if row.checked || !row.blocked_by.is_empty() || row.starts.is_some() {
                p.muted
            } else {
                p.text
            };
            let title = widgets::fit(
                painter,
                &row.title,
                if row.note {
                    theme::body(13.5)
                } else {
                    theme::body(14.0)
                },
                colour,
                (right - x).max(40.0),
                row.checked,
            );
            let title_width = title.size().x;
            painter.galley(
                pos2(x, rect.center().y - title.size().y / 2.0),
                title,
                colour,
            );
            x += title_width + 10.0;
            let mut chips: Vec<(String, Color32)> = self.state_chips(row);
            if row.progress.1 > 0 {
                chips.push((format!("{}/{}", row.progress.0, row.progress.1), p.muted));
            }
            if let Some(deadline) = self.deadline_chip(row) {
                chips.push(deadline);
            }
            if let Some(spent) = &row.spent {
                chips.push((spent.clone(), self.spent_colour(row)));
            } else if let Some(minutes) = row.duration {
                chips.push((parser::format_duration(minutes), p.muted));
            }
            if let Some(repeat) = &row.repeat {
                chips.push((repeat.to_string(), p.p3));
            }
            if let Some(name) = &row.assignee {
                chips.push((format!("+{name}"), p.p3));
            }
            chips.extend(row.tags.iter().map(|t| (format!("@{t}"), p.p2)));
            for (text, colour) in chips {
                let galley = painter.layout_no_wrap(text, theme::body(11.5), colour);
                let chip = Rect::from_min_size(
                    pos2(x, rect.center().y - 9.0),
                    galley.size() + vec2(12.0, 4.0),
                );
                if chip.right() > right {
                    break;
                }
                painter.rect_filled(chip, CornerRadius::same(9), colour.gamma_multiply(0.14));
                painter.galley(chip.min + vec2(6.0, 2.0), galley, colour);
                x = chip.right() + 6.0;
            }
        }

        if let Some(check) = &check {
            if check.clicked() {
                self.act(Action::Toggle(row.id.clone(), Some(check_rect.center())));
            }
        }
        if arrow.as_ref().is_some_and(|a| a.clicked()) {
            self.act(Action::Collapse(row.id.clone()));
        }
        if switched {
            self.shown_rows.push(row.id.clone());
        }
        let response = if row.blocked_by.is_empty() {
            response
        } else {
            response.on_hover_text(Self::blocked_hint(row))
        };
        if response.clicked() {
            self.click_task(ui, &row.id);
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(TaskDrag(row.id.clone()));
        }
        if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
            if drag.0 != row.id {
                self.act(Action::SetParent(drag.0.clone(), Some(row.id.clone())));
            }
        }
        response.context_menu(|ui| self.task_menu(ui, row));
    }

    fn board(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let group_by = match (&self.view, self.group()) {
            (View::Project(_), _) => GroupBy::Section,
            (_, GroupBy::None | GroupBy::Section | GroupBy::Name) => GroupBy::Priority,
            (_, g) => g,
        };
        let mut groups = self.data.grouped(
            &self.view,
            group_by,
            self.sort(),
            today,
            self.show_completed(),
        );
        if group_by == GroupBy::Priority {
            // Every priority gets a column, so tasks can be dropped on an empty one.
            for pr in 1..=4u8 {
                if !groups.iter().any(|g| g.target == Target::Priority(pr)) {
                    groups.push(Group {
                        key: pr.to_string(),
                        label: if pr == 4 {
                            t("No priority").into()
                        } else {
                            tf!("Priority {n}", n = pr)
                        },
                        overdue: false,
                        target: Target::Priority(pr),
                        task_ids: Vec::new(),
                    });
                }
            }
            groups.sort_by(|a, b| a.key.cmp(&b.key));
        }
        let rows: Vec<Vec<Row>> = {
            let index = self.data.index();
            let row = |id: &String| Some(self.row_of(index.task(id)?, 0, &index));
            let rows = |g: &Group| g.task_ids.iter().filter_map(row).collect();
            groups.iter().map(rows).collect()
        };
        let height = ui.available_height();
        let side = if self.narrow() { 12.0 } else { 20.0 };
        // A narrow window shows one column at a time; scroll sideways for the rest.
        let column_width = (ui.available_width() - side * 2.0 - 16.0).clamp(200.0, 268.0);
        egui::ScrollArea::horizontal()
            .auto_shrink([false, false])
            .id_salt("board")
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add_space(side);
                    for (group, rows) in groups.iter().zip(&rows) {
                        let column = egui::Frame::new()
                            .fill(p.sidebar)
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::same(8))
                            .show(ui, |ui| {
                                ui.set_width(column_width);
                                ui.set_min_height(height - 40.0);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        let label = if group.label.is_empty() {
                                            t("Tasks")
                                        } else {
                                            &group.label
                                        };
                                        ui.label(
                                            egui::RichText::new(label)
                                                .font(theme::semi(13.5))
                                                .color(if group.overdue {
                                                    p.accent_text
                                                } else {
                                                    p.text
                                                }),
                                        );
                                        ui.label(
                                            egui::RichText::new(group.task_ids.len().to_string())
                                                .font(theme::body(12.0))
                                                .color(p.muted),
                                        );
                                    });
                                    egui::ScrollArea::vertical()
                                        .id_salt(("board-col", &group.key))
                                        .max_height(height - 110.0)
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 6.0;
                                            for row in rows {
                                                self.card(ui, row);
                                            }
                                        });
                                    ui.add_space(4.0);
                                    self.column_add(ui, group);
                                });
                            });
                        let zone = ui.interact(
                            column.response.rect,
                            Id::unique(("board-drop", &group.key)),
                            Sense::hover(),
                        );
                        if zone.dnd_hover_payload::<TaskDrag>().is_some()
                            && group.target != Target::Nothing
                        {
                            ui.painter().rect_stroke(
                                column.response.rect,
                                CornerRadius::same(10),
                                Stroke::new(2.0, p.accent),
                                StrokeKind::Inside,
                            );
                        }
                        if let Some(drag) = zone.dnd_release_payload::<TaskDrag>() {
                            self.act(Action::Drop(drag.0.clone(), group.target.clone()));
                        }
                    }
                    ui.add_space(20.0);
                });
            });
    }

    /// The "add" field at the foot of a board column.
    fn column_add(&mut self, ui: &mut Ui, group: &Group) {
        let id = Id::unique(("column-add", &group.key));
        let mut text = ui
            .data_mut(|d| d.get_temp::<String>(id))
            .unwrap_or_default();
        if let Some(pasted) = super::app::pasted_outline(ui.ctx(), id) {
            let mut ctx = self.add_context();
            match &group.target {
                Target::Section(section) => ctx.section_id = section.clone(),
                Target::Project(project) => ctx.project_id = project.clone(),
                Target::Date(date) => ctx.due_date = *date,
                _ => {}
            }
            self.act(Action::AddOutline(pasted, ctx));
        }
        let edit = ui.add(
            egui::TextEdit::singleline(&mut text)
                .hint_text(t("+ Add task"))
                .desired_width(f32::INFINITY)
                .id(id),
        );
        if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !text.trim().is_empty() {
            let mut ctx = self.add_context();
            let mut typed = std::mem::take(&mut text);
            match &group.target {
                Target::Section(section) => ctx.section_id = section.clone(),
                Target::Project(project) => ctx.project_id = project.clone(),
                Target::Date(date) => ctx.due_date = *date,
                Target::Priority(pr) if *pr < 4 => typed = format!("{typed} p{pr}"),
                _ => {}
            }
            self.act(Action::Add(typed, ctx));
        }
        ui.data_mut(|d| d.insert_temp(id, text));
    }

    fn card(&mut self, ui: &mut Ui, row: &Row) {
        let p = self.pal;
        let check_colour = self.check_colour(row);
        let width = ui.available_width();
        let colour = if row.checked || !row.blocked_by.is_empty() {
            p.muted
        } else {
            p.text
        };
        let title = {
            let mut job = egui::text::LayoutJob::simple(
                row.title.clone(),
                theme::body(13.5),
                colour,
                width - 46.0,
            );
            job.wrap.max_rows = 3;
            ui.painter().layout_job(job)
        };
        let mut meta: Vec<(String, Color32)> = self.state_chips(row);
        if let Some(due) = self.due_text(row.due, row.time.as_deref(), row.checked) {
            meta.push(due);
        }
        if row.progress.1 > 0 {
            meta.push((format!("{}/{}", row.progress.0, row.progress.1), p.muted));
        }
        if row.repeat.is_some() {
            meta.push((t("Repeats").into(), p.p3));
        }
        if let Some(deadline) = self.deadline_chip(row) {
            meta.push(deadline);
        }
        if let Some(spent) = &row.spent {
            meta.push((spent.clone(), self.spent_colour(row)));
        } else if let Some(minutes) = row.duration {
            meta.push((parser::format_duration(minutes), p.muted));
        }
        if let Some(name) = &row.assignee {
            meta.push((format!("+{name}"), p.p3));
        }
        meta.extend(row.tags.iter().take(3).map(|t| (format!("@{t}"), p.p2)));
        let height = title.size().y + if meta.is_empty() { 20.0 } else { 40.0 };
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, height.max(40.0)), Sense::click_and_drag());
        self.note_row("board", &row.id, rect, ui);
        let check_rect = Rect::from_center_size(
            pos2(rect.left() + 18.0, rect.top() + 19.0),
            vec2(24.0, 24.0),
        );
        let check = (!row.note).then(|| {
            ui.interact(
                check_rect,
                Id::unique(("card-check", &row.id)),
                Sense::click(),
            )
        });
        {
            let label = row.title.clone();
            response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
            if let Some(check) = &check {
                let (label, checked) = (tf!("Complete {title}", title = row.title), row.checked);
                check.widget_info(move || {
                    WidgetInfo::selected(Role::CheckBox, true, checked, &label)
                });
            }
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            painter.rect(
                rect,
                CornerRadius::same(8),
                p.bg,
                Stroke::new(1.0, if response.hovered() { p.muted } else { p.line }),
                StrokeKind::Inside,
            );
            if let Some(check) = &check {
                widgets::paint_checkbox_in(
                    painter,
                    &p,
                    check_rect.center(),
                    row.checked,
                    check_colour,
                    check.hovered(),
                );
            }
            painter.galley(
                pos2(rect.left() + 36.0, rect.top() + 10.0),
                title.clone(),
                colour,
            );
            let mut x = rect.left() + 36.0;
            for (text, colour) in meta {
                let galley = painter.layout_no_wrap(text, theme::body(11.5), colour);
                if x + galley.size().x > rect.right() - 8.0 {
                    break;
                }
                let w = galley.size().x;
                painter.galley(pos2(x, rect.top() + 14.0 + title.size().y), galley, colour);
                x += w + 10.0;
            }
        }
        if check.as_ref().is_some_and(|c| c.clicked()) {
            self.act(Action::Toggle(row.id.clone(), Some(check_rect.center())));
        }
        self.shown_rows.push(row.id.clone());
        let response = if row.blocked_by.is_empty() {
            response
        } else {
            response.on_hover_text(Self::blocked_hint(row))
        };
        if response.clicked() {
            self.click_task(ui, &row.id);
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(TaskDrag(row.id.clone()));
        }
        response.context_menu(|ui| self.task_menu(ui, row));
    }

    /// Tasks per day for the calendar: real due dates plus future repeats.
    fn calendar_items(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> BTreeMap<NaiveDate, Vec<(Row, bool)>> {
        let today = self.today();
        let scoped = matches!(self.view, View::Project(_) | View::Tag(_) | View::Search(_));
        let mut out: BTreeMap<NaiveDate, Vec<(Row, bool)>> = BTreeMap::new();
        let tasks: Vec<&Task> = if scoped {
            self.data.view_tasks(&self.view, today, true)
        } else {
            self.data.tasks.iter().collect()
        };
        let index = self.data.index();
        for t in tasks {
            let Some(due) = t.due_date else { continue };
            if t.is_checked && !self.show_completed() {
                continue;
            }
            if due >= from && due <= to {
                out.entry(due).or_default().push((self.row_of(t, 0, &index), false));
            }
            if !t.is_checked {
                for date in recurrence::occurrences(t, from, to) {
                    out.entry(date).or_default().push((self.row_of(t, 0, &index), true));
                }
            }
        }
        // Events from calendar files sit beside the tasks, greyed and fixed.
        if !scoped {
            for e in &self.data.calendar_events {
                let (Some(start), Some(end)) = (e.start, e.end) else {
                    continue;
                };
                let mut day = start.date();
                let last = if e.all_day {
                    (end - Duration::seconds(1)).date().max(day)
                } else {
                    day
                };
                while day <= last && day <= to {
                    if day >= from {
                        let mut row = self.row_of(&Task::new(&e.title), 0, &index);
                        row.id = format!("event:{}", e.id);
                        row.project = e.source.clone();
                        if !e.all_day {
                            row.time = Some(start.format("%H:%M").to_string());
                            row.duration =
                                Some(((end - start).num_minutes()).clamp(15, 24 * 60) as u32);
                        }
                        out.entry(day).or_default().push((row, true));
                    }
                    day += Duration::days(1);
                }
            }
        }
        for list in out.values_mut() {
            list.sort_by_key(|a| (a.0.time.is_none(), a.0.time.clone(), a.0.priority));
        }
        out
    }

    fn calendar(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let first_dow = self.data.settings.first_day_of_week;
        let side = if self.narrow() { 12.0 } else { 20.0 };
        ui.horizontal(|ui| {
            ui.add_space(side);
            if ui.button("‹").on_hover_text(t("Earlier")).clicked() {
                self.month = if self.week_view {
                    self.month - Duration::days(7)
                } else {
                    widgets::shift_month(self.month, -1)
                };
            }
            if ui.button(t("Today")).clicked() {
                self.month = today;
            }
            if ui.button("›").on_hover_text(t("Later")).clicked() {
                self.month = if self.week_view {
                    self.month + Duration::days(7)
                } else {
                    widgets::shift_month(self.month, 1)
                };
            }
            let label = if self.week_view && self.narrow() {
                // A phone has room for the date only.
                week_start(self.month, first_dow)
                    .lformat(t("%-d %b"))
                    .to_string()
            } else if self.week_view {
                tf!(
                    "Week of {date}",
                    date = week_start(self.month, first_dow).lformat(t("%-d %B %Y"))
                )
            } else {
                self.month.lformat(crate::i18n::t("%B %Y")).to_string()
            };
            // Leave room for the Month and Week switch on the right; a long
            // label is cut short rather than drawn under it.
            let switch_font = egui::TextStyle::Button.resolve(ui.style());
            let sync_label = if crate::WEB {
                String::new()
            } else {
                match self.view_syncs().len() {
                    0 => t("Sync…").to_string(),
                    n => tf!("Synced · {n}", n = n),
                }
            };
            let switch: f32 = [
                t("Week"),
                t("Month"),
                t("Project"),
                t("Priority"),
                "|",
                "|",
                sync_label.as_str(),
            ]
            .iter()
            .map(|text| {
                ui.painter()
                    .layout_no_wrap(text.to_string(), switch_font.clone(), p.text)
                    .size()
                    .x
                    + ui.spacing().button_padding.x * 2.0
                    + ui.spacing().item_spacing.x
            })
            .sum();
            let room = (ui.available_width() - switch - side - 8.0).max(40.0);
            ui.allocate_ui_with_layout(
                vec2(room, ui.spacing().interact_size.y),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(label).font(theme::semi(15.0)))
                            .truncate(),
                    );
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(side);
                let was_week = self.week_view;
                ui.selectable_value(&mut self.week_view, true, t("Week"));
                ui.selectable_value(&mut self.week_view, false, t("Month"));
                ui.separator();
                self.colour_switch(ui);
                ui.separator();
                self.calendar_sync_menu(ui);
                // From the current month, the week view opens on this week.
                if self.week_view
                    && !was_week
                    && self.month.month() == today.month()
                    && self.month.year() == today.year()
                {
                    self.month = today;
                }
            });
        });
        ui.add_space(6.0);
        let (start, days) = if self.week_view {
            (week_start(self.month, first_dow), 7)
        } else {
            (widgets::grid_start(self.month, first_dow), 42)
        };
        let items = self.calendar_items(start, start + Duration::days(days - 1));
        if self.week_view && self.narrow() {
            return self.week_agenda(ui, start, &items);
        }
        if self.week_view {
            return self.week_hours(ui, start, side, &items);
        }
        let area = ui.available_rect_before_wrap().shrink2(vec2(side, 0.0));
        let head = 22.0;
        let rows = (days / 7) as f32;
        let cell = vec2(
            area.width() / 7.0,
            ((area.height() - head - 12.0) / rows).max(60.0),
        );
        ui.allocate_rect(
            Rect::from_min_size(area.min, vec2(area.width(), head + cell.y * rows)),
            Sense::hover(),
        );
        for (i, name) in widgets::weekday_names(first_dow).into_iter().enumerate() {
            ui.painter().text(
                pos2(
                    area.left() + cell.x * i as f32 + 8.0,
                    area.top() + head / 2.0,
                ),
                Align2::LEFT_CENTER,
                name,
                theme::mono(10.5),
                p.muted,
            );
        }
        for i in 0..days {
            let day = start + Duration::days(i);
            let rect = Rect::from_min_size(
                pos2(
                    area.left() + cell.x * (i % 7) as f32,
                    area.top() + head + cell.y * (i / 7) as f32,
                ),
                cell,
            );
            let response = ui.interact(rect, Id::unique(("cal-day", i)), Sense::click());
            let label = day.lformat(t("%-d %B %Y")).to_string();
            response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
            let in_month = self.week_view || day.month() == self.month.month();
            let dropping = response.dnd_hover_payload::<TaskDrag>().is_some();
            {
                let painter = ui.painter();
                if !in_month {
                    painter.rect_filled(rect, CornerRadius::ZERO, p.sidebar.gamma_multiply(0.6));
                }
                painter.rect_stroke(
                    rect,
                    CornerRadius::ZERO,
                    Stroke::new(1.0, if dropping { p.accent } else { p.line }),
                    StrokeKind::Inside,
                );
                let number = pos2(rect.left() + 14.0, rect.top() + 13.0);
                if day == today {
                    painter.circle_filled(number, 10.0, p.accent);
                }
                painter.text(
                    number,
                    Align2::CENTER_CENTER,
                    day.day().to_string(),
                    theme::semi(11.5),
                    if day == today {
                        p.on_accent
                    } else if in_month {
                        p.text
                    } else {
                        p.muted
                    },
                );
            }
            let list = items.get(&day).cloned().unwrap_or_default();
            if cell.x < 96.0 {
                // Too narrow for titles: a dot per task, and a tap opens that week.
                let painter = ui.painter();
                for (n, (row, repeat)) in list.iter().take(4).enumerate() {
                    let colour = self.calendar_colour(row);
                    let centre = pos2(rect.left() + 9.0 + n as f32 * 10.0, rect.top() + 34.0);
                    painter.circle_filled(
                        centre,
                        3.5,
                        if *repeat || row.checked {
                            colour.gamma_multiply(0.45)
                        } else {
                            colour
                        },
                    );
                }
                if list.len() > 4 {
                    painter.text(
                        pos2(rect.left() + 6.0, rect.top() + 50.0),
                        Align2::LEFT_CENTER,
                        format!("+{}", list.len() - 4),
                        theme::body(10.5),
                        p.muted,
                    );
                }
                if response.clicked() {
                    self.month = day;
                    self.week_view = true;
                }
                if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                    self.act(Action::Due(vec![drag.0.clone()], Some(day)));
                }
                continue;
            }
            let line = 20.0;
            let room = (((cell.y - 28.0) / line).floor() as usize).max(1);
            let shown = if list.len() > room {
                room.saturating_sub(1)
            } else {
                list.len()
            };
            for (n, (row, repeat)) in list.iter().take(shown).enumerate() {
                let chip = Rect::from_min_size(
                    pos2(rect.left() + 4.0, rect.top() + 26.0 + n as f32 * line),
                    vec2(cell.x - 8.0, line - 2.0),
                );
                let chip_response = ui.interact(
                    chip,
                    Id::unique(("cal-chip", &row.id, i)),
                    Sense::click_and_drag(),
                );
                let label = row.title.clone();
                chip_response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
                let colour = self.calendar_colour(row);
                let painter = ui.painter();
                let fill = if *repeat {
                    colour.gamma_multiply(0.07)
                } else {
                    colour.gamma_multiply(if chip_response.hovered() { 0.28 } else { 0.16 })
                };
                painter.rect_filled(chip, CornerRadius::same(4), fill);
                painter.rect_filled(
                    Rect::from_min_size(chip.min, vec2(3.0, chip.height())),
                    CornerRadius::same(2),
                    colour,
                );
                let text = match &row.time {
                    Some(time) => format!("{} {}", recurrence::format_time(time), row.title),
                    None => row.title.clone(),
                };
                let text_colour = if row.checked || *repeat {
                    p.muted
                } else {
                    p.text
                };
                let galley = widgets::fit(
                    painter,
                    &text,
                    theme::body(11.5),
                    text_colour,
                    chip.width() - 12.0,
                    row.checked,
                );
                painter.galley(
                    pos2(chip.left() + 8.0, chip.center().y - galley.size().y / 2.0),
                    galley,
                    text_colour,
                );
                if chip_response.clicked() {
                    self.act(Action::Open(row.id.clone()));
                }
                if chip_response.drag_started() && !*repeat {
                    chip_response.dnd_set_drag_payload(TaskDrag(row.id.clone()));
                }
                chip_response.context_menu(|ui| self.task_menu(ui, row));
            }
            if list.len() > shown {
                ui.painter().text(
                    pos2(rect.left() + 8.0, rect.bottom() - 10.0),
                    Align2::LEFT_CENTER,
                    tf!("+{n} more", n = list.len() - shown),
                    theme::body(11.0),
                    p.muted,
                );
            }
            if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                self.act(Action::Due(vec![drag.0.clone()], Some(day)));
            }
            if response.double_clicked() {
                self.dialog = Dialog::QuickAdd;
                self.dialog_text = format!("{day} ");
                self.focus_dialog = true;
            }
        }
    }

    /// The week as a list of days, for narrow windows.
    /// The week as a timetable: tasks without a time pinned in an all-day
    /// row on top, the others in hourly slots. Drop a task on a slot to
    /// give it that day and hour; double-click a slot to add a task there.
    fn week_hours(
        &mut self,
        ui: &mut Ui,
        start: NaiveDate,
        side: f32,
        items: &BTreeMap<NaiveDate, Vec<(Row, bool)>>,
    ) {
        const HOUR: f32 = 44.0;
        const GUTTER: f32 = 52.0;
        const LINE: f32 = 20.0;
        let p = self.pal;
        let today = self.today();
        let now = self.now();
        let first_dow = self.data.settings.first_day_of_week;
        let area = ui.available_rect_before_wrap().shrink2(vec2(side, 0.0));
        let col = (area.width() - GUTTER) / 7.0;
        let days: Vec<NaiveDate> = (0..7).map(|i| start + Duration::days(i)).collect();
        let all_day: Vec<Vec<(Row, bool)>> = days
            .iter()
            .map(|d| {
                items
                    .get(d)
                    .map(|l| {
                        l.iter()
                            .filter(|(r, _)| r.time.is_none())
                            .cloned()
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .collect();
        let pinned_rows = all_day.iter().map(Vec::len).max().unwrap_or(0).clamp(1, 4);
        let head = 40.0;
        let pinned_h = pinned_rows as f32 * LINE + 8.0;
        ui.allocate_rect(
            Rect::from_min_size(area.min, vec2(area.width(), head + pinned_h)),
            Sense::hover(),
        );
        let x_of = |i: usize| area.left() + GUTTER + col * i as f32;

        // Day headings.
        for (i, (day, name)) in days
            .iter()
            .zip(widgets::weekday_names(first_dow))
            .enumerate()
        {
            let painter = ui.painter();
            let centre = pos2(x_of(i) + col / 2.0, area.top() + 26.0);
            painter.text(
                pos2(centre.x, area.top() + 8.0),
                Align2::CENTER_CENTER,
                name,
                theme::mono(10.5),
                p.muted,
            );
            if *day == today {
                painter.circle_filled(centre, 11.0, p.accent);
            }
            painter.text(
                centre,
                Align2::CENTER_CENTER,
                day.day().to_string(),
                theme::semi(13.0),
                if *day == today { p.on_accent } else { p.text },
            );
        }
        // The all-day row.
        let pinned_top = area.top() + head;
        ui.painter().text(
            pos2(area.left() + GUTTER - 8.0, pinned_top + LINE / 2.0 + 2.0),
            Align2::RIGHT_CENTER,
            t("all day"),
            theme::body(10.5),
            p.muted,
        );
        for (i, day) in days.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(x_of(i), pinned_top), vec2(col, pinned_h));
            let response = ui.interact(cell, Id::unique(("week-all-day", i)), Sense::click());
            let label = tf!(
                "All day {date}",
                date = day.lformat(crate::i18n::t("%A %-d %B"))
            );
            response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
            let dropping = response.dnd_hover_payload::<TaskDrag>().is_some();
            ui.painter().rect_stroke(
                cell,
                CornerRadius::ZERO,
                Stroke::new(1.0, if dropping { p.accent } else { p.line }),
                StrokeKind::Inside,
            );
            let list = &all_day[i];
            let room = if list.len() > pinned_rows {
                pinned_rows - 1
            } else {
                list.len()
            };
            for (n, (row, repeat)) in list.iter().take(room).enumerate() {
                let chip = Rect::from_min_size(
                    pos2(cell.left() + 3.0, cell.top() + 4.0 + n as f32 * LINE),
                    vec2(col - 6.0, LINE - 2.0),
                );
                self.week_chip(ui, chip, row, *repeat, ("week-pin", i, n));
            }
            if list.len() > room {
                ui.painter().text(
                    pos2(cell.left() + 8.0, cell.bottom() - LINE / 2.0 - 2.0),
                    Align2::LEFT_CENTER,
                    tf!("+{n} more", n = list.len() - room),
                    theme::body(11.0),
                    p.muted,
                );
            }
            if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                let id = drag.0.clone();
                let day = *day;
                self.edit_task(&id, "date", |t| {
                    t.due_date = Some(day);
                    t.due_time = None;
                });
            }
            if response.double_clicked() {
                self.dialog = Dialog::QuickAdd;
                self.dialog_text = format!("{day} ");
                self.focus_dialog = true;
            }
        }

        // The hours, scrolled to the morning the first time.
        let scroll_id = Id::unique("week-hours-scroll");
        let first = ui.ctx().data_mut(|d| {
            let seen = d.get_temp::<bool>(scroll_id).unwrap_or(false);
            d.insert_temp(scroll_id, true);
            !seen
        });
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(scroll_id)
            .auto_shrink([false, false]);
        if first {
            let hour = if days.contains(&today) {
                now.hour().saturating_sub(1).min(16)
            } else {
                7
            };
            scroll = scroll.vertical_scroll_offset(hour as f32 * HOUR);
        }
        scroll.show(ui, |ui| {
            let top = ui.min_rect().top();
            let grid = Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), HOUR * 24.0));
            ui.allocate_rect(grid, Sense::hover());
            let x_of = |i: usize| grid.left() + GUTTER + col * i as f32;
            for h in 0..24u32 {
                let y = grid.top() + h as f32 * HOUR;
                let painter = ui.painter();
                painter.hline(
                    (grid.left() + GUTTER)..=grid.right(),
                    y,
                    Stroke::new(1.0, p.line),
                );
                if h > 0 {
                    let label = recurrence::format_time(&format!("{h:02}:00"));
                    painter.text(
                        pos2(grid.left() + GUTTER - 8.0, y),
                        Align2::RIGHT_CENTER,
                        label,
                        theme::body(10.5),
                        p.muted,
                    );
                }
            }
            // Moves and stretches snap to the step picked in Settings.
            let step = self.data.settings.calendar_snap_minutes.clamp(1, 60);
            // Where in the dragged task the pointer holds it, so it lands
            // where its top is shown rather than where the pointer is.
            let grab = ui
                .ctx()
                .data(|d| d.get_temp::<(String, f32)>(Id::unique(WEEK_GRAB)));
            let drop_start = |id: &str, y: f32| {
                let held = match &grab {
                    Some((g, off)) if g == id => *off,
                    _ => 0.0,
                };
                snap_start((y - held - grid.top()) / HOUR * 60.0, step)
            };
            let pointer = ui.ctx().pointer_interact_pos();
            for (i, day) in days.iter().enumerate() {
                let x = x_of(i);
                ui.painter()
                    .vline(x, grid.y_range(), Stroke::new(1.0, p.line));
                // Each hour of each day takes drops and double-clicks.
                for h in 0..24u32 {
                    let slot =
                        Rect::from_min_size(pos2(x, grid.top() + h as f32 * HOUR), vec2(col, HOUR));
                    let response =
                        ui.interact(slot, Id::unique(("week-slot", i, h)), Sense::click());
                    response.widget_info(|| {
                        let label = format!(
                            "{}, {}",
                            day.lformat(t("%A %-d %B")),
                            recurrence::format_time(&clock(h * 60))
                        );
                        WidgetInfo::labeled(Role::Button, true, label)
                    });
                    if let (Some(drag), Some(at)) =
                        (response.dnd_hover_payload::<TaskDrag>(), pointer)
                    {
                        // Where the task would land, as long as it lasts.
                        let start = drop_start(&drag.0, at.y);
                        let length = self
                            .data
                            .task(&drag.0)
                            .and_then(|t| t.duration)
                            .unwrap_or(60)
                            .clamp(step, 24 * 60 - start);
                        let ghost = Rect::from_min_size(
                            pos2(x + 2.0, grid.top() + start as f32 / 60.0 * HOUR),
                            vec2(col - 4.0, length as f32 / 60.0 * HOUR),
                        );
                        let painter = ui.painter();
                        painter.rect_filled(
                            ghost,
                            CornerRadius::same(4),
                            p.accent.gamma_multiply(0.18),
                        );
                        painter.rect_stroke(
                            ghost,
                            CornerRadius::same(4),
                            Stroke::new(1.0, p.accent),
                            StrokeKind::Inside,
                        );
                        painter.text(
                            pos2(ghost.left() + 6.0, ghost.top() + 3.0),
                            Align2::LEFT_TOP,
                            recurrence::format_time(&clock(start)),
                            theme::semi(10.5),
                            p.accent,
                        );
                    }
                    if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                        let id = drag.0.clone();
                        let day = *day;
                        let at = pointer.map_or(h * 60, |at| drop_start(&id, at.y));
                        self.edit_task(&id, "date", |t| {
                            t.due_date = Some(day);
                            t.due_time = Some(clock(at));
                        });
                        ui.ctx()
                            .data_mut(|d| d.remove::<(String, f32)>(Id::unique(WEEK_GRAB)));
                    }
                    if response.double_clicked() {
                        self.dialog = Dialog::QuickAdd;
                        self.dialog_text = format!("{day} at {h:02}:00 ");
                        self.focus_dialog = true;
                    }
                }
                // Timed tasks, side by side when they share an hour.
                let stretching = ui
                    .ctx()
                    .data(|d| d.get_temp::<(String, u32)>(Id::unique(WEEK_STRETCH)));
                let timed: Vec<(Row, bool, f32)> = items
                    .get(day)
                    .map(|l| {
                        l.iter()
                            .filter_map(|(r, rep)| {
                                let t = r.time.as_deref()?;
                                let tm = chrono::NaiveTime::parse_from_str(t, "%H:%M").ok()?;
                                let mut r = r.clone();
                                // Show a task being stretched at its new length.
                                if let Some((id, minutes)) = &stretching {
                                    if *id == r.id && !*rep {
                                        r.duration = Some(*minutes);
                                    }
                                }
                                Some((r, *rep, tm.hour() as f32 + tm.minute() as f32 / 60.0))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                // A task takes its duration, or most of an hour without one.
                let span = |row: &Row| {
                    row.duration
                        .map(|m| m as f32 / 60.0)
                        .unwrap_or(0.9)
                        .clamp(0.4, 24.0)
                };
                for (n, (row, repeat, at)) in timed.iter().enumerate() {
                    let end = at + span(row);
                    let same: Vec<usize> = timed
                        .iter()
                        .enumerate()
                        .filter(|(_, (r, _, a))| *a < end && *a + span(r) > *at)
                        .map(|(k, _)| k)
                        .collect();
                    let lane = same.iter().position(|k| *k == n).unwrap_or(0) as f32;
                    let width = (col - 6.0) / same.len() as f32;
                    let height = (span(row) * HOUR - 3.0).max(18.0).min((24.0 - at) * HOUR);
                    let chip = Rect::from_min_size(
                        pos2(x + 3.0 + lane * width, grid.top() + at * HOUR + 1.0),
                        vec2(width - 2.0, height),
                    );
                    self.week_chip(ui, chip, row, *repeat, ("week-timed", i, n));
                    // Drag the bottom edge to change when the task ends.
                    if !*repeat {
                        let edge = Rect::from_min_max(
                            pos2(chip.left(), chip.bottom() - 5.0),
                            pos2(chip.right(), chip.bottom() + 2.0),
                        );
                        let handle =
                            ui.interact(edge, Id::unique(("week-stretch", &row.id)), Sense::drag());
                        let title = row.title.clone();
                        handle.widget_info(move || {
                            WidgetInfo::labeled(
                                Role::Splitter,
                                true,
                                tf!("Change when {task} ends", task = title),
                            )
                        });
                        if handle.hovered() || handle.dragged() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                        }
                        let begin = (at * 60.0).round() as u32;
                        if handle.dragged() {
                            if let Some(pos) = pointer.or(ui.ctx().pointer_interact_pos()) {
                                let end = (pos.y - grid.top()) / HOUR * 60.0;
                                let length = stretch_to(begin, end, step);
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(
                                        Id::unique(WEEK_STRETCH),
                                        (row.id.clone(), length),
                                    )
                                });
                            }
                        }
                        if handle.drag_stopped() {
                            let live = ui.ctx().data_mut(|d| {
                                d.remove_temp::<(String, u32)>(Id::unique(WEEK_STRETCH))
                            });
                            if let Some((id, length)) = live {
                                let before = self.data.task(&id).and_then(|t| t.duration);
                                if id == row.id && before != Some(length) {
                                    self.edit_task(&id, "duration", |t| t.duration = Some(length));
                                }
                            }
                        }
                    }
                }
                // Now, on today's column.
                if *day == today {
                    let y = grid.top() + (now.hour() as f32 + now.minute() as f32 / 60.0) * HOUR;
                    let painter = ui.painter();
                    painter.hline(x..=x + col, y, Stroke::new(2.0, p.accent));
                    painter.circle_filled(pos2(x, y), 4.0, p.accent);
                }
            }
        });
    }

    /// One task in the week timetable.
    fn week_chip(
        &mut self,
        ui: &mut Ui,
        chip: Rect,
        row: &Row,
        repeat: bool,
        salt: impl std::hash::Hash + std::fmt::Debug,
    ) {
        let p = self.pal;
        let response = ui.interact(chip, Id::unique(salt), Sense::click_and_drag());
        let label = row.title.clone();
        response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
        let colour = self.calendar_colour(row);
        let painter = ui.painter();
        let fill = if repeat {
            colour.gamma_multiply(0.07)
        } else {
            colour.gamma_multiply(if response.hovered() { 0.28 } else { 0.16 })
        };
        painter.rect_filled(chip, CornerRadius::same(4), fill);
        painter.rect_filled(
            Rect::from_min_size(chip.min, vec2(3.0, chip.height())),
            CornerRadius::same(2),
            colour,
        );
        let text_colour = if row.checked || repeat {
            p.muted
        } else {
            p.text
        };
        let title = widgets::fit(
            painter,
            &row.title,
            theme::body(11.5),
            text_colour,
            chip.width() - 12.0,
            row.checked,
        );
        let tall = chip.height() > 30.0;
        let title_y = if tall {
            chip.top() + 4.0
        } else {
            chip.center().y - title.size().y / 2.0
        };
        painter.galley(pos2(chip.left() + 8.0, title_y), title, text_colour);
        if let (true, Some(time)) = (tall, &row.time) {
            let mut when = recurrence::format_time(time);
            if let (Some(minutes), Ok(start)) = (
                row.duration,
                chrono::NaiveTime::parse_from_str(time, "%H:%M"),
            ) {
                let end = start + Duration::minutes(minutes as i64);
                when = format!(
                    "{when} – {}",
                    recurrence::format_time(&end.format("%H:%M").to_string())
                );
            }
            let galley = widgets::fit(
                painter,
                &when,
                theme::body(10.5),
                p.muted,
                chip.width() - 12.0,
                false,
            );
            painter.galley(pos2(chip.left() + 8.0, chip.top() + 20.0), galley, p.muted);
        }
        if response.clicked() {
            self.act(Action::Open(row.id.clone()));
        }
        if response.drag_started() && !repeat {
            let held = ui
                .ctx()
                .input(|i| i.pointer.press_origin())
                .map_or(0.0, |at| (at.y - chip.top()).clamp(0.0, chip.height()));
            ui.ctx()
                .data_mut(|d| d.insert_temp(Id::unique(WEEK_GRAB), (row.id.clone(), held)));
            response.dnd_set_drag_payload(TaskDrag(row.id.clone()));
        }
        response.context_menu(|ui| self.task_menu(ui, row));
    }

    fn week_agenda(
        &mut self,
        ui: &mut Ui,
        start: NaiveDate,
        items: &BTreeMap<NaiveDate, Vec<(Row, bool)>>,
    ) {
        let p = self.pal;
        let today = self.today();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt("week-agenda")
            .show(ui, |ui| {
                for i in 0..7 {
                    let day = start + Duration::days(i);
                    let list = items.get(&day).cloned().unwrap_or_default();
                    let block = ui.scope(|ui| {
                        let (rect, response) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
                        let label = day.lformat(t("%A %-d %B")).to_string();
                        response
                            .widget_info(move || WidgetInfo::labeled(Role::Heading, true, &label));
                        let painter = ui.painter();
                        let colour = if day == today { p.accent_text } else { p.text };
                        painter.text(
                            pos2(rect.left() + 12.0, rect.center().y + 2.0),
                            Align2::LEFT_CENTER,
                            day.lformat(t("%a %-d %b")).to_string(),
                            theme::semi(13.5),
                            colour,
                        );
                        painter.hline(
                            (rect.left() + 12.0)..=(rect.right() - 12.0),
                            rect.bottom() - 1.0,
                            p.line_stroke(),
                        );
                        if response.double_clicked() {
                            self.dialog = Dialog::QuickAdd;
                            self.dialog_text = format!("{day} ");
                            self.focus_dialog = true;
                        }
                        if list.is_empty() {
                            ui.label(
                                egui::RichText::new(format!("      {}", t("Nothing planned")))
                                    .font(theme::body(12.0))
                                    .color(p.muted),
                            );
                        }
                        for (row, repeat) in &list {
                            let (chip, chip_response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 28.0),
                                Sense::click_and_drag(),
                            );
                            let label = row.title.clone();
                            chip_response.widget_info(move || {
                                WidgetInfo::labeled(Role::Button, true, &label)
                            });
                            let chip = chip.shrink2(vec2(12.0, 2.0));
                            let colour = self.calendar_colour(row);
                            let painter = ui.painter();
                            painter.rect_filled(
                                chip,
                                CornerRadius::same(5),
                                colour.gamma_multiply(if chip_response.hovered() {
                                    0.24
                                } else if *repeat {
                                    0.07
                                } else {
                                    0.14
                                }),
                            );
                            painter.rect_filled(
                                Rect::from_min_size(chip.min, vec2(3.0, chip.height())),
                                CornerRadius::same(2),
                                colour,
                            );
                            let text = match &row.time {
                                Some(time) => {
                                    format!("{}  {}", recurrence::format_time(time), row.title)
                                }
                                None => row.title.clone(),
                            };
                            let text_colour = if row.checked || *repeat {
                                p.muted
                            } else {
                                p.text
                            };
                            let galley = widgets::fit(
                                painter,
                                &text,
                                theme::body(13.0),
                                text_colour,
                                chip.width() - 16.0,
                                row.checked,
                            );
                            painter.galley(
                                pos2(chip.left() + 10.0, chip.center().y - galley.size().y / 2.0),
                                galley,
                                text_colour,
                            );
                            if chip_response.clicked() {
                                self.act(Action::Open(row.id.clone()));
                            }
                            if chip_response.drag_started() && !*repeat {
                                chip_response.dnd_set_drag_payload(TaskDrag(row.id.clone()));
                            }
                            chip_response.context_menu(|ui| self.task_menu(ui, row));
                        }
                        ui.add_space(6.0);
                    });
                    let zone = ui.interact(
                        block.response.rect,
                        Id::unique(("agenda-day", i)),
                        Sense::hover(),
                    );
                    if zone.dnd_hover_payload::<TaskDrag>().is_some() {
                        ui.painter().rect_stroke(
                            block.response.rect.shrink(2.0),
                            CornerRadius::same(6),
                            Stroke::new(1.5, p.accent),
                            StrokeKind::Inside,
                        );
                    }
                    if let Some(drag) = zone.dnd_release_payload::<TaskDrag>() {
                        self.act(Action::Due(vec![drag.0.clone()], Some(day)));
                    }
                }
            });
    }
}

/// The start of the week that holds `day`.
/// Where the week view keeps how far down the dragged task is held.
const WEEK_GRAB: &str = "week-drag-grab";
/// Where the week view keeps the length of the task being stretched.
const WEEK_STRETCH: &str = "week-stretch-live";

/// `HH:MM` for minutes after midnight.
fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The start, in minutes after midnight, that a task dropped at `minutes`
/// snaps to: the nearest multiple of `step`, inside the day.
pub fn snap_start(minutes: f32, step: u32) -> u32 {
    let step = step.clamp(1, 60);
    let snapped = (minutes / step as f32).round().max(0.0) as u32 * step;
    snapped.min(24 * 60 - step)
}

/// The length a task starting at `begin` takes when its end is dragged to
/// `end` (both minutes after midnight): snapped to `step`, at least one
/// step, and not past midnight.
pub fn stretch_to(begin: u32, end: f32, step: u32) -> u32 {
    let step = step.clamp(1, 60);
    let snapped = (end / step as f32).round().max(0.0) as u32 * step;
    let last = (24 * 60u32).saturating_sub(begin).max(step);
    snapped.saturating_sub(begin).clamp(step, last)
}

pub fn week_start(day: NaiveDate, first_dow: u8) -> NaiveDate {
    let offset = (day.weekday().num_days_from_sunday() as i64 - first_dow as i64).rem_euclid(7);
    day - Duration::days(offset)
}

/// Where a new subtask of `parent` goes.
pub fn subtask_context(parent: &str) -> AddContext {
    AddContext {
        parent_id: Some(parent.to_string()),
        ..Default::default()
    }
}

/// Where a task made from a `[[link]]` goes: next to the linking task.
pub fn link_context(from: &Task) -> AddContext {
    AddContext {
        project_id: from.project_id.clone(),
        section_id: from.section_id.clone(),
        ..Default::default()
    }
}

/// The display name of a stored attachment.
pub fn file_label(stored: &str) -> &str {
    store::attachment_label(stored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_snap_to_the_chosen_step() {
        // 9:07 lands on 9:00 with 15 minutes, 9:10 with 5 or 10.
        assert_eq!(snap_start(547.0, 15), 540);
        assert_eq!(snap_start(553.0, 15), 555);
        assert_eq!(snap_start(548.0, 5), 550);
        assert_eq!(snap_start(548.0, 10), 550);
        assert_eq!(snap_start(570.0, 60), 600);
        // Never before midnight, and the last step of the day at most.
        assert_eq!(snap_start(-30.0, 15), 0);
        assert_eq!(snap_start(1500.0, 15), 1425);
        assert_eq!(clock(555), "09:15");
        assert_eq!(clock(0), "00:00");
    }

    #[test]
    fn stretching_snaps_the_end_and_keeps_one_step() {
        // From 9:00, an end dragged to 10:20 snaps to 10:15.
        assert_eq!(stretch_to(540, 620.0, 15), 75);
        // Dragged above the start: one step long.
        assert_eq!(stretch_to(540, 500.0, 15), 15);
        // Not past midnight.
        assert_eq!(stretch_to(1380, 1500.0, 30), 60);
    }

    #[test]
    fn weeks_start_on_the_chosen_day() {
        let wed = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        assert_eq!(
            week_start(wed, 1),
            NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
        );
        assert_eq!(
            week_start(wed, 0),
            NaiveDate::from_ymd_opt(2026, 12, 6).unwrap()
        );
        let mon = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        assert_eq!(week_start(mon, 1), mon);
    }
}
