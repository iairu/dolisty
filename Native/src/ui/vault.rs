//! Opens the sign-ins of the data file (`core::secrets`) with the key from
//! the system's credential store.
//!
//! The store is asked on a thread of its own, only when there is a sign-in
//! to open or to keep, and the window never waits for it: a locked keyring
//! may ask for its password first. Until it answers, tasks work as always
//! and everything that needs a sign-in (sync, calendars, mail, webhooks)
//! holds off.

use super::app::App;
use super::theme;
use crate::core::secrets::{self, SecretKey};
use crate::i18n::{t, tf};
use eframe::egui::{self, Ui};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use web_time::{Duration, Instant};

/// Gets the key; may take as long as the person needs to unlock it.
pub type KeySource = Arc<dyn Fn() -> Result<SecretKey, String> + Send + Sync>;

#[derive(Default)]
enum State {
    /// Not asked yet: there was no sign-in so far.
    #[default]
    Idle,
    Asked {
        answer: Receiver<Result<SecretKey, String>>,
        since: Instant,
        told: bool,
    },
    Open,
    /// No credential store, or it said no.
    Failed(String),
}

/// How the sign-ins are kept.
#[derive(Default)]
pub struct Vault {
    /// `None`: they stay in the data file as they are (the web app, a
    /// `DOLISTY_HOME` folder that moves between computers).
    pub source: Option<KeySource>,
    state: State,
}

impl Vault {
    pub fn with(source: Option<KeySource>) -> Vault {
        Vault {
            source,
            state: State::Idle,
        }
    }
    /// The store was asked and has not answered.
    pub fn waiting(&self) -> bool {
        matches!(self.state, State::Asked { .. })
    }
}

/// The credential store, as people know it on their system.
fn store_name() -> &'static str {
    if cfg!(windows) {
        t("Windows Credential Manager")
    } else if cfg!(target_os = "macos") {
        t("the macOS Keychain")
    } else {
        t("the system's keyring")
    }
}

impl App {
    fn ask_for_key(&mut self, ctx: &egui::Context) {
        let Some(source) = self.vault.source.clone() else {
            return;
        };
        let (tx, answer) = channel();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(source());
            wake.request_repaint();
        });
        self.vault.state = State::Asked {
            answer,
            since: Instant::now(),
            told: false,
        };
    }

    /// The sign-ins are saved, and the store has not given their key yet.
    pub(crate) fn sign_ins_shut(&self) -> bool {
        self.vault.waiting() && self.data.sealed_secrets.is_some()
    }

    /// Once per round of background work. Returns whether the sign-ins are
    /// there to work with.
    pub(crate) fn vault_tick(&mut self, ctx: &egui::Context) -> bool {
        if self.vault.source.is_none() || self.store.is_none() || self.unread {
            return true;
        }
        if matches!(self.vault.state, State::Idle)
            && (self.data.sealed_secrets.is_some() || secrets::any(&self.data.settings))
        {
            self.ask_for_key(ctx);
        }
        let State::Asked {
            answer,
            since,
            told,
        } = &mut self.vault.state
        else {
            return true;
        };
        let got = match answer.try_recv() {
            Ok(got) => got,
            Err(TryRecvError::Disconnected) => Err("no answer".into()),
            Err(TryRecvError::Empty) => {
                let sealed = self.data.sealed_secrets.is_some();
                if sealed && !*told && since.elapsed() > Duration::from_secs(4) {
                    *told = true;
                    self.toast(tf!(
                        "Waiting for {store} to open your sign-ins. Sync starts after that.",
                        store = store_name()
                    ));
                }
                ctx.request_repaint_after(Duration::from_millis(300));
                // Sign-ins still in the open (the first start with a
                // credential store) can be used meanwhile.
                return !sealed;
            }
        };
        match got {
            Ok(key) => {
                self.vault.state = State::Open;
                let had = self.data.sealed_secrets.is_some();
                if !secrets::open(&mut self.data, &key) {
                    self.data.sealed_secrets = None;
                    self.toast(t("The sign-ins in this data file belong to another computer and cannot be opened here. Sign in again in Settings."));
                }
                if let Some(store) = &mut self.store {
                    store.set_secret_key(key);
                    #[cfg(not(target_arch = "wasm32"))]
                    if !had {
                        store.seal_copies();
                    }
                }
                // Sign-ins that were in the open go into the file sealed.
                if !had {
                    self.touch();
                }
            }
            Err(e) => {
                if self.data.sealed_secrets.is_some() {
                    self.toast(tf!(
                        "Your sign-ins could not be opened with {store}: {error}",
                        store = store_name(),
                        error = e
                    ));
                }
                self.vault.state = State::Failed(e);
            }
        }
        true
    }

    /// Settings, Data: where the sign-ins are.
    pub(crate) fn settings_vault(&mut self, ui: &mut Ui) {
        let muted = egui::RichText::new;
        let colour = self.pal.muted;
        let line = |ui: &mut Ui, text: String| {
            ui.label(muted(text).font(theme::body(12.0)).color(colour));
        };
        let store = store_name();
        let mut again = false;
        match &self.vault.state {
            State::Idle => {}
            State::Asked { .. } => line(
                ui,
                tf!("Waiting for {store} to open your sign-ins. Sync starts after that.", store = store),
            ),
            State::Open => line(
                ui,
                tf!("Your sign-ins are encrypted in the data file. The key is in {store}, so a copy of the file does not give them away.", store = store),
            ),
            State::Failed(e) => {
                line(
                    ui,
                    if self.data.sealed_secrets.is_some() {
                        tf!("Your sign-ins could not be opened with {store}: {error}", store = store, error = e)
                    } else {
                        tf!("Your sign-ins are in the data file as plain text, because {store} cannot be used: {error}", store = store, error = e)
                    },
                );
                again = ui.button(t("Try again")).clicked();
            }
        }
        if again {
            self.ask_for_key(&ui.ctx().clone());
        }
    }
}
