//! Shared projects in the window: the Share dialog on a project's menu,
//! joining one from Settings, and keeping them in step (see
//! `crate::cloud::shares`).

use super::settings_search::Named;
use super::app::App;
use super::pages::heading;
use super::{theme, widgets};
use crate::cloud;
use crate::core::model::ShareSettings;
use crate::i18n::{t, tf};
use eframe::egui::{self, vec2, Id, Ui};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

const MIN_PASSPHRASE: usize = 8;

/// The Share or Join form while it is open.
#[derive(Default)]
pub struct ShareUi {
    /// Sharing this project; `Some("")` joins one.
    pub open: Option<String>,
    pub address: String,
    pub user: String,
    pub password: String,
    pub passphrase: String,
    pub show: bool,
    /// The invitation link pasted to join.
    pub invitation: String,
    /// The WebDAV form is open (invitations are the default).
    pub webdav: bool,
    /// The server check under way, and the share it is for.
    pub checking: Option<(Receiver<Result<(), String>>, ShareSettings)>,
    pub error: Option<String>,
}

impl App {
    /// Open the Share dialog for a project, filled in from the cloud
    /// sync's WebDAV sign-in when there is one.
    pub fn open_share(&mut self, project_id: &str) {
        let c = &self.data.settings.cloud;
        let existing = self
            .data
            .settings
            .shares
            .iter()
            .find(|s| s.project_id == project_id)
            .cloned();
        self.share_ui = match existing {
            Some(s) => ShareUi {
                open: Some(project_id.into()),
                webdav: !cloud::invite::is_invitation(&s),
                address: s.webdav_url,
                user: s.webdav_user,
                password: s.webdav_password,
                passphrase: s.passphrase,
                ..Default::default()
            },
            None => {
                let name = self.data.project_name(Some(project_id));
                let file: String = name
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '-' })
                    .collect();
                let folder = if c.provider == "webdav" {
                    c.webdav_url.trim().trim_end_matches('/').to_string()
                } else {
                    String::new()
                };
                ShareUi {
                    open: Some(project_id.into()),
                    address: if folder.is_empty() {
                        String::new()
                    } else {
                        format!("{folder}/{}.dolisty", file.trim_matches('-'))
                    },
                    user: if c.provider == "webdav" {
                        c.webdav_user.clone()
                    } else {
                        String::new()
                    },
                    password: if c.provider == "webdav" {
                        c.webdav_password.clone()
                    } else {
                        String::new()
                    },
                    ..Default::default()
                }
            }
        };
    }

    /// Once per frame: start and stop shares, take in what arrived, and
    /// finish a server check.
    pub(crate) fn share_tick(&mut self, ctx: &egui::Context) {
        if let Some((rx, settings)) = &self.share_ui.checking {
            if let Ok(result) = rx.try_recv() {
                let settings = settings.clone();
                self.share_ui.checking = None;
                match result {
                    Ok(()) => self.add_share(settings),
                    Err(e) => self.share_ui.error = Some(e),
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.fixed_now.is_some()
            || self.data.settings.shares.is_empty() && self.shares.is_empty()
        {
            return;
        }
        let wake = ctx.clone();
        let tracker = &mut self.tracker;
        let (history, mut mark) = (&self.history, None);
        let took = self.shares.tick(
            &mut self.data,
            Arc::new(move || wake.request_repaint()),
            // Changes made here get their stamps first, so they win over
            // older copies from the file.
            &mut |d| {
                tracker.stamp(d);
                if mark.is_none() {
                    mark = history.mark(d);
                }
            },
        );
        if took.data {
            self.history.rebase(mark, &self.data);
            self.reset_tracker();
            self.after_history();
            self.touch();
        }
        if took.settings {
            self.settings_changed();
        }
        if !self.shares.is_empty() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    fn add_share(&mut self, settings: ShareSettings) {
        let joining = settings.project_id.is_empty();
        let shares = &mut self.data.settings.shares;
        match shares
            .iter_mut()
            .find(|s| !joining && s.project_id == settings.project_id)
        {
            Some(s) => *s = settings.clone(),
            None => shares.push(settings.clone()),
        }
        let me = self.data.settings.your_name.trim().to_string();
        if !joining && !me.is_empty() {
            if let Some(p) = self
                .data
                .projects
                .iter_mut()
                .find(|p| p.id == settings.project_id)
            {
                if !p.members.iter().any(|m| m.eq_ignore_ascii_case(&me)) {
                    p.members.push(me);
                }
            }
        }
        self.share_ui = ShareUi::default();
        self.settings_changed();
        self.toast(if joining {
            t("Joined. The project appears once it has been read.")
        } else if cloud::invite::is_invitation(&settings) {
            t("Invitation link copied. Send it to the people you want in this project.")
        } else {
            t("Shared. Send the others the address and the passphrase.")
        });
    }

    /// Stop sharing a project here. Its tasks stay.
    pub(crate) fn stop_share(&mut self, project_id: &str) {
        self.data
            .settings
            .shares
            .retain(|s| s.project_id != project_id);
        self.settings_changed();
        self.toast(t("Stopped sharing. The tasks stay here."));
    }

    pub(crate) fn is_shared(&self, project_id: &str) -> bool {
        self.data
            .settings
            .shares
            .iter()
            .any(|s| s.project_id == project_id)
    }

    /// The Share or Join dialog.
    pub(crate) fn share_dialog(&mut self, ctx: &egui::Context) {
        let Some(project_id) = self.share_ui.open.clone() else {
            return;
        };
        let p = self.pal;
        let joining = project_id.is_empty();
        let shared = !joining && self.is_shared(&project_id);
        let title = if joining {
            t("Join a shared project").to_string()
        } else {
            tf!(
                "Share \"{project}\"",
                project = self.data.project_name(Some(&project_id))
            )
        };
        let members: Vec<String> = self
            .data
            .projects
            .iter()
            .find(|pr| pr.id == project_id)
            .map(|pr| pr.members.clone())
            .unwrap_or_default();
        let mut close = false;
        let mut go = false;
        let mut stop = false;
        let mut invite = false;
        let mut join_link = false;
        let mut copied = false;
        let invited = self
            .data
            .settings
            .shares
            .iter()
            .find(|s| !joining && s.project_id == project_id && cloud::invite::is_invitation(s))
            .cloned();
        let waiting = self.share_ui.checking.is_some();
        let muted = |text: &str| {
            egui::RichText::new(text.to_string())
                .font(theme::body(12.0))
                .color(p.muted)
        };
        let response = super::widgets::dialog(ctx, Id::unique("share-project"), |ui| {
            ui.set_width(520.0_f32.min(ctx.content_rect().width() - 56.0).max(200.0));
            ui.label(egui::RichText::new(&title).font(theme::display(18.0)));
            let link = invited.as_ref().and_then(cloud::invite::link);
            super::widgets::dialog_body(ui, 110.0, |ui| {
                if let Some(link) = &link {
                    // Shared by invitation: the link to pass on.
                    super::widgets::link_label(ui, muted(t("Anyone with this link can open this project and change its tasks. Send it only to the people you want in it. The tasks are encrypted with the secret in the link; the relay on dolisty.app keeps only that encrypted copy.")));
                    ui.add_space(6.0);
                    let mut shown = link.clone();
                    ui.add(
                        egui::TextEdit::singleline(&mut shown)
                            .desired_width(f32::INFINITY)
                            .font(egui::TextStyle::Monospace)
                            .id(Id::unique("share-link")),
                    );
                } else if joining && !self.share_ui.webdav {
                    super::widgets::link_label(ui, muted(t("Paste the invitation link someone sent you.")));
                    ui.add_space(6.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.share_ui.invitation)
                            .hint_text("https://dolisty.app/join#…")
                            .desired_width(f32::INFINITY)
                            .id(Id::unique("share-invitation")),
                    );
                    if !self.share_ui.invitation.trim().is_empty()
                        && cloud::invite::parse(&self.share_ui.invitation).is_none()
                    {
                        ui.label(
                            egui::RichText::new(t("That is not a Dolisty invitation link."))
                                .color(p.accent_text),
                        );
                    }
                } else if !joining && !shared && !self.share_ui.webdav {
                    super::widgets::link_label(ui, muted(t("Create a link and send it to the people you want in this project. Whoever opens it sees its tasks and sections and can change them; your other projects are not shared. The tasks are encrypted on your device with a secret that only the link holds.")));
                }
                if self.share_ui.webdav {
                    super::widgets::link_label(ui, muted(if joining {
                        t("Paste the address and the passphrase the person who shared it sent you. You need a sign-in to the same WebDAV server or shared folder.")
                    } else {
                        t("Everyone who opens this project's file sees its tasks and sections and can change them. The file is encrypted with the passphrase, kept in a WebDAV folder you all can reach (a shared Nextcloud folder, a NAS and others). Your other projects are not shared.")
                    }));
                    ui.add_space(6.0);
                    // The names of the fields take the rest.
                    let field = |most: f32| most.min(ui.available_width() - 120.0).max(80.0);
                    let (wide, middle) = (field(340.0), field(240.0));
                    egui::Grid::new("share-form")
                        .num_columns(2)
                        .spacing(vec2(16.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(t("File address"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.share_ui.address)
                                    .hint_text("https://cloud.example.com/remote.php/dav/files/me/Shared/Party.dolisty")
                                    .desired_width(wide)
                                    .id(Id::unique("share-address")),
                            );
                            ui.end_row();
                            ui.label(t("User name"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.share_ui.user)
                                    .desired_width(middle)
                                    .id(Id::unique("share-user")),
                            );
                            ui.end_row();
                            ui.label(t("App password"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.share_ui.password)
                                    .password(true)
                                    .desired_width(middle)
                                    .id(Id::unique("share-password")),
                            );
                            ui.end_row();
                            ui.label(t("Passphrase"));
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.share_ui.passphrase)
                                        .password(!self.share_ui.show)
                                        .hint_text(t("At least 8 characters"))
                                        .desired_width(middle.min(wide - 64.0).max(80.0))
                                        .id(Id::unique("share-passphrase")),
                                );
                                ui.checkbox(&mut self.share_ui.show, t("Show"));
                            });
                            ui.end_row();
                        });
                }
                if !joining && !members.is_empty() {
                    ui.add_space(4.0);
                    super::widgets::link_label(ui, muted(&tf!("Members: {names}", names = members.join(", "))));
                }
                if self.data.settings.your_name.trim().is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(t("Your name"));
                        let mut name = self.data.settings.your_name.clone();
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut name)
                                    .hint_text(t("How the others see you"))
                                    .desired_width(200.0)
                                    .id(Id::unique("share-your-name")),
                            )
                            .changed()
                        {
                            self.data.settings.your_name = name;
                            self.settings_changed();
                        }
                    });
                }
                if let Some(e) = &self.share_ui.error {
                    ui.label(egui::RichText::new(e).color(p.accent_text));
                }
            });
            let pass_ok =
                self.share_ui.passphrase.trim().chars().count() >= MIN_PASSPHRASE;
            if self.share_ui.webdav && !pass_ok && !self.share_ui.passphrase.is_empty() {
                ui.label(
                    egui::RichText::new(t("Use a passphrase of at least 8 characters."))
                        .color(p.accent_text),
                );
            }
            ui.add_space(6.0);
            if !self.share_ui.webdav {
                ui.horizontal(|ui| {
                    if let Some(link) = &link {
                        if ui.button(t("Copy link")).clicked() {
                            ui.ctx().copy_text(link.clone());
                            copied = true;
                        }
                        if widgets::quiet_button(ui, &p, t("Stop sharing")).clicked() {
                            stop = true;
                        }
                        if widgets::quiet_button(ui, &p, t("Close")).clicked() {
                            close = true;
                        }
                    } else if joining {
                        let ok = cloud::invite::parse(&self.share_ui.invitation).is_some();
                        if ui.add_enabled(ok, egui::Button::new(t("Join"))).clicked() {
                            join_link = true;
                        }
                        if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                            close = true;
                        }
                    } else {
                        if ui.button(t("Create invitation link")).clicked() {
                            invite = true;
                        }
                        if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                            close = true;
                        }
                    }
                });
                if link.is_none() && !shared {
                    ui.add_space(4.0);
                    let other = if joining {
                        t("Join through a WebDAV folder instead…")
                    } else {
                        t("Use your own WebDAV folder instead…")
                    };
                    if widgets::quiet_button(ui, &p, other).clicked() {
                        self.share_ui.webdav = true;
                    }
                }
                return;
            }
            ui.horizontal(|ui| {
                let ready = pass_ok && !self.share_ui.address.trim().is_empty() && !waiting;
                let label = if joining {
                    t("Join")
                } else if shared {
                    t("Save")
                } else {
                    t("Share")
                };
                if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
                    go = true;
                }
                if shared && widgets::quiet_button(ui, &p, t("Stop sharing")).clicked() {
                    stop = true;
                }
                if !shared
                    && !self.share_ui.address.trim().is_empty()
                    && widgets::quiet_button(ui, &p, t("Copy address")).clicked()
                {
                    ui.ctx().copy_text(self.share_ui.address.trim().to_string());
                }
                if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                    close = true;
                }
                if waiting {
                    App::busy(ui);
                }
            });
        });
        if go {
            let settings = ShareSettings {
                project_id: project_id.clone(),
                webdav_url: self.share_ui.address.trim().to_string(),
                webdav_user: self.share_ui.user.trim().to_string(),
                webdav_password: self.share_ui.password.clone(),
                passphrase: self.share_ui.passphrase.trim().to_string(),
            };
            let (folder, file) = cloud::split_address(&settings.webdav_url);
            let (folder, file) = (folder.to_string(), file.to_string());
            let (tx, rx) = channel();
            let user = settings.webdav_user.clone();
            let password = settings.webdav_password.clone();
            self.share_ui.error = None;
            self.share_ui.checking = Some((rx, settings));
            cloud::spawn(async move {
                let _ = tx.send(cloud::webdav_check_file(folder, file, user, password).await);
            });
        }
        if invite {
            let settings = cloud::invite::create(&project_id);
            if let Some(link) = cloud::invite::link(&settings) {
                ctx.copy_text(link);
            }
            self.add_share(settings);
            // Keep the dialog open on the link.
            self.open_share(&project_id);
        }
        if join_link {
            if let Some(settings) = cloud::invite::parse(&self.share_ui.invitation) {
                if self
                    .data
                    .settings
                    .shares
                    .iter()
                    .any(|s| s.webdav_url == settings.webdav_url)
                {
                    self.share_ui.error = Some(t("You are already in this shared project.").into());
                } else {
                    self.add_share(settings);
                }
            }
        }
        if copied {
            self.toast(t("Link copied."));
        }
        if stop {
            self.stop_share(&project_id);
            close = true;
        }
        super::a11y::dialog(&response.response, &title);
        if close || response.should_close() {
            self.share_ui = ShareUi::default();
        }
    }

    /// Settings → Shared projects: your name, the shares, and joining one.
    pub(crate) fn settings_sharing(&mut self, ui: &mut Ui) {
        let p = self.pal;
        heading(ui, t("Shared projects"));
        ui.label(
            egui::RichText::new(t("Share a project from its menu in the sidebar. Type +Name in a task to assign it; filter with \"assigned to me\"."))
                .font(theme::body(12.5))
                .color(p.muted),
        );
        ui.horizontal(|ui| {
            ui.label(t("Your name")).named("Your name");
            let mut name = self.data.settings.your_name.clone();
            if ui
                .add(
                    egui::TextEdit::singleline(&mut name)
                        .hint_text(t("How the others see you"))
                        .desired_width(220.0)
                        .id(Id::unique("settings-your-name")),
                )
                .changed()
            {
                self.data.settings.your_name = name;
                self.settings_changed();
            }
        });
        let list = self.data.settings.shares.clone();
        let mut open: Option<String> = None;
        for s in &list {
            let status = self.shares.status(s);
            let name = if s.project_id.is_empty() {
                t("Waiting for the project…").to_string()
            } else {
                self.data.project_name(Some(&s.project_id))
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(&name).strong());
                let line = match &status {
                    Some(st) if st.error.is_some() => st.error.clone().unwrap_or_default(),
                    Some(st) if st.busy => t("Syncing…").to_string(),
                    Some(st) => match st.last_sync {
                        Some(at) => tf!("Last synced at {time}.", time = at.format("%H:%M:%S")),
                        None => t("Waiting to sync.").to_string(),
                    },
                    None => t("Waiting to sync.").to_string(),
                };
                let error = status.as_ref().is_some_and(|st| st.error.is_some());
                ui.label(
                    egui::RichText::new(line)
                        .font(theme::body(12.0))
                        .color(if error { p.accent_text } else { p.muted }),
                );
                if !s.project_id.is_empty() && ui.small_button(t("Edit…")).clicked() {
                    open = Some(s.project_id.clone());
                }
            });
        }
        if let Some(id) = open {
            self.open_share(&id);
        }
        ui.horizontal(|ui| {
            if ui.button(t("Join a shared project…")).clicked() {
                self.share_ui = ShareUi {
                    open: Some(String::new()),
                    ..Default::default()
                };
            }
            if !list.is_empty() && ui.button(t("Sync now")).clicked() {
                self.shares.poke();
            }
        });
    }
}
