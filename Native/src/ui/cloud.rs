//! Settings → Cloud sync: signing in to Dropbox or a WebDAV server, the
//! passphrase, and the running sync (see `crate::cloud`).

use super::app::App;
use super::pages::heading;
use super::theme;
use crate::cloud::{self, Backend, Pkce};
use crate::core::model::CloudSettings;
use crate::i18n::{t, tf};
use eframe::egui::{self, vec2, Id, Ui};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// What the cloud section is in the middle of.
#[derive(Default)]
pub struct CloudUi {
    pub provider: String,
    pub passphrase: String,
    pub show_passphrase: bool,
    pub webdav_url: String,
    pub webdav_user: String,
    pub webdav_password: String,
    /// The App key of the person's own Dropbox app (empty: Dolisty's).
    pub dropbox_app_key: String,
    /// The "Use your own Dropbox app" steps are open.
    pub own_app_open: bool,
    /// The desktop sign-in: Dropbox shows a code to paste back.
    pub pkce: Option<Pkce>,
    pub code: String,
    /// A sign-in or a server check under way.
    pub waiting: Option<Receiver<Result<CloudSettings, String>>>,
    pub error: Option<String>,
}

/// The steps for making a Dropbox app of one's own, for this platform.
fn own_app_steps() -> Vec<String> {
    let mut steps = vec![
        t("1. In the Dropbox App Console, choose Create app, then Scoped access and App folder. Name it anything without the word Dropbox, for example \"Dolisty sync\" and your name.").to_string(),
        t("2. On the Permissions tab, tick files.content.read and files.content.write, then Submit.").to_string(),
    ];
    #[cfg(target_arch = "wasm32")]
    steps.push(tf!(
        "3. On the Settings tab, add this page under OAuth 2 Redirect URIs: {address}",
        address = crate::web::page_address()
    ));
    #[cfg(not(target_arch = "wasm32"))]
    steps.push(t("3. Leave Allow public clients on. This app needs no redirect address; the web app needs its own page's address under OAuth 2 Redirect URIs.").to_string());
    steps.push(t("4. Copy the App key from the Settings tab here (never the App secret). Use the same key on every device: each Dropbox app has its own folder, so devices on different apps do not see each other.").to_string());
    steps
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub const PENDING_KEY: &str = "dolisty-cloud-pending";
const MIN_PASSPHRASE: usize = 8;

impl App {
    /// The cloud sync settings as the sync needs them, or `None` when off.
    pub(crate) fn wanted_cloud(&self) -> Option<cloud::Config> {
        let c = &self.data.settings.cloud;
        if !c.enabled || c.passphrase.trim().is_empty() {
            return None;
        }
        let backend = match c.provider.as_str() {
            "dropbox" if !c.dropbox_token.is_empty() => Backend::Dropbox {
                refresh_token: c.dropbox_token.clone(),
                app_key: c.dropbox_app_key.clone(),
            },
            "webdav" if !c.webdav_url.trim().is_empty() => Backend::WebDav {
                folder: c.webdav_url.clone(),
                user: c.webdav_user.clone(),
                password: c.webdav_password.clone(),
            },
            _ => return None,
        };
        Some(cloud::Config::own(backend, c.passphrase.clone()))
    }

    /// Once per frame: start or stop cloud sync, merge what it read, and
    /// finish a sign-in.
    pub(crate) fn cloud_tick(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.cloud_ui.waiting {
            if let Ok(result) = rx.try_recv() {
                self.cloud_ui.waiting = None;
                match result {
                    Ok(settings) => {
                        self.data.settings.cloud = settings;
                        self.cloud_ui.pkce = None;
                        self.cloud_ui.code.clear();
                        self.cloud_ui.error = None;
                        self.settings_changed();
                        self.toast(t("Cloud sync is on."));
                    }
                    Err(e) => self.cloud_ui.error = Some(e),
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if self.fixed_now.is_some() {
            return;
        }
        let want = self.wanted_cloud();
        if want.as_ref() != self.cloud.as_ref().map(|s| &s.config) {
            self.cloud = None;
            if let Some(config) = want {
                self.stamp_changes();
                let wake = ctx.clone();
                self.cloud = Some(cloud::Sync::start(config, &self.data, move || {
                    wake.request_repaint()
                }));
            }
        }
        let docs = self
            .cloud
            .as_ref()
            .map(|s| s.received())
            .unwrap_or_default();
        for doc in docs {
            if self.merge_in(doc) {
                self.save_now();
            }
        }
        if self.cloud.is_some() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
    }

    /// Finish a Dropbox sign-in that came back to the web app's address.
    #[cfg(target_arch = "wasm32")]
    pub fn finish_cloud_redirect(&mut self, code: String, state: String, redirect: String) {
        let Some(pending) = crate::web::read_key(PENDING_KEY) else {
            return;
        };
        crate::web::remove_key(PENDING_KEY);
        let v: serde_json::Value = serde_json::from_str(&pending).unwrap_or_default();
        let field = |k: &str| {
            v.get(k)
                .and_then(|x| x.as_str())
                .unwrap_or_default()
                .to_string()
        };
        if field("state") != state {
            self.cloud_ui.error = Some(t("The Dropbox sign-in did not match; try again.").into());
            return;
        }
        let pkce = Pkce {
            verifier: field("verifier"),
            state,
            app_key: field("app_key"),
        };
        let passphrase = field("passphrase");
        self.cloud_ui.passphrase = passphrase.clone();
        self.cloud_ui.provider = "dropbox".into();
        self.dropbox_finish(code, pkce, Some(redirect), passphrase);
        self.page = super::app::Page::Settings;
    }

    fn dropbox_finish(
        &mut self,
        code: String,
        pkce: Pkce,
        redirect: Option<String>,
        passphrase: String,
    ) {
        let (tx, rx) = channel();
        self.cloud_ui.waiting = Some(rx);
        self.cloud_ui.error = None;
        cloud::spawn(async move {
            let app_key = pkce.app_key.clone();
            let result = cloud::dropbox_sign_in(code, pkce, redirect)
                .await
                .map(|token| CloudSettings {
                    enabled: true,
                    provider: "dropbox".into(),
                    passphrase,
                    dropbox_token: token,
                    dropbox_app_key: app_key,
                    ..CloudSettings::default()
                });
            let _ = tx.send(result);
        });
    }

    fn dropbox_start(&mut self) {
        // Signing in again keeps the app the token was made for.
        let key = if self.data.settings.cloud.enabled {
            self.data.settings.cloud.dropbox_app_key.clone()
        } else {
            self.cloud_ui.dropbox_app_key.trim().to_string()
        };
        let pkce = Pkce::with_key(&key);
        #[cfg(target_arch = "wasm32")]
        {
            let redirect = crate::web::page_address();
            let pending = serde_json::json!({
                "verifier": pkce.verifier,
                "state": pkce.state,
                "app_key": pkce.app_key,
                "passphrase": self.cloud_ui.passphrase.trim(),
            });
            let _ = crate::web::write_key(PENDING_KEY, &pending.to_string());
            // Make sure the tasks are saved before the page goes away.
            self.save_now();
            crate::web::go_to(&pkce.dropbox_url(Some(&redirect)));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let url = pkce.dropbox_url(None);
            if open::that(&url).is_err() {
                self.cloud_ui.error = Some(tf!("Open this address in a browser: {url}", url = url));
            }
            self.cloud_ui.pkce = Some(pkce);
        }
    }

    fn webdav_connect(&mut self) {
        let (tx, rx) = channel();
        self.cloud_ui.waiting = Some(rx);
        self.cloud_ui.error = None;
        let settings = CloudSettings {
            enabled: true,
            provider: "webdav".into(),
            passphrase: self.cloud_ui.passphrase.trim().to_string(),
            webdav_url: self.cloud_ui.webdav_url.trim().to_string(),
            webdav_user: self.cloud_ui.webdav_user.trim().to_string(),
            webdav_password: self.cloud_ui.webdav_password.clone(),
            dropbox_app_key: self.cloud_ui.dropbox_app_key.trim().to_string(),
            ..CloudSettings::default()
        };
        cloud::spawn(async move {
            let result = cloud::webdav_check(
                settings.webdav_url.clone(),
                settings.webdav_user.clone(),
                settings.webdav_password.clone(),
            )
            .await
            .map(|()| settings);
            let _ = tx.send(result);
        });
    }

    fn cloud_sign_out(&mut self) {
        let c = std::mem::take(&mut self.data.settings.cloud);
        self.cloud = None;
        if !c.dropbox_token.is_empty() {
            cloud::spawn(cloud::dropbox_sign_out(
                c.dropbox_token,
                c.dropbox_app_key.clone(),
            ));
        }
        // The own Dropbox app stays picked for the next sign-in.
        self.data.settings.cloud.dropbox_app_key = c.dropbox_app_key.clone();
        self.cloud_ui = CloudUi {
            provider: c.provider,
            webdav_url: c.webdav_url,
            webdav_user: c.webdav_user,
            dropbox_app_key: c.dropbox_app_key,
            ..CloudUi::default()
        };
        self.settings_changed();
    }

    /// The Cloud sync section of Settings.
    pub(crate) fn settings_cloud(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let muted = |text: &str| {
            egui::RichText::new(text.to_string())
                .font(theme::body(12.0))
                .color(p.muted)
        };
        heading(ui, t("Cloud sync"));
        ui.label(
            egui::RichText::new(t("Keep your tasks the same on every device, the web app included, through your own Dropbox or WebDAV storage. Everything is encrypted on this device with your passphrase before it leaves, so the storage provider cannot read it. There is no Dolisty server and no account."))
                .font(theme::body(12.5))
                .color(p.muted),
        );
        ui.add_space(4.0);

        let c = self.data.settings.cloud.clone();
        if c.enabled {
            let status = self.cloud.as_ref().map(|s| s.status()).unwrap_or_default();
            let place = match c.provider.as_str() {
                "dropbox" => t("Dropbox (Apps folder)").to_string(),
                _ => c.webdav_url.clone(),
            };
            ui.label(tf!("Syncing with {place}.", place = place));
            if c.provider == "dropbox" && !c.dropbox_app_key.trim().is_empty() {
                super::widgets::link_label(
                    ui,
                    muted(&tf!(
                        "Through your own Dropbox app ({key}).",
                        key = c.dropbox_app_key.trim()
                    )),
                );
            }
            let line = if status.busy {
                t("Syncing…").to_string()
            } else if let Some(at) = status.last_sync {
                tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))
            } else {
                t("Waiting to sync.").to_string()
            };
            super::widgets::link_label(ui, muted(&line));
            if let Some(e) = &status.error {
                ui.label(egui::RichText::new(e).color(p.accent_text));
            }
            let mut sign_out = false;
            let mut sign_in_again = false;
            ui.horizontal(|ui| {
                if ui.button(t("Sync now")).clicked() {
                    if let Some(s) = &self.cloud {
                        s.poke();
                    }
                }
                if status.signed_out
                    && c.provider == "dropbox"
                    && ui.button(t("Sign in again")).clicked()
                {
                    sign_in_again = true;
                }
                if ui.button(t("Turn off and sign out")).clicked() {
                    sign_out = true;
                }
            });
            if status.wrong_passphrase {
                let mut apply = false;
                ui.horizontal(|ui| {
                    ui.label(t("Passphrase"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cloud_ui.passphrase)
                            .password(true)
                            .desired_width(240.0)
                            .id(Id::unique("cloud-pass-fix")),
                    );
                    apply = ui.button(t("Use this passphrase")).clicked();
                });
                if apply && !self.cloud_ui.passphrase.trim().is_empty() {
                    self.data.settings.cloud.passphrase =
                        self.cloud_ui.passphrase.trim().to_string();
                    self.settings_changed();
                }
            }
            if sign_in_again {
                self.cloud_ui.passphrase = c.passphrase.clone();
                self.cloud_ui.provider = "dropbox".into();
                self.dropbox_start();
            }
            if sign_out {
                self.cloud_sign_out();
            }
            self.dropbox_code_box(ui);
            return;
        }

        // Not on: pick the storage, the passphrase, and sign in.
        if self.cloud_ui.provider.is_empty() {
            self.cloud_ui.provider = if c.provider.is_empty() {
                "dropbox".into()
            } else {
                c.provider.clone()
            };
            self.cloud_ui.dropbox_app_key = c.dropbox_app_key.clone();
            self.cloud_ui.own_app_open = !c.dropbox_app_key.trim().is_empty();
        }
        let waiting = self.cloud_ui.waiting.is_some();
        egui::Grid::new("settings-cloud")
            .num_columns(2)
            .spacing(vec2(24.0, 10.0))
            .show(ui, |ui| {
                ui.label(t("Storage"));
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.cloud_ui.provider, "dropbox".to_string(), "Dropbox");
                    ui.radio_value(&mut self.cloud_ui.provider, "webdav".to_string(), t("WebDAV (Nextcloud and others)"));
                });
                ui.end_row();
                ui.label(t("Passphrase"));
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.cloud_ui.passphrase)
                                .password(!self.cloud_ui.show_passphrase)
                                .hint_text(t("At least 8 characters"))
                                .desired_width(240.0)
                                .id(Id::unique("cloud-pass")),
                        );
                        ui.checkbox(&mut self.cloud_ui.show_passphrase, t("Show"));
                    });
                    super::widgets::link_label(ui, muted(t("Use the same passphrase on every device. Nobody can recover it: without it, the copy in the cloud cannot be read, but the tasks on your devices stay.")));
                });
                ui.end_row();
                if self.cloud_ui.provider == "webdav" {
                    ui.label(t("Folder address"));
                    ui.vertical(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.cloud_ui.webdav_url)
                                .hint_text("https://cloud.example.com/remote.php/dav/files/me/Dolisty")
                                .desired_width(360.0)
                                .id(Id::unique("cloud-webdav-url")),
                        );
                        super::widgets::link_label(ui, muted(t("Dolisty keeps one encrypted file in this folder. In the web app, the server must allow this page (CORS).")));
                    });
                    ui.end_row();
                    ui.label(t("User name"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cloud_ui.webdav_user)
                            .desired_width(240.0)
                            .id(Id::unique("cloud-webdav-user")),
                    );
                    ui.end_row();
                    ui.label(t("App password"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cloud_ui.webdav_password)
                            .password(true)
                            .desired_width(240.0)
                            .id(Id::unique("cloud-webdav-pass")),
                    );
                    ui.end_row();
                }
            });
        let pass_ok = self.cloud_ui.passphrase.trim().chars().count() >= MIN_PASSPHRASE;
        let key_ok = cloud::dropbox_key_ok(&self.cloud_ui.dropbox_app_key);
        let dropbox_ready =
            key_ok && !cloud::dropbox_key(&self.cloud_ui.dropbox_app_key).is_empty();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if self.cloud_ui.provider == "dropbox" {
                let go = ui.add_enabled(
                    pass_ok && dropbox_ready && !waiting,
                    egui::Button::new(t("Sign in with Dropbox")),
                );
                if go.clicked() {
                    self.dropbox_start();
                }
            } else {
                let ready = pass_ok && !self.cloud_ui.webdav_url.trim().is_empty() && !waiting;
                if ui
                    .add_enabled(ready, egui::Button::new(t("Connect")))
                    .clicked()
                {
                    self.webdav_connect();
                }
            }
            if waiting {
                ui.spinner();
            }
        });
        if !pass_ok && !self.cloud_ui.passphrase.is_empty() {
            ui.label(
                egui::RichText::new(t("Use a passphrase of at least 8 characters."))
                    .color(p.accent_text),
            );
        }
        if self.cloud_ui.provider == "dropbox" && key_ok && !dropbox_ready {
            super::widgets::link_label(
                ui,
                muted(t("This build of Dolisty has no Dropbox app key.")),
            );
        }
        if self.cloud_ui.provider == "dropbox" {
            self.own_dropbox_app(ui);
        }
        self.dropbox_code_box(ui);
        if let Some(e) = &self.cloud_ui.error {
            ui.label(egui::RichText::new(e).color(p.accent_text));
        }
    }

    /// "Use your own Dropbox app": an App key of the person's own, with the
    /// steps to make one. Dropbox lets an app link only a limited number of
    /// people until it approves the app, so this keeps sync working for
    /// anyone who meets that limit.
    fn own_dropbox_app(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let small = |text: String| {
            egui::RichText::new(text)
                .font(theme::body(12.0))
                .color(p.muted)
        };
        ui.add_space(6.0);
        egui::CollapsingHeader::new(t("Use your own Dropbox app"))
            .id_salt("cloud-own-dropbox-app")
            .open(self.cloud_ui.own_app_open.then_some(true))
            .show(ui, |ui| {
                super::widgets::link_label(ui, small(t("Optional. Dropbox lets a new app link only a limited number of people until it approves the app. If signing in fails for that reason, make a Dropbox app of your own in a few minutes; only you will use it.").into()));
                for step in own_app_steps() {
                    super::widgets::link_label(ui, small(step));
                }
                ui.hyperlink_to(
                    t("Open the Dropbox App Console"),
                    "https://www.dropbox.com/developers/apps",
                );
                ui.horizontal(|ui| {
                    ui.label(t("App key"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.cloud_ui.dropbox_app_key)
                            .hint_text(t("Empty: Dolisty's own app"))
                            .desired_width(240.0)
                            .id(Id::unique("cloud-dropbox-app-key")),
                    );
                });
                if !cloud::dropbox_key_ok(&self.cloud_ui.dropbox_app_key) {
                    ui.label(
                        egui::RichText::new(t("That does not look like an App key: it is letters and digits, like 1a2b3c4d5e6f7g8."))
                            .color(p.accent_text),
                    );
                }
            });
        self.cloud_ui.own_app_open = false;
    }

    /// The desktop sign-in: paste the code Dropbox shows.
    fn dropbox_code_box(&mut self, ui: &mut Ui) {
        if self.cloud_ui.pkce.is_none() {
            return;
        }
        ui.add_space(6.0);
        ui.label(t(
            "Allow Dolisty in the browser, then copy the code Dropbox shows and paste it here.",
        ));
        let mut finish = false;
        let mut cancel = false;
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.cloud_ui.code)
                    .hint_text(t("Code from Dropbox"))
                    .desired_width(320.0)
                    .id(Id::unique("cloud-dropbox-code")),
            );
            finish = ui
                .add_enabled(
                    !self.cloud_ui.code.trim().is_empty() && self.cloud_ui.waiting.is_none(),
                    egui::Button::new(t("Finish sign-in")),
                )
                .clicked();
            cancel = ui.button(t("Cancel")).clicked();
        });
        if finish {
            let pkce = self.cloud_ui.pkce.clone().unwrap();
            let code = self.cloud_ui.code.clone();
            let passphrase = if self.data.settings.cloud.enabled {
                self.data.settings.cloud.passphrase.clone()
            } else {
                self.cloud_ui.passphrase.trim().to_string()
            };
            self.dropbox_finish(code, pkce, None, passphrase);
        }
        if cancel {
            self.cloud_ui.pkce = None;
            self.cloud_ui.code.clear();
        }
    }
}
