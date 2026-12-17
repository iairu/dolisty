//! Email to task (see `cloud::imap`): now and then the desktop app reads
//! one folder of the person's mailbox, on a thread of its own, and each new
//! message there becomes a task in the Inbox. Set up under Settings → Save
//! from other apps. Not in the web app: web pages cannot reach mail servers.

#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use super::app::App;
use super::theme;
use crate::i18n::{t, tf, tn};
use eframe::egui;

/// How email to task is doing on this window.
#[derive(Default)]
pub struct MailCheck {
    #[cfg(not(target_arch = "wasm32"))]
    waiting: Option<std::sync::mpsc::Receiver<Result<crate::cloud::imap::Fetched, String>>>,
    /// When to look next; `None`: now.
    next: Option<web_time::Instant>,
    /// The server, user and folder looked at last: when they change the
    /// count of messages taken starts over.
    looked_at: Option<(String, String, String)>,
    /// What the last look said, and whether it went well.
    pub status: Option<(bool, String)>,
}

impl App {
    /// What the last look at the mail folder said, and whether it went well.
    pub fn mail_status(&self) -> Option<(bool, String)> {
        self.mail.status.clone()
    }

    /// Look at the mail folder now (the "Check now" button).
    pub(crate) fn mail_check_now(&mut self) {
        self.mail.next = None;
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn mail_tick(&mut self, _ctx: &egui::Context) {}

    /// Once per frame: take in what the last look found, and start the
    /// next one when it is time.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn mail_tick(&mut self, ctx: &egui::Context) {
        use crate::cloud::imap;
        use std::time::Duration;
        use web_time::Instant;

        if let Some(rx) = &self.mail.waiting {
            match rx.try_recv() {
                Ok(result) => {
                    self.mail.waiting = None;
                    self.mail_take(result);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.mail.waiting = None,
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(500));
                    return;
                }
            }
        }
        let s = &self.data.settings.mail_inbox;
        if self.fixed_now.is_some() || !s.enabled {
            self.mail.next = None;
            return;
        }
        let account = imap::Account {
            server: s.server.clone(),
            user: s.user.clone(),
            password: s.password.clone(),
            folder: s.folder.clone(),
        };
        if !account.usable() {
            return;
        }
        // Another mailbox or folder: its messages are counted afresh.
        let key = (
            account.server.trim().to_string(),
            account.user.trim().to_string(),
            account.folder.trim().to_string(),
        );
        if self.mail.looked_at.as_ref() != Some(&key) {
            if self.mail.looked_at.is_some() {
                let m = &mut self.data.settings.mail_inbox;
                m.uid_validity = 0;
                m.last_uid = 0;
                self.mail.next = None;
                self.mail.status = None;
            }
            self.mail.looked_at = Some(key);
        }
        let now = Instant::now();
        if let Some(next) = self.mail.next {
            if now < next {
                ctx.request_repaint_after((next - now).min(Duration::from_secs(60)));
                return;
            }
        }
        let s = &self.data.settings.mail_inbox;
        let (validity, last) = (s.uid_validity, s.last_uid);
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        let started = std::thread::Builder::new()
            .name("dolisty-mail".into())
            .spawn(move || {
                let got = imap::fetch_new(&account, validity, last, imap::MAX_PER_CHECK)
                    .map_err(|e| e.message());
                let _ = tx.send(got);
                wake.request_repaint();
            });
        if started.is_ok() {
            self.mail.waiting = Some(rx);
        }
        // Until the answer comes, and again after a failed start.
        self.mail.next = Some(now + self.mail_every());
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn mail_every(&self) -> std::time::Duration {
        let minutes = self
            .data
            .settings
            .mail_inbox
            .every_minutes
            .clamp(1, 24 * 60);
        std::time::Duration::from_secs(u64::from(minutes) * 60)
    }

    /// Turn what a look found into tasks.
    #[cfg(not(target_arch = "wasm32"))]
    fn mail_take(&mut self, result: Result<crate::cloud::imap::Fetched, String>) {
        use crate::core::capture::Capture;
        use crate::core::ops::AddContext;
        let at = chrono::Local::now().format("%H:%M").to_string();
        let fetched = match result {
            Ok(f) => f,
            Err(e) => {
                self.mail.status = Some((false, e));
                return;
            }
        };
        let read_subject = self.data.settings.mail_inbox.read_subject;
        let captures: Vec<Capture> = fetched
            .mails
            .iter()
            .filter_map(|m| Capture::from_mailbox(&m.bytes, read_subject))
            .collect();
        let now = self.now();
        let mut added = 0;
        if !captures.is_empty() {
            self.change(t("Email to task"), |d| {
                for c in &captures {
                    if c.add(d, &AddContext::default(), now).is_some() {
                        added += 1;
                    }
                }
            });
        }
        let uids: Vec<u32> = fetched.mails.iter().map(|m| m.uid).collect();
        let m = &mut self.data.settings.mail_inbox;
        m.uid_validity = fetched.uid_validity;
        if let Some(&highest) = uids.iter().max() {
            m.last_uid = m.last_uid.max(highest);
        }
        let m = m.clone();
        self.touch();
        if m.mark_read && !uids.is_empty() {
            let account = crate::cloud::imap::Account {
                server: m.server.clone(),
                user: m.user.clone(),
                password: m.password.clone(),
                folder: m.folder.clone(),
            };
            let validity = fetched.uid_validity;
            let _ = std::thread::Builder::new()
                .name("dolisty-mail-read".into())
                .spawn(move || {
                    let _ = crate::cloud::imap::mark_read(&account, validity, &uids);
                });
        }
        if fetched.more {
            // The rest of a full folder, in a moment.
            self.mail.next = Some(web_time::Instant::now() + std::time::Duration::from_secs(2));
        }
        self.mail.status = Some((
            true,
            if added == 0 {
                tf!("Looked at {time}: no new email.", time = at)
            } else {
                tf!("Looked at {time}.", time = at)
            },
        ));
        if added > 0 {
            self.toast(tn!(
                "Saved {n} email to the Inbox.",
                "Saved {n} emails to the Inbox.",
                added
            ));
        }
    }

    /// Settings: the mail folder whose new messages become tasks.
    pub(crate) fn settings_mail(&mut self, ui: &mut egui::Ui) {
        let p = self.pal;
        let muted = |ui: &mut egui::Ui, text: &str| {
            super::widgets::link_label(
                ui,
                egui::RichText::new(text)
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
        };
        ui.add_space(10.0);
        ui.label(egui::RichText::new(t("Email to task")).font(theme::display(14.0)));
        if crate::WEB {
            muted(ui, t("The desktop app can also turn new emails in a folder of your mailbox into tasks. Web pages cannot reach mail servers, so the web app cannot."));
            return;
        }
        muted(ui, t("Dolisty can look in one folder of your mailbox every few minutes and make each new email there a task in the Inbox: the subject is the task, the sender and the message its notes. Make a folder (a label in Gmail) named Dolisty, and a mail filter that moves mail sent to your address with +dolisty added (you+dolisty@gmail.com) into it. Then forward emails there, or write one to yourself."));
        let mut check = false;
        let m = &mut self.data.settings.mail_inbox;
        ui.checkbox(
            &mut m.enabled,
            t("Turn new emails in a mail folder into tasks"),
        );
        if m.enabled {
            #[cfg(not(target_arch = "wasm32"))]
            let guess = crate::cloud::imap::guess_server(&m.user).unwrap_or_default();
            #[cfg(target_arch = "wasm32")]
            let guess = String::new();
            egui::Grid::new("mail-inbox")
                .num_columns(2)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label(t("Email address"));
                    ui.add(
                        egui::TextEdit::singleline(&mut m.user)
                            .hint_text("you@gmail.com")
                            .desired_width(260.0),
                    );
                    ui.end_row();
                    ui.label(t("App password"));
                    ui.add(
                        egui::TextEdit::singleline(&mut m.password)
                            .password(true)
                            .desired_width(260.0),
                    );
                    ui.end_row();
                    ui.label(t("IMAP server"));
                    ui.add(
                        egui::TextEdit::singleline(&mut m.server)
                            .hint_text(if guess.is_empty() {
                                "imap.example.com"
                            } else {
                                guess.as_str()
                            })
                            .desired_width(260.0),
                    );
                    ui.end_row();
                    ui.label(t("Folder or label"));
                    ui.add(egui::TextEdit::singleline(&mut m.folder).desired_width(260.0));
                    ui.end_row();
                    ui.label(t("Look every"));
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut m.every_minutes).range(1..=1440));
                        ui.label(t("minutes"));
                    });
                    ui.end_row();
                });
            ui.checkbox(
                &mut m.mark_read,
                t("Mark the emails read once they are tasks"),
            );
            ui.checkbox(
                &mut m.read_subject,
                t("Read dates, #projects, @tags and p1–p4 in the subject, as quick add does"),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("Check now")).clicked() {
                    check = true;
                }
                if let Some((ok, text)) = &self.mail.status {
                    ui.label(
                        egui::RichText::new(text)
                            .font(theme::body(12.0))
                            .color(if *ok { p.muted } else { p.accent_text }),
                    );
                }
            });
            muted(ui, t("Gmail, iCloud, Yahoo and Fastmail need an app password: in Gmail, turn on 2-Step Verification and make one at myaccount.google.com/apppasswords. Outlook.com and Microsoft 365 do not take app passwords for this; have them forward mail to another mailbox. Each unread email in the folder becomes a task once."));
        }
        if check {
            self.mail_check_now();
        }
    }
}
