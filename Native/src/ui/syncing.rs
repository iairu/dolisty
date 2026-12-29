//! Keeping the window's data in step with other computers (sync) and with
//! other programs that write the data file (the command line).

use super::app::App;
use crate::core::model::AppData;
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
        let merged = sync::merge(&mut self.data, doc);
        self.hooks_rebase();
        if settings_changed && !merged.any() {
            self.touch();
            return true;
        }
        if merged.any() {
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

    fn watch_file(&mut self) {
        if self.last_file_check.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_file_check = Instant::now();
        let Some(store) = &self.store else {
            return;
        };
        // In the browser, another tab of the app may have saved.
        #[cfg(target_arch = "wasm32")]
        {
            let _ = store;
            let Some(text) = crate::web::read_data() else {
                return;
            };
            let hash = crate::web::hash(&text);
            if self.web_seen == 0 {
                self.web_seen = hash;
                return;
            }
            if hash == self.web_seen || hash == crate::web::last_written() {
                self.web_seen = hash;
                return;
            }
            self.web_seen = hash;
            let (data, note) = store.load();
            if note.is_none() {
                let changed = self.merge_in(sync::SyncDoc::from_data(AppData {
                    settings: self.data.settings.clone(),
                    ..data
                }));
                if changed {
                    self.toast("Took in changes made in another tab.");
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = store;
            self.watch_disk();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn watch_disk(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        let Ok(modified) = std::fs::metadata(store.file()).and_then(|m| m.modified()) else {
            return;
        };
        match self.file_written {
            None => self.file_written = Some(modified),
            Some(ours) if ours != modified => {
                self.file_written = Some(modified);
                let (data, note) = store.load();
                if note.is_none() {
                    let changed = self.merge_in(sync::SyncDoc::from_data(AppData {
                        settings: self.data.settings.clone(),
                        ..data
                    }));
                    if changed {
                        self.toast(t("Took in changes made outside this window."));
                    }
                }
            }
            _ => {}
        }
    }
}
