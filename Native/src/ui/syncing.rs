//! Keeping the window's data in step with other computers (sync) and with
//! other programs that write the data file (the command line).

use super::app::App;
use crate::core::model::AppData;
use crate::core::store::Store;
use crate::core::sync;
#[cfg(not(target_arch = "wasm32"))]
use crate::i18n::t;
use crate::net;
use eframe::egui;
use std::time::Duration;
use web_time::Instant;

impl App {
    /// The sync settings as the sync threads need them, or `None` when off.
    pub(crate) fn wanted_sync(&self) -> Option<net::Config> {
        let s = &self.data.settings.sync;
        (s.enabled && !net::normalise_code(&s.code).is_empty()).then(|| net::Config {
            code: s.code.clone(),
            device_id: s.device_id.clone(),
            device_name: s.device_name.clone(),
            peers: s
                .peers
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect(),
            port: 0,
            discovery: true,
        })
    }

    /// Merge a copy from elsewhere into the open data.
    pub(crate) fn merge_in(&mut self, doc: sync::SyncDoc) -> bool {
        // Changes made here since the last save get their stamps first, so
        // they win over older copies from elsewhere.
        self.stamp_changes();
        // Webhooks hear about this window's own changes, not the merged ones.
        self.hooks_fire();
        // Settings from your other devices, when newer than these.
        let mut doc = doc;
        let mut settings_changed = false;
        if let Some(theirs) = doc.settings.take() {
            if self
                .data
                .settings
                .updated_at
                .is_none_or(|mine| theirs.updated_at > mine)
            {
                self.data.settings = theirs.apply(&self.data.settings);
                settings_changed = true;
            }
        }
        let mark = self.history.mark(&self.data);
        let merged = sync::merge(&mut self.data, doc);
        self.hooks_rebase();
        if settings_changed && !merged.any() {
            self.touch();
            return true;
        }
        if merged.any() {
            self.history.rebase(mark, &self.data);
            self.reset_tracker();
            self.after_history();
            self.touch();
        }
        merged.any()
    }

    /// Once per frame: start or stop sync, take in merged copies, and notice
    /// when another program changed the data file.
    pub(crate) fn sync_tick(&mut self, ctx: &egui::Context) {
        if self.fixed_now.is_some() {
            return;
        }
        let want = self.wanted_sync();
        if want.as_ref() != self.sync.as_ref().map(|s| &s.config) {
            self.sync = None;
            if let Some(config) = want {
                self.stamp_changes();
                let wake = ctx.clone();
                self.sync = Some(net::Sync::start_with_files(
                    config,
                    &self.data,
                    self.files.clone(),
                    move || wake.request_repaint(),
                ));
            }
        }
        let docs = self.sync.as_ref().map(|s| s.received()).unwrap_or_default();
        for doc in docs {
            self.merge_in(doc);
        }
        if self.sync.is_some() {
            ctx.request_repaint_after(Duration::from_secs(2));
        }
        self.watch_file();
    }

    pub(crate) fn watch_file(&mut self) {
        if self.last_file_check.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_file_check = Instant::now();
        if self.unread {
            self.read_again();
            return;
        }
        let Some(store) = &self.store else {
            return;
        };
        // In the browser, another tab of the app may have saved.
        #[cfg(target_arch = "wasm32")]
        {
            let _ = store;
            crate::web::kept::look();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = store;
            // This window's own saves are no news.
            if self.saver.busy() {
                return;
            }
            self.watch_disk();
        }
    }

    /// What the browser's storage has to say: how saves went, what other
    /// tabs saved, and files that were attached.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn kept_tick(&mut self) {
        use crate::i18n::{t, tf};
        use crate::web::kept;
        match kept::take_saved() {
            Some(Ok(())) => self.save_trouble = None,
            Some(Err(e)) => self.save_failed(e),
            None => {}
        }
        for trouble in kept::take_troubles() {
            self.toast(trouble);
        }
        for file in kept::take_attached() {
            match file.stored {
                Ok(stored) => self.attached(&file.task, stored),
                Err(e) => self.toast(tf!(
                    "Could not attach {path}: {error}",
                    path = file.name,
                    error = e
                )),
            }
        }
        // Data that needs a passcode first is taken in after it was given.
        let open = self.store.as_ref().is_some_and(|s| !s.needs_passcode());
        if !open || self.unread || !kept::has_outside() {
            return;
        }
        let (texts, again) = kept::take_outside();
        let mut changed = false;
        for text in texts {
            let Some(data) = self.store.as_ref().and_then(|s| s.read_text(&text)) else {
                // Not to be opened with this passcode, or damaged.
                let at = chrono::Utc::now().format("%Y%m%d-%H%M%S");
                kept::keep_aside(&format!("dolisty.data.broken-{at}"), &text);
                continue;
            };
            changed |= self.merge_in(sync::SyncDoc::from_data(AppData {
                settings: self.data.settings.clone(),
                ..data
            }));
        }
        if changed {
            self.toast(t("Took in changes made in another tab."));
        }
        if again {
            self.touch();
        }
        if !self.dirty {
            kept::settled();
        }
    }

    /// The data file could not be read at the start: try again. Once it can
    /// be, the window shows it, with what was added in the meantime.
    pub fn read_again(&mut self) {
        let Some(store) = self.store.take() else {
            return;
        };
        let (data, note) = store.load();
        if store.unreadable() {
            self.store = Some(store);
            return;
        }
        self.stamp_changes();
        let made = std::mem::take(&mut self.data);
        if store.needs_passcode() {
            // `try_unlock` puts them together.
            self.reopen(data, store, None);
            self.lock.made = Some(made);
        } else {
            self.reopen(data, store, note);
            self.take_made(made);
        }
    }

    /// Put what was added while the data file could not be read into it.
    pub(crate) fn take_made(&mut self, made: AppData) {
        let before = sync::SyncDoc::of(&self.data);
        sync::carry_over(&mut self.data, made);
        self.reset_tracker();
        if sync::SyncDoc::of(&self.data) != before {
            self.touch();
        }
    }

    /// Start over with other data in the same window.
    pub(crate) fn reopen(&mut self, data: AppData, store: Store, note: Option<String>) {
        let mut app = App::new(data, Some(store));
        app.chrome = self.chrome;
        app.system_frame = self.system_frame;
        app.maximized = self.maximized;
        app.hidden = self.hidden;
        app.fixed_now = self.fixed_now;
        app.window_cmd = std::mem::take(&mut self.window_cmd);
        app.quick = std::mem::take(&mut self.quick);
        app.load_note = note;
        app.take_up_history();
        app.vault = super::vault::Vault::with(self.vault.source.take());
        *self = app;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn watch_disk(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        let modified = std::fs::metadata(store.file())
            .and_then(|m| m.modified())
            .ok();
        // A program that changed the file may still hold it: look again.
        let held = store.unreadable();
        if modified.is_none() && !held {
            return;
        }
        match self.file_written {
            None if !held => self.file_written = modified,
            ours if ours != modified || held => {
                let (data, note) = store.load();
                if store.unreadable() {
                    return;
                }
                self.file_written = modified;
                if note.is_none() {
                    let changed = self.merge_in(sync::SyncDoc::from_data(AppData {
                        settings: self.data.settings.clone(),
                        ..data
                    }));
                    if changed {
                        self.toast(t("Took in changes made outside this window."));
                    }
                } else {
                    // It was damaged or is gone; the data here is whole.
                    self.touch();
                }
            }
            _ => {}
        }
    }
}
