//! App lock: the data file encrypted with a key made from a passcode.
//!
//! With a passcode set, `data.json` is no longer JSON: it is `DLLOCK01`,
//! the number of PBKDF2 rounds (4 bytes, little-endian), 16 bytes of salt,
//! 12 of nonce, then the data sealed with ChaCha20-Poly1305 under the key
//! PBKDF2-SHA256 makes from the passcode and the salt. The same file opens
//! on every platform with the same passcode. Nobody can recover a forgotten
//! passcode: without it the file cannot be read.
//!
//! In the browser, where the data is text, the same bytes are kept as
//! `DLLOCK01:` followed by their base64.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use sha2::Sha256;

pub const MAGIC: &[u8; 8] = b"DLLOCK01";
/// The rounds a new passcode gets: the same as cloud sync's passphrase.
pub const ROUNDS: u32 = 600_000;
const HEADER: usize = 8 + 4 + 16 + 12;
/// The shortest passcode Dolisty takes.
pub const MIN_LEN: usize = 4;
/// The text the browser keeps a locked file as starts with this.
pub const TEXT_PREFIX: &str = "DLLOCK01:";

/// Minutes away after which Dolisty asks for the passcode again.
pub const LOCK_AFTER: [u32; 5] = [0, 1, 5, 15, 60];

/// Whether these bytes are a locked data file.
pub fn is_locked(bytes: &[u8]) -> bool {
    bytes.len() >= HEADER && bytes.starts_with(MAGIC)
}

/// Whether two locked files were locked with the same key, as far as their
/// headers tell (the rounds and the salt).
pub fn same_key(a: &[u8], b: &[u8]) -> bool {
    is_locked(a) && is_locked(b) && a[..28] == b[..28]
}

/// Whether a passcode is long enough.
pub fn valid_passcode(passcode: &str) -> bool {
    passcode.chars().count() >= MIN_LEN
}

#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    /// Not a locked file at all.
    NotLocked,
    /// The passcode is wrong (or the file was changed).
    WrongPasscode,
}

/// The key a passcode makes, with the salt and rounds it was made with.
#[derive(Clone)]
pub struct LockKey {
    key: [u8; 32],
    salt: [u8; 16],
    rounds: u32,
}

impl std::fmt::Debug for LockKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LockKey(..)")
    }
}

fn derive(passcode: &str, salt: &[u8; 16], rounds: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(passcode.as_bytes(), salt, rounds, &mut key);
    key
}

fn random<const N: usize>() -> [u8; N] {
    let mut out = [0u8; N];
    let _ = getrandom::fill(&mut out);
    out
}

/// Compares without stopping at the first difference.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

impl LockKey {
    /// A key for a new passcode, with a fresh salt.
    pub fn new(passcode: &str) -> LockKey {
        LockKey::with_rounds(passcode, ROUNDS)
    }

    /// The same with fewer rounds (tests).
    pub fn with_rounds(passcode: &str, rounds: u32) -> LockKey {
        let salt = random();
        LockKey {
            key: derive(passcode, &salt, rounds),
            salt,
            rounds: rounds.max(1),
        }
    }

    /// The key that opens a locked file, if the passcode is right.
    pub fn for_file(passcode: &str, bytes: &[u8]) -> Result<LockKey, OpenError> {
        if !is_locked(bytes) {
            return Err(OpenError::NotLocked);
        }
        let rounds = u32::from_le_bytes(bytes[8..12].try_into().unwrap_or_default()).max(1);
        let salt: [u8; 16] = bytes[12..28].try_into().unwrap_or_default();
        let key = LockKey {
            key: derive(passcode, &salt, rounds),
            salt,
            rounds,
        };
        key.open(bytes)?;
        Ok(key)
    }

    /// Whether a passcode is the one this key was made from.
    pub fn matches(&self, passcode: &str) -> bool {
        same(&derive(passcode, &self.salt, self.rounds), &self.key)
    }

    pub fn seal(&self, plain: &[u8]) -> Vec<u8> {
        let nonce: [u8; 12] = random();
        let sealed = ChaCha20Poly1305::new(&Key::from(self.key))
            .encrypt(&Nonce::from(nonce), plain)
            .unwrap_or_default();
        let mut out = Vec::with_capacity(HEADER + sealed.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.rounds.to_le_bytes());
        out.extend_from_slice(&self.salt);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&sealed);
        out
    }

    pub fn open(&self, bytes: &[u8]) -> Result<Vec<u8>, OpenError> {
        if !is_locked(bytes) {
            return Err(OpenError::NotLocked);
        }
        let nonce: [u8; 12] = bytes[28..40].try_into().unwrap_or_default();
        ChaCha20Poly1305::new(&Key::from(self.key))
            .decrypt(&Nonce::from(nonce), &bytes[HEADER..])
            .map_err(|_| OpenError::WrongPasscode)
    }
}

// ------------------------------------------------------------------ base64

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0;
    for c in text.bytes() {
        if c == b'=' {
            break;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        let v = B64.iter().position(|&x| x == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// A locked file's bytes as the browser keeps them.
pub fn to_text(bytes: &[u8]) -> String {
    format!("{TEXT_PREFIX}{}", base64_encode(bytes))
}

/// The bytes of a locked file the browser kept, if the text is one.
pub fn from_text(text: &str) -> Option<Vec<u8>> {
    base64_decode(text.strip_prefix(TEXT_PREFIX)?).filter(|b| is_locked(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seals_and_opens_with_the_passcode_only() {
        let key = LockKey::with_rounds("1234", 10);
        let sealed = key.seal(b"{\"tasks\":[]}");
        assert!(is_locked(&sealed));
        assert_eq!(key.open(&sealed).unwrap(), b"{\"tasks\":[]}");
        let again = LockKey::for_file("1234", &sealed).unwrap();
        assert_eq!(again.open(&sealed).unwrap(), b"{\"tasks\":[]}");
        assert_eq!(LockKey::for_file("4321", &sealed).unwrap_err(), OpenError::WrongPasscode);
        assert_eq!(LockKey::for_file("1234", b"{}").unwrap_err(), OpenError::NotLocked);
        assert!(key.matches("1234"));
        assert!(!key.matches("12345"));
    }

    #[test]
    fn a_changed_byte_does_not_open() {
        let key = LockKey::with_rounds("pass", 10);
        let mut sealed = key.seal(b"hello");
        let last = sealed.len() - 1;
        sealed[last] ^= 1;
        assert_eq!(key.open(&sealed).unwrap_err(), OpenError::WrongPasscode);
    }

    #[test]
    fn base64_round_trips() {
        for n in 0..20 {
            let bytes: Vec<u8> = (0..n).map(|i| (i * 37 + 5) as u8).collect();
            assert_eq!(base64_decode(&base64_encode(&bytes)).unwrap(), bytes);
        }
        let key = LockKey::with_rounds("abcd", 10);
        let sealed = key.seal(b"x");
        assert_eq!(from_text(&to_text(&sealed)).unwrap(), sealed);
        assert!(from_text("{\"tasks\":[]}").is_none());
    }

    #[test]
    fn passcodes_need_four_characters() {
        assert!(!valid_passcode("123"));
        assert!(valid_passcode("1234"));
    }
}
