//! The weekly review page: one step at a time, with the tasks of each step
//! as rows that can be ticked, opened and rescheduled in place (see
//! `core::review`).

use super::app::{Action, App};
use super::pages::{heading, page_frame};
use super::theme;
use crate::core::ops::View;
use crate::core::review::{self, Kind, DAYS};
use crate::i18n::{t, tf, tn};
use eframe::egui::{self, vec2, Sense};

impl App {
    pub(crate) fn review_page(&mut self, ui: &mut egui::Ui) {
        let p = self.pal;
        let today = self.today();
        let steps = review::steps(&self.data, today);
        let at = self.review_step.min(steps.len() - 1);
        let step = &steps[at];
        let last = review::last(&self.data);
        let mut go: Option<usize> = None;
        let mut open_project: Option<String> = None;
        let mut finish = false;
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Weekly review")).font(theme::display(22.0)));
            ui.horizontal_wrapped(|ui| {
                let when = match last {
                    Some(day) => tf!(
                        "Last done {date}.",
                        date = crate::core::ops::day_label(day, today)
                    ),
                    None => t("Not done yet.").to_string(),
                };
                ui.label(egui::RichText::new(when).color(p.muted));
                ui.label(egui::RichText::new(t("Review day")).color(p.muted));
                let s = &mut self.data.settings;
                let before = s.review_day;
                egui::ComboBox::from_id_salt("review-day")
                    .selected_text(t(DAYS[usize::from(s.review_day.min(6))]))
                    .show_ui(ui, |ui| {
                        for (i, day) in DAYS.iter().enumerate() {
                            ui.selectable_value(&mut s.review_day, i as u8, t(day));
                        }
                    });
                if s.review_day != before {
                    self.settings_changed();
                }
            });
            ui.add_space(6.0);
            // The steps, each with what is in it.
            ui.horizontal_wrapped(|ui| {
                for (i, s) in steps.iter().enumerate() {
                    let label = if s.kind == Kind::Finish || s.count() == 0 {
                        format!("{}. {}", i + 1, t(s.kind.title()))
                    } else {
                        format!("{}. {} ({})", i + 1, t(s.kind.title()), s.count())
                    };
                    if ui.selectable_label(i == at, label).clicked() {
                        go = Some(i);
                    }
                }
            });
            heading(
                ui,
                &tf!(
                    "Step {n} of {total}: {title}",
                    n = at + 1,
                    total = steps.len(),
                    title = t(step.kind.title())
                ),
            );
            ui.label(egui::RichText::new(t(step.kind.hint())).color(p.muted));
            ui.add_space(6.0);
            match step.kind {
                Kind::Projects => {
                    if step.projects.is_empty() {
                        ui.label(egui::RichText::new(t(step.kind.empty())).color(p.muted));
                    }
                    for project in &step.projects {
                        ui.horizontal(|ui| {
                            let colour = theme::parse_hex(&project.color).unwrap_or(p.muted);
                            let (dot, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                            ui.painter().circle_filled(dot.center(), 5.0, colour);
                            if ui.link(&project.name).clicked() {
                                open_project = Some(project.id.clone());
                            }
                            ui.label(
                                egui::RichText::new(tn!("{n} open", "{n} open", project.open))
                                    .color(p.muted),
                            );
                            if project.overdue > 0 {
                                ui.label(
                                    egui::RichText::new(tn!(
                                        "{n} overdue",
                                        "{n} overdue",
                                        project.overdue
                                    ))
                                    .color(p.accent_text),
                                );
                            }
                            match &project.next {
                                Some(next) => {
                                    ui.label(tf!("Next: {task}", task = next));
                                }
                                None => {
                                    ui.label(
                                        egui::RichText::new(t("No next step"))
                                            .color(p.accent_text),
                                    );
                                }
                            }
                        });
                    }
                }
                Kind::Finish => {
                    for s in steps.iter().filter(|s| s.kind != Kind::Finish) {
                        ui.label(format!("{}: {}", t(s.kind.title()), s.count()));
                    }
                    ui.add_space(8.0);
                    if ui
                        .add(egui::Button::new(
                            egui::RichText::new(t("Finish the review")).color(p.accent_text),
                        ))
                        .clicked()
                    {
                        finish = true;
                    }
                }
                _ => {
                    if step.tasks.is_empty() {
                        ui.label(egui::RichText::new(t(step.kind.empty())).color(p.muted));
                    }
                    let mut rows = Vec::new();
                    for id in &step.tasks {
                        self.rows_under_public(id, &mut rows);
                    }
                    ui.scope(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for row in &rows {
                            self.task_row(ui, row, true);
                        }
                    });
                }
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if at > 0 && ui.button(t("Back")).clicked() {
                    go = Some(at - 1);
                }
                if at + 1 < steps.len() && ui.button(t("Next step")).clicked() {
                    go = Some(at + 1);
                }
            });
        });
        if let Some(i) = go {
            self.review_step = i;
        }
        if let Some(id) = open_project {
            self.act(Action::Go(View::Project(id)));
        }
        if finish {
            review::finish(&mut self.data, today);
            self.settings_changed();
            self.review_step = 0;
            self.toast(tf!(
                "Week reviewed. The next review is on {day}.",
                day = t(DAYS[usize::from(self.data.settings.review_day.min(6))])
            ));
            self.act(Action::Go(View::Today));
        }
    }
}
