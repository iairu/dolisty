//! Going back to an earlier day: Settings, Data lists the good copies of
//! the data file (`core::copies`).

use super::app::App;
use super::theme;
use crate::core::copies::GoodCopy;
use crate::core::model::AppData;
use crate::i18n::{t, tf, tn};
use eframe::egui::{self, Ui};

/// The list in Settings, once it was asked for.
#[derive(Default)]
pub(crate) struct EarlierDays {
    /// Each copy with its number of open tasks, `None` for one that cannot
    /// be read.
    shown: Option<Vec<(GoodCopy, Option<usize>)>>,
}

impl App {
    /// Replace the open data with older data, as one undo step. Settings and
    /// sign-ins stay as they are now.
    ///
    /// The tracker stamps what changes with this moment at the next save,
    /// and buries what goes. So sync carries the older state to the other
    /// devices instead of merging the present back in.
    pub fn go_back_to(&mut self, older: AppData) {
        self.stamp_changes();
        // Webhooks hear of what the person does, not of each task that
        // comes back.
        self.hooks_fire();
        self.change(t("Go back to an earlier day"), |d| d.go_back(older));
        self.hooks_rebase();
        self.selected.clear();
        self.after_history();
    }

    fn look_at_copies(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        let copies = store
            .good_copies()
            .into_iter()
            .map(|c| {
                let open = store
                    .open_copy(&c)
                    .map(|d| d.tasks.iter().filter(|t| !t.is_checked).count());
                (c, open)
            })
            .collect();
        self.earlier_days.shown = Some(copies);
    }

    /// Settings, Data: "Go back to an earlier day".
    pub(crate) fn settings_earlier_days(&mut self, ui: &mut Ui) {
        if self.store.is_none() || self.unread {
            return;
        }
        let p = self.pal;
        let muted = |text: String| {
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(p.muted)
        };
        ui.add_space(6.0);
        let Some(shown) = self.earlier_days.shown.clone() else {
            if ui.button(t("Go back to an earlier day…")).clicked() {
                self.look_at_copies();
            }
            return;
        };
        ui.label(muted(t("Dolisty keeps a copy of your tasks for each of the last five days they changed on. Going back replaces all tasks and projects, on synced devices too. Settings stay, and Undo brings the present back.").into()));
        if shown.is_empty() {
            ui.label(muted(t("There is no copy yet. The first one comes with the next change.").into()));
        }
        let today = self.today();
        let mut pick = None;
        for (copy, open) in &shown {
            ui.horizontal(|ui| {
                let when = copy.label(today);
                let button = ui.add_enabled(open.is_some(), egui::Button::new(t("Go back")));
                button.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::accesskit::Role::Button,
                        open.is_some(),
                        tf!("Go back to {when}", when = when),
                    )
                });
                if button.clicked() {
                    pick = Some(copy.clone());
                }
                ui.label(&when);
                ui.label(muted(match open {
                    Some(n) => tn!("{n} open task", "{n} open tasks", *n as i64),
                    None => t("This copy cannot be read.").into(),
                }));
            });
        }
        let Some(copy) = pick else {
            return;
        };
        let older = self.store.as_ref().and_then(|s| s.open_copy(&copy));
        match older {
            Some(older) => {
                self.go_back_to(older);
                self.earlier_days.shown = None;
                self.toast(tf!(
                    "Your tasks are back as they were ({when}). Undo brings the present back.",
                    when = copy.label(today)
                ));
            }
            None => self.toast(t("This copy cannot be read.")),
        }
    }
}
