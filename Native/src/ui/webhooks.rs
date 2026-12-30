//! Sending webhooks (see `core::webhook`): after each save, the changes
//! made in this window since the last save are posted to every webhook
//! that asked for them. Changes merged in from sync, other tabs or the
//! command line are taken as the new starting point and not sent.

use super::app::App;
use crate::core::webhook::{self, Change, Snapshot, Webhook};
use crate::i18n::{t, tf};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// How the last request to a webhook went, by webhook id.
#[derive(Clone, Debug, PartialEq)]
pub struct Delivery {
    pub ok: bool,
    /// `HTTP 200`, or why it failed.
    pub text: String,
    /// Local time, `HH:MM:SS`.
    pub at: String,
}

static LAST: LazyLock<Mutex<HashMap<String, Delivery>>> = LazyLock::new(Default::default);

/// The last result for a webhook, if anything was sent this session.
pub fn last(id: &str) -> Option<Delivery> {
    LAST.lock().ok()?.get(id).cloned()
}

fn words() -> webhook::Words<'static> {
    webhook::Words {
        added: t("Added"),
        completed: t("Completed"),
        reopened: t("Reopened"),
        updated: t("Changed"),
        deleted: t("Deleted"),
        test: t("Test from Dolisty"),
    }
}

impl App {
    fn hooks_on(&self) -> bool {
        self.fixed_now.is_none()
            && !self.safe
            && self
                .data
                .settings
                .webhooks
                .iter()
                .any(|h| h.enabled && h.usable())
    }

    /// Once per frame: take the starting point when webhooks are switched
    /// on, and let it go when they are off.
    pub(crate) fn hooks_tick(&mut self) {
        if !self.hooks_on() {
            self.hook_seen = None;
        } else if self.hook_seen.is_none() {
            self.hook_seen = Some(Snapshot::of(&self.data));
        }
    }

    /// Send what changed since the last look. Called on each save, and
    /// before a copy from elsewhere is merged in.
    pub(crate) fn hooks_fire(&mut self) {
        if !self.hooks_on() {
            self.hook_seen = None;
            return;
        }
        if self.sign_ins_shut() {
            // Sent once the signing secrets are there.
            return;
        }
        let Some(before) = &self.hook_seen else {
            self.hook_seen = Some(Snapshot::of(&self.data));
            return;
        };
        let changes = webhook::changes(before, &self.data);
        self.hook_seen = Some(Snapshot::of(&self.data));
        if changes.is_empty() {
            return;
        }
        let hooks = self.data.settings.webhooks.clone();
        let mut sent = 0;
        let mut skipped = 0;
        for change in &changes {
            for hook in hooks.iter().filter(|h| webhook::matches(h, change)) {
                if sent >= webhook::MAX_PER_SAVE {
                    skipped += 1;
                    continue;
                }
                self.hook_send(hook, change);
                sent += 1;
            }
        }
        if skipped > 0 {
            self.toast(tf!(
                "Webhooks: {n} more changes were not sent, to avoid flooding the service.",
                n = skipped
            ));
        }
    }

    /// After a copy from elsewhere was merged in: start from what is there now.
    pub(crate) fn hooks_rebase(&mut self) {
        if self.hook_seen.is_some() {
            self.hook_seen = Some(Snapshot::of(&self.data));
        }
    }

    /// The "Send a test" button.
    pub(crate) fn hook_test(&mut self, hook: &Webhook) {
        if !hook.usable() {
            self.toast(t("Type an address that starts with https:// first."));
            return;
        }
        let change = webhook::test_change(&self.data);
        self.hook_send(hook, &change);
        self.toast(t("Sent. The result shows under the webhook."));
    }

    fn hook_send(&self, hook: &Webhook, change: &Change) {
        let device = self.data.settings.sync.device_name.clone();
        let body = webhook::body(&hook.url, change, &self.data, &device, self.now(), &words());
        let bytes = body.to_string().into_bytes();
        let mut req = crate::cloud::http::Request::new("POST", hook.url.trim());
        req.header("Content-Type", "application/json");
        for (k, v) in webhook::headers(hook, change.event, &bytes) {
            req.header(&k, &v);
        }
        req.body = bytes;
        let id = hook.id.clone();
        crate::cloud::http::spawn(async move {
            let result = match crate::cloud::http::send(req).await {
                Ok(r) if (200..300).contains(&r.status) => (true, format!("HTTP {}", r.status)),
                Ok(r) if r.status == 0 => (false, t("no answer").to_string()),
                Ok(r) => (false, format!("HTTP {}", r.status)),
                Err(e) => (false, e),
            };
            if let Ok(mut last) = LAST.lock() {
                last.insert(
                    id,
                    Delivery {
                        ok: result.0,
                        text: result.1,
                        at: chrono::Local::now().format("%H:%M:%S").to_string(),
                    },
                );
            }
        });
    }
}
