//! The Integrations page: everything Dolisty connects to, as cards with
//! their state, and the setup of the one that is open. AI apps (MCP) and
//! webhooks are set up here; the others open their part of Settings or
//! show it in place.

use super::app::{Action, App, Export};
use super::pages::page_frame;
use super::theme;
use crate::core::webhook::{self, Kind, Webhook};
use crate::i18n::{t, tf, tn};
use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
};

/// The integrations, in the order the page shows them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Integration {
    #[default]
    Ai,
    Webhooks,
    Calendars,
    Cloud,
    Wifi,
    Assistant,
    Capture,
    Automation,
    Import,
}

impl Integration {
    pub const ALL: [Integration; 9] = [
        Integration::Ai,
        Integration::Webhooks,
        Integration::Calendars,
        Integration::Cloud,
        Integration::Wifi,
        Integration::Assistant,
        Integration::Capture,
        Integration::Automation,
        Integration::Import,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Integration::Ai => t("AI apps (MCP)"),
            Integration::Webhooks => t("Webhooks"),
            Integration::Calendars => t("Calendars"),
            Integration::Cloud => t("Cloud sync"),
            Integration::Wifi => t("Sync over Wi-Fi"),
            Integration::Assistant => t("Ollama assistant"),
            Integration::Capture => t("Browser and email"),
            Integration::Automation => t("Command line and links"),
            Integration::Import => t("Import and export"),
        }
    }

    fn blurb(self) -> &'static str {
        match self {
            Integration::Ai => t("Claude, Cursor, VS Code, Windsurf, Gemini CLI, LM Studio and Codex read and manage your tasks."),
            Integration::Webhooks => t("Zapier, Make, n8n, IFTTT, Home Assistant, Slack and Discord hear about changes."),
            Integration::Calendars => t("Keep an .ics copy of dated tasks, and show events from Google, Outlook or iCloud."),
            Integration::Cloud => t("Sync every device through your own Dropbox or WebDAV storage."),
            Integration::Wifi => t("Computers and phones on the same network keep the same tasks, with no server."),
            Integration::Assistant => t("Plan and add tasks by chatting with a model that runs on your computer."),
            Integration::Capture => t("Save web pages with a bookmark, and turn emails into tasks."),
            Integration::Automation => t("Add, list and finish tasks from scripts, launchers and Shortcuts."),
            Integration::Import => t("Bring tasks over from Todoist, TickTick and Microsoft To Do, or take them anywhere."),
        }
    }
}

/// What a card says about its integration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    Ready,
    DesktopOnly,
    NotInWeb,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::On => t("On"),
            State::Off => t("Off"),
            State::Ready => t("Ready"),
            State::DesktopOnly => t("Desktop app only"),
            State::NotInWeb => t("Not in the web app"),
        }
    }
}

impl App {
    /// Whether an integration is in use.
    pub fn integration_state(&self, which: Integration) -> State {
        let s = &self.data.settings;
        let on = |b: bool| if b { State::On } else { State::Off };
        match which {
            Integration::Ai if crate::WEB => State::DesktopOnly,
            Integration::Ai => on(s.mcp.enabled),
            Integration::Webhooks => on(s.webhooks.iter().any(|h| h.enabled && h.usable())),
            Integration::Calendars => {
                on(!s.ics_export.trim().is_empty() || !s.calendar_files.is_empty())
            }
            Integration::Cloud => on(s.cloud.enabled),
            Integration::Wifi if !crate::net::AVAILABLE => State::NotInWeb,
            Integration::Wifi => on(s.sync.enabled),
            Integration::Assistant => on(s.assistant.open),
            Integration::Capture if s.mail_inbox.enabled && !crate::WEB => State::On,
            Integration::Capture | Integration::Automation | Integration::Import => State::Ready,
        }
    }

    pub(crate) fn integrations_page(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let before = self.data.settings.clone();
        page_frame(ui, |ui| {
            ui.label(egui::RichText::new(t("Integrations")).font(theme::display(22.0)));
            ui.label(
                egui::RichText::new(t("Connect Dolisty to AI apps, automation services, calendars and your own storage. Everything runs from this device: nothing goes through a Dolisty server."))
                    .font(theme::body(12.5))
                    .color(p.muted),
            );
            ui.add_space(8.0);
            let picked = self.integration_cards(ui);
            ui.add_space(12.0);
            let open = self.integration;
            let panel = egui::Frame::new()
                .fill(p.sidebar)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Those shown as they are in Settings bring their own heading.
                    let own_heading = matches!(
                        open,
                        Integration::Cloud | Integration::Assistant | Integration::Capture
                    );
                    if !own_heading {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(open.title()).font(theme::display(17.0)));
                            let state = self.integration_state(open);
                            ui.label(
                                egui::RichText::new(state.label())
                                    .font(theme::body(12.0))
                                    .color(if state == State::On {
                                        p.accent_text
                                    } else {
                                        p.muted
                                    }),
                            );
                        });
                    }
                    self.integration_detail(ui, open);
                });
            // One card to a row: the setup is far below the card, so go there.
            if picked && ui.available_width() < 480.0 {
                panel.response.scroll_to_me(Some(egui::Align::TOP));
            }
        });
        if self.data.settings != before {
            self.settings_changed();
        }
    }

    /// The cards, two or three to a row; a click opens one. Returns
    /// whether one was clicked.
    fn integration_cards(&mut self, ui: &mut Ui) -> bool {
        let mut picked = false;
        let p = self.pal;
        let gap = 10.0;
        let width = ui.available_width();
        let columns = if width >= 780.0 {
            3
        } else if width >= 480.0 {
            2
        } else {
            1
        };
        let card_w = (width - gap * (columns - 1) as f32) / columns as f32;
        let inner = card_w - 28.0;
        for row in Integration::ALL.chunks(columns) {
            // Lay the texts out first: the row is as tall as its tallest card.
            let laid: Vec<_> = row
                .iter()
                .map(|&which| {
                    let state = self.integration_state(which);
                    let title = ui.painter().layout(
                        which.title().to_string(),
                        theme::body(14.0),
                        p.text,
                        inner - 70.0,
                    );
                    let blurb = ui.painter().layout(
                        which.blurb().to_string(),
                        theme::body(12.0),
                        p.muted,
                        inner,
                    );
                    (which, state, title, blurb)
                })
                .collect();
            let height = laid
                .iter()
                .map(|(_, _, title, blurb)| title.size().y + blurb.size().y + 30.0)
                .fold(76.0, f32::max);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (which, state, title, blurb) in laid {
                    let (rect, response) =
                        ui.allocate_exact_size(vec2(card_w, height), Sense::click());
                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let selected = self.integration == which;
                    let name = which.title().to_string();
                    response.widget_info(move || {
                        WidgetInfo::selected(Role::Button, true, selected, &name)
                    });
                    let painter = ui.painter();
                    let fill = if selected {
                        p.accent.gamma_multiply(if p.dark { 0.22 } else { 0.12 })
                    } else if response.hovered() {
                        p.hover
                    } else {
                        p.sidebar
                    };
                    painter.rect(
                        rect,
                        CornerRadius::same(10),
                        fill,
                        if selected {
                            Stroke::new(1.5, p.accent)
                        } else {
                            p.line_stroke()
                        },
                        StrokeKind::Inside,
                    );
                    let at = rect.left_top() + vec2(14.0, 12.0);
                    let title_h = title.size().y;
                    painter.galley(at, title, p.text);
                    let (chip, colour) = match state {
                        State::On => (state.label(), p.accent_text),
                        _ => (state.label(), p.muted),
                    };
                    painter.text(
                        pos2(rect.right() - 14.0, rect.top() + 14.0),
                        Align2::RIGHT_TOP,
                        chip,
                        theme::mono(10.5),
                        colour,
                    );
                    if state == State::On {
                        painter.circle_filled(
                            pos2(
                                rect.right() - 14.0 - chip_width(ui, chip) - 8.0,
                                rect.top() + 20.0,
                            ),
                            3.5,
                            p.accent,
                        );
                    }
                    painter.galley(at + vec2(0.0, title_h + 6.0), blurb, p.muted);
                    if response.clicked() {
                        self.integration = which;
                        picked = true;
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
        picked
    }

    fn integration_detail(&mut self, ui: &mut Ui, which: Integration) {
        match which {
            Integration::Ai => {
                #[cfg(not(target_arch = "wasm32"))]
                self.integration_ai(ui);
                #[cfg(target_arch = "wasm32")]
                self.muted(ui, t("AI apps start Dolisty as a program on the computer, so this needs the desktop app for Windows, Mac or Linux. Its tasks can sync with this web app through Dropbox or WebDAV."));
            }
            Integration::Webhooks => self.integration_webhooks(ui),
            Integration::Calendars => self.integration_calendars(ui),
            Integration::Cloud => self.settings_cloud(ui),
            Integration::Wifi => {
                self.muted(ui, t("Computers on the same network with the same sync code keep the same tasks. Nothing goes through a server: they talk to each other directly, encrypted with the code."));
                if crate::net::AVAILABLE {
                    if ui.button(t("Open sync settings")).clicked() {
                        self.open_settings_at(ui.ctx(), t("Sync between computers"));
                    }
                } else {
                    self.muted(ui, t("A web page cannot talk to other devices directly: use the desktop or phone app, or Cloud sync."));
                }
            }
            Integration::Assistant => self.settings_assistant(ui),
            Integration::Capture => self.settings_capture(ui),
            Integration::Automation => self.integration_automation(ui),
            Integration::Import => {
                self.muted(ui, t("Dolisty and 2DoListy backups, Todoist and TickTick exports, CSV files from Microsoft To Do, Outlook and others, .ics to-do lists, and dashed or indented text lists (.txt, .md)"));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t("Import…")).clicked() {
                        self.actions.push(Action::Import);
                    }
                    if ui.button(t("Export CSV…")).clicked() {
                        self.actions.push(Action::Export(Export::Csv));
                    }
                    if ui.button(t("Export JSON backup…")).clicked() {
                        self.actions.push(Action::Export(Export::Json));
                    }
                });
                self.muted(ui, t("Or drop the file on this window."));
            }
        }
    }

    pub(crate) fn muted(&self, ui: &mut Ui, text: &str) {
        super::widgets::link_label(
            ui,
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(self.pal.muted),
        );
    }

    /// A line of code to type somewhere, with a Copy button.
    pub(crate) fn copy_line(&mut self, ui: &mut Ui, line: &str) {
        let p = self.pal;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(line)
                    .font(theme::mono(11.5))
                    .color(p.text),
            );
            if ui.button(t("Copy")).clicked() {
                ui.ctx().copy_text(line.to_string());
                self.toast(t("Copied."));
            }
        });
    }

    fn integration_calendars(&mut self, ui: &mut Ui) {
        let s = &self.data.settings;
        let copy = s.ics_export.trim().to_string();
        let followed = s.calendar_files.len();
        if !crate::WEB {
            if copy.is_empty() {
                self.muted(ui, t("No .ics copy of your tasks is kept."));
            } else {
                self.muted(
                    ui,
                    &tf!(
                        "An .ics copy of dated tasks is kept at {path}.",
                        path = copy
                    ),
                );
            }
        }
        if followed == 0 {
            self.muted(ui, t("No calendars are shown yet."));
        } else {
            self.muted(
                ui,
                &tn!(
                    "Events from {n} calendar show in the calendar views.",
                    "Events from {n} calendars show in the calendar views.",
                    followed
                ),
            );
        }
        self.muted(ui, t("Subscribe Outlook, Thunderbird or Apple Calendar to the .ics copy, and follow Google, Outlook or iCloud calendars by their secret iCal address."));
        let feed = self.data.settings.cloud.feed_url.trim().to_string();
        if self.data.settings.cloud.feed && !feed.is_empty() {
            self.muted(
                ui,
                &tf!(
                    "Your calendar feed for Google Calendar and other apps: {address}",
                    address = feed
                ),
            );
        } else {
            self.muted(ui, t("For Google Calendar, turn on the calendar feed under Cloud sync: it gives the .ics a link to subscribe to."));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("Open calendar settings")).clicked() {
                self.open_settings_at(ui.ctx(), t("Calendars"));
            }
            if ui.button(t("Export dated tasks as .ics…")).clicked() {
                self.actions.push(Action::Export(Export::Ics));
            }
        });
    }

    fn integration_automation(&mut self, ui: &mut Ui) {
        self.muted(ui, t("Scripts, launchers and automation tools can add, list and complete tasks without opening the window. A running Dolisty picks the changes up."));
        if !crate::WEB {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("Command line")).strong());
            for line in [
                "dolisty add \"Call the dentist tomorrow 9am #Health p2\"",
                "dolisty list today",
                "dolisty list \"p1 | @work\"",
                "dolisty done 3f2a",
                "dolisty export-ics dolisty.ics",
            ] {
                self.copy_line(ui, line);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let path = crate::mcp::command();
                self.muted(
                    ui,
                    &tf!(
                        "Run dolisty help for every command. If the terminal does not find dolisty, use its full path: {path}",
                        path = path
                    ),
                );
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("Links")).strong());
            self.copy_line(ui, "dolisty:add?text=Buy%20milk%20tomorrow%20%23Home");
            self.muted(ui, t("Any app that opens links can add a task: Apple Shortcuts, Raycast, Alfred, PowerToys, Stream Deck or a notes app. The text is read like quick add; notes= and url= are kept with the task."));
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("Ideas")).strong());
            for idea in [
                t("Task Scheduler on Windows, or cron on Mac and Linux: run dolisty add every Monday to plan the week."),
                t("n8n or Home Assistant on this computer: an Execute Command or shell_command step can run dolisty add."),
                t("Apple Shortcuts: an Open URLs action with a dolisty:add link, or Run Shell Script with dolisty add."),
            ] {
                self.muted(ui, &format!("• {idea}"));
            }
        } else {
            #[cfg(target_arch = "wasm32")]
            let address = crate::web::page_address();
            #[cfg(not(target_arch = "wasm32"))]
            let address = String::from("https://dolisty.app/app/");
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t("Links")).strong());
            self.copy_line(
                ui,
                &format!("{address}?add&text=Buy%20milk%20tomorrow%20%23Home"),
            );
            self.muted(ui, t("Opening this address adds a task to the web app in this browser: use it from bookmarks, launchers or Apple Shortcuts. The text is read like quick add."));
            self.muted(
                ui,
                t("The desktop app also has a command line for scripts."),
            );
        }
    }

    fn integration_webhooks(&mut self, ui: &mut Ui) {
        let p = self.pal;
        self.muted(ui, t("Post each change to a web address, so another service can act on it: add a row to a sheet with Zapier or Make, run an n8n workflow, flash a light with Home Assistant, or post to a Slack or Discord channel. Only changes made on this device are sent, straight from this device."));
        if crate::WEB {
            self.muted(ui, t("In the web app the browser may block services that do not accept requests from web pages (Slack, for one). The desktop app can post to any address."));
        }
        let projects: Vec<(String, String)> = self
            .data
            .projects
            .iter()
            .map(|pr| (pr.id.clone(), pr.name.clone()))
            .collect();
        let mut test = None;
        let mut remove = None;
        let events = [
            (webhook::ADDED, t("a task is added")),
            (webhook::COMPLETED, t("a task is completed")),
            (webhook::REOPENED, t("a task is reopened")),
            (webhook::UPDATED, t("a task changes")),
            (webhook::DELETED, t("a task is deleted")),
        ];
        for (i, hook) in self.data.settings.webhooks.iter_mut().enumerate() {
            ui.add_space(6.0);
            egui::Frame::new()
                .stroke(p.line_stroke())
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let id = ui.make_persistent_id(("webhook", &hook.id));
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut hook.enabled, "")
                            .widget_info(|| WidgetInfo::selected(Role::CheckBox, true, hook.enabled, t("Webhook on")));
                        ui.add(
                            egui::TextEdit::singleline(&mut hook.name)
                                .hint_text(t("Name, such as Zapier: done tasks"))
                                .desired_width(240.0)
                                .id(id.with("name")),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut hook.url)
                                .hint_text("https://hooks.zapier.com/hooks/catch/…")
                                .desired_width(ui.available_width().min(460.0))
                                .id(id.with("url")),
                        );
                        if let Some(service) = Kind::of(&hook.url).name() {
                            ui.label(
                                egui::RichText::new(tf!("{service} message", service = service))
                                    .font(theme::body(12.0))
                                    .color(p.accent_text),
                            );
                        }
                    });
                    if !hook.url.trim().is_empty() && !hook.usable() {
                        ui.label(
                            egui::RichText::new(t("Type an address that starts with https:// first."))
                                .font(theme::body(12.0))
                                .color(p.accent_text),
                        );
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t("Send when"));
                        for (event, label) in events {
                            let mut on = hook.wants(event);
                            if ui.checkbox(&mut on, label).changed() {
                                if hook.events.is_empty() {
                                    hook.events = webhook::EVENTS.iter().map(|e| e.to_string()).collect();
                                }
                                hook.events.retain(|e| e != event);
                                if on {
                                    hook.events.push(event.to_string());
                                }
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(t("Project"));
                        let shown = hook
                            .project_id
                            .as_ref()
                            .and_then(|id| projects.iter().find(|(pid, _)| pid == id))
                            .map(|(_, name)| name.clone())
                            .unwrap_or_else(|| t("Every project").to_string());
                        egui::ComboBox::from_id_salt(id.with("project"))
                            .selected_text(shown)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut hook.project_id, None, t("Every project"));
                                for (pid, name) in &projects {
                                    ui.selectable_value(&mut hook.project_id, Some(pid.clone()), name);
                                }
                            })
                            .response
                            .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, t("Project")));
                    });
                    ui.horizontal_wrapped(|ui| {
                        if hook.secret.is_empty() {
                            if ui
                                .button(t("Sign requests"))
                                .on_hover_text(t("Adds the header X-Dolisty-Signature: sha256= and the HMAC-SHA256 of the body, so the receiving end can check the request came from you."))
                                .clicked()
                            {
                                hook.secret = webhook::new_secret();
                            }
                        } else {
                            ui.label(t("Signing secret"));
                            ui.label(egui::RichText::new(&hook.secret).font(theme::mono(11.0)));
                            if ui.small_button(t("Copy")).clicked() {
                                crate::clipboard::copy_secret(ui.ctx(), &hook.secret);
                            }
                            if ui.small_button(t("Stop signing")).clicked() {
                                hook.secret.clear();
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t("Send a test")).clicked() {
                            test = Some(hook.clone());
                        }
                        if ui.button(t("Remove")).clicked() {
                            remove = Some(i);
                        }
                        if let Some(last) = super::webhooks::last(&hook.id) {
                            ui.label(
                                egui::RichText::new(tf!(
                                    "Last sent at {time}: {result}",
                                    time = last.at,
                                    result = last.text
                                ))
                                .font(theme::body(12.0))
                                .color(if last.ok { p.muted } else { p.accent_text }),
                            );
                        }
                    });
                });
        }
        if let Some(i) = remove {
            self.data.settings.webhooks.remove(i);
        }
        ui.add_space(6.0);
        if ui.button(t("Add a webhook")).clicked() {
            self.data.settings.webhooks.push(Webhook::default());
        }
        if let Some(hook) = test {
            self.hook_test(&hook);
        }

        ui.add_space(8.0);
        ui.label(egui::RichText::new(t("Where to get an address")).strong());
        for how in [
            t("Zapier: start a Zap with Webhooks by Zapier → Catch Hook, and paste its address."),
            t("Make: start a scenario with Webhooks → Custom webhook, and paste its address."),
            t("n8n: add a Webhook node set to POST, and paste its production URL."),
            t("IFTTT: use the Webhooks trigger \"Receive a web request\" and paste https://maker.ifttt.com/trigger/<event>/with/key/<your key>. Dolisty sends the title as value1, the event as value2 and the due date or project as value3."),
            t("Slack and Discord: paste an incoming webhook address; Dolisty posts a short message to the channel."),
            t("Home Assistant: make an automation with a Webhook trigger, and paste http://homeassistant.local:8123/api/webhook/<id>."),
        ] {
            self.muted(ui, &format!("• {how}"));
        }
        egui::CollapsingHeader::new(t("What Dolisty sends"))
            .id_salt("webhook-example")
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(EXAMPLE)
                        .font(theme::mono(11.0))
                        .color(p.text),
                );
                self.muted(ui, t("Events: task.added, task.completed, task.reopened, task.updated, task.deleted and test. The header X-Dolisty-Event names it too."));
            });
    }
}

/// The body of a webhook for Zapier, Make, n8n and the like.
const EXAMPLE: &str = r#"POST <your address>
Content-Type: application/json
X-Dolisty-Event: task.completed

{
  "event": "task.completed",
  "occurredAt": "2026-12-11T09:30:00",
  "source": "dolisty",
  "device": "Laptop",
  "summary": "Completed: Send the invoice (Work)",
  "task": {
    "id": "6f1c…", "title": "Send the invoice", "notes": "",
    "completed": true, "priority": 2,
    "dueDate": "2026-12-11", "dueTime": "09:00",
    "project": "Work", "tags": ["billing"],
    "parentTitle": null, …
  }
}"#;

fn chip_width(ui: &Ui, text: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_string(), theme::mono(10.5), Color32::WHITE)
        .size()
        .x
}
