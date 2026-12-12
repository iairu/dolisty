//! Integrations → AI apps (MCP): let Claude Desktop, Claude Code, Cursor,
//! VS Code, Windsurf, Gemini CLI, LM Studio, Codex and other MCP clients
//! read and manage tasks through `dolisty mcp` (see `crate::mcp`). Desktop
//! only: the AI app starts the server as a program on this computer.

use super::theme;
use super::App;
use crate::i18n::{t, tf};
use crate::mcp::{self, Client};
use eframe::egui::{self, Ui};

impl App {
    pub(crate) fn integration_ai(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let muted = |text: String| {
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(p.muted)
        };
        super::widgets::link_label(ui, muted(t("Let AI apps such as Claude, Cursor or VS Code see and manage your tasks and projects. The app starts Dolisty as a program on this computer (an MCP server) and talks to it directly; nothing goes through the internet on Dolisty's side, but what the app reads is sent to its AI service.").to_string()));
        let m = &mut self.data.settings.mcp;
        ui.checkbox(&mut m.enabled, t("Let AI apps use Dolisty"));
        if !m.enabled {
            return;
        }
        ui.checkbox(
            &mut m.read_only,
            t("Read only: AI apps can look at tasks but not change them"),
        );
        let command = mcp::command();

        for client in Client::ALL {
            ui.add_space(6.0);
            let file = client.config_file();
            let added = file.as_ref().is_some_and(|f| mcp::in_config(client, f));
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(client.name()).strong());
                let (status, colour) = match (&file, added) {
                    (None, _) => (t("Not found on this computer"), p.muted),
                    (Some(_), true) => (t("Added"), p.accent_text),
                    (Some(_), false) => (t("Not added"), p.muted),
                };
                ui.label(
                    egui::RichText::new(status)
                        .font(theme::body(12.0))
                        .color(colour),
                );
            });
            ui.horizontal_wrapped(|ui| {
                if let Some(file) = &file {
                    let label = if added {
                        t("Update")
                    } else {
                        t("Add to this app")
                    };
                    if ui
                        .button(label)
                        .on_hover_text(file.display().to_string())
                        .clicked()
                    {
                        match mcp::add_to_config(client, file, &command) {
                            Ok(()) if client == Client::ClaudeDesktop => self
                                .toast(t("Added. Quit and reopen Claude Desktop to connect it.")),
                            Ok(()) => self.toast(tf!(
                                "Added. Restart {app} to connect it.",
                                app = client.name()
                            )),
                            Err(e) => self.toast(e),
                        }
                    }
                    if added && ui.button(t("Remove")).clicked() {
                        match mcp::remove_from_config(client, file) {
                            Ok(()) => self.toast(tf!("Removed from {app}.", app = client.name())),
                            Err(e) => self.toast(e),
                        }
                    }
                }
                if ui
                    .button(t("Copy settings"))
                    .on_hover_text(client.snippet(&command))
                    .clicked()
                {
                    ui.ctx().copy_text(client.snippet(&command));
                    self.toast(t("Copied."));
                }
            });
            let (file, menu) = client.file_and_menu();
            super::widgets::link_label(
                ui,
                muted(tf!(
                    "Its settings file is {file} ({menu}). Restart the app after a change.",
                    file = file,
                    menu = menu
                )),
            );
        }

        for (name, line) in [
            (t("Claude Code"), mcp::claude_code_command(&command)),
            ("Codex CLI", mcp::codex_command(&command)),
        ] {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(name).strong());
            self.copy_line(ui, &line);
        }
        super::widgets::link_label(ui, muted(t("Run it once in a terminal.").to_string()));

        ui.add_space(6.0);
        ui.label(egui::RichText::new(t("Other AI apps")).strong());
        super::widgets::link_label(ui, muted(t("Any app that runs local MCP servers over standard input and output can use Dolisty: give it this program with the argument mcp.").to_string()));
        self.copy_line(ui, &format!("{command} mcp"));
        ui.add_space(4.0);
        super::widgets::link_label(
            ui,
            muted(t("Turning this setting off stops every app's access at once.").to_string()),
        );
    }
}
