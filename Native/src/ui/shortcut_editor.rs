//! The list of shortcuts (`?`, and in Settings) and changing them.

use super::app::{App, Dialog};
use super::commands::{self, COMMANDS};
use super::{theme, widgets};
use crate::i18n::{t, tf};
use eframe::egui::{self, vec2, Key, Ui};

/// The column with the keys: names line up whatever the keys are.
const KEYS_WIDTH: f32 = 104.0;

impl App {
    /// The shortcuts as they are, for the `?` dialog.
    pub(crate) fn shortcut_table(&self, ui: &mut Ui) {
        let p = self.pal;
        egui::Grid::new("shortcut-table")
            .num_columns(2)
            .spacing(vec2(18.0, 6.0))
            .show(ui, |ui| {
                for command in COMMANDS {
                    let Some(keys) = self.keys_of(command.id) else {
                        continue;
                    };
                    widgets::keycap(ui, &p, &keys);
                    ui.label(t(command.name));
                    ui.end_row();
                }
                widgets::keycap(ui, &p, "Esc");
                ui.label(t("Close, or clear the selection"));
                ui.end_row();
            });
    }

    /// Settings → Keyboard shortcuts.
    pub(crate) fn shortcut_editor(&mut self, ui: &mut Ui) {
        let p = self.pal;
        ui.label(
            egui::RichText::new(t("Every command, with its keys. Commands without keys can be given some; all of them are also in the command palette."))
                .font(theme::body(12.0))
                .color(p.muted),
        );
        let mut edit = None;
        let mut reset = None;
        egui::Grid::new("shortcut-editor")
            .num_columns(3)
            .min_col_width(KEYS_WIDTH)
            .spacing(vec2(18.0, 6.0))
            .show(ui, |ui| {
                for command in COMMANDS {
                    match self.keys_of(command.id) {
                        Some(keys) => {
                            widgets::keycap(ui, &p, &keys);
                        }
                        None => {
                            ui.label(egui::RichText::new("–").color(p.muted));
                        }
                    }
                    let name = t(command.name);
                    ui.label(name);
                    ui.horizontal(|ui| {
                        let change = ui.small_button(t("Change…"));
                        change.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::accesskit::Role::Button,
                                true,
                                tf!("Change the keys of {command}", command = name),
                            )
                        });
                        if change.clicked() {
                            edit = Some(command.id);
                        }
                        if self.data.settings.shortcuts.contains_key(command.id) {
                            let back = ui.small_button(t("Reset"));
                            back.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::accesskit::Role::Button,
                                    true,
                                    tf!("Reset the keys of {command}", command = name),
                                )
                            });
                            if back.clicked() {
                                reset = Some(command);
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        if !self.data.settings.shortcuts.is_empty() && ui.button(t("Reset all shortcuts")).clicked()
        {
            self.data.settings.shortcuts.clear();
        }
        if let Some(command) = edit {
            self.dialog = Dialog::Shortcut {
                command,
                presses: Vec::new(),
            };
        }
        if let Some(command) = reset {
            let changes = &mut self.data.settings.shortcuts;
            let usual = command
                .keys
                .first()
                .and_then(|k| commands::read(k))
                .unwrap_or_default();
            commands::change(command.id, &usual, changes);
        }
    }

    /// Asks for a command's new keys. The presses come from
    /// [`App::shortcut_keys`].
    pub(crate) fn shortcut_dialog(&mut self, ctx: &egui::Context) {
        let Dialog::Shortcut { command, presses } = &self.dialog else {
            return;
        };
        let (id, presses) = (*command, presses.clone());
        let Some(command) = commands::by_id(id) else {
            return;
        };
        let p = self.pal;
        let title = tf!("New keys for {command}", command = t(command.name));
        let taken: Vec<&str> = if presses.is_empty() {
            Vec::new()
        } else {
            commands::taken(id, &presses, &self.data.settings.shortcuts)
                .iter()
                .map(|c| t(c.name))
                .collect()
        };
        let mut new = None;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("shortcut")).show(ctx, |ui| {
            ui.set_width(super::app::dialog_width(400.0, ctx));
            ui.label(egui::RichText::new(&title).font(theme::display(17.0)));
            ui.label(
                egui::RichText::new(t("Press the keys: one combination, or two one after the other."))
                    .color(p.muted),
            );
            ui.add_space(6.0);
            let shown = commands::show(&presses);
            ui.horizontal(|ui| {
                ui.set_min_height(24.0);
                if presses.is_empty() {
                    ui.label(egui::RichText::new("…").color(p.muted));
                } else {
                    super::a11y::live(&widgets::keycap(ui, &p, &shown));
                }
            });
            if !taken.is_empty() {
                let warning = ui.label(
                    egui::RichText::new(tf!(
                        "Used by: {commands}. Saving takes the keys away from there.",
                        commands = taken.join(", ")
                    ))
                    .color(p.accent_text),
                );
                super::a11y::live(&warning);
            }
            ui.add_space(6.0);
            // Enter is no shortcut, so it can save, unless a button has it.
            let enter = ctx.memory(|m| m.focused().is_none())
                && ui.input(|i| i.key_pressed(Key::Enter));
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, &p, t("Save")).clicked() || enter {
                    if presses.is_empty() {
                        close = true;
                    } else {
                        new = Some(presses.clone());
                    }
                }
                if widgets::quiet_button(ui, &p, t("No keys")).clicked() {
                    new = Some(Vec::new());
                }
                if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        super::a11y::dialog(&response.response, &title);
        if let Some(presses) = new {
            commands::change(id, &presses, &mut self.data.settings.shortcuts);
            self.settings_changed();
            close = true;
        }
        if close || response.should_close() {
            self.dialog = Dialog::None;
        }
    }
}
