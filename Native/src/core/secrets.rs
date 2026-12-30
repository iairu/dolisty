//! Sign-ins in the data file, encrypted with a key the system keeps.
//!
//! Passwords, tokens and the codes that encrypt sync are settings like any
//! other while Dolisty runs. In the saved file they are taken out of the
//! settings and put, encrypted, into `sealedSecrets`. The key is random,
//! made on this computer and kept in the system's credential store
//! (`crate::keychain`), never in the file. A copy of the file, on a backup
//! disk or in a cloud folder, therefore gives none of them away.
//!
//! Only the window opens them. The command line and the MCP server read and
//! write the file with `sealedSecrets` as it is.
//!
//! The format: `1:` and the base64 of a 12-byte nonce and a JSON object
//! (name to secret) sealed with ChaCha20-Poly1305.

use super::lock::{base64_decode, base64_encode};
use super::model::{AppData, Settings};
use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::collections::{BTreeMap, HashMap};

const PREFIX: &str = "1:";

/// The key the sign-ins are encrypted with.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretKey([u8; 32]);

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretKey(..)")
    }
}

impl SecretKey {
    /// A new random key. `None` when the system gives no randomness.
    pub fn random() -> Option<SecretKey> {
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).ok()?;
        Some(SecretKey(key))
    }
    /// The key as text, as the credential store keeps it.
    pub fn to_text(&self) -> String {
        base64_encode(&self.0)
    }
    pub fn from_text(text: &str) -> Option<SecretKey> {
        let bytes = base64_decode(text.trim())?;
        Some(SecretKey(bytes.try_into().ok()?))
    }
}

/// Hands every secret in the settings to `f`, with a name that stays the
/// same from one save to the next.
fn each(s: &mut Settings, f: &mut dyn FnMut(String, &mut String)) {
    f("sync.code".into(), &mut s.sync.code);
    f("cloud.passphrase".into(), &mut s.cloud.passphrase);
    f("cloud.dropboxToken".into(), &mut s.cloud.dropbox_token);
    f("cloud.webdavPassword".into(), &mut s.cloud.webdav_password);
    f("backup.password".into(), &mut s.auto_export.password);
    f("mail.password".into(), &mut s.mail_inbox.password);
    // Two entries with the same id (from an old or edited file) still get
    // names of their own.
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut unique = |name: String| {
        let n = seen.entry(name.clone()).or_default();
        *n += 1;
        if *n == 1 {
            name
        } else {
            format!("{name}#{n}")
        }
    };
    for c in &mut s.calendar_syncs {
        let name = unique(format!("calendar:{}", c.id));
        f(format!("{name}.password"), &mut c.password);
        f(format!("{name}.clientSecret"), &mut c.google_client_secret);
        f(format!("{name}.refreshToken"), &mut c.google_refresh_token);
    }
    for share in &mut s.shares {
        let name = unique(format!("share:{}", share.project_id));
        f(format!("{name}.password"), &mut share.webdav_password);
        f(format!("{name}.passphrase"), &mut share.passphrase);
    }
    for hook in &mut s.webhooks {
        let name = unique(format!("webhook:{}", hook.id));
        f(format!("{name}.secret"), &mut hook.secret);
    }
}

/// Whether the settings hold any secret in the open.
pub fn any(s: &Settings) -> bool {
    let mut s = SecretsOnly::of(s);
    let mut found = false;
    each(&mut s.0, &mut |_, v| found |= !v.is_empty());
    found
}

/// The settings with only the parts [`each`] looks at, so that asking about
/// them copies little.
struct SecretsOnly(Settings);

impl SecretsOnly {
    fn of(s: &Settings) -> SecretsOnly {
        SecretsOnly(Settings {
            sync: s.sync.clone(),
            cloud: s.cloud.clone(),
            auto_export: s.auto_export.clone(),
            mail_inbox: s.mail_inbox.clone(),
            calendar_syncs: s
                .calendar_syncs
                .iter()
                .map(|c| super::model::CalDavSettings {
                    id: c.id.clone(),
                    password: c.password.clone(),
                    google_client_secret: c.google_client_secret.clone(),
                    google_refresh_token: c.google_refresh_token.clone(),
                    ..Default::default()
                })
                .collect(),
            shares: s.shares.clone(),
            webhooks: s.webhooks.clone(),
            ..Settings::default()
        })
    }
}

/// Take every secret out, for copies that leave this computer unencrypted.
pub fn remove(data: &mut AppData) {
    each(&mut data.settings, &mut |_, v| v.clear());
    data.sealed_secrets = None;
}

/// Move the secrets out of the settings into `sealed_secrets`. Without
/// randomness they stay where they are, so none is ever lost.
pub fn seal(data: &mut AppData, key: &SecretKey) {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    each(&mut data.settings, &mut |name, v| {
        if !v.is_empty() {
            found.insert(name, v.clone());
        }
    });
    if found.is_empty() {
        data.sealed_secrets = None;
        return;
    }
    let mut nonce = [0u8; 12];
    let Ok(json) = serde_json::to_vec(&found) else {
        return;
    };
    if getrandom::fill(&mut nonce).is_err() {
        return;
    }
    let Ok(sealed) =
        ChaCha20Poly1305::new(&Key::from(key.0)).encrypt(&Nonce::from(nonce), json.as_slice())
    else {
        return;
    };
    let mut bytes = nonce.to_vec();
    bytes.extend(sealed);
    data.sealed_secrets = Some(format!("{PREFIX}{}", base64_encode(&bytes)));
    each(&mut data.settings, &mut |_, v| v.clear());
}

fn unseal(text: &str, key: &SecretKey) -> Option<BTreeMap<String, String>> {
    let bytes = base64_decode(text.strip_prefix(PREFIX)?)?;
    let (nonce, sealed) = bytes.split_at_checked(12)?;
    let nonce: [u8; 12] = nonce.try_into().ok()?;
    let json = ChaCha20Poly1305::new(&Key::from(key.0))
        .decrypt(&Nonce::from(nonce), sealed)
        .ok()?;
    serde_json::from_slice(&json).ok()
}

/// Put the secrets back into the settings. One typed in the meantime stays.
/// Returns whether they opened: not with the key of another computer, and
/// then `sealed_secrets` is left as it is.
pub fn open(data: &mut AppData, key: &SecretKey) -> bool {
    let Some(text) = &data.sealed_secrets else {
        return true;
    };
    let Some(mut found) = unseal(text, key) else {
        return false;
    };
    each(&mut data.settings, &mut |name, v| {
        if let Some(secret) = found.remove(&name).filter(|_| v.is_empty()) {
            *v = secret;
        }
    });
    data.sealed_secrets = None;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::{CalDavSettings, ShareSettings};
    use crate::core::webhook::Webhook;

    fn with_secrets() -> AppData {
        let mut data = AppData::default();
        let s = &mut data.settings;
        s.sync.code = "hush-code".into();
        s.cloud.passphrase = "hush-phrase".into();
        s.cloud.dropbox_token = "hush-token".into();
        s.cloud.webdav_password = "hush-dav".into();
        s.auto_export.password = "hush-backup".into();
        s.mail_inbox.password = "hush-mail".into();
        // Two calendars with the same id do not mix up their passwords.
        for password in ["hush-one", "hush-two"] {
            s.calendar_syncs.push(CalDavSettings {
                id: "c".into(),
                password: password.into(),
                google_client_secret: "hush-client".into(),
                google_refresh_token: "hush-refresh".into(),
                ..Default::default()
            });
        }
        s.shares.push(ShareSettings {
            project_id: "p".into(),
            webdav_password: "hush-share".into(),
            passphrase: "hush-shared".into(),
            ..Default::default()
        });
        s.webhooks.push(Webhook {
            secret: "hush-hook".into(),
            ..Default::default()
        });
        data
    }

    #[test]
    fn no_secret_is_left_in_the_open() {
        let mut data = with_secrets();
        let before = data.clone();
        assert!(any(&data.settings));
        let key = SecretKey::random().unwrap();
        seal(&mut data, &key);
        let json = serde_json::to_string(&data).unwrap();
        assert!(!json.contains("hush"), "{json}");
        assert!(!any(&data.settings));

        let mut back: AppData = serde_json::from_str(&json).unwrap();
        assert!(open(&mut back, &key));
        assert_eq!(back.settings, before.settings);
        assert!(back.sealed_secrets.is_none());
    }

    /// A setting whose name sounds like a secret must be in [`each`]: this
    /// fails when a new one is added and forgotten.
    #[test]
    fn every_setting_that_sounds_secret_is_covered() {
        fn look(v: &serde_json::Value, path: &str, out: &mut Vec<String>) {
            match v {
                serde_json::Value::Object(o) => {
                    for (k, v) in o {
                        let name = k.to_lowercase();
                        let secret = ["password", "passphrase", "secret", "token"]
                            .iter()
                            .any(|s| name.contains(s))
                            || path.ends_with(".sync") && name == "code";
                        if secret && v.as_str().is_some_and(str::is_empty) {
                            out.push(format!("{path}.{k}"));
                        }
                        look(v, &format!("{path}.{k}"), out);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|v| look(v, path, out)),
                _ => {}
            }
        }
        // Every such field is filled in `with_secrets`, and `seal` empties
        // it (see the test above).
        let mut empty = Vec::new();
        let data = serde_json::to_value(with_secrets().settings).unwrap();
        look(&data, "settings", &mut empty);
        assert!(empty.is_empty(), "add these to `each` and `with_secrets`: {empty:?}");
    }

    #[test]
    fn another_computers_key_does_not_open_them() {
        let mut data = with_secrets();
        seal(&mut data, &SecretKey::random().unwrap());
        let sealed = data.sealed_secrets.clone();
        let other = SecretKey::random().unwrap();
        assert!(!open(&mut data, &other));
        assert_eq!(data.sealed_secrets, sealed, "kept for the right key");
        data.sealed_secrets = Some("1:short".into());
        assert!(!open(&mut data, &other));
    }

    #[test]
    fn one_typed_while_waiting_stays() {
        let mut data = with_secrets();
        let key = SecretKey::random().unwrap();
        seal(&mut data, &key);
        data.settings.mail_inbox.password = "typed now".into();
        assert!(open(&mut data, &key));
        assert_eq!(data.settings.mail_inbox.password, "typed now");
        assert_eq!(data.settings.cloud.passphrase, "hush-phrase");
    }

    #[test]
    fn keys_are_kept_as_text() {
        let key = SecretKey::random().unwrap();
        assert_eq!(SecretKey::from_text(&key.to_text()), Some(key));
        assert_eq!(SecretKey::from_text("c2hvcnQ="), None);
    }
}
