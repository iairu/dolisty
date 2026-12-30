//! Settings profiles: the section in Settings, and the switch at the foot of
//! the sidebar once there are two (see `core::profiles`).

use super::app::{Action, App, Dialog, Prompt};
use super::pages::heading;
use super::theme;
use crate::core::profiles::DEFAULT;
use crate::i18n::{t, tf};
use eframe::egui::{self, Response, Ui};

/// Opens the prompt for a new profile's name.
fn ask_new() -> Action {
    Action::Ask(Prompt::NewProfile, String::new())
}

impl App {
    /// The profiles, first to last: id, name and whether it is in use.
    pub fn profile_list(&self) -> Vec<(String, String, bool)> {
        let s = &self.data.settings;
        if s.profiles.is_empty() {
            return vec![(DEFAULT.into(), t("Default").into(), true)];
        }
        s.profiles
            .iter()
            .map(|p| {
                let active = p.id == s.active_profile();
                (p.id.clone(), p.label().to_string(), active)
            })
            .collect()
    }

    pub(crate) fn use_profile(&mut self, id: &str) {
        if self.data.settings.switch_profile(id) {
            self.settings_changed();
        }
    }

    pub(crate) fn ask_delete_profile(&mut self, id: String) {
        let Some((_, name, _)) = self.profile_list().into_iter().find(|p| p.0 == id) else {
            return;
        };
        self.dialog = Dialog::Confirm {
            title: tf!("Delete the profile \"{name}\"?", name = name),
            body: t("Its looks and preferences will be gone. Your tasks stay.").into(),
            confirm: t("Delete").into(),
            action: Box::new(Action::DeleteProfile(id)),
        };
    }

    pub(crate) fn delete_profile(&mut self, id: &str) {
        let s = &mut self.data.settings;
        s.keep_profile();
        let picture = s
            .profiles
            .iter()
            .find(|p| p.id == id)
            .and_then(|p| p.settings.get("background")?.as_str().map(str::to_string));
        s.delete_profile(id);
        if let Some(picture) = picture {
            self.drop_background(&picture);
        }
        self.settings_changed();
    }

    pub(crate) fn settings_profiles(&mut self, ui: &mut Ui) {
        let p = self.pal;
        heading(ui, t("Profiles"));
        ui.label(
            egui::RichText::new(t("Different looks and preferences, such as for work and for home. Sign-ins, sync and the language are the same in all profiles."))
                .font(theme::body(12.0))
                .color(p.muted),
        );
        let list = self.profile_list();
        for (id, name, active) in &list {
            ui.horizontal(|ui| {
                if ui.radio(*active, name).clicked() {
                    self.act(Action::UseProfile(id.clone()));
                }
                if list.len() < 2 {
                    return;
                }
                if ui.small_button(t("Rename")).clicked() {
                    self.act(Action::Ask(Prompt::RenameProfile(id.clone()), name.clone()));
                }
                if ui.small_button(t("Delete")).clicked() {
                    self.act(Action::AskDeleteProfile(id.clone()));
                }
            });
        }
        if ui
            .button(t("New profile…"))
            .on_hover_text(t("Starts as a copy of the profile in use"))
            .clicked()
        {
            self.act(ask_new());
        }
    }

    /// The menu of the profile switch in the sidebar.
    pub(crate) fn profile_menu(&mut self, row: &Response) {
        egui::Popup::menu(row).show(|ui| {
            for (id, name, active) in self.profile_list() {
                if ui.radio(active, name).clicked() {
                    self.act(Action::UseProfile(id));
                    ui.close();
                }
            }
            ui.separator();
            if ui.button(t("New profile…")).clicked() {
                self.act(ask_new());
                ui.close();
            }
        });
    }
}
