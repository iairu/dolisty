//! The assistant pane: a chat on the right of the window, answered by a
//! model of the user's own Ollama server (see `crate::ollama`). Nothing
//! is sent anywhere else.
//!
//! The model is told today's date and, unless Settings say otherwise, the
//! open tasks. Tasks it suggests come back as lines starting with `+ `,
//! written in quick-add syntax, and each gets an Add button: the model
//! never changes the list by itself.

use super::app::{Action, App};
use super::theme;
use super::widgets;
use crate::i18n::{t, t_dyn, tf, tn};
use crate::ollama::{self, Event, Message, Server};
use eframe::egui::{self, vec2, Color32, CornerRadius, Id, Key, Ui};
use std::collections::HashSet;
use std::sync::mpsc::Receiver;

/// How many open tasks the model is told about at most.
const TASKS_SHARED: usize = 150;
pub const MIN_WIDTH: f32 = 280.0;
pub const MAX_WIDTH: f32 = 720.0;

/// The widest the pane may be in a window this wide: half of it.
pub fn max_width(window: f32) -> f32 {
    (window * 0.5).clamp(MIN_WIDTH, MAX_WIDTH)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub from_user: bool,
    pub text: String,
    /// The answer could not be had; `text` says why.
    pub failed: bool,
}

/// The conversation and the connection, kept while the window is open.
#[derive(Default)]
pub struct Assistant {
    pub turns: Vec<Turn>,
    pub input: String,
    pub server: Option<Server>,
    /// The addresses tried, and why each failed, when none answered.
    pub not_found: Option<Vec<(String, String)>>,
    finding: Option<Receiver<Event>>,
    /// The address setting the last search was made for.
    searched: Option<String>,
    chat: Option<ollama::Chat>,
    /// The model is reasoning and has not written anything yet.
    pub thinking: bool,
    pub focus_input: bool,
    /// Proposals already applied: (turn, line).
    applied: HashSet<(usize, usize)>,
    /// Task ids by their reference in this conversation (`t1` is the first).
    pub refs: Vec<String>,
}

impl Assistant {
    pub fn busy(&self) -> bool {
        self.chat.is_some()
    }
    pub fn searching(&self) -> bool {
        self.finding.is_some()
    }
    /// Look for the server again on the next frame.
    pub fn search_again(&mut self) {
        self.searched = None;
    }
}

/// Models often write a project with spaces as `#Two Words` at the end of a
/// suggestion, which quick add would read as `#Two`. Puts such a name in
/// quotes (`#"Two Words"`): the words after the `#` up to the modifiers that
/// end the line (dates, priority, tags), when they hold no modifier
/// themselves. Names of existing projects are left to quick add, which
/// knows them.
pub fn quote_project(line: &str, now: chrono::NaiveDateTime, projects: &[String]) -> String {
    use crate::core::parser::{parse, parse_in, Parsed};
    let Some(at) = line
        .match_indices('#')
        .map(|(i, _)| i)
        .rfind(|&i| i == 0 || line[..i].ends_with(char::is_whitespace))
    else {
        return line.to_string();
    };
    let tail = &line[at + 1..];
    if tail.starts_with(['"', '[', '“']) || tail.contains('#') {
        return line.to_string();
    }
    if parse_in(line, now, projects)
        .project
        .is_some_and(|p| p.contains(char::is_whitespace))
    {
        return line.to_string();
    }
    let words: Vec<&str> = tail.split_whitespace().collect();
    let plain = |text: &str| {
        parse(text, now)
            == Parsed {
                title: text.to_string(),
                ..Default::default()
            }
    };
    let only_modifiers = |text: &str| text.is_empty() || parse(text, now).title.trim().is_empty();
    for k in (2..=words.len()).rev() {
        let name = words[..k].join(" ");
        let rest = words[k..].join(" ");
        if plain(&name) && only_modifiers(&rest) {
            let before = line[..at].trim_end();
            let mut out = format!("{before} #\"{name}\"");
            if !rest.is_empty() {
                out.push(' ');
                out.push_str(&rest);
            }
            return out.trim_start().to_string();
        }
    }
    line.to_string()
}

impl App {
    /// The pane's width in a window this wide.
    pub fn assistant_width(&self, window: f32) -> f32 {
        self.data
            .settings
            .assistant
            .width
            .clamp(MIN_WIDTH, max_width(window))
    }

    pub fn toggle_assistant(&mut self) {
        let a = &mut self.data.settings.assistant;
        a.open = !a.open;
        if a.open {
            self.assistant.focus_input = true;
        }
        self.settings_changed();
    }

    /// What the model is told before the conversation.
    pub fn assistant_brief(&mut self) -> String {
        let now = self.now();
        let mut s = format!(
            "You are the assistant inside Dolisty, a to-do list app. Today is {}. \
             Be brief, concrete and friendly. Answer in the language the user writes in.\n\n\
             When you suggest tasks the user could add, put each one on its own line that \
             starts with \"+ \", followed by the task in Dolisty's quick-add syntax: the title, \
             then optional words such as today, tomorrow, fri, dec 24, at 5pm, every monday, \
             p1 to p4 for priority (p1 is the highest), #Project and @tag. Write a project \
             name that has spaces in double quotes after the #, as in #\"Home Renovation\", \
             and use the user's existing project names when they fit. The user adds those \
             lines with one click.\n",
            now.format("%A, %-d %B %Y, %H:%M")
        );
        if !self.data.settings.assistant.share_tasks {
            s.push_str(
                "\nThe user has not shared their tasks with you, so you cannot change them; \
                 suggest new tasks only.\n",
            );
            return s;
        }
        s.push('\n');
        s.push_str(super::assistant_changes::BRIEF);
        let projects: Vec<String> = self
            .data
            .projects
            .iter()
            .map(|p| {
                if p.name.contains(char::is_whitespace) {
                    format!("#\"{}\"", p.name)
                } else {
                    format!("#{}", p.name)
                }
            })
            .collect();
        if !projects.is_empty() {
            s.push_str(&format!("\nThe user's projects: {}\n", projects.join(", ")));
        }
        let mut open: Vec<crate::core::model::Task> = self
            .data
            .tasks
            .iter()
            .filter(|t| !t.is_checked)
            .cloned()
            .collect();
        open.sort_by_key(|t| (t.due_date.is_none(), t.due_date, t.priority));
        if open.is_empty() {
            s.push_str("\nThe user has no open tasks.\n");
            return s;
        }
        s.push_str(&format!(
            "\nThe user's open tasks ({} in all{}), as reference | title | project | due | priority | tags:\n",
            open.len(),
            if open.len() > TASKS_SHARED {
                format!(", the first {TASKS_SHARED} by date")
            } else {
                String::new()
            }
        ));
        for t in open.iter().take(TASKS_SHARED) {
            let due = match (t.due_date, &t.due_time) {
                (Some(d), Some(time)) => format!("{d} {time}"),
                (Some(d), None) => d.to_string(),
                _ => "no date".into(),
            };
            let tags = if t.tags.is_empty() {
                "-".into()
            } else {
                t.tags
                    .iter()
                    .map(|g| format!("@{g}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let reference = self.assistant_ref(&t.id);
            s.push_str(&format!(
                "- {} | {}{} | {} | {} | p{} | {}\n",
                reference,
                if t.parent_id.is_some() {
                    "(subtask) "
                } else {
                    ""
                },
                t.display_title(),
                self.data.project_name(t.project_id.as_deref()),
                due,
                t.priority.clamp(1, 4),
                tags
            ));
        }
        if let Some(task) = self
            .detail
            .as_ref()
            .and_then(|d| self.data.task(&d.id))
            .cloned()
        {
            let reference = self.assistant_ref(&task.id);
            s.push_str(&format!(
                "\nThe task open on screen: {reference} | {}",
                task.display_title()
            ));
            if !task.notes.trim().is_empty() {
                s.push_str(&format!(" — notes: {}", task.notes.trim()));
            }
            s.push('\n');
        }
        s
    }

    /// Send what is typed to the model.
    pub fn assistant_send(&mut self, ctx: &egui::Context) {
        let text = self.assistant.input.trim().to_string();
        if text.is_empty() || self.assistant.busy() {
            return;
        }
        let Some(server) = self.assistant.server.clone() else {
            return;
        };
        let model = self.data.settings.assistant.model.clone();
        if model.is_empty() {
            return;
        }
        self.assistant.input.clear();
        self.assistant.turns.push(Turn {
            from_user: true,
            text,
            failed: false,
        });
        let mut messages = vec![Message::new("system", self.assistant_brief())];
        messages.extend(
            self.assistant
                .turns
                .iter()
                .filter(|t| !t.failed)
                .map(|t| Message::new(if t.from_user { "user" } else { "assistant" }, &t.text)),
        );
        self.assistant.turns.push(Turn {
            from_user: false,
            text: String::new(),
            failed: false,
        });
        self.assistant.thinking = false;
        let wake = ctx.clone();
        self.assistant.chat = Some(ollama::Chat::start(
            server.url,
            model,
            messages,
            move || wake.request_repaint(),
        ));
    }

    pub fn assistant_stop(&mut self) {
        if let Some(chat) = self.assistant.chat.take() {
            chat.stop();
        }
        self.assistant.thinking = false;
        if let Some(last) = self.assistant.turns.last_mut() {
            if !last.from_user && last.text.is_empty() {
                last.text = t("Stopped.").into();
                last.failed = true;
            }
        }
    }

    /// Once per frame: look for the server, and take in the answer.
    pub(crate) fn assistant_tick(&mut self, ctx: &egui::Context) {
        let settings = self.data.settings.assistant.clone();
        if settings.open
            && self.assistant.finding.is_none()
            && self.assistant.searched.as_deref() != Some(settings.url.as_str())
        {
            self.assistant.searched = Some(settings.url.clone());
            let wake = ctx.clone();
            self.assistant.finding = Some(ollama::find_in_background(settings.url, move || {
                wake.request_repaint()
            }));
        }
        if let Some(rx) = &self.assistant.finding {
            if let Ok(event) = rx.try_recv() {
                self.assistant.finding = None;
                match event {
                    Event::Found(server) => {
                        let a = &mut self.data.settings.assistant;
                        if !server.models.contains(&a.model) {
                            if let Some(first) = server.models.first() {
                                a.model = first.clone();
                                self.settings_changed();
                            }
                        }
                        self.assistant.server = Some(server);
                        self.assistant.not_found = None;
                    }
                    Event::NotFound(tried) => {
                        self.assistant.server = None;
                        self.assistant.not_found = Some(tried);
                    }
                    _ => {}
                }
            }
        }
        let Some(chat) = &self.assistant.chat else {
            return;
        };
        let mut finished = false;
        while let Ok(event) = chat.events.try_recv() {
            let Some(last) = self.assistant.turns.last_mut() else {
                break;
            };
            match event {
                Event::Token(t) => {
                    self.assistant.thinking = false;
                    last.text.push_str(&t);
                }
                Event::Thinking => self.assistant.thinking = true,
                Event::Done => finished = true,
                Event::Failed(e) => {
                    last.text = if last.text.is_empty() {
                        e
                    } else {
                        format!("{}\n\n({e})", last.text)
                    };
                    last.failed = true;
                    finished = true;
                }
                _ => {}
            }
        }
        if finished {
            self.assistant.chat = None;
            self.assistant.thinking = false;
            if self.data.settings.assistant.auto_apply {
                self.assistant_apply_last();
            }
        }
    }

    /// Apply every proposal of the last answer (Settings allow it).
    pub fn assistant_apply_last(&mut self) {
        let Some(i) = self.assistant.turns.len().checked_sub(1) else {
            return;
        };
        let turn = &self.assistant.turns[i];
        if turn.from_user || turn.failed {
            return;
        }
        for (n, proposal) in super::assistant_changes::proposals(&turn.text.clone(), self.now()) {
            if !self.assistant.applied.contains(&(i, n)) && self.assistant_apply(&proposal) {
                self.assistant.applied.insert((i, n));
            }
        }
    }

    /// The pane itself.
    pub(crate) fn assistant_pane(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let ctx = ui.ctx().clone();
        let mut close = false;
        let mut send = false;
        let mut stop = false;
        let mut apply: Vec<((usize, usize), super::assistant_changes::Proposal)> = Vec::new();

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t("Assistant")).font(theme::display(18.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::quiet_button(ui, &p, t("Close"))
                    .on_hover_text(t("Hide the assistant (A)"))
                    .clicked()
                {
                    close = true;
                }
                if !self.assistant.turns.is_empty()
                    && widgets::quiet_button(ui, &p, t("New chat"))
                        .on_hover_text(t("Start the conversation over"))
                        .clicked()
                {
                    self.assistant_stop();
                    self.assistant.turns.clear();
                    self.assistant.applied.clear();
                    self.assistant.refs.clear();
                }
            });
        });

        self.assistant_status(ui);
        ui.add_space(6.0);

        let ready = self
            .assistant
            .server
            .as_ref()
            .is_some_and(|s| !s.models.is_empty());
        let input_h = 92.0;
        let list_h = (ui.available_height() - input_h).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("assistant-chat")
            .max_height(list_h)
            .min_scrolled_height(list_h)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.assistant.turns.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(t(
                            "Ask about your tasks, plan the day, or break a big task into steps. \
                             Everything stays on this computer.",
                        ))
                        .color(p.muted),
                    );
                    if ready {
                        ui.add_space(8.0);
                        for prompt in [
                            t("Plan my day"),
                            t("What is overdue or due soon?"),
                            t("Break the open task into subtasks"),
                        ] {
                            if ui.button(prompt).clicked() {
                                self.assistant.input = prompt.into();
                                send = true;
                            }
                        }
                    }
                }
                let busy = self.assistant.busy();
                let count = self.assistant.turns.len();
                for (i, turn) in self.assistant.turns.iter().enumerate() {
                    ui.add_space(6.0);
                    if turn.from_user {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            egui::Frame::new()
                                .fill(p.accent.gamma_multiply(0.16))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_max_width(ui.available_width() * 0.85);
                                    ui.label(egui::RichText::new(&turn.text).color(p.text));
                                });
                        });
                        continue;
                    }
                    let last = i + 1 == count;
                    if turn.failed {
                        ui.label(egui::RichText::new(&turn.text).color(p.accent_text));
                        continue;
                    }
                    if turn.text.is_empty() && last && busy {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                egui::RichText::new(if self.assistant.thinking {
                                    t("Thinking…")
                                } else {
                                    t("Writing…")
                                })
                                .color(p.muted),
                            );
                        });
                        continue;
                    }
                    // Plain text in blocks, proposals as rows with a button.
                    let proposed = super::assistant_changes::proposals(&turn.text, self.now());
                    let mut block = String::new();
                    let flush = |ui: &mut Ui, block: &mut String| {
                        if !block.trim().is_empty() {
                            widgets::markdown(ui, &p, block.trim_end());
                        }
                        block.clear();
                    };
                    let streaming = busy && last;
                    for (n, line) in turn.text.lines().enumerate() {
                        let Some((_, proposal)) = proposed.iter().find(|(at, _)| *at == n) else {
                            block.push_str(line);
                            block.push('\n');
                            continue;
                        };
                        flush(ui, &mut block);
                        let done = self.assistant.applied.contains(&(i, n));
                        let described = self.assistant_describe(proposal);
                        let adds = matches!(proposal, super::assistant_changes::Proposal::Add(_));
                        ui.horizontal(|ui| {
                            let can = !done && !streaming && described.is_ok();
                            let label = match (done, adds) {
                                (true, true) => t("Added"),
                                (true, false) => t("Applied"),
                                (false, true) => t("Add"),
                                (false, false) => t("Apply"),
                            };
                            if ui
                                .add_enabled(can, egui::Button::new(label).small())
                                .on_hover_text(if adds {
                                    t("Add this task to the Inbox")
                                } else {
                                    t("Make this change; Undo takes it back")
                                })
                                .clicked()
                            {
                                apply.push(((i, n), proposal.clone()));
                            }
                            let (text, colour) = match &described {
                                Ok(text) => (text.clone(), if done { p.muted } else { p.text }),
                                Err(why) => (why.clone(), p.muted),
                            };
                            ui.add(
                                egui::Label::new(egui::RichText::new(text).color(colour)).wrap(),
                            );
                        });
                    }
                    flush(ui, &mut block);
                    let open: Vec<_> = proposed
                        .iter()
                        .filter(|(n, pr)| {
                            !self.assistant.applied.contains(&(i, *n))
                                && self.assistant_describe(pr).is_ok()
                        })
                        .collect();
                    if open.len() >= 2 && !streaming {
                        let all_adds = open.iter().all(|(_, pr)| {
                            matches!(pr, super::assistant_changes::Proposal::Add(_))
                        });
                        let label = if all_adds {
                            t("Add all")
                        } else {
                            t("Apply all")
                        };
                        if ui.button(label).clicked() {
                            apply.extend(open.iter().map(|(n, pr)| ((i, *n), pr.clone())));
                        }
                    }
                }
            });

        ui.add_space(6.0);
        let busy = self.assistant.busy();
        let hint = if ready {
            t("Ask anything. Enter sends, Shift+Enter adds a line.")
        } else {
            t("Waiting for Ollama…")
        };
        let edit = ui.add_enabled(
            ready,
            egui::TextEdit::multiline(&mut self.assistant.input)
                .hint_text(hint)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .id(Id::unique("assistant-input")),
        );
        if self.assistant.focus_input && ready {
            edit.request_focus();
            self.assistant.focus_input = false;
        }
        if edit.has_focus() {
            let enter = ui.input_mut(|i| {
                let shift = i.modifiers.shift;
                !shift && i.consume_key(egui::Modifiers::NONE, Key::Enter)
            });
            if enter {
                // The text field has already taken the new line.
                let trimmed = self.assistant.input.trim_end_matches(['\n', '\r']).len();
                self.assistant.input.truncate(trimmed);
                send = true;
            }
        }
        ui.horizontal(|ui| {
            if busy {
                if widgets::quiet_button(ui, &p, t("Stop")).clicked() {
                    stop = true;
                }
            } else {
                let can = ready && !self.assistant.input.trim().is_empty();
                ui.add_enabled_ui(can, |ui| {
                    if widgets::primary_button(ui, &p, t("Send")).clicked() {
                        send = true;
                    }
                });
            }
        });

        if stop {
            self.assistant_stop();
        }
        if send && ready {
            self.assistant_send(&ctx);
            self.assistant.focus_input = true;
        }
        for (key, proposal) in apply {
            if self.assistant_apply(&proposal) {
                self.assistant.applied.insert(key);
            }
        }
        if close {
            self.toggle_assistant();
        }
    }

    /// The server and model line, or what to do when there is none.
    fn assistant_status(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let small = |text: &str, colour: Color32| {
            egui::RichText::new(text.to_string())
                .font(theme::body(12.0))
                .color(colour)
        };
        if self.assistant.searching() && self.assistant.server.is_none() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(small(t("Looking for Ollama…"), p.muted));
            });
            return;
        }
        if let Some(server) = self.assistant.server.clone() {
            if server.models.is_empty() {
                ui.label(small(
                    &tf!(
                        "Ollama {version} has no models yet.",
                        version = server.version
                    ),
                    p.accent_text,
                ));
                ui.label(small(
                    t("Download one in a terminal, for example: ollama pull llama3.2"),
                    p.muted,
                ));
                if ui.button(t("Check again")).clicked() {
                    self.assistant.search_again();
                }
                return;
            }
            let row = vec2(ui.available_width(), ui.spacing().interact_size.y);
            ui.allocate_ui_with_layout(
                row,
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    if ui
                        .small_button(t("Refresh"))
                        .on_hover_text(t("Look for Ollama and its models again"))
                        .clicked()
                    {
                        self.assistant.search_again();
                    }
                    let model = &mut self.data.settings.assistant.model;
                    let before = model.clone();
                    egui::ComboBox::from_id_salt("assistant-model")
                        .selected_text(model.as_str())
                        .width(ui.available_width().clamp(100.0, 360.0))
                        .show_ui(ui, |ui| {
                            for m in &server.models {
                                ui.selectable_value(model, m.clone(), m);
                            }
                        })
                        .response
                        .on_hover_text(t("The model that answers"))
                        .widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::ComboBox, true, t("Model"))
                        });
                    if *model != before {
                        self.settings_changed();
                    }
                },
            );
            ui.label(small(
                &tf!(
                    "Ollama {version} at {address} ({source})",
                    version = server.version,
                    address = server.url.trim_start_matches("http://"),
                    source = t_dyn(&server.found_by)
                ),
                p.muted,
            ));
            return;
        }
        if let Some(tried) = self.assistant.not_found.clone() {
            ui.label(small(
                t("Ollama is not running, or could not be reached."),
                p.accent_text,
            ));
            ui.add_space(2.0);
            for line in [
                t("Install it from ollama.com and start it (Windows, macOS and Linux)."),
                t("In WSL, run ollama serve inside WSL. If Windows cannot reach it, start it with OLLAMA_HOST=0.0.0.0 ollama serve."),
                t("Elsewhere on the network: type its address in Settings, under Assistant."),
            ] {
                ui.label(small(&format!("•  {line}"), p.muted));
            }
            #[cfg(target_arch = "wasm32")]
            {
                // A web page may only reach Ollama when Ollama allows the
                // page's address, and only from Chrome or Edge.
                let origin = web_sys::window()
                    .and_then(|w| w.location().origin().ok())
                    .unwrap_or_default();
                ui.label(small(
                    &format!(
                        "•  {}",
                        tf!(
                            "In the browser, start Ollama with OLLAMA_ORIGINS={origin} so this page may talk to it, and allow the page to reach devices on your network if the browser asks. Chrome and Edge allow this; Safari does not.",
                            origin = origin
                        )
                    ),
                    p.muted,
                ));
            }
            egui::CollapsingHeader::new(small(t("Addresses tried"), p.muted))
                .id_salt("assistant-tried")
                .show(ui, |ui| {
                    for (url, why) in &tried {
                        ui.label(small(&format!("{url}: {why}"), p.muted));
                    }
                });
            ui.horizontal(|ui| {
                if ui.button(t("Try again")).clicked() {
                    self.assistant.search_again();
                }
                if ui.button(t("Settings")).clicked() {
                    self.act(Action::GoPage(super::app::Page::Settings));
                }
            });
        }
    }

    /// The Assistant section of the Settings page.
    pub(crate) fn settings_assistant(&mut self, ui: &mut Ui) {
        let p = self.pal;
        super::pages::heading(ui, t("Assistant"));
        let before = self.data.settings.assistant.clone();
        let a = &mut self.data.settings.assistant;
        ui.checkbox(&mut a.open, t("Show the assistant pane (A)"));
        egui::Grid::new("settings-assistant")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Ollama address"));
                ui.add(
                    egui::TextEdit::singleline(&mut a.url)
                        .hint_text(t("Automatic"))
                        .desired_width(240.0),
                )
                .on_hover_text(t(
                    "Leave empty to look on this computer, in WSL and at OLLAMA_HOST. \
                     Or type host:port, such as 192.168.1.20:11434.",
                ));
                ui.end_row();
            });
        ui.checkbox(
            &mut a.share_tasks,
            t("Tell the model about my open tasks, so it can plan with them"),
        );
        ui.checkbox(
            &mut a.auto_apply,
            t("Apply the assistant's changes without asking (Undo still takes them back)"),
        );
        let url_ok = a.url.trim().is_empty() || ollama::normalise_url(&a.url).is_some();
        if !url_ok {
            ui.label(
                egui::RichText::new(t("This is not an address Ollama can be reached at."))
                    .color(p.accent_text),
            );
        }
        let status = match (&self.assistant.server, self.assistant.searching()) {
            (_, true) => t("Looking for Ollama…").to_string(),
            (Some(s), _) => tf!(
                "Connected to Ollama {version} at {address}, {models}.",
                version = s.version,
                address = s.url.trim_start_matches("http://"),
                models = tn!("{n} model", "{n} models", s.models.len())
            ),
            (None, _) if self.assistant.not_found.is_some() => {
                t("Ollama was not found.").to_string()
            }
            (None, _) => t("Not looked for yet.").to_string(),
        };
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(status)
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            if ui.button(t("Find Ollama")).clicked() {
                self.assistant.search_again();
                // Settings may be open with the pane closed: search anyway.
                self.assistant_find_now(ui.ctx());
            }
        });
        ui.label(
            egui::RichText::new(t("Answers come from Ollama on your own computer or network; nothing is sent elsewhere."))
            .font(theme::body(12.0))
            .color(p.muted),
        );
        if self.data.settings.assistant != before {
            if self.data.settings.assistant.url != before.url {
                self.assistant.server = None;
                self.assistant.not_found = None;
            }
            if self.data.settings.assistant.open && !before.open {
                self.assistant.focus_input = true;
            }
        }
    }

    /// Start looking for the server now, pane open or not.
    fn assistant_find_now(&mut self, ctx: &egui::Context) {
        if self.assistant.finding.is_some() {
            return;
        }
        let url = self.data.settings.assistant.url.clone();
        self.assistant.searched = Some(url.clone());
        let wake = ctx.clone();
        self.assistant.finding = Some(ollama::find_in_background(url, move || {
            wake.request_repaint()
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names_with_spaces_are_quoted() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let q = |line: &str| quote_project(line, now, &["Home".to_string()]);
        assert_eq!(
            q("Vytvorenie a úprava úlohy #Demo Pôvodné Funkcie"),
            "Vytvorenie a úprava úlohy #\"Demo Pôvodné Funkcie\""
        );
        assert_eq!(
            q("Call the plumber #Home Renovation tomorrow p2 @phone"),
            "Call the plumber #\"Home Renovation\" tomorrow p2 @phone"
        );
        // One word, already quoted, or a date after the name: as it was.
        assert_eq!(q("Buy milk #Home tomorrow"), "Buy milk #Home tomorrow");
        assert_eq!(q("Buy milk today #Home"), "Buy milk today #Home");
        assert_eq!(q(r#"Tiles #"Big Job" p1"#), r#"Tiles #"Big Job" p1"#);
        assert_eq!(q("No project here"), "No project here");
        // An existing project with spaces is left to quick add.
        let known = vec!["Demo Pôvodné Funkcie".to_string()];
        assert_eq!(
            quote_project("Úloha #Demo Pôvodné Funkcie", now, &known),
            "Úloha #Demo Pôvodné Funkcie"
        );
        // And the quoted line lands in the right project.
        let parsed = crate::core::parser::parse(&q("Úloha #Demo Pôvodné Funkcie p3"), now);
        assert_eq!(parsed.project.as_deref(), Some("Demo Pôvodné Funkcie"));
        assert_eq!(parsed.title, "Úloha");
        assert_eq!(parsed.priority, Some(3));
    }
}
