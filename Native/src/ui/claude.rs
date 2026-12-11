//! Settings → Claude (MCP): let Claude Desktop or Claude Code read and
//! manage tasks through `dolisty mcp` (see `crate::mcp`). Desktop only:
//! Claude starts the server as a program on this computer.

use super::pages::heading;
use super::theme;
use super::App;
use crate::i18n::t;
use crate::mcp;
use eframe::egui::{self, Ui};

impl App {
    pub(crate) fn settings_claude(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let muted = |text: String| {
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(p.muted)
        };
        heading(ui, t("Claude (MCP)"));
        ui.label(muted(t("Let Claude Desktop or Claude Code see and manage your tasks and projects. Claude starts Dolisty as a program on this computer (an MCP server) and talks to it directly; nothing goes through the internet on Dolisty's side, but what Claude reads is sent to Claude.").to_string()));
        let m = &mut self.data.settings.mcp;
        ui.checkbox(&mut m.enabled, t("Let Claude use Dolisty"));
        if !m.enabled {
            return;
        }
        ui.checkbox(
            &mut m.read_only,
            t("Read only: Claude can look at tasks but not change them"),
        );
        let command = mcp::command();

        ui.add_space(4.0);
        ui.label(egui::RichText::new(t("Claude Desktop")).strong());
        let config_file = mcp::desktop_config_file();
        ui.horizontal_wrapped(|ui| {
            if let Some(file) = &config_file {
                if ui
                    .button(t("Add to Claude Desktop"))
                    .on_hover_text(file.display().to_string())
                    .clicked()
                {
                    match mcp::add_to_desktop_config(file, &command) {
                        Ok(()) => {
                            self.toast(t("Added. Quit and reopen Claude Desktop to connect it."))
                        }
                        Err(e) => self.toast(e),
                    }
                }
            }
            if ui.button(t("Copy settings")).clicked() {
                ui.ctx().copy_text(mcp::desktop_config(&command));
                self.toast(t("Copied."));
            }
        });
        ui.label(muted(if config_file.is_some() {
            t("Or paste the copied settings into claude_desktop_config.json (Claude Desktop → Settings → Developer → Edit Config), then restart Claude Desktop.").to_string()
        } else {
            t("Claude Desktop was not found. Paste the copied settings into claude_desktop_config.json (Claude Desktop → Settings → Developer → Edit Config), then restart Claude Desktop.").to_string()
        }));

        ui.add_space(4.0);
        ui.label(egui::RichText::new(t("Claude Code")).strong());
        let line = mcp::claude_code_command(&command);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(&line)
                    .font(theme::mono(11.5))
                    .color(p.text),
            );
            if ui.button(t("Copy")).clicked() {
                ui.ctx().copy_text(line.clone());
                self.toast(t("Copied."));
            }
        });
        ui.label(muted(
            t("Run it once in a terminal. Turning this setting off stops Claude's access at once.")
                .to_string(),
        ));
    }
}
