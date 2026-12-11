//! Planning views and helpers: the Eisenhower matrix, the timeline, "Plan
//! my day", the saved filter editor, and the actions behind them.

use super::app::{Action, App, Dialog, Mode, Page, TaskDrag};
use super::theme;
use super::widgets;
use crate::core::filter;
use crate::core::model::{SavedFilter, Task};
use crate::core::ops::{self, View};
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf, tn};
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Sense, Stroke, StrokeKind, Ui,
};

/// A task as a bar on the timeline.
struct TimelineRow {
    id: String,
    title: String,
    project: String,
    /// The project's colour, for the project's heading.
    colour: Color32,
    /// The bar's colour: the project's or the priority's, as switched.
    bar: Color32,
    from: NaiveDate,
    to: NaiveDate,
    has_deadline: bool,
}

/// What dragging a timeline bar does.
#[derive(Clone, Copy, PartialEq, Debug)]
enum BarDrag {
    Move,
    Start,
    End,
}

/// The days a task covers on the timeline: from its date (or deadline) to
/// its deadline, or as many days as its duration runs.
pub fn timeline_span(t: &Task) -> Option<(NaiveDate, NaiveDate)> {
    let from = t.due_date.or(t.deadline)?;
    let mut to = t.deadline.unwrap_or(from).max(from);
    if let Some(minutes) = t.duration {
        to = to.max(from + Duration::days(((minutes as i64) - 1).max(0) / 1440));
    }
    Some((from, to))
}

/// Sets the duration so the bar ends on `to`, keeping a short duration
/// (an hour's work) when the bar is one day and nothing needs stretching.
fn fit_duration(t: &mut Task, to: NaiveDate) {
    let Some(from) = t.due_date.or(t.deadline) else {
        return;
    };
    let days = (to - from).num_days().max(0) + 1;
    let by_deadline = t.deadline.unwrap_or(from).max(from);
    let minutes = t.duration.unwrap_or(0) as i64;
    if by_deadline == to {
        if minutes > 1440 && minutes > days * 1440 {
            t.duration = Some((days * 1440) as u32);
        }
    } else if days == 1 {
        if minutes > 1440 {
            t.duration = Some(1440);
        }
    } else {
        t.duration = Some((days * 1440) as u32);
    }
}

/// Drags the start of a timeline bar by `days`; the end stays put.
pub fn resize_start(t: &mut Task, days: i64) {
    let Some((from, to)) = timeline_span(t) else {
        return;
    };
    let new_from = (from + Duration::days(days)).min(to);
    t.due_date = Some(new_from);
    fit_duration(t, to);
}

/// Drags the end of a timeline bar by `days`; the start stays put. A task
/// with a date and a later deadline moves its deadline, any other task
/// gets a duration of that many days.
pub fn resize_end(t: &mut Task, days: i64) {
    let Some((from, to)) = timeline_span(t) else {
        return;
    };
    let new_to = (to + Duration::days(days)).max(from);
    if let (Some(due), Some(deadline)) = (t.due_date, t.deadline) {
        if deadline > due {
            t.deadline = Some(new_to);
        }
    }
    fit_duration(t, new_to);
}

/// Where a task sits in the matrix.
pub fn urgent(t: &Task, today: NaiveDate) -> bool {
    t.due_date.is_some_and(|d| d <= today + Duration::days(1))
        || t.deadline.is_some_and(|d| d <= today + Duration::days(3))
}
pub fn important(t: &Task) -> bool {
    t.priority <= 2
}

/// The tasks "Plan my day" goes through: late, due today, deadlines close
/// by, then undated important tasks and the Inbox.
pub fn plan_candidates(data: &crate::core::model::AppData, today: NaiveDate) -> Vec<String> {
    let open = || {
        data.tasks
            .iter()
            .filter(|t| !t.is_checked && !t.is_note() && t.parent_id.is_none())
    };
    let mut out: Vec<String> = Vec::new();
    let mut push = |id: &str| {
        if !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
    };
    let mut late: Vec<&Task> = open()
        .filter(|t| t.due_date.is_some_and(|d| d < today))
        .collect();
    late.sort_by_key(|t| (t.due_date, t.priority));
    late.iter().for_each(|t| push(&t.id));
    let mut now: Vec<&Task> = open().filter(|t| t.due_date == Some(today)).collect();
    now.sort_by_key(|t| (t.priority, t.due_time.clone()));
    now.iter().for_each(|t| push(&t.id));
    open()
        .filter(|t| t.deadline.is_some_and(|d| d <= today + Duration::days(3)))
        .for_each(|t| push(&t.id));
    open()
        .filter(|t| t.due_date.is_none() && !t.someday && t.priority <= 2)
        .for_each(|t| push(&t.id));
    open()
        .filter(|t| t.due_date.is_none() && !t.someday && t.project_id.is_none())
        .take(15)
        .for_each(|t| push(&t.id));
    out.truncate(40);
    out
}

impl App {
    /// The actions added with these views.
    pub(crate) fn apply_more(&mut self, action: Action) {
        match action {
            Action::Someday(ids, on) => {
                self.checkpoint(if on {
                    t("Move to Someday")
                } else {
                    t("Back from Someday")
                });
                for id in &ids {
                    self.data.edit(id, "someday", |t| {
                        t.someday = on;
                        if on {
                            t.due_date = None;
                            t.due_time = None;
                        }
                    });
                }
                self.touch();
                self.selected.clear();
            }
            Action::EditFilter(id) => {
                let (name, query) = id
                    .as_deref()
                    .and_then(|id| self.data.filters.iter().find(|f| f.id == id))
                    .map(|f| (f.name.clone(), f.query.clone()))
                    .unwrap_or_default();
                self.dialog = Dialog::Filter { id, name, query };
                self.focus_dialog = true;
            }
            Action::SaveFilter(id, name, query) => {
                self.checkpoint(t("Save filter"));
                let id = match id.and_then(|id| self.data.filters.iter_mut().find(|f| f.id == id)) {
                    Some(f) => {
                        f.name = name;
                        f.query = query;
                        f.id.clone()
                    }
                    None => {
                        let palette = ["#2468D8", "#6D4AE8", "#1E9E6A", "#C2378A", "#E07B00"];
                        let f = SavedFilter {
                            name,
                            query,
                            color: palette[self.data.filters.len() % palette.len()].into(),
                            ..SavedFilter::default()
                        };
                        let id = f.id.clone();
                        self.data.filters.push(f);
                        id
                    }
                };
                self.touch();
                self.apply(Action::Go(View::Filter(id)));
            }
            Action::DeleteFilter(id) => {
                self.checkpoint(t("Delete filter"));
                self.data.filters.retain(|f| f.id != id);
                if self.view == View::Filter(id) {
                    self.view = View::Inbox;
                }
                self.touch();
            }
            Action::SaveTemplate(task, project) => {
                self.save_template(task.as_deref(), project.as_deref())
            }
            Action::FocusOn(id) => self.focus_on(&id),
            Action::PlanDay => {
                let ids = plan_candidates(&self.data, self.today());
                if ids.is_empty() {
                    self.toast(t(t(
                        "Nothing to plan: no late, due or undated important tasks.",
                    )));
                } else {
                    self.dialog = Dialog::PlanDay {
                        ids,
                        at: 0,
                        planned: 0,
                    };
                }
            }
            _ => {}
        }
    }

    /// Offer "Plan my day" once a day, when Settings ask for it.
    pub(crate) fn plan_day_tick(&mut self) {
        if self.fixed_now.is_some() || !self.data.settings.plan_day_prompt {
            return;
        }
        let today = self.today().to_string();
        if self.data.settings.plan_day_last == today || !matches!(self.dialog, Dialog::None) {
            return;
        }
        self.data.settings.plan_day_last = today;
        self.settings_changed();
        if !plan_candidates(&self.data, self.today()).is_empty() {
            self.act(Action::PlanDay);
        }
    }

    pub(crate) fn more_dialogs(&mut self, ctx: &egui::Context) {
        let p = self.pal;
        let today = self.today();
        let width = 520.0_f32.min(ctx.content_rect().width() - 56.0).max(220.0);
        let mut close = false;
        let mut run: Option<Action> = None;
        let mut step: Option<(String, &'static str)> = None;
        let preview: Option<Result<usize, String>> = match &self.dialog {
            Dialog::Filter { query, .. } => Some(filter::parse(query, today).map(|q| {
                let now = today.and_hms_opt(12, 0, 0).unwrap_or_default();
                self.data
                    .tasks
                    .iter()
                    .filter(|t| {
                        (!t.is_checked || q.wants_completed()) && q.matches(&self.data, t, now)
                    })
                    .count()
            })),
            _ => None,
        };
        let plan_task = match &self.dialog {
            Dialog::PlanDay { ids, at, .. } => {
                ids.get(*at).and_then(|id| self.data.task(id)).cloned()
            }
            _ => None,
        };
        let project_of = |t: &Task| self.data.project_name(t.project_id.as_deref());
        let plan_project = plan_task.as_ref().map(project_of);
        match &mut self.dialog {
            Dialog::Filter { id, name, query } => {
                let response = egui::Modal::new(Id::unique("filter-editor")).show(ctx, |ui| {
                    ui.set_width(width);
                    ui.label(
                        egui::RichText::new(if id.is_some() { t("Edit filter") } else { t("New filter") })
                            .font(theme::display(18.0)),
                    );
                    ui.add(
                        egui::TextEdit::singleline(name)
                            .hint_text(t("Name"))
                            .desired_width(f32::INFINITY)
                            .id(Id::unique("filter-name")),
                    );
                    let edit = ui.add(
                        egui::TextEdit::singleline(query)
                            .hint_text("(today | overdue) & p1")
                            .font(theme::mono(13.0))
                            .desired_width(f32::INFINITY)
                            .id(Id::unique("filter-query")),
                    );
                    if self.focus_dialog {
                        edit.request_focus();
                        self.focus_dialog = false;
                    }
                    match &preview {
                        Some(Ok(n)) => ui.label(
                            egui::RichText::new(tn!("{n} task matches.", "{n} tasks match.", *n))
                                .color(p.muted),
                        ),
                        Some(Err(e)) => ui.label(egui::RichText::new(e).color(p.accent_text)),
                        None => ui.label(""),
                    };
                    ui.label(
                        egui::RichText::new(t("Join with & (and), | (or), ! (not), brackets. Conditions: today, tomorrow, overdue, no date, next 7 days, this week, date before: friday, deadline, p1 to p4, #Project, /Section, @tag, assigned to me, +Name, unassigned, recurring, someday, subtask, has notes, duration, completed, or words to search for."))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(t("Start from:")).font(theme::body(12.0)).color(p.muted));
                        for (label, q) in filter::EXAMPLES {
                            if ui.small_button(label).clicked() {
                                *query = q.to_string();
                                if name.trim().is_empty() {
                                    *name = label.to_string();
                                }
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let ok = !name.trim().is_empty() && matches!(preview, Some(Ok(_)));
                        if ui
                            .add_enabled(ok, egui::Button::new(t("Save filter")))
                            .clicked()
                        {
                            run = Some(Action::SaveFilter(
                                id.clone(),
                                name.trim().to_string(),
                                query.trim().to_string(),
                            ));
                            close = true;
                        }
                        if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                            close = true;
                        }
                    });
                });
                close |= response.should_close();
            }
            Dialog::PlanDay { ids, at, planned } => {
                let total = ids.len();
                let response = egui::Modal::new(Id::unique("plan-day")).show(ctx, |ui| {
                    ui.set_width(width);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(t("Plan my day")).font(theme::display(18.0)));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(tf!(
                                    "{at} of {total}",
                                    at = (*at + 1).min(total),
                                    total = total
                                ))
                                .color(p.muted),
                            );
                        });
                    });
                    let Some(task) = &plan_task else {
                        ui.label(tn!(
                            "Done. {n} task planned.",
                            "Done. {n} tasks planned.",
                            *planned
                        ));
                        ui.add_space(6.0);
                        if widgets::primary_button(ui, &p, t("Show Today")).clicked() {
                            run = Some(Action::Go(View::Today));
                            close = true;
                        }
                        return;
                    };
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(task.display_title()).font(theme::semi(16.0)));
                    let mut facts = vec![plan_project.clone().unwrap_or_default()];
                    if let Some(d) = task.due_date {
                        facts.push(if d < today {
                            tf!(
                                "was due {day}",
                                day = ops::day_label(d, today).to_lowercase()
                            )
                        } else {
                            tf!("due {day}", day = ops::day_label(d, today).to_lowercase())
                        });
                    }
                    if let Some(d) = task.deadline {
                        facts.push(tf!(
                            "deadline {day}",
                            day = ops::day_label(d, today).to_lowercase()
                        ));
                    }
                    if task.priority < 4 {
                        facts.push(format!("P{}", task.priority));
                    }
                    ui.label(egui::RichText::new(facts.join(" · ")).color(p.muted));
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        for (label, what) in [
                            (t("Today"), "today"),
                            (t("Tomorrow"), "tomorrow"),
                            (t("Next week"), "next week"),
                            (t("Someday"), "someday"),
                            (t("Done"), "done"),
                        ] {
                            let button = if what == "today" {
                                widgets::primary_button(ui, &p, label)
                            } else {
                                ui.button(label)
                            };
                            if button.clicked() {
                                step = Some((task.id.clone(), what));
                            }
                        }
                        if widgets::quiet_button(ui, &p, t("Skip")).clicked() {
                            step = Some((task.id.clone(), "skip"));
                        }
                    });
                    ui.add_space(4.0);
                    if widgets::quiet_button(ui, &p, t("Stop planning")).clicked() {
                        close = true;
                    }
                });
                close |= response.should_close();
                if step.is_some() {
                    *at += 1;
                    if step.as_ref().is_some_and(|s| s.1 != "skip") {
                        *planned += 1;
                    }
                }
            }
            _ => {}
        }
        if let Some((id, what)) = step {
            match what {
                "today" => self.act(Action::Due(vec![id.clone()], Some(today))),
                "tomorrow" => self.act(Action::Due(
                    vec![id.clone()],
                    Some(today + Duration::days(1)),
                )),
                "next week" => {
                    let monday =
                        today + Duration::days(7 - today.weekday().num_days_from_monday() as i64);
                    self.act(Action::Due(vec![id.clone()], Some(monday)))
                }
                "someday" => self.act(Action::Someday(vec![id.clone()], true)),
                "done" => self.act(Action::Toggle(id.clone(), None)),
                _ => {}
            }
            if matches!(what, "today" | "tomorrow" | "next week")
                && self.data.task(&id).is_some_and(|t| t.someday)
            {
                self.act(Action::Someday(vec![id], false));
            }
        }
        if close {
            self.dialog = Dialog::None;
        }
        if let Some(a) = run {
            self.act(a);
        }
    }

    /// Four boxes: urgent or not, important or not.
    pub(crate) fn matrix(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let tasks: Vec<&Task> = self
            .data
            .view_tasks(&self.view, today, false)
            .into_iter()
            .filter(|t| !t.is_note())
            .collect();
        let mut boxes: [Vec<String>; 4] = Default::default();
        let mut sorted = tasks;
        self.data.sort_tasks(&mut sorted, ops::SortBy::Date);
        for t in sorted {
            let i = match (important(t), urgent(t, today)) {
                (true, true) => 0,
                (true, false) => 1,
                (false, true) => 2,
                (false, false) => 3,
            };
            boxes[i].push(t.id.clone());
        }
        let titles = [
            (t("Do first"), t("Important and urgent")),
            (t("Schedule"), t("Important, not urgent")),
            (t("Fit in"), t("Urgent, less important")),
            (t("Later"), t("Neither")),
        ];
        let colours = [p.accent, p.p3, p.p2, p.muted];
        let side = if self.narrow() { 12.0 } else { 20.0 };
        let area = ui.available_rect_before_wrap().shrink2(vec2(side, 4.0));
        ui.allocate_rect(area, Sense::hover());
        let stacked = self.narrow();
        let gap = 10.0;
        let cell = |i: usize| -> Rect {
            if stacked {
                let h = (area.height() - gap * 3.0) / 4.0;
                Rect::from_min_size(
                    pos2(area.left(), area.top() + i as f32 * (h + gap)),
                    vec2(area.width(), h),
                )
            } else {
                let w = (area.width() - gap) / 2.0;
                let h = (area.height() - gap) / 2.0;
                Rect::from_min_size(
                    pos2(
                        area.left() + (i % 2) as f32 * (w + gap),
                        area.top() + (i / 2) as f32 * (h + gap),
                    ),
                    vec2(w, h),
                )
            }
        };
        for i in 0..4 {
            let rect = cell(i);
            let response = ui.interact(rect, Id::unique(("matrix-box", i)), Sense::hover());
            let dropping = response.dnd_hover_payload::<TaskDrag>().is_some();
            ui.painter().rect(
                rect,
                CornerRadius::same(10),
                colours[i].gamma_multiply(if p.dark { 0.10 } else { 0.06 }),
                Stroke::new(
                    if dropping { 2.0 } else { 1.0 },
                    if dropping { p.accent } else { p.line },
                ),
                StrokeKind::Inside,
            );
            ui.painter().text(
                rect.left_top() + vec2(14.0, 10.0),
                Align2::LEFT_TOP,
                titles[i].0,
                theme::semi(14.0),
                colours[i],
            );
            ui.painter().text(
                rect.right_top() + vec2(-14.0, 12.0),
                Align2::RIGHT_TOP,
                format!("{} · {}", titles[i].1, boxes[i].len()),
                theme::body(11.5),
                p.muted,
            );
            let inner = Rect::from_min_max(
                rect.left_top() + vec2(2.0, 34.0),
                rect.right_bottom() - vec2(2.0, 6.0),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner)
                    .id_salt(("matrix", i)),
            );
            egui::ScrollArea::vertical()
                .id_salt(("matrix-scroll", i))
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if boxes[i].is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_space(14.0);
                            ui.label(
                                egui::RichText::new(t("Drop tasks here"))
                                    .font(theme::body(12.0))
                                    .color(p.muted),
                            );
                        });
                    }
                    for id in &boxes[i] {
                        if let Some(t) = self.data.task(id) {
                            let row = self.row_for(t);
                            self.task_row(ui, &row, true);
                        }
                    }
                });
            if let Some(drag) = response.dnd_release_payload::<TaskDrag>() {
                self.matrix_drop(&drag.0, i < 2, i % 2 == 0);
            }
        }
    }

    fn matrix_drop(&mut self, id: &str, want_important: bool, want_urgent: bool) {
        let today = self.today();
        let Some(t) = self.data.task(id).cloned() else {
            return;
        };
        self.checkpoint(crate::i18n::t("Move in matrix"));
        self.data.edit(id, "priority", |task| {
            if want_important && !important(&t) {
                task.priority = 2;
            } else if !want_important && important(&t) {
                task.priority = 3;
            }
            if want_urgent && !urgent(&t, today) {
                task.due_date = Some(today);
                task.someday = false;
            } else if !want_urgent && urgent(&t, today) {
                task.due_date = Some(today + Duration::days(7));
            }
        });
        self.touch();
    }

    /// Five weeks across: each dated task as a bar from its date to its
    /// deadline. Drag a bar to move it.
    pub(crate) fn timeline(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let first_dow = self.data.settings.first_day_of_week;
        let start =
            super::tasks::week_start(self.month.max(today - Duration::days(400)), first_dow);
        const DAYS: i64 = 35;
        let end = start + Duration::days(DAYS - 1);
        let side = if self.narrow() { 12.0 } else { 20.0 };
        ui.horizontal(|ui| {
            ui.add_space(side);
            if ui.button("‹").on_hover_text(t("Earlier")).clicked() {
                self.month -= Duration::days(7);
            }
            if ui.button(t("Today")).clicked() {
                self.month = today;
            }
            if ui.button("›").on_hover_text(t("Later")).clicked() {
                self.month += Duration::days(7);
            }
            ui.label(
                egui::RichText::new(format!(
                    "{} – {}",
                    start.lformat(t("%-d %b")),
                    end.lformat(t("%-d %b %Y"))
                ))
                .font(theme::semi(14.0)),
            );
        });
        let mut rows: Vec<TimelineRow> = self
            .data
            .view_tasks(&self.view, today, false)
            .into_iter()
            .filter(|t| !t.is_note())
            .filter_map(|t| {
                let (from, to) = timeline_span(t)?;
                // The project's colour; grey for tasks outside any
                // project, such as the Inbox.
                let project = t
                    .project_id
                    .as_deref()
                    .and_then(|id| self.data.project(id))
                    .and_then(|pr| theme::parse_hex(&pr.color));
                (to >= start && from <= end).then(|| TimelineRow {
                    id: t.id.clone(),
                    title: t.display_title().to_string(),
                    project: self.data.project_name(t.project_id.as_deref()),
                    colour: project.unwrap_or(p.muted),
                    bar: self.task_colour(t.priority, project),
                    from,
                    to,
                    has_deadline: t.deadline.is_some(),
                })
            })
            .collect();
        rows.sort_by(|a, b| {
            a.project
                .cmp(&b.project)
                .then(a.from.cmp(&b.from))
                .then(a.title.cmp(&b.title))
        });
        let label_w = if self.narrow() { 120.0 } else { 220.0 };
        let avail = ui.available_width() - side * 2.0;
        let day_w = ((avail - label_w) / DAYS as f32).max(18.0);
        let row_h = 26.0;
        egui::ScrollArea::both()
            .id_salt("timeline")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let width = label_w + day_w * DAYS as f32;
                let mut projects = 0;
                let mut last = String::new();
                for r in &rows {
                    if r.project != last {
                        projects += 1;
                        last = r.project.clone();
                    }
                }
                let height = 30.0 + rows.len() as f32 * row_h + projects as f32 * 24.0 + 20.0;
                let (rect, _) = ui.allocate_exact_size(vec2(width + side * 2.0, height.max(200.0)), Sense::hover());
                let origin = rect.left_top() + vec2(side, 0.0);
                let grid_left = origin.x + label_w;
                let painter = ui.painter().clone();
                for i in 0..DAYS {
                    let day = start + Duration::days(i);
                    let x = grid_left + i as f32 * day_w;
                    if day.weekday().num_days_from_monday() >= 5 {
                        painter.rect_filled(
                            Rect::from_min_size(pos2(x, origin.y + 26.0), vec2(day_w, height - 26.0)),
                            CornerRadius::ZERO,
                            p.hover,
                        );
                    }
                    if day == today {
                        painter.rect_filled(
                            Rect::from_min_size(pos2(x, origin.y + 26.0), vec2(day_w, height - 26.0)),
                            CornerRadius::ZERO,
                            p.accent.gamma_multiply(0.10),
                        );
                    }
                    if day.weekday().num_days_from_sunday() as u8 == first_dow || i == 0 {
                        painter.vline(x, (origin.y + 2.0)..=(origin.y + height), Stroke::new(1.0, p.line));
                        painter.text(
                            pos2(x + 3.0, origin.y + 2.0),
                            Align2::LEFT_TOP,
                            day.lformat(t("%-d %b")).to_string(),
                            theme::body(11.0),
                            p.muted,
                        );
                    }
                    painter.text(
                        pos2(x + day_w / 2.0, origin.y + 16.0),
                        Align2::CENTER_TOP,
                        day.lformat(crate::i18n::t("%a")).to_string().chars().next().unwrap_or(' ').to_string(),
                        theme::mono(9.5),
                        if day == today { p.accent_text } else { p.muted },
                    );
                }
                let mut y = origin.y + 30.0;
                let mut last = String::new();
                let mut change: Option<(String, BarDrag, i64)> = None;
                let edge = 6.0_f32.min(day_w / 3.0);
                for row in &rows {
                    let TimelineRow { id, title, project, colour, bar: fill, from, to, has_deadline } = row;
                    let colour = *colour;
                    let fill = *fill;
                    if *project != last {
                        last = project.clone();
                        painter.circle_filled(pos2(origin.x + 4.0, y + 13.0), 4.0, colour);
                        painter.text(
                            pos2(origin.x + 14.0, y + 6.0),
                            Align2::LEFT_TOP,
                            project,
                            theme::semi(12.5),
                            p.text,
                        );
                        y += 24.0;
                    }
                    let galley = widgets::fit(&painter, title, theme::body(12.5), p.text, label_w - 16.0, false);
                    painter.galley(pos2(origin.x + 10.0, y + row_h / 2.0 - galley.size().y / 2.0), galley, p.text);
                    let a = (*from - start).num_days().max(0) as f32;
                    let b = ((*to - start).num_days().min(DAYS - 1) + 1) as f32;
                    let bar = Rect::from_min_max(
                        pos2(grid_left + a * day_w + 2.0, y + 4.0),
                        pos2(grid_left + b * day_w - 2.0, y + row_h - 4.0),
                    );
                    // The whole bar moves the task; its edges change where
                    // it starts and ends. The edges come later so they win.
                    let body = ui.interact(bar, Id::unique(("timeline-bar", id)), Sense::click_and_drag());
                    let label = title.clone();
                    body.widget_info(move || {
                        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &label)
                    });
                    let left_zone = Rect::from_min_size(bar.min, vec2(edge, bar.height()));
                    let right_zone = Rect::from_min_size(pos2(bar.right() - edge, bar.top()), vec2(edge, bar.height()));
                    let left = (*from >= start).then(|| {
                        ui.interact(left_zone, Id::unique(("timeline-start", id)), Sense::drag())
                            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                    });
                    let right = (*to <= end).then(|| {
                        ui.interact(right_zone, Id::unique(("timeline-end", id)), Sense::drag())
                            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
                    });
                    // egui forgets the drag distance on the frame the button
                    // is let go, so remember it while dragging.
                    let memo = Id::unique(("timeline-drag-days", id));
                    let days_of = |r: &egui::Response| match r.total_drag_delta() {
                        Some(d) => {
                            let days = (d.x / day_w).round() as i64;
                            ui.data_mut(|m| m.insert_temp(memo, days));
                            days
                        }
                        None => ui.data_mut(|m| m.remove_temp::<i64>(memo)).unwrap_or(0),
                    };
                    let mut drag: Option<(BarDrag, &egui::Response)> = None;
                    if let Some(r) = left.as_ref().filter(|r| r.dragged() || r.drag_stopped()) {
                        drag = Some((BarDrag::Start, r));
                    } else if let Some(r) = right.as_ref().filter(|r| r.dragged() || r.drag_stopped()) {
                        drag = Some((BarDrag::End, r));
                    } else if body.dragged() || body.drag_stopped() {
                        drag = Some((BarDrag::Move, &body));
                    }
                    let mut shown = bar;
                    if let Some((kind, r)) = drag {
                        let days = days_of(r);
                        let px = days as f32 * day_w;
                        match kind {
                            BarDrag::Move => shown = bar.translate(vec2(px, 0.0)),
                            BarDrag::Start => {
                                let days = days.min((*to - *from).num_days());
                                shown.min.x = bar.min.x + days as f32 * day_w;
                            }
                            BarDrag::End => {
                                let days = days.max(-(*to - *from).num_days());
                                shown.max.x = bar.max.x + days as f32 * day_w;
                            }
                        }
                        if r.drag_stopped() && days != 0 {
                            change = Some((id.clone(), kind, days));
                        }
                    }
                    let active = drag.is_some();
                    let hot = body.hovered()
                        || active
                        || left.as_ref().is_some_and(|r| r.hovered())
                        || right.as_ref().is_some_and(|r| r.hovered());
                    painter.rect_filled(
                        shown,
                        CornerRadius::same(5),
                        fill.gamma_multiply(if hot { 0.55 } else { 0.35 }),
                    );
                    painter.rect_filled(
                        Rect::from_min_size(shown.min, vec2(4.0, shown.height())),
                        CornerRadius::same(2),
                        fill,
                    );
                    if hot && right.is_some() {
                        painter.rect_filled(
                            Rect::from_min_size(pos2(shown.right() - 4.0, shown.top()), vec2(4.0, shown.height())),
                            CornerRadius::same(2),
                            fill,
                        );
                    }
                    if *has_deadline {
                        painter.circle_filled(pos2(shown.right() - 9.0, shown.center().y), 3.5, p.accent);
                    }
                    let body = body.on_hover_text(format!(
                        "{title}\n{}{}",
                        from.lformat(t("%a %-d %b")),
                        if to != from { format!(" – {}", to.lformat(crate::i18n::t("%a %-d %b"))) } else { String::new() }
                    ));
                    if body.clicked() {
                        self.act(Action::Open(id.clone()));
                    }
                    painter.hline(
                        origin.x..=(grid_left + DAYS as f32 * day_w),
                        y + row_h,
                        Stroke::new(1.0, p.line.gamma_multiply(0.5)),
                    );
                    y += row_h;
                }
                if rows.is_empty() {
                    painter.text(
                        pos2(origin.x, origin.y + 44.0),
                        Align2::LEFT_TOP,
                        t("No dated tasks in these five weeks. Give tasks a date and a deadline to see them as bars."),
                        theme::body(13.0),
                        p.muted,
                    );
                }
                if let Some((id, kind, days)) = change {
                    self.checkpoint(match kind {
                        BarDrag::Move => t("Move on timeline"),
                        BarDrag::Start | BarDrag::End => t("Resize on timeline"),
                    });
                    self.data.edit(&id, "dueDate", |task| match kind {
                        BarDrag::Move => {
                            task.due_date = task.due_date.map(|d| d + Duration::days(days));
                            task.deadline = task.deadline.map(|d| d + Duration::days(days));
                        }
                        BarDrag::Start => resize_start(task, days),
                        BarDrag::End => resize_end(task, days),
                    });
                    self.touch();
                }
            });
    }

    /// The button on Today that starts "Plan my day".
    pub(crate) fn plan_day_button(&mut self, ui: &mut Ui) {
        if self.view == View::Today
            && self.page == Page::Tasks
            && matches!(self.mode, Mode::List | Mode::Board)
            && widgets::quiet_button(ui, &self.pal, t("Plan my day"))
                .on_hover_text(t("Go through late, due and important tasks one at a time"))
                .clicked()
        {
            self.act(Action::PlanDay);
        }
    }

    /// Keys for the new views: V M, V T.
    pub(crate) fn more_mode_key(&mut self, c: char) -> Option<Action> {
        match c {
            'm' => Some(Action::SetMode(Mode::Matrix)),
            't' => Some(Action::SetMode(Mode::Timeline)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::AppData;
    use crate::core::ops::AddContext;
    use crate::core::parser::parse;

    #[test]
    fn plan_day_takes_late_and_due_first() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let mut d = AppData::default();
        for text in [
            "Later #Work",
            "Due p3 #Work",
            "Late #Work",
            "Important p1 #Work",
            "Inbox thing",
        ] {
            d.add_parsed(parse(text, now), &AddContext::default());
        }
        let today = now.date();
        for (title, due) in [("Later", 6), ("Due", 0), ("Late", -6)] {
            d.tasks
                .iter_mut()
                .find(|t| t.title == title)
                .unwrap()
                .due_date = Some(today + Duration::days(due));
        }
        let ids = plan_candidates(&d, now.date());
        let titles: Vec<&str> = ids
            .iter()
            .map(|id| d.task(id).unwrap().title.as_str())
            .collect();
        assert_eq!(titles, vec!["Late", "Due", "Important", "Inbox thing"]);
        let t = d.tasks.iter().find(|t| t.title == "Important").unwrap();
        assert!(important(t) && !urgent(t, now.date()));
    }

    #[test]
    fn timeline_resizing() {
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        // A dated task without a deadline stretches by duration.
        let mut a = Task::new("Paint");
        a.due_date = Some(day(7));
        a.duration = Some(30);
        assert_eq!(timeline_span(&a), Some((day(7), day(7))));
        resize_end(&mut a, 2);
        assert_eq!(timeline_span(&a), Some((day(7), day(9))));
        assert_eq!(a.duration, Some(3 * 1440));
        resize_start(&mut a, 1);
        assert_eq!(timeline_span(&a), Some((day(8), day(9))));
        resize_end(&mut a, -5);
        assert_eq!(timeline_span(&a), Some((day(8), day(8))));
        assert_eq!(a.duration, Some(1440));
        // A date and a later deadline move the deadline.
        let mut b = Task::new("Report");
        b.due_date = Some(day(7));
        b.deadline = Some(day(10));
        resize_end(&mut b, 1);
        assert_eq!((b.deadline, b.duration), (Some(day(11)), None));
        resize_start(&mut b, -2);
        assert_eq!(timeline_span(&b), Some((day(5), day(11))));
        // A deadline alone gains a start date when its start is dragged.
        let mut c = Task::new("Tax");
        c.deadline = Some(day(20));
        resize_start(&mut c, -3);
        assert_eq!(timeline_span(&c), Some((day(17), day(20))));
        assert_eq!(c.due_date, Some(day(17)));
    }
}
