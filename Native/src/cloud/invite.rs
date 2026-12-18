//! Sharing a project by invitation: no WebDAV folder in common, only a link.
//!
//! An invitation is `https://dolisty.app/join#<id>.<secret>`. The secret is
//! the share's passphrase, so the file is sealed with it on each device like
//! any shared file (see [`super::shares`]); the part after `#` never leaves
//! the device that opens the link. The file is kept by the relay at
//! [`RELAY`] (`website/api/share.js`), which speaks just enough WebDAV for
//! the file sync and only ever sees a token derived from the secret, so it
//! holds bytes it cannot read.

use super::{base64url, random};
use crate::core::model::ShareSettings;
use sha2::{Digest, Sha256};

/// Where invited shares are kept. A build can point at its own relay with
/// `DOLISTY_SHARE_RELAY`.
pub const RELAY: &str = match option_env!("DOLISTY_SHARE_RELAY") {
    Some(url) => url,
    None => "https://dolisty.app/api/share",
};

/// The page an invitation link opens.
pub const JOIN_PAGE: &str = "https://dolisty.app/join";

/// The user name sent to the relay (it only looks at the token).
const USER: &str = "dolisty";

/// What the relay is shown instead of the secret.
fn token(secret: &str) -> String {
    let digest = Sha256::digest(format!("dolisty-invitation\n{secret}").as_bytes());
    base64url(&digest)
}

fn settings(project_id: &str, id: &str, secret: &str) -> ShareSettings {
    ShareSettings {
        project_id: project_id.into(),
        webdav_url: format!("{}/{id}", RELAY.trim_end_matches('/')),
        webdav_user: USER.into(),
        webdav_password: token(secret),
        passphrase: secret.into(),
    }
}

/// A new invitation for a project: the share to keep in Settings.
pub fn create(project_id: &str) -> ShareSettings {
    let id = base64url(&random::<16>());
    let secret = base64url(&random::<32>());
    settings(project_id, &id, secret.as_str())
}

/// Whether a share goes through the relay (it was made by invitation).
pub fn is_invitation(s: &ShareSettings) -> bool {
    id_of(s).is_some()
}

fn id_of(s: &ShareSettings) -> Option<&str> {
    let relay = RELAY.trim_end_matches('/');
    let id = s.webdav_url.strip_prefix(relay)?.strip_prefix('/')?;
    valid_part(id, 16).then_some(id)
}

fn valid_part(text: &str, min: usize) -> bool {
    (min..=86).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// The link that lets someone else join this share, for a share made by
/// invitation. Anyone in the project can pass it on.
pub fn link(s: &ShareSettings) -> Option<String> {
    let id = id_of(s)?;
    Some(format!("{JOIN_PAGE}#{id}.{}", s.passphrase))
}

/// The share an invitation stands for: a link, or just the part after `#`,
/// as pasted (spaces and line breaks from a message are ignored). The
/// project is learnt once the file has been read.
pub fn parse(text: &str) -> Option<ShareSettings> {
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let code = match text.rsplit_once('#') {
        Some((_, code)) => code,
        None => text.rsplit('/').next().unwrap_or(&text),
    };
    let code = code.trim_matches(|c: char| c == '.' || c == '<' || c == '>' || c == '"');
    let (id, secret) = code.split_once('.')?;
    (valid_part(id, 16) && valid_part(secret, 32)).then(|| settings("", id, secret))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invitations_round_trip() {
        let s = create("p1");
        assert!(is_invitation(&s));
        assert_eq!(s.project_id, "p1");
        assert!(s.passphrase.len() >= 40);
        // The relay never sees the secret.
        assert_ne!(s.webdav_password, s.passphrase);
        assert!(!s.webdav_password.contains(&s.passphrase));
        let link = link(&s).unwrap();
        assert!(link.starts_with("https://dolisty.app/join#"));
        let joined = parse(&link).unwrap();
        assert_eq!(joined.project_id, "");
        assert_eq!(joined.webdav_url, s.webdav_url);
        assert_eq!(joined.webdav_password, s.webdav_password);
        assert_eq!(joined.passphrase, s.passphrase);
        // Pasted from a message: wrapped, with a full stop after it.
        let pasted = format!("  Join me: <{}\n{}>.", &link[..40], &link[40..]);
        assert_eq!(parse(&pasted).unwrap().passphrase, s.passphrase);
        // Just the code.
        let code = link.split_once('#').unwrap().1;
        assert_eq!(parse(code).unwrap().webdav_url, s.webdav_url);
        // The file is at <relay>/<id>/dolisty.share.
        let (folder, file) = crate::cloud::split_address(&s.webdav_url);
        assert!(folder.starts_with(RELAY));
        assert_eq!(file, crate::cloud::SHARE_FILE);
    }

    #[test]
    fn not_invitations() {
        assert!(parse("").is_none());
        assert!(parse("https://dolisty.app/join").is_none());
        assert!(parse("https://dolisty.app/join#short.short").is_none());
        assert!(parse("https://dolisty.app/join#aaaaaaaaaaaaaaaaaaaa.bad secret!!").is_none());
        let webdav = ShareSettings {
            webdav_url: "https://cloud.example.com/Shared/Party.dolisty".into(),
            ..Default::default()
        };
        assert!(!is_invitation(&webdav));
        assert!(link(&webdav).is_none());
    }
}
