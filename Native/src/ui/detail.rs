//! The task window: title, priority, date, repeat, project and tags, with
//! notes, subtasks, files and comments on one page and the mind map on its own tab.

use super::app::{Action, App, Detail, Tab};
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf};

/// Width of the properties pane on the left of the task window.
const PANE_W: f32 = 264.0;
use super::tasks::{file_label, subtask_context};
use super::theme;
use super::widgets;
use crate::core::model::{Comment, NodeLayout, Task};
use crate::core::{mindmap, ops, parser, recurrence, tasklinks, timer};
use chrono::{Duration, Local};
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Id, Key, Rect, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo,
};

impl App {
    pub(crate) fn detail_modal(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.detail.take() else {
            return;
        };
        let Some(task) = self.data.task(&d.id).cloned() else {
            return;
        };
        let p = self.pal;
        let screen = ctx.content_rect().size();
        let mut keep = true;
        // Leave the title bar free above the dialog, and fill a small window.
        let narrow = self.narrow();
        let margin = if narrow { 12 } else { 18 };
        let outside = if narrow { 16.0 } else { 80.0 };
        let width = (screen.x - outside - margin as f32 * 2.0).clamp(240.0, 980.0);
        let height = (screen.y - super::chrome::TITLEBAR_H * 2.0 - 24.0 - margin as f32 * 2.0)
            .clamp(240.0, 640.0);
        let response = egui::Modal::new(Id::unique("task-detail"))
            .frame(egui::Frame::popup(&ctx.global_style()).inner_margin(egui::Margin::same(margin)))
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.set_height(height);
                ui.spacing_mut().item_spacing.y = 8.0;

                // Title row.
                ui.horizontal(|ui| {
                    if !task.is_note() {
                        let check = widgets::checkbox(
                            ui,
                            &p,
                            task.is_checked,
                            task.priority,
                            &tf!("Complete {title}", title = task.display_title()),
                        );
                        if check.clicked() {
                            self.act(Action::Toggle(task.id.clone(), Some(check.rect.center())));
                        }
                    }
                    let close_width = 64.0;
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut d.title)
                            .font(theme::display(19.0))
                            .desired_width(ui.available_width() - close_width)
                            .frame(egui::Frame::NONE)
                            .hint_text(t("Task name"))
                            .id(Id::unique("detail-title")),
                    );
                    super::a11y::field(&edit, t("Task name"));
                    if edit.gained_focus() {
                        self.checkpoint(t("Edit title"));
                    }
                    if edit.changed() && !d.title.trim().is_empty() {
                        let title = d.title.clone();
                        self.edit_quietly(&task.id, |t| t.title = title);
                    }
                    if widgets::quiet_button(ui, &p, t("Close"))
                        .on_hover_text("Esc")
                        .clicked()
                    {
                        keep = false;
                    }
                });

                ui.add_space(2.0);
                // Wide: the properties sit in a pane on the left. Narrow: they
                // get a tab of their own.
                let pane = width >= 640.0;
                if pane && d.tab == Tab::Properties {
                    d.tab = Tab::Details;
                }
                let footer = 34.0;
                let body_height = (ui.available_height() - footer).max(120.0);
                ui.allocate_ui(vec2(ui.available_width(), body_height), |ui| {
                    ui.set_min_height(body_height);
                    if pane {
                        ui.horizontal_top(|ui| {
                            egui::Frame::new()
                                .fill(p.sidebar)
                                .corner_radius(CornerRadius::same(p.look.radius() + 2))
                                .inner_margin(egui::Margin::same(12))
                                .show(ui, |ui| {
                                    ui.set_width(PANE_W - 24.0);
                                    ui.set_height(body_height - 24.0);
                                    egui::ScrollArea::vertical()
                                        .id_salt("detail-pane")
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_width(PANE_W - 34.0);
                                                self.detail_meta(ui, &mut d, &task);
                                            });
                                        });
                                });
                            ui.add_space(6.0);
                            ui.vertical(|ui| {
                                self.detail_tabs(ui, &mut d, false);
                                self.detail_body(ui, &mut d, &task);
                            });
                        });
                    } else {
                        self.detail_tabs(ui, &mut d, true);
                        self.detail_body(ui, &mut d, &task);
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tf!(
                            "Created {date}",
                            date = task
                                .created_date
                                .with_timezone(&Local)
                                .lformat(t("%-d %b %Y"))
                        ))
                        .font(theme::body(12.0))
                        .color(p.muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(egui::RichText::new(t("Delete")).color(p.accent_text))
                            .clicked()
                        {
                            self.act(Action::AskDelete(vec![task.id.clone()]));
                        }
                        if widgets::quiet_button(ui, &p, t("Duplicate")).clicked() {
                            self.act(Action::Duplicate(task.id.clone()));
                        }
                        if task.cancelled {
                            if widgets::quiet_button(ui, &p, t("Reopen"))
                                .on_hover_text(t("Mark as not done"))
                                .clicked()
                            {
                                self.act(Action::Toggle(task.id.clone(), None));
                            }
                            ui.label(
                                egui::RichText::new(t("Won't do"))
                                    .font(theme::body(12.0))
                                    .color(p.muted),
                            );
                        } else if !task.is_checked
                            && !task.is_note()
                            && widgets::quiet_button(ui, &p, t("Won't do"))
                                .on_hover_text(t(
                                    "Close it without doing it: no karma, not counted as done",
                                ))
                                .clicked()
                        {
                            self.act(Action::Cancel(vec![task.id.clone()]));
                        }
                    });
                });
            });
        super::a11y::dialog(
            &response.response,
            &tf!("Task: {title}", title = task.display_title()),
        );
        if keep && !response.should_close() {
            // Opening a subtask from inside replaces the open task next frame.
            self.detail = Some(d);
        }
    }

    fn detail_tabs(&mut self, ui: &mut Ui, d: &mut Detail, with_properties: bool) {
        let p = self.pal;
        ui.horizontal(|ui| {
            let mut tabs = vec![(Tab::Details, t("Details"))];
            if with_properties {
                tabs.push((Tab::Properties, t("Properties")));
            }
            tabs.push((Tab::MindMap, t("Mind map")));
            for (tab, label) in tabs {
                let active = d.tab == tab;
                let text = egui::RichText::new(label)
                    .font(if active {
                        theme::semi(13.0)
                    } else {
                        theme::body(13.0)
                    })
                    .color(if active { p.accent_text } else { p.muted });
                if ui
                    .add(
                        egui::Button::new(text)
                            .fill(if active {
                                p.accent.gamma_multiply(0.12)
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(Stroke::NONE)
                            .selected(active),
                    )
                    .clicked()
                {
                    d.tab = tab;
                }
            }
        });
    }

    fn detail_body(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        match d.tab {
            Tab::Details => {
                egui::ScrollArea::vertical()
                    .id_salt("detail-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        // Keep the scroll bar off the text.
                        ui.set_width(ui.available_width() - 10.0);
                        self.section_notes(ui, d, task);
                        self.section_links(ui, task);
                        self.section_subtasks(ui, d, task);
                        let full = ui.available_width();
                        self.detail_blockers(ui, d, task, full.min(420.0));
                        self.section_files(ui, task);
                        self.section_comments(ui, d, task);
                        ui.add_space(8.0);
                    });
            }
            Tab::Properties => {
                egui::ScrollArea::vertical()
                    .id_salt("detail-properties")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().min(PANE_W + 60.0));
                        self.detail_meta(ui, d, task);
                    });
            }
            Tab::MindMap => self.tab_mindmap(ui, d, task),
        }
    }

    fn detail_meta(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        let today = self.today();
        let full = ui.available_width();
        ui.spacing_mut().item_spacing.y = 6.0;
        field_label(ui, &p, t("Priority"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let each = (full - 12.0) / 4.0;
            for pr in 1..=4u8 {
                let active = task.priority == pr;
                let colour = p.priority(pr);
                let text = egui::RichText::new(if pr == 4 {
                    t("None").to_string()
                } else {
                    format!("P{pr}")
                })
                .font(theme::mono(12.0))
                .color(if active { colour } else { p.muted });
                let button = egui::Button::new(text)
                    .fill(if active {
                        colour.gamma_multiply(0.16)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(Stroke::new(1.0, if active { colour } else { p.line }))
                    .min_size(vec2(each, 26.0))
                    .selected(active);
                if ui
                    .add(button)
                    .on_hover_text(if pr == 4 {
                        t("No priority").to_string()
                    } else {
                        tf!("Priority {n}", n = pr)
                    })
                    .clicked()
                    && !active
                {
                    self.edit_task(&task.id, "priority", |t| t.priority = pr);
                }
            }
        });
        field_label(ui, &p, t("Date"));
        {
            let label = match task.due_date {
                Some(date) => ops::day_label(date, today),
                None => t("No date").into(),
            };
            let overdue = task.due_date.is_some_and(|x| x < today) && !task.is_checked;
            if ui
                .add(
                    egui::Button::new(egui::RichText::new(label).color(if overdue {
                        p.accent_text
                    } else {
                        p.text
                    }))
                    .min_size(vec2(full, 26.0))
                    .selected(d.picker_open),
                )
                .clicked()
            {
                d.picker_open = !d.picker_open;
            }
        }
        // The picker opens right under the date.
        if d.picker_open {
            self.date_picker_pane(ui, d, task);
        }
        field_label(ui, &p, t("Time"));
        {
            let time = ui.add(
                egui::TextEdit::singleline(&mut d.time_input)
                    .hint_text("9am, 14:30")
                    .desired_width(full)
                    .id(Id::unique("detail-time")),
            );
            super::a11y::field(&time, t("Time"));
            if time.lost_focus() {
                let parsed = if d.time_input.trim().is_empty() {
                    Some(None)
                } else {
                    recurrence::parse_time(&d.time_input).map(Some)
                };
                match parsed {
                    Some(value) if value != task.due_time => {
                        d.time_input = value.clone().unwrap_or_default();
                        self.edit_task(&task.id, "dueTime", |t| {
                            if value.is_some() && t.due_date.is_none() {
                                t.due_date = Some(today);
                            }
                            t.due_time = value;
                        });
                    }
                    Some(_) => {}
                    None => {
                        self.toast(tf!(
                            "\"{text}\" is not a time. Try 9am or 14:30.",
                            text = d.time_input.trim()
                        ));
                        d.time_input = task.due_time.clone().unwrap_or_default();
                    }
                }
            }
        }

        field_label(ui, &p, t("Repeat"));
        ui.horizontal_wrapped(|ui| {
            match task.recurrence_rule.as_ref().filter(|_| task.is_recurring) {
                Some(rule) => {
                    widgets::chip(
                        ui,
                        &recurrence::describe(rule),
                        p.p3,
                        p.p3.gamma_multiply(0.14),
                    );
                    if task.due_date.is_some()
                        && widgets::quiet_button(ui, &p, t("Skip this one"))
                            .on_hover_text(t("Move it to the next date without ticking it off"))
                            .clicked()
                    {
                        let mut skipped = None;
                        self.edit_task(&task.id, "dueDate", |t| skipped = recurrence::skip(t));
                        match skipped {
                            Some(date) => self.toast(tf!(
                                "Skipped. Next: {date}",
                                date = date.lformat(t("%b %-d, %Y"))
                            )),
                            None => self.toast(t("This repeat has no next date.")),
                        }
                    }
                    if widgets::quiet_button(ui, &p, t("Stop repeating")).clicked() {
                        self.edit_task(&task.id, "recurrence", |t| {
                            t.is_recurring = false;
                            t.recurrence_rule = None;
                        });
                    }
                    ui.end_row();
                    let mut fixed = rule.from_due_date;
                    if ui
                        .checkbox(&mut fixed, t("Count from the due date, not from completion"))
                        .on_hover_text(t(
                            "On: a fixed schedule, such as rent on the 1st. Off: the next one comes a set time after you tick it off.",
                        ))
                        .changed()
                    {
                        self.edit_task(&task.id, "recurrence", |t| {
                            if let Some(rule) = t.recurrence_rule.as_mut() {
                                rule.from_due_date = fixed;
                            }
                        });
                    }
                }
                None => {
                    let edit = ui.add(
                        egui::TextEdit::singleline(&mut d.repeat_input)
                            .hint_text(t("every 2 weeks, every 2nd tuesday, every last workday…"))
                            .desired_width(full)
                            .id(Id::unique("detail-repeat")),
                    );
                    super::a11y::field(&edit, t("Repeat"));
                    if edit.lost_focus()
                        && ui.input(|i| i.key_pressed(Key::Enter))
                        && !d.repeat_input.trim().is_empty()
                    {
                        match recurrence::parse_recurrence(&d.repeat_input) {
                            Some(mut rule) => {
                                rule.time = task.due_time.clone();
                                self.edit_task(&task.id, "recurrence", |t| {
                                    t.is_recurring = true;
                                    if t.due_date.is_none() {
                                        t.due_date = Some(recurrence::first_on_or_after(&rule, today));
                                    }
                                    t.recurrence_rule = Some(rule);
                                });
                                d.repeat_input.clear();
                            }
                            None => self.toast(tf!(
                                "\"{text}\" is not a repeat rule. Try \"every 3 days\".",
                                text = d.repeat_input.trim()
                            )),
                        }
                    }
                }
            }
        });
        self.detail_planning(ui, d, task, full);
        field_label(ui, &p, t("Project"));
        {
            let projects: Vec<(Option<String>, String)> =
                std::iter::once((None, t("Inbox").to_string()))
                    .chain(
                        self.data
                            .projects
                            .iter()
                            .map(|pr| (Some(pr.id.clone()), pr.name.clone())),
                    )
                    .collect();
            egui::ComboBox::from_id_salt("detail-project")
                .selected_text(self.data.project_name(task.project_id.as_deref()))
                .width(full)
                .show_ui(ui, |ui| {
                    for (id, name) in projects {
                        if ui.selectable_label(task.project_id == id, name).clicked()
                            && task.project_id != id
                        {
                            self.act(Action::Move(vec![task.id.clone()], id, None));
                        }
                    }
                })
                .response
                .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Project")));
            if let Some(project) = &task.project_id {
                let sections: Vec<(Option<String>, String)> =
                    std::iter::once((None, t("No section").to_string()))
                        .chain(
                            self.data
                                .sections_of(project)
                                .into_iter()
                                .map(|s| (Some(s.id.clone()), s.name.clone())),
                        )
                        .collect();
                if sections.len() > 1 {
                    let current = sections
                        .iter()
                        .find(|s| s.0 == task.section_id)
                        .map(|s| s.1.clone())
                        .unwrap_or_else(|| t("No section").into());
                    field_label(ui, &p, t("Section"));
                    egui::ComboBox::from_id_salt("detail-section")
                        .selected_text(current)
                        .width(full)
                        .show_ui(ui, |ui| {
                            for (id, name) in sections {
                                if ui.selectable_label(task.section_id == id, name).clicked()
                                    && task.section_id != id
                                {
                                    self.act(Action::Move(
                                        vec![task.id.clone()],
                                        task.project_id.clone(),
                                        id,
                                    ));
                                }
                            }
                        })
                        .response
                        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Section")));
                }
            }
        }

        field_label(ui, &p, t("Tags"));
        ui.horizontal_wrapped(|ui| {
            for tag in &task.tags {
                if widgets::chip(ui, &format!("@{tag}  ×"), p.p2, p.p2.gamma_multiply(0.14))
                    .on_hover_text(t("Remove this tag"))
                    .clicked()
                {
                    let tag = tag.clone();
                    self.edit_task(&task.id, "tags", |t| t.tags.retain(|x| *x != tag));
                }
            }
            let edit = ui.add(
                egui::TextEdit::singleline(&mut d.tag_input)
                    .hint_text(t("Add a tag, press Enter"))
                    .desired_width(full)
                    .id(Id::unique("detail-tag")),
            );
            super::a11y::field(&edit, t("Tags"));
            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                let tag = d.tag_input.trim().trim_start_matches('@').replace(' ', "-");
                if !tag.is_empty() && !task.tags.contains(&tag) {
                    self.edit_task(&task.id, "tags", |t| t.tags.push(tag));
                }
                d.tag_input.clear();
                edit.request_focus();
            }
        });
        self.detail_assignee(ui, d, task, full);
    }

    /// Who the task is for: anyone already known, or a new name.
    fn detail_assignee(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task, full: f32) {
        let p = self.pal;
        field_label(ui, &p, t("Assigned to"));
        if let Some(name) = &task.assignee {
            let me = self.data.settings.your_name.trim();
            let text = if !me.is_empty() && name.eq_ignore_ascii_case(me) {
                tf!("{name} (you)  ×", name = name)
            } else {
                format!("{name}  ×")
            };
            if widgets::chip(ui, &text, p.p3, p.p3.gamma_multiply(0.14))
                .on_hover_text(t("Unassign"))
                .clicked()
            {
                self.edit_task(&task.id, "assignee", |t| t.assignee = None);
            }
            return;
        }
        let people = self.data.people();
        ui.horizontal_wrapped(|ui| {
            for name in &people {
                if ui.small_button(name).clicked() {
                    let name = name.clone();
                    self.edit_task(&task.id, "assignee", |t| t.assignee = Some(name));
                }
            }
            let edit = ui.add(
                egui::TextEdit::singleline(&mut d.assignee_input)
                    .hint_text(t("Type a name, press Enter"))
                    .desired_width(if people.is_empty() { full } else { 160.0 })
                    .id(Id::unique("detail-assignee")),
            );
            super::a11y::field(&edit, t("Assigned to"));
            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                let typed = d.assignee_input.trim().trim_start_matches('+').trim();
                if !typed.is_empty() {
                    let name = self.data.member_name(typed);
                    self.edit_task(&task.id, "assignee", |t| t.assignee = Some(name));
                }
                d.assignee_input.clear();
            }
        });
    }

    /// The tasks this one waits on, a search to add one, and the tasks
    /// that wait on this one.
    fn detail_blockers(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task, full: f32) {
        let p = self.pal;
        field_label(ui, &p, t("Blocked by"));
        let mut open: Option<String> = None;
        let mut remove: Option<String> = None;
        let mut add: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            for id in &task.blocked_by {
                let Some(b) = self.data.task(id) else {
                    continue;
                };
                let colour = if b.is_checked { p.muted } else { p.p2 };
                let chip = widgets::chip(
                    ui,
                    &format!(
                        "{}{}",
                        if b.is_checked { "✓ " } else { "" },
                        b.display_title()
                    ),
                    colour,
                    colour.gamma_multiply(0.14),
                )
                .on_hover_text(t("Open"));
                if chip.clicked() {
                    open = Some(id.clone());
                }
                if ui
                    .small_button("×")
                    .on_hover_text(t("It no longer waits on this task"))
                    .clicked()
                {
                    remove = Some(id.clone());
                }
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut d.blocker_input)
                .hint_text(t("Search a task it waits on"))
                .desired_width(full)
                .id(Id::unique("detail-blocker")),
        );
        if !d.blocker_input.trim().is_empty() {
            let found: Vec<(String, String)> = self
                .data
                .blocker_candidates(&task.id, &d.blocker_input, 6)
                .into_iter()
                .map(|t| (t.id.clone(), t.display_title().to_string()))
                .collect();
            if found.is_empty() {
                ui.label(
                    egui::RichText::new(t("No open task matches."))
                        .font(theme::body(12.0))
                        .color(p.muted),
                );
            }
            for (id, title) in found {
                if ui
                    .add(egui::Button::new(title).min_size(vec2(full, 22.0)))
                    .clicked()
                {
                    add = Some(id);
                }
            }
        }
        let waiting: Vec<(String, String)> = self
            .data
            .blocking(&task.id)
            .into_iter()
            .map(|t| (t.id.clone(), t.display_title().to_string()))
            .collect();
        if !waiting.is_empty() {
            field_label(ui, &p, t("Blocks"));
            ui.horizontal_wrapped(|ui| {
                for (id, title) in waiting {
                    if widgets::chip(ui, &title, p.p3, p.p3.gamma_multiply(0.14))
                        .on_hover_text(t("Open"))
                        .clicked()
                    {
                        open = Some(id);
                    }
                }
            });
        }
        if let Some(blocker) = add {
            self.checkpoint(&tf!("Edit {field}", field = "blockedBy"));
            if self.data.add_blocker(&task.id, &blocker) {
                self.touch();
            }
            d.blocker_input.clear();
        }
        if let Some(blocker) = remove {
            self.checkpoint(&tf!("Edit {field}", field = "blockedBy"));
            if self.data.remove_blocker(&task.id, &blocker) {
                self.touch();
            }
        }
        if let Some(id) = open {
            self.act(Action::Open(id));
        }
    }

    /// Deadline, duration, reminders and Someday.
    fn detail_planning(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task, full: f32) {
        let p = self.pal;
        let today = self.today();
        field_label(ui, &p, t("Deadline"));
        ui.horizontal_wrapped(|ui| {
            if let Some(deadline) = task.deadline {
                let late = deadline < today && !task.is_checked;
                widgets::chip(
                    ui,
                    &format!("{}  ×", ops::day_label(deadline, today)),
                    if late { p.accent_text } else { p.p2 },
                    p.p2.gamma_multiply(0.14),
                )
                .on_hover_text(t("Remove the deadline"))
                .clicked()
                .then(|| self.edit_task(&task.id, "deadline", |t| t.deadline = None));
            } else {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut d.deadline_input)
                        .hint_text("friday, 20.12., in 2 weeks")
                        .desired_width(full)
                        .id(Id::unique("detail-deadline")),
                );
                super::a11y::field(&edit, t("Deadline"));
                if edit.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && !d.deadline_input.trim().is_empty()
                {
                    match crate::core::parser::find_date(d.deadline_input.trim(), today) {
                        Some((_, date)) => {
                            self.edit_task(&task.id, "deadline", |t| t.deadline = Some(date));
                            d.deadline_input.clear();
                        }
                        None => self.toast(tf!(
                            "\"{text}\" is not a date. Try \"friday\" or \"20.12.\".",
                            text = d.deadline_input.trim()
                        )),
                    }
                }
            }
        });
        field_label(ui, &p, t("Starts"));
        ui.horizontal_wrapped(|ui| {
            if let Some(start) = task.start_date {
                widgets::chip(
                    ui,
                    &format!("{}  ×", ops::day_label(start, today)),
                    p.p3,
                    p.p3.gamma_multiply(0.14),
                )
                .on_hover_text(t("Remove the start date"))
                .clicked()
                .then(|| self.edit_task(&task.id, "startDate", |t| t.start_date = None));
            } else {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut d.start_input)
                        .hint_text(t("Hidden from the lists until then"))
                        .desired_width(full)
                        .id(Id::unique("detail-start")),
                );
                super::a11y::field(&edit, t("Starts"));
                if edit.lost_focus()
                    && ui.input(|i| i.key_pressed(Key::Enter))
                    && !d.start_input.trim().is_empty()
                {
                    match crate::core::parser::find_date(d.start_input.trim(), today) {
                        Some((_, date)) => {
                            self.edit_task(&task.id, "startDate", |t| t.start_date = Some(date));
                            d.start_input.clear();
                        }
                        None => self.toast(tf!(
                            "\"{text}\" is not a date. Try \"friday\" or \"20.12.\".",
                            text = d.start_input.trim()
                        )),
                    }
                }
            }
        });
        field_label(ui, &p, t("Duration"));
        // The timeline changes the duration too: show the saved one unless
        // the field is being typed in.
        let duration_id = Id::unique("detail-duration");
        if !ui.memory(|m| m.has_focus(duration_id)) {
            let saved = task
                .duration
                .map(crate::core::parser::format_duration)
                .unwrap_or_default();
            if d.duration_input != saved {
                d.duration_input = saved;
            }
        }
        let edit = ui.add(
            egui::TextEdit::singleline(&mut d.duration_input)
                .hint_text("45m, 1h 30m, 3d")
                .desired_width(full)
                .id(duration_id),
        );
        super::a11y::field(&edit, t("Duration"));
        if edit.lost_focus() {
            let typed = d.duration_input.trim().to_string();
            let value = if typed.is_empty() {
                Some(None)
            } else {
                crate::core::parser::parse_duration(&typed).map(Some)
            };
            match value {
                Some(value) if value != task.duration => {
                    self.edit_task(&task.id, "duration", |t| t.duration = value);
                    d.duration_input = value
                        .map(crate::core::parser::format_duration)
                        .unwrap_or_default();
                }
                Some(_) => {}
                None => {
                    self.toast(tf!(
                        "\"{text}\" is not a length. Try 45m or 1h 30m.",
                        text = typed
                    ));
                    d.duration_input = task
                        .duration
                        .map(crate::core::parser::format_duration)
                        .unwrap_or_default();
                }
            }
        }
        if let Some((from, to)) = super::planning::timeline_span(task).filter(|(f, t)| t > f) {
            ui.label(
                egui::RichText::new(tf!(
                    "On the timeline: {from} – {to}, {days} days",
                    from = from.lformat(t("%a %-d %b")),
                    to = to.lformat(t("%a %-d %b")),
                    days = (to - from).num_days() + 1
                ))
                .color(p.muted)
                .size(12.0),
            );
        }
        field_label(ui, &p, t("Reminders"));
        ui.horizontal_wrapped(|ui| {
            let base = if task.due_time.is_some() {
                None
            } else if self.data.settings.default_reminder_time.trim().is_empty() {
                Some(t(t(
                    "Set a time, or a default reminder time in Settings, for reminders.",
                )))
            } else {
                Some(t("Reminds before the default reminder time from Settings."))
            };
            for (i, before) in task.reminders.iter().enumerate() {
                if widgets::chip(
                    ui,
                    &format!("{}  ×", ops::describe_reminder(*before)),
                    p.p3,
                    p.p3.gamma_multiply(0.14),
                )
                .on_hover_text(t("Remove this reminder"))
                .clicked()
                {
                    self.edit_task(&task.id, "reminders", |t| {
                        if i < t.reminders.len() {
                            t.reminders.remove(i);
                        }
                    });
                }
            }
            if task.reminders.is_empty() && task.due_date.is_some() {
                ui.label(
                    egui::RichText::new(t("At the due time"))
                        .font(theme::body(12.5))
                        .color(p.muted),
                );
            }
            let edit = ui.add(
                egui::TextEdit::singleline(&mut d.reminder_input)
                    .hint_text(t("Add: 10m, 1h, 1d before"))
                    .desired_width(full)
                    .id(Id::unique("detail-reminder")),
            );
            super::a11y::field(&edit, t("Reminders"));
            if edit.lost_focus()
                && ui.input(|i| i.key_pressed(Key::Enter))
                && !d.reminder_input.trim().is_empty()
            {
                match ops::parse_reminder(&d.reminder_input) {
                    Some(before) => {
                        self.edit_task(&task.id, "reminders", |t| {
                            if t.reminders.is_empty() && before != 0 {
                                t.reminders.push(0);
                            }
                            if !t.reminders.contains(&before) {
                                t.reminders.push(before);
                                t.reminders.sort_unstable_by(|a, b| b.cmp(a));
                            }
                        });
                        d.reminder_input.clear();
                    }
                    None => self.toast(tf!(
                        "\"{text}\" is not a reminder. Try 10m, 2h or 1d.",
                        text = d.reminder_input.trim()
                    )),
                }
            }
            if let Some(note) = base {
                if task.due_date.is_some() {
                    ui.label(
                        egui::RichText::new(note)
                            .font(theme::body(11.5))
                            .color(p.muted),
                    );
                }
            }
        });
        field_label(ui, &p, t("Location"));
        self.location_field(ui, task, full);
        let mut someday = task.someday;
        if ui
            .checkbox(&mut someday, t("Someday"))
            .on_hover_text(t("Park it in the Someday list, out of the Inbox"))
            .changed()
        {
            self.edit_task(&task.id, "someday", |t| t.someday = someday);
        }
        self.time_spent_field(ui, d, task, full);
    }

    /// Quick dates, a typed date and a month calendar, stacked to fit the pane.
    fn date_picker_pane(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        let today = self.today();
        if d.picker_open {
            egui::Frame::new()
                .fill(p.bg)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (label, date) in [
                                (t("Today"), Some(today)),
                                (t("Tomorrow"), Some(today + Duration::days(1))),
                                (t("Next week"), Some(today + Duration::days(7))),
                                (t("No date"), None),
                            ] {
                                if ui.button(label).clicked() {
                                    self.edit_task(&task.id, "dueDate", |t| t.due_date = date);
                                    d.picker_open = false;
                                }
                            }
                            let typed = ui.add(
                                egui::TextEdit::singleline(&mut d.due_input)
                                    .hint_text("friday, 12.12., in 3 days")
                                    .desired_width(f32::INFINITY),
                            );
                            if typed.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                match parser::find_date(&d.due_input, today) {
                                    Some((_, date)) => {
                                        self.edit_task(&task.id, "dueDate", |t| {
                                            t.due_date = Some(date)
                                        });
                                        d.due_input.clear();
                                        d.picker_open = false;
                                    }
                                    None => self.toast(tf!(
                                        "\"{text}\" is not a date Dolisty can read.",
                                        text = d.due_input.trim()
                                    )),
                                }
                            }
                        });
                        ui.add_space(6.0);
                        {
                            if let Some(date) = widgets::date_picker(
                                ui,
                                &p,
                                &mut d.month,
                                task.due_date,
                                today,
                                self.data.settings.first_day_of_week,
                            ) {
                                self.edit_task(&task.id, "dueDate", |t| t.due_date = Some(date));
                                d.picker_open = false;
                            }
                        }
                    });
                });
        }
    }

    fn section_notes(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        section_heading(ui, &p, t("Notes"), None, |ui| {
            if d.preview {
                if widgets::quiet_button(ui, &p, t("Edit")).clicked() {
                    d.preview = false;
                    d.focus_notes = true;
                }
            } else if !d.notes.trim().is_empty()
                && widgets::quiet_button(ui, &p, t("Done")).clicked()
            {
                d.preview = true;
            }
        });
        if d.preview && !d.notes.trim().is_empty() {
            // Read the notes as formatted text; a click switches to editing.
            // A click on a link opens it instead.
            let frame = egui::Frame::new()
                .fill(p.sidebar)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    widgets::markdown(ui, &p, &d.notes)
                });
            let link = frame.inner;
            let open = ui
                .interact(
                    frame.response.rect,
                    Id::unique("notes-preview"),
                    Sense::click(),
                )
                .on_hover_cursor(if link.is_some() {
                    egui::CursorIcon::PointingHand
                } else {
                    egui::CursorIcon::Text
                });
            open.widget_info(|| WidgetInfo::labeled(Role::Button, true, t("Edit notes")));
            if open.clicked() {
                if let Some(url) = link {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                } else {
                    d.preview = false;
                    d.focus_notes = true;
                }
            }
            return;
        }
        let edit = ui.add(
            egui::TextEdit::multiline(&mut d.notes)
                .desired_width(f32::INFINITY)
                .desired_rows(4)
                .hint_text(t(t(
                    "Add notes. Markdown works: # heading, - list, **bold**, `code`",
                )))
                .id(Id::unique("detail-notes")),
        );
        super::a11y::field(&edit, t("Notes"));
        if std::mem::take(&mut d.focus_notes) {
            edit.request_focus();
        }
        if edit.gained_focus() {
            self.checkpoint(t("Edit notes"));
        }
        if edit.changed() {
            let notes = d.notes.clone();
            self.edit_quietly(&task.id, |t| t.notes = notes);
        }
        // Typing `[[` offers the titles of other tasks to link to.
        let mut picked = None;
        if let Some(typed) = tasklinks::open_link(&d.notes).filter(|_| edit.has_focus()) {
            let found = self.data.link_suggestions(typed, &task.id, 6);
            if !found.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(t("Link to"))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                    for title in found {
                        if widgets::chip(ui, &title, p.p3, p.p3.gamma_multiply(0.14)).clicked() {
                            picked = Some(title);
                        }
                    }
                });
            }
        }
        if let Some(title) = picked {
            if let Some(start) = d.notes.rfind("[[") {
                d.notes.truncate(start + 2);
                d.notes.push_str(&title);
                d.notes.push_str("]]");
                let notes = d.notes.clone();
                self.edit_quietly(&task.id, |t| t.notes = notes);
                d.focus_notes = true;
            }
        } else if edit.lost_focus() && !d.notes.trim().is_empty() {
            d.preview = true;
        }
    }

    /// The tasks this one links to with `[[Title]]`, and those linking here.
    fn section_links(&mut self, ui: &mut Ui, task: &Task) {
        let p = self.pal;
        let links = self.data.links_of(&task.id);
        let back: Vec<(String, String, bool)> = self
            .data
            .backlinks(&task.id)
            .into_iter()
            .map(|t| (t.id.clone(), t.display_title().to_string(), t.is_checked))
            .collect();
        if links.is_empty() && back.is_empty() {
            return;
        }
        let link_row = |ui: &mut Ui, title: &str, done: bool, missing: bool| {
            let colour = if missing { p.muted } else { p.accent_text };
            let mut text = egui::RichText::new(title)
                .font(theme::body(13.0))
                .color(colour);
            if done {
                text = text.strikethrough();
            }
            ui.add(egui::Label::new(text).sense(Sense::click()))
                .on_hover_cursor(egui::CursorIcon::PointingHand)
        };
        if !links.is_empty() {
            section_heading(ui, &p, t("Links"), Some(&links.len().to_string()), |_| {});
            for link in links {
                ui.horizontal(
                    |ui| match link.id.as_deref().and_then(|id| self.data.task(id)) {
                        Some(target) => {
                            let (id, done) = (target.id.clone(), target.is_checked);
                            if link_row(ui, &link.title, done, false)
                                .on_hover_text(t("Open this task"))
                                .clicked()
                            {
                                self.act(Action::Open(id));
                            }
                        }
                        None => {
                            link_row(ui, &link.title, false, true)
                                .on_hover_text(t("No task has this title"));
                            if widgets::quiet_button(ui, &p, t("Create")).clicked() {
                                let ctx = super::tasks::link_context(task);
                                self.act(Action::Add(link.title.clone(), ctx));
                            }
                        }
                    },
                );
            }
        }
        if !back.is_empty() {
            section_heading(
                ui,
                &p,
                t("Linked from"),
                Some(&back.len().to_string()),
                |_| {},
            );
            for (id, title, done) in back {
                if link_row(ui, &title, done, false)
                    .on_hover_text(t("Open this task"))
                    .clicked()
                {
                    self.act(Action::Open(id));
                }
            }
        }
    }

    /// Time spent on the task next to its estimate, a start/stop timer and
    /// a field to log time by hand.
    fn time_spent_field(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task, full: f32) {
        let p = self.pal;
        let now = chrono::Utc::now();
        field_label(ui, &p, t("Time spent"));
        ui.horizontal_wrapped(|ui| {
            let spent = self
                .data
                .spent_label(task, now)
                .unwrap_or_else(|| t("None yet").to_string());
            let over = self.data.over_estimate(task, now);
            ui.label(
                egui::RichText::new(spent)
                    .font(theme::body(13.0))
                    .color(if over { p.accent_text } else { p.text }),
            );
            if let Some(seconds) = timer::running_seconds(task, now) {
                ui.label(
                    egui::RichText::new(timer::clock(seconds))
                        .font(theme::semi(13.0))
                        .color(p.accent_text),
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs(1));
                if ui.button(t("Stop timer")).clicked() {
                    self.act(Action::StopTimer(task.id.clone()));
                }
            } else if !task.is_checked && ui.button(t("Start timer")).clicked() {
                self.act(Action::StartTimer(task.id.clone()));
            }
        });
        let edit = ui.add(
            egui::TextEdit::singleline(&mut d.spent_input)
                .hint_text(t("Log time: 15m, 1h 30m"))
                .desired_width(full)
                .id(Id::unique("detail-spent")),
        );
        super::a11y::field(&edit, t("Log time"));
        if edit.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && !d.spent_input.trim().is_empty()
        {
            let typed = d
                .spent_input
                .trim()
                .trim_start_matches('+')
                .trim()
                .to_string();
            match parser::parse_duration(&typed) {
                Some(minutes) => {
                    self.change(t("Log time"), |data| data.add_time_spent(&task.id, minutes));
                    d.spent_input.clear();
                }
                None => self.toast(tf!(
                    "\"{text}\" is not a length. Try 45m or 1h 30m.",
                    text = typed
                )),
            }
        }
        if task.time_spent > 0
            && widgets::quiet_button(ui, &p, t("Clear logged time"))
                .on_hover_text(t("Focus sessions for this task still count"))
                .clicked()
        {
            self.change(t("Log time"), |data| data.set_time_spent(&task.id, 0));
        }
    }

    fn section_subtasks(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        let children = self.data.children(&task.id);
        let total = children.len();
        let done = children.iter().filter(|c| c.is_checked).count();
        let children: Vec<String> = children.into_iter().map(|c| c.id.clone()).collect();
        let count = (total > 0).then(|| format!("{done}/{total}"));
        section_heading(ui, &p, t("Subtasks"), count.as_deref(), |_| {});
        if total > 0 {
            let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
            ui.painter().rect_filled(bar, 2.0, p.line);
            let mut fill = bar;
            fill.set_width(bar.width() * done as f32 / total as f32);
            ui.painter().rect_filled(fill, 2.0, p.accent);
        }
        let mut rows = Vec::new();
        let before = std::mem::replace(&mut self.completed_override, true);
        for child in &children {
            self.rows_under_public(child, &mut rows);
        }
        self.completed_override = before;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for row in &rows {
                self.task_row(ui, row, false);
            }
        });
        if let Some(text) = super::app::pasted_outline(ui.ctx(), Id::unique("detail-subtask")) {
            self.act(Action::AddOutline(text, subtask_context(&task.id)));
        }
        let edit = ui.add(
            egui::TextEdit::singleline(&mut d.sub_input)
                .hint_text(t("+ Add a subtask, press Enter"))
                .desired_width(f32::INFINITY)
                .id(Id::unique("detail-subtask")),
        );
        super::a11y::field(&edit, t("+ Add a subtask, press Enter"));
        if edit.lost_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && !d.sub_input.trim().is_empty()
        {
            self.act(Action::Add(
                std::mem::take(&mut d.sub_input),
                subtask_context(&task.id),
            ));
            edit.request_focus();
        }
    }

    fn section_files(&mut self, ui: &mut Ui, task: &Task) {
        let p = self.pal;
        let count = (!task.attachments.is_empty()).then(|| task.attachments.len().to_string());
        let mut attach = false;
        section_heading(ui, &p, t("Files"), count.as_deref(), |ui| {
            attach = widgets::quiet_button(ui, &p, t("Attach a file…")).clicked();
        });
        #[cfg(target_arch = "wasm32")]
        if attach {
            if self.store.is_some() {
                crate::web::pick_files(crate::web::Purpose::Attach(task.id.clone()), "", false);
            } else {
                self.toast("Files cannot be attached in demo mode.");
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if attach {
            match (&self.store, crate::freeze::file_dialog().pick_file()) {
                (Some(store), Some(path)) => match store.attach(&path) {
                    Ok(stored) => self.attached(&task.id, stored),
                    Err(e) => self.toast(tf!(
                        "Could not attach {path}: {error}",
                        path = path.display(),
                        error = e
                    )),
                },
                (None, Some(_)) => self.toast(t("Files cannot be attached in demo mode.")),
                _ => {}
            }
        }
        if task.attachments.is_empty() {
            ui.label(
                egui::RichText::new(if crate::WEB {
                    t("No files. Attached files are kept in this browser, up to a few megabytes in all.")
                } else {
                    t("No files. Attached files are copied into Dolisty's data folder.")
                })
                .font(theme::body(12.5))
                .color(p.muted),
            );
        }
        for stored in &task.attachments {
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::quiet_button(ui, &p, t("Remove")).clicked() {
                        // A duplicated task may still have the file.
                        let elsewhere = self
                            .data
                            .tasks
                            .iter()
                            .any(|t| t.id != task.id && t.attachments.contains(stored));
                        if let (Some(store), false) = (&self.store, elsewhere) {
                            store.remove_attachment(stored);
                        }
                        self.forget_preview(stored);
                        let stored = stored.clone();
                        self.edit_task(&task.id, "attachments", |t| {
                            t.attachments.retain(|a| *a != stored)
                        });
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    if widgets::quiet_button(ui, &p, t("Save as…")).clicked() {
                        self.save_attachment(stored);
                    }
                    if ui
                        .button(if crate::WEB { t("Download") } else { t("Open") })
                        .clicked()
                    {
                        self.open_attachment(stored);
                    }
                    // The name takes the room the buttons leave.
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(file_label(stored)).truncate());
                    });
                });
            });
            self.attachment_progress(ui, stored);
            self.attachment_preview(ui, stored);
        }
    }

    fn section_comments(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        let count = (!task.comments.is_empty()).then(|| task.comments.len().to_string());
        let searchable = task.comments.len() >= 2;
        section_heading(ui, &p, t("Comments"), count.as_deref(), |ui| {
            if searchable {
                ui.add(
                    egui::TextEdit::singleline(&mut d.comment_search)
                        .hint_text(t("Search comments"))
                        .desired_width(180.0)
                        .id(Id::unique("detail-comment-search")),
                );
            }
        });
        let needle = d.comment_search.trim().to_lowercase();
        let shown: Vec<&Comment> = task
            .comments
            .iter()
            .filter(|c| !searchable || needle.is_empty() || c.text.to_lowercase().contains(&needle))
            .collect();
        if shown.is_empty() && !task.comments.is_empty() {
            ui.label(
                egui::RichText::new(tf!(
                    "No comments with \"{text}\".",
                    text = d.comment_search.trim()
                ))
                .font(theme::body(12.5))
                .color(p.muted),
            );
        }
        for comment in shown {
            egui::Frame::new()
                .fill(p.sidebar)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if !comment.author.is_empty() && comment.author != "User" {
                            ui.label(
                                egui::RichText::new(&comment.author)
                                    .font(theme::body(11.5))
                                    .strong()
                                    .color(p.text),
                            );
                        }
                        ui.label(
                            egui::RichText::new(
                                comment
                                    .created_at
                                    .with_timezone(&Local)
                                    .lformat(t("%-d %b %Y, %H:%M"))
                                    .to_string(),
                            )
                            .font(theme::body(11.5))
                            .color(p.muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::quiet_button(ui, &p, t("Delete")).clicked() {
                                let id = comment.id.clone();
                                self.edit_task(&task.id, "comments", |t| {
                                    t.comments.retain(|c| c.id != id)
                                });
                            }
                        });
                    });
                    ui.label(&comment.text);
                });
        }
        ui.horizontal(|ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut d.comment_input)
                    .hint_text(t("Write a comment"))
                    .desired_width(ui.available_width() - 100.0)
                    .id(Id::unique("detail-comment")),
            );
            super::a11y::field(&edit, t("Write a comment"));
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if (widgets::primary_button(ui, &p, t("Comment")).clicked() || enter)
                && !d.comment_input.trim().is_empty()
            {
                let name = self.data.settings.your_name.trim();
                let comment = Comment {
                    text: std::mem::take(&mut d.comment_input).trim().to_string(),
                    author: if name.is_empty() {
                        "User".into()
                    } else {
                        name.to_string()
                    },
                    ..Comment::default()
                };
                self.edit_task(&task.id, "comments", |t| t.comments.push(comment));
            }
        });
    }

    fn tab_mindmap(&mut self, ui: &mut Ui, d: &mut Detail, task: &Task) {
        let p = self.pal;
        let subtasks: Vec<(String, String)> = self
            .data
            .children(&task.id)
            .into_iter()
            .map(|c| (c.id.clone(), c.display_title().to_string()))
            .collect();
        let mut layout: NodeLayout =
            mindmap::sync(task.node_layout.clone(), task.display_title(), &subtasks);
        let before = layout.clone();
        let mut structural = false;

        ui.horizontal(|ui| {
            if ui.button(t("+ Node")).clicked() {
                let id = mindmap::add_free(
                    &mut layout,
                    -d.pan.x / d.zoom - 95.0,
                    -d.pan.y / d.zoom + 90.0,
                );
                d.node = Some(id);
                structural = true;
            }
            let selected = d
                .node
                .as_ref()
                .and_then(|id| layout.nodes.iter().find(|n| n.id == *id))
                .cloned();
            if let Some(node) = &selected {
                if ui
                    .add(
                        egui::Button::new(if d.link_from.is_some() {
                            t("Click a node to link…")
                        } else {
                            t("Link to…")
                        })
                        .selected(d.link_from.is_some()),
                    )
                    .clicked()
                {
                    d.link_from = if d.link_from.is_some() {
                        None
                    } else {
                        Some(node.id.clone())
                    };
                }
                if ui
                    .button(t("Unlink"))
                    .on_hover_text(t("Remove this node's links"))
                    .clicked()
                {
                    layout
                        .connections
                        .retain(|c| c.from_id != node.id && c.to_id != node.id);
                    structural = true;
                }
                if !node.is_main
                    && node.sub_task_id.is_none()
                    && ui.button(t("Delete node")).clicked()
                {
                    mindmap::remove(&mut layout, &node.id);
                    d.node = None;
                    structural = true;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(t("Reset view")).clicked() {
                    d.pan = egui::Vec2::ZERO;
                    d.zoom = 1.0;
                }
                if ui.button("+").on_hover_text(t("Zoom in")).clicked() {
                    d.zoom = (d.zoom * 1.2).min(2.5);
                }
                if ui.button("−").on_hover_text(t("Zoom out")).clicked() {
                    d.zoom = (d.zoom / 1.2).max(0.4);
                }
            });
        });
        // A free node's text is edited here; the others follow their task.
        if let Some(node) = d.node.as_ref().and_then(|id| {
            layout
                .nodes
                .iter_mut()
                .find(|n| n.id == *id && !n.is_main && n.sub_task_id.is_none())
        }) {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut node.title)
                        .desired_width(180.0)
                        .hint_text(t("Node title")),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut node.content)
                        .desired_width(ui.available_width())
                        .hint_text(t("Details")),
                );
            });
        }

        let (rect, canvas) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            CornerRadius::same(8),
            p.sidebar,
            p.line_stroke(),
            StrokeKind::Inside,
        );
        if canvas.dragged() {
            d.pan += canvas.drag_delta();
        }
        if canvas.hovered() {
            let zoom = ui.input(|i| i.zoom_delta());
            if zoom != 1.0 {
                d.zoom = (d.zoom * zoom).clamp(0.4, 2.5);
            }
        }
        let origin = rect.center() + d.pan;
        let zoom = d.zoom;
        let to_screen = |x: f32, y: f32| pos2(origin.x + x * zoom, origin.y + y * zoom);
        if canvas.double_clicked() {
            if let Some(pos) = canvas.interact_pointer_pos() {
                let id = mindmap::add_free(
                    &mut layout,
                    (pos.x - origin.x) / zoom - mindmap::NODE_W / 2.0,
                    (pos.y - origin.y) / zoom - mindmap::NODE_H / 2.0,
                );
                d.node = Some(id);
                structural = true;
            }
        } else if canvas.clicked() {
            d.node = None;
            d.link_from = None;
        }

        let rect_of = |n: &crate::core::model::NodeData| {
            Rect::from_min_size(to_screen(n.x, n.y), vec2(n.width, n.height) * zoom)
        };
        for c in &layout.connections {
            let (Some(a), Some(b)) = (
                layout.nodes.iter().find(|n| n.id == c.from_id),
                layout.nodes.iter().find(|n| n.id == c.to_id),
            ) else {
                continue;
            };
            let (a, b) = (rect_of(a).center(), rect_of(b).center());
            let bend = vec2((b.x - a.x) * 0.5, 0.0);
            painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                [a, a + bend, b - bend, b],
                false,
                Color32::TRANSPARENT,
                Stroke::new(1.6 * zoom.max(0.7), p.muted),
            ));
        }
        let mut link: Option<(String, String)> = None;
        for node in &mut layout.nodes {
            let r = rect_of(node);
            let response = ui.interact(
                r.intersect(rect),
                Id::unique(("mind-node", &node.id)),
                Sense::click_and_drag(),
            );
            let label = tf!("Node {title}", title = node.title);
            response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
            if response.dragged() {
                let delta = response.drag_delta() / zoom;
                node.x += delta.x;
                node.y += delta.y;
            }
            if response.clicked() {
                match d.link_from.take() {
                    Some(from) if from != node.id => link = Some((from, node.id.clone())),
                    _ => d.node = Some(node.id.clone()),
                }
            }
            let selected = d.node.as_deref() == Some(node.id.as_str());
            let (fill, edge) = if node.is_main {
                (p.accent, p.accent)
            } else if node.sub_task_id.is_some() {
                (p.bg, p.p3)
            } else {
                (p.bg, p.muted)
            };
            painter.rect(
                r,
                CornerRadius::same((10.0 * zoom) as u8),
                fill,
                Stroke::new(
                    if selected { 2.5 } else { 1.2 },
                    if selected { p.text } else { edge },
                ),
                StrokeKind::Inside,
            );
            let text_colour = if node.is_main { p.on_accent } else { p.text };
            let size = (13.0 * zoom).clamp(8.0, 22.0);
            let has_second = node.sub_task_id.is_some() || !node.content.is_empty();
            let title = widgets::fit(
                &painter,
                &node.title,
                if node.is_main {
                    theme::semi(size)
                } else {
                    theme::body(size)
                },
                text_colour,
                r.width() - 16.0 * zoom,
                false,
            );
            painter.galley(
                pos2(
                    r.left() + 8.0 * zoom,
                    r.center().y - title.size().y / 2.0 - if has_second { 7.0 * zoom } else { 0.0 },
                ),
                title,
                text_colour,
            );
            if has_second {
                let (text, colour) = if node.sub_task_id.is_some() {
                    ("SUB".to_string(), p.p3)
                } else {
                    (node.content.clone(), p.muted)
                };
                let second = widgets::fit(
                    &painter,
                    &text,
                    if node.sub_task_id.is_some() {
                        theme::mono(size * 0.72)
                    } else {
                        theme::body(size * 0.85)
                    },
                    colour,
                    r.width() - 16.0 * zoom,
                    false,
                );
                painter.galley(
                    pos2(r.left() + 8.0 * zoom, r.center().y + 3.0 * zoom),
                    second,
                    colour,
                );
            }
        }
        if let Some((from, to)) = link {
            if mindmap::connect(&mut layout, &from, &to) {
                structural = true;
            } else {
                self.toast(t("Those two nodes are already linked."));
            }
        }
        painter.text(
            rect.left_bottom() + vec2(10.0, -8.0),
            Align2::LEFT_BOTTOM,
            t("Drag to move. Double-click empty space to add a node. Ctrl+scroll to zoom."),
            theme::body(11.0),
            p.muted,
        );

        if layout != before || task.node_layout.is_none() {
            if structural {
                self.checkpoint(t("Edit mind map"));
            }
            self.edit_quietly(&task.id, |t| t.node_layout = Some(layout));
        }
    }
}

/// A small label above a field in the properties pane.
fn field_label(ui: &mut Ui, p: &theme::Pal, text: &str) {
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(text)
            .font(theme::semi(11.5))
            .color(p.muted),
    );
}

/// A section title on the task page, with its count and actions on the right.
fn section_heading(
    ui: &mut Ui,
    p: &theme::Pal,
    title: &str,
    count: Option<&str>,
    actions: impl FnOnce(&mut Ui),
) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .font(theme::semi(13.5))
                .color(p.text),
        );
        if let Some(count) = count {
            ui.label(
                egui::RichText::new(count)
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), actions);
    });
}
