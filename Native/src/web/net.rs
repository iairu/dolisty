//! A browser page cannot listen on the local network, so the web app has no
//! network sync. This stands in for `crate::net` with the same names; sync
//! never starts.

use crate::core::model::AppData;
use crate::core::sync::SyncDoc;
use chrono::{DateTime, Local};

/// Whether this build can sync over the local network.
pub const AVAILABLE: bool = false;
pub const PORT: u16 = 47321;

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub code: String,
    pub device_id: String,
    pub device_name: String,
    pub peers: Vec<String>,
    pub port: u16,
    pub discovery: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Status {
    pub port: Option<u16>,
    pub peers: Vec<Peer>,
    pub error: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Peer {
    pub name: String,
    pub addr: String,
    pub last_sync: Option<DateTime<Local>>,
    pub error: Option<String>,
}

pub fn normalise_code(code: &str) -> String {
    code.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn new_code() -> String {
    const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut bytes = [0u8; 16];
    let _ = getrandom::fill(&mut bytes);
    let chars: Vec<char> = bytes
        .iter()
        .map(|b| LETTERS[*b as usize % LETTERS.len()] as char)
        .collect();
    chars
        .chunks(4)
        .map(|c| c.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("-")
}

pub struct Sync {
    pub config: Config,
}

impl Sync {
    pub fn start(config: Config, _data: &AppData, _wake: impl Fn() + 'static) -> Sync {
        Sync { config }
    }
    pub fn start_with_files(
        config: Config,
        data: &AppData,
        _files: Option<crate::core::files::Files>,
        wake: impl Fn() + 'static,
    ) -> Sync {
        Sync::start(config, data, wake)
    }
    pub fn publish(&mut self, _data: &AppData) {}
    pub fn received(&self) -> Vec<SyncDoc> {
        Vec::new()
    }
    pub fn status(&self) -> Status {
        Status {
            error: Some("Network sync is not available in the browser.".into()),
            ..Status::default()
        }
    }
}

/// The web app has no address of its own on the network.
pub fn local_address() -> Option<std::net::IpAddr> {
    None
}
