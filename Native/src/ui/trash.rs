//! The Trash page (deleted tasks, kept for 30 days) and printing a list.

use super::app::{Action, App};
use super::pages::{heading, page_frame};
use super::theme;
use crate::core::{ops, print, trash};
use crate::i18n::{t, tf, tn};
use chrono::{Local, Utc};
use eframe::egui::{self, Sense, Ui};

impl App {
    pub(crate) fn trash_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let today = self.today();
        let now = Utc::now();
        let entries: Vec<(String, String, usize, String, i64)> = self
            .data
            .trash
            .iter()
            .map(|e| {
                (
                    e.id.clone(),
                    e.title().to_string(),
                    e.tasks.len().saturating_sub(1),
                    ops::day_label(e.deleted_at.with_timezone(&Local).date_naive(), today),
                    e.days_left(now),
                )
            })
            .collect();
        let mut action = None;
        page_frame(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(t("Trash")).font(theme::display(22.0)));
                if !entries.is_empty() {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t("Empty trash")).clicked() {
                            action = Some(Action::AskEmptyTrash);
                        }
                    });
                }
            });
            ui.label(
                egui::RichText::new(tf!(
                    "Deleted tasks stay here for {days} days, then go for good.",
                    days = trash::KEEP_DAYS
                ))
                .color(p.muted),
            );
            if entries.is_empty() {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(t("The trash is empty.")).color(p.muted));
            }
            let mut last = String::new();
            for (id, title, nested, day, left) in &entries {
                if *day != last {
                    heading(ui, day);
                    last = day.clone();
                }
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .small_button(t("Restore"))
                        .on_hover_text(t("Put it back where it was"))
                        .clicked()
                    {
                        action = Some(Action::Restore(id.clone()));
                    }
                    ui.add(egui::Label::new(egui::RichText::new(title)).sense(Sense::hover()));
                    let mut meta = Vec::new();
                    if *nested > 0 {
                        meta.push(tn!("{n} subtask", "{n} subtasks", *nested));
                    }
                    meta.push(tn!("{n} day left", "{n} days left", *left));
                    ui.label(
                        egui::RichText::new(meta.join(" · "))
                            .font(theme::body(12.0))
                            .color(p.muted),
                    );
                    if ui
                        .small_button(t("Delete for good"))
                        .on_hover_text(t("It cannot be brought back"))
                        .clicked()
                    {
                        action = Some(Action::DeleteForever(id.clone()));
                    }
                });
            }
        });
        if let Some(a) = action {
            self.act(a);
        }
    }

    /// The open list as a printable page: opened in the browser, which
    /// prints it or saves it as a PDF.
    pub(crate) fn print_list(&mut self) {
        let today = self.today();
        let view = self.view.clone();
        let title = self.view_title();
        let show_completed = self.show_completed();
        let sections = print::view_sections(
            &self.data,
            &view,
            self.group(),
            self.sort(),
            today,
            show_completed,
        );
        let page = print::html(&self.data, &title, &sections, true);
        self.open_printable(&title, page);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_printable(&mut self, title: &str, page: String) {
        let safe: String = title
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect();
        let path = std::env::temp_dir().join(format!("dolisty-print-{safe}.html"));
        match std::fs::write(&path, page) {
            Ok(()) => {
                if open::that_detached(&path).is_err() {
                    self.toast(t("Could not open the browser to print."));
                } else {
                    self.toast(t("Opened in your browser: print it or save it as a PDF."));
                }
            }
            Err(_) => self.toast(t("Could not open the browser to print.")),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn open_printable(&mut self, _title: &str, page: String) {
        if !crate::web::print_html(&page) {
            self.toast(t("Allow pop-ups for Dolisty to print."));
        }
    }
}
