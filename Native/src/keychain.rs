//! The key that encrypts the sign-ins (`core::secrets`), kept where the
//! system keeps passwords: the Windows Credential Manager, the macOS
//! Keychain, or on Linux the keyring behind the Secret Service (GNOME
//! Keyring, KDE Wallet, KeePassXC).
//!
//! The system may ask the person to unlock it first, so [`key`] can take as
//! long as they do. Call it on a thread of its own (`ui::vault` does).

use crate::core::secrets::SecretKey;

/// What the entry is called in the system's own list of passwords.
#[cfg(any(windows, target_os = "macos"))]
const SERVICE: &str = "Dolisty";
#[cfg(any(windows, target_os = "macos"))]
const ACCOUNT: &str = "sign-ins key";

/// The key of this computer, made at the first call.
///
/// A new one is made only when the store says that there is none. When it
/// could not be asked the answer is an error, as a second key would lock
/// away what the first one encrypted.
pub fn key() -> Result<SecretKey, String> {
    if let Some(key) = read()? {
        return Ok(key);
    }
    let key = SecretKey::random().ok_or("no random numbers")?;
    write(&key.to_text())?;
    // Read it back: it must be there at the next start, and if another
    // Dolisty made one at the same moment, both use the same.
    read()?.ok_or_else(|| "the new key was not kept".into())
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn parsed(bytes: &[u8]) -> Result<Option<SecretKey>, String> {
    SecretKey::from_text(&String::from_utf8_lossy(bytes))
        .map(Some)
        .ok_or_else(|| "the kept key is damaged".into())
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(windows)]
fn read() -> Result<Option<SecretKey>, String> {
    use windows_sys::Win32::Foundation::ERROR_NOT_FOUND;
    use windows_sys::Win32::Security::Credentials::{
        CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
    };
    let target = wide(&format!("{SERVICE}: {ACCOUNT}"));
    let mut found: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: `target` ends in zero and outlives the call. On success
    // `found` points at a credential that is ours until `CredFree`, and its
    // blob is copied before that.
    unsafe {
        if CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) == 0 {
            let error = std::io::Error::last_os_error();
            return if error.raw_os_error() == Some(ERROR_NOT_FOUND as i32) {
                Ok(None)
            } else {
                Err(error.to_string())
            };
        }
        let (blob, len) = ((*found).CredentialBlob, (*found).CredentialBlobSize);
        let bytes = if blob.is_null() {
            Vec::new()
        } else {
            std::slice::from_raw_parts(blob, len as usize).to_vec()
        };
        CredFree(found.cast());
        parsed(&bytes)
    }
}

#[cfg(windows)]
fn write(text: &str) -> Result<(), String> {
    use windows_sys::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };
    let mut target = wide(&format!("{SERVICE}: {ACCOUNT}"));
    let mut user = wide(ACCOUNT);
    let mut blob = text.as_bytes().to_vec();
    // SAFETY: a credential of zeroes is valid; every pointer put in it
    // outlives the call, which only reads them. "Local machine" keeps it for
    // this person on this computer, without roaming to others.
    let done = unsafe {
        let mut entry: CREDENTIALW = std::mem::zeroed();
        entry.Type = CRED_TYPE_GENERIC;
        entry.TargetName = target.as_mut_ptr();
        entry.UserName = user.as_mut_ptr();
        entry.CredentialBlobSize = blob.len() as u32;
        entry.CredentialBlob = blob.as_mut_ptr();
        entry.Persist = CRED_PERSIST_LOCAL_MACHINE;
        CredWriteW(&entry, 0)
    };
    if done == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn read() -> Result<Option<SecretKey>, String> {
    use security_framework::passwords::{generic_password, PasswordOptions};
    /// `errSecItemNotFound`.
    const NOT_FOUND: i32 = -25300;
    match generic_password(PasswordOptions::new_generic_password(SERVICE, ACCOUNT)) {
        Ok(bytes) => parsed(&bytes),
        Err(e) if e.code() == NOT_FOUND => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(target_os = "macos")]
fn write(text: &str) -> Result<(), String> {
    security_framework::passwords::set_generic_password(SERVICE, ACCOUNT, text.as_bytes())
        .map_err(|e| e.to_string())
}

/// How the entry is found again: these are not secret.
#[cfg(target_os = "linux")]
fn attributes() -> std::collections::HashMap<&'static str, &'static str> {
    [("application", "app.dolisty.desktop"), ("kind", "sign-ins-key")].into()
}

#[cfg(target_os = "linux")]
fn service() -> Result<secret_service::blocking::SecretService<'static>, String> {
    use secret_service::{blocking::SecretService, EncryptionType};
    SecretService::connect(EncryptionType::Dh).map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn read() -> Result<Option<SecretKey>, String> {
    let service = service()?;
    let found = service
        .search_items(attributes())
        .map_err(|e| e.to_string())?;
    let Some(item) = found.unlocked.first().or(found.locked.first()) else {
        return Ok(None);
    };
    // Asks the person when the keyring is locked, and waits for them.
    item.unlock().map_err(|e| e.to_string())?;
    parsed(&item.get_secret().map_err(|e| e.to_string())?)
}

#[cfg(target_os = "linux")]
fn write(text: &str) -> Result<(), String> {
    let service = service()?;
    let keyring = service.get_any_collection().map_err(|e| e.to_string())?;
    keyring.unlock().map_err(|e| e.to_string())?;
    keyring
        .create_item(
            "Dolisty: key of the saved sign-ins",
            attributes(),
            text.as_bytes(),
            true,
            "text/plain",
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn read() -> Result<Option<SecretKey>, String> {
    Err("not on this system".into())
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn write(_: &str) -> Result<(), String> {
    read().map(|_| ())
}

#[cfg(test)]
mod tests {
    /// Against the real credential store of this computer, so only when
    /// asked for: `DOLISTY_KEYCHAIN_TEST=1 cargo test keychain`.
    #[test]
    fn the_same_key_comes_back() {
        if std::env::var_os("DOLISTY_KEYCHAIN_TEST").is_none() {
            return;
        }
        let first = super::key().unwrap();
        assert_eq!(super::key().unwrap(), first);
    }
}
