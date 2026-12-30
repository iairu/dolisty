//! Is there a newer Dolisty? Once a day the desktop app asks GitHub for the
//! list of releases and, when one is newer, shows a note with a link to it.
//! Nothing is downloaded or installed, and the request carries nothing but
//! Dolisty's own version.
//!
//! Releases are signed with a key GitHub never sees (docs/RELEASING.md):
//! `SHA256SUMS.txt` lists every package's checksum and `SHA256SUMS.txt.sig`
//! signs that list, in the format of `ssh-keygen -Y sign`. Once the public
//! key is in `packaging/release-key.pub`, a version without a good signature
//! is not offered, so whoever takes over the GitHub account cannot send
//! people to a release of their own.

use crate::cloud::http::{send, Request};
use crate::core::lock::base64_decode;
use sha2::{Digest, Sha256, Sha512};

const RELEASES: &str = "https://api.github.com/repos/iairu/dolisty/releases?per_page=20";
/// The keys releases are signed with; none until the first one is made.
pub const KEYS: &str = include_str!("../packaging/release-key.pub");
/// What the signature is for, so one made for something else does not count.
pub const NAMESPACE: &str = "dolisty-release";
const TAG: &str = "dolisty-v";
const SUMS: &str = "SHA256SUMS.txt";
const SIGNATURE: &str = "SHA256SUMS.txt.sig";

/// The version this program is.
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// What a look at the releases found.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// Nothing newer than this version.
    Newest,
    /// This version is out.
    Newer(String),
    /// This version is out, but without a good signature (yet).
    Unsigned(String),
}

#[derive(Debug, PartialEq)]
struct Release {
    version: String,
    sums: Option<String>,
    signature: Option<String>,
}

/// `1.2.3` as numbers; anything else is no version of a release.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.');
    let mut out = [0; 3];
    for n in &mut out {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *n = part.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

/// Whether version `a` is newer than version `b`.
pub fn newer(a: &str, b: &str) -> bool {
    matches!((numbers(a), numbers(b)), (Some(a), Some(b)) if a > b)
}

/// The page of a version. Made here, not taken from GitHub's answer.
pub fn page(version: &str) -> String {
    format!("{}/releases/tag/{TAG}{version}", crate::support::REPO)
}

/// The published releases newer than `current`, the newest first.
fn releases(json: &[u8], current: &str) -> Result<Vec<Release>, String> {
    let list: Vec<serde_json::Value> = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    let mut out: Vec<Release> = list
        .iter()
        .filter(|r| r["draft"] != true && r["prerelease"] != true)
        .filter_map(|r| {
            let version = r["tag_name"].as_str()?.strip_prefix(TAG)?;
            if !newer(version, current) {
                return None;
            }
            let asset = |name: &str| {
                r["assets"].as_array()?.iter().find(|a| a["name"] == name)?["browser_download_url"]
                    .as_str()
                    .map(str::to_string)
            };
            Some(Release {
                version: version.to_string(),
                sums: asset(SUMS),
                signature: asset(SIGNATURE),
            })
        })
        .collect();
    out.sort_by_key(|r| std::cmp::Reverse(numbers(&r.version)));
    Ok(out)
}

/// Look for a newer version. Waits for the network, so not on the window's
/// thread.
pub fn check() -> Result<Found, String> {
    look(RELEASES, CURRENT, KEYS)
}

/// [`check`], with the address, version and keys to use.
pub fn look(address: &str, current: &str, keys: &str) -> Result<Found, String> {
    let list = releases(&get(address)?, current)?;
    let Some(newest) = list.first() else {
        return Ok(Found::Newest);
    };
    if public_keys(keys).is_empty() {
        return Ok(Found::Newer(newest.version.clone()));
    }
    // The newest may be waiting for its signature: the one before may do.
    for release in list.iter().take(3) {
        let (Some(sums), Some(signature)) = (&release.sums, &release.signature) else {
            continue;
        };
        let (sums, signature) = (get(sums)?, get(signature)?);
        if signed(keys, &sums, &String::from_utf8_lossy(&signature))
            && lists(&sums, &release.version)
        {
            return Ok(Found::Newer(release.version.clone()));
        }
    }
    Ok(Found::Unsigned(newest.version.clone()))
}

fn get(address: &str) -> Result<Vec<u8>, String> {
    let answer = pollster::block_on(send(Request::new("GET", address)))?;
    match answer.status {
        200 => Ok(answer.body),
        status => Err(format!("HTTP {status}")),
    }
}

/// Whether the list of checksums is one of this version's packages: an old
/// signed list put beside another release does not count.
fn lists(sums: &[u8], version: &str) -> bool {
    let text = String::from_utf8_lossy(sums);
    let mut names = text
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(_, name)| name.trim_start_matches([' ', '*']))
        .filter(|name| !name.is_empty())
        .peekable();
    let ours = |name: &str| {
        name.strip_prefix("Dolisty-")
            .or_else(|| name.strip_prefix("dolisty_"))
            .and_then(|rest| rest.strip_prefix(version))
            .is_some_and(|rest| rest.starts_with(['-', '_']))
    };
    names.peek().is_some() && names.all(ours)
}

// ------------------------------------------------------------- signatures

/// The next `length, bytes` field of an SSH message.
fn field<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
    let (length, after) = rest.split_first_chunk::<4>()?;
    let length = u32::from_be_bytes(*length) as usize;
    if after.len() < length {
        return None;
    }
    let (value, after) = after.split_at(length);
    *rest = after;
    Some(value)
}

fn put(out: &mut Vec<u8>, value: &[u8]) {
    out.extend((value.len() as u32).to_be_bytes());
    out.extend(value);
}

/// The 32 bytes of an ed25519 key out of its SSH form.
fn ed25519(blob: &[u8]) -> Option<&[u8]> {
    let mut rest = blob;
    let kind = field(&mut rest)?;
    let key = field(&mut rest)?;
    (kind == b"ssh-ed25519" && key.len() == 32 && rest.is_empty()).then_some(key)
}

/// The usable keys of a `.pub` file, in their SSH form.
fn public_keys(file: &str) -> Vec<Vec<u8>> {
    file.lines()
        .filter_map(|l| l.trim().strip_prefix("ssh-ed25519 "))
        .filter_map(|l| base64_decode(l.split_whitespace().next()?))
        .filter(|blob| ed25519(blob).is_some())
        .collect()
}

/// Whether `signature` (from `ssh-keygen -Y sign -n dolisty-release`) is one
/// of `message` made with one of `keys`.
pub fn signed(keys: &str, message: &[u8], signature: &str) -> bool {
    check_signature(keys, message, signature).is_some()
}

fn check_signature(keys: &str, message: &[u8], signature: &str) -> Option<()> {
    let body = signature
        .trim()
        .strip_prefix("-----BEGIN SSH SIGNATURE-----")?
        .strip_suffix("-----END SSH SIGNATURE-----")?;
    let blob = base64_decode(body)?;
    let mut rest = blob
        .strip_prefix(b"SSHSIG")?
        .strip_prefix(&1u32.to_be_bytes())?;
    let signer = field(&mut rest)?;
    let namespace = field(&mut rest)?;
    let reserved = field(&mut rest)?;
    let hash = field(&mut rest)?;
    let mut inner = field(&mut rest)?;
    if !rest.is_empty() || namespace != NAMESPACE.as_bytes() {
        return None;
    }
    // Only our own keys, whatever key the signature names.
    let known = public_keys(keys);
    let key = ed25519(known.iter().find(|k| k.as_slice() == signer)?)?;
    let digest = match hash {
        b"sha512" => Sha512::digest(message).to_vec(),
        b"sha256" => Sha256::digest(message).to_vec(),
        _ => return None,
    };
    let kind = field(&mut inner)?;
    let raw = field(&mut inner)?;
    if kind != b"ssh-ed25519" || !inner.is_empty() {
        return None;
    }
    let mut said = b"SSHSIG".to_vec();
    for part in [namespace, reserved, hash, digest.as_slice()] {
        put(&mut said, part);
    }
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key)
        .verify(&said, raw)
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with ssh-keygen for these tests; the private keys were not kept.
    const KEY: &str = include_str!("../tests/data/release-test.pub");
    const LIST: &[u8] = include_bytes!("../tests/data/release-test.txt");
    const SIG: &str = include_str!("../tests/data/release-test.txt.sig");
    const OTHER_KEY: &str = include_str!("../tests/data/release-other.pub");
    const OTHER_NAMESPACE: &str = include_str!("../tests/data/release-test.file.sig");

    #[test]
    fn versions_compare_by_number() {
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0.0", "0.99.99"));
        assert!(!newer("0.9.1", "0.9.1"));
        assert!(!newer("0.9.0", "0.9.1"));
        for odd in ["0.9", "0.9.2-abc", "0.9.2.1", "../../x", "", "+1.0.0"] {
            assert!(!newer(odd, "0.0.1"), "{odd}");
        }
    }

    #[test]
    fn the_newest_published_release_comes_first() {
        let json = br#"[
            {"tag_name":"dolisty-v0.9.2","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"dolisty-v0.10.0","draft":false,"prerelease":false,"assets":[
                {"name":"SHA256SUMS.txt","browser_download_url":"https://x/s"}]},
            {"tag_name":"dolisty-v0.12.0","draft":true,"prerelease":false,"assets":[]},
            {"tag_name":"dolisty-v0.11.0","draft":false,"prerelease":true,"assets":[]},
            {"tag_name":"v9.0.0","draft":false,"prerelease":false,"assets":[]},
            {"tag_name":"dolisty-v0.9.0","draft":false,"prerelease":false,"assets":[]}]"#;
        let found = releases(json, "0.9.1").unwrap();
        let versions: Vec<_> = found.iter().map(|r| r.version.as_str()).collect();
        assert_eq!(versions, ["0.10.0", "0.9.2"]);
        assert_eq!(found[0].sums.as_deref(), Some("https://x/s"));
        assert_eq!(found[0].signature, None);
        assert!(releases(b"<html>", "0.9.1").is_err());
    }

    #[test]
    fn only_our_signature_of_this_list_counts() {
        assert!(signed(KEY, LIST, SIG));
        // A second key beside it, and the file's own comments, are fine.
        assert!(signed(&format!("# x\n{OTHER_KEY}\n{KEY}"), LIST, SIG));
        assert!(!signed(OTHER_KEY, LIST, SIG));
        assert!(!signed("", LIST, SIG));
        assert!(!signed(KEY, LIST, OTHER_NAMESPACE));
        let mut changed = LIST.to_vec();
        changed[0] ^= 1;
        assert!(!signed(KEY, &changed, SIG));
        assert!(!signed(KEY, LIST, ""));
        // Damaged at any place, it never counts and never panics.
        for i in 0..SIG.trim_end().len() {
            let mut bytes = SIG.as_bytes().to_vec();
            bytes[i] = if bytes[i] == b'A' { b'B' } else { b'A' };
            let text = String::from_utf8(bytes).unwrap();
            let body = |s: &str| {
                s.trim()
                    .strip_prefix("-----BEGIN SSH SIGNATURE-----")
                    .and_then(|s| s.strip_suffix("-----END SSH SIGNATURE-----"))
                    .and_then(base64_decode)
            };
            // A changed line break or padding can leave the same bytes.
            if body(&text) != body(SIG) {
                assert!(!signed(KEY, LIST, &text), "changed at {i}");
            }
            assert!(!signed(KEY, LIST, &SIG[..i]));
        }
    }

    #[test]
    fn a_signed_list_of_another_version_does_not_count() {
        assert!(lists(LIST, "0.9.2"));
        assert!(!lists(LIST, "0.9.3"));
        assert!(!lists(LIST, "0.9"));
        assert!(!lists(b"", "0.9.2"));
        assert!(!lists(
            b"aa  Dolisty-0.9.2-x64.msi\nbb  Dolisty-0.9.1-x64.msi\n",
            "0.9.2"
        ));
    }

    #[test]
    fn the_key_file_is_empty_or_holds_a_usable_key() {
        let lines = KEYS
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
        assert_eq!(lines.count(), public_keys(KEYS).len());
    }

    /// A stand-in for GitHub that answers each path with the bytes given.
    fn serve(pages: Vec<(&'static str, Vec<u8>)>) -> String {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let base = address.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                let _ = reader.read_line(&mut first);
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                    line.clear();
                }
                let path = first.split(' ').nth(1).unwrap_or("");
                let page = pages.iter().find(|(p, _)| *p == path);
                let (status, body) = match page {
                    Some((_, body)) => (
                        "200 OK",
                        String::from_utf8_lossy(body)
                            .replace("HOST", &base)
                            .into_bytes(),
                    ),
                    None => ("404 Not Found", Vec::new()),
                };
                let mut stream = stream;
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            }
        });
        address
    }

    fn release(version: &str, folder: &str) -> String {
        format!(
            r#"{{"tag_name":"dolisty-v{version}","draft":false,"prerelease":false,"assets":[
                {{"name":"SHA256SUMS.txt","browser_download_url":"HOST/{folder}/sums"}},
                {{"name":"SHA256SUMS.txt.sig","browser_download_url":"HOST/{folder}/sig"}}]}}"#
        )
    }

    #[test]
    fn a_new_version_is_offered_only_when_signed() {
        let two = format!("[{},{}]", release("0.9.3", "bad"), release("0.9.2", "good"));
        let one = format!("[{}]", release("0.9.3", "bad"));
        let address = serve(vec![
            ("/two", two.into_bytes()),
            ("/one", one.into_bytes()),
            ("/good/sums", LIST.to_vec()),
            ("/good/sig", SIG.as_bytes().to_vec()),
            // 0.9.2's signed list, put beside another release.
            ("/bad/sums", LIST.to_vec()),
            ("/bad/sig", SIG.as_bytes().to_vec()),
        ]);
        let look = |page: &str, current, keys| look(&format!("{address}/{page}"), current, keys);
        assert_eq!(
            look("one", "0.9.1", KEY),
            Ok(Found::Unsigned("0.9.3".into()))
        );
        assert_eq!(look("two", "0.9.1", KEY), Ok(Found::Newer("0.9.2".into())));
        // Before there is a key, the newest is offered as it is.
        assert_eq!(look("two", "0.9.1", ""), Ok(Found::Newer("0.9.3".into())));
        assert_eq!(look("two", "0.9.3", KEY), Ok(Found::Newest));
        assert_eq!(look("gone", "0.9.1", KEY), Err("HTTP 404".into()));
    }
}
