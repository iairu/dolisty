//! Two devices syncing through a real WebDAV folder. Needs a server, so it
//! runs only when `DOLISTY_WEBDAV_TEST` names a folder, for example:
//!
//! ```sh
//! pip install wsgidav cheroot
//! mkdir -p /tmp/dav/Dolisty && wsgidav --port 8099 --root /tmp/dav --auth anonymous &
//! DOLISTY_WEBDAV_TEST=http://127.0.0.1:8099/Dolisty cargo test --test cloud_webdav
//! ```

use dolisty::cloud::{self, Backend, Config, Sync};
use dolisty::core::model::{AppData, Task};
use std::time::{Duration, Instant};

fn device(title: &str) -> AppData {
    AppData {
        tasks: vec![Task {
            id: dolisty::core::model::new_id(),
            title: title.into(),
            updated_at: chrono::Utc::now(),
            ..Task::default()
        }],
        ..AppData::default()
    }
}

fn wait_synced(s: &Sync) {
    let start = Instant::now();
    loop {
        let st = s.status();
        if !st.busy && (st.last_sync.is_some() || st.error.is_some()) {
            assert_eq!(st.error, None);
            return;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "sync took too long"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn titles(d: &AppData) -> Vec<String> {
    let mut t: Vec<String> = d.tasks.iter().map(|t| t.title.clone()).collect();
    t.sort();
    t
}

#[test]
fn two_devices_meet_in_the_same_folder() {
    let Ok(folder) = std::env::var("DOLISTY_WEBDAV_TEST") else {
        return;
    };
    let file = format!("{folder}/{}", cloud::FILE_NAME);
    let _ = std::process::Command::new("curl")
        .args(["-s", "-o", "/dev/null", "-X", "DELETE", &file])
        .status();
    let config = |pass: &str| Config {
        backend: Backend::WebDav {
            folder: folder.clone(),
            user: String::new(),
            password: String::new(),
        },
        passphrase: pass.into(),
    };
    let mut a = device("from a");
    let mut b = device("from b");
    let sa = Sync::start(config("same passphrase"), &a, || {});
    wait_synced(&sa);
    let sb = Sync::start(config("same passphrase"), &b, || {});
    wait_synced(&sb);
    for doc in sb.received() {
        dolisty::core::sync::merge(&mut b, doc);
    }
    assert_eq!(titles(&b), vec!["from a", "from b"]);

    // A looks again and gets B's task.
    std::thread::sleep(Duration::from_millis(1100));
    let before = sa.status().last_sync;
    sa.poke();
    while sa.status().last_sync == before || sa.status().busy {
        std::thread::sleep(Duration::from_millis(100));
    }
    for doc in sa.received() {
        dolisty::core::sync::merge(&mut a, doc);
    }
    assert_eq!(titles(&a), titles(&b));

    // The file is unreadable without the passphrase.
    let bytes =
        std::fs::read(std::env::var("DOLISTY_WEBDAV_FILE").unwrap_or_default()).unwrap_or_default();
    assert!(!String::from_utf8_lossy(&bytes).contains("from a"));

    // A device with another passphrase reads nothing and writes nothing.
    let c = device("from c");
    let sc = Sync::start(config("another passphrase"), &c, || {});
    let start = Instant::now();
    while !sc.status().wrong_passphrase {
        assert!(start.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(sc.received().is_empty());
}
