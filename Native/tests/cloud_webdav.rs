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

fn by_title<'a>(d: &'a AppData, title: &str) -> Option<&'a Task> {
    d.tasks.iter().find(|t| t.title == title)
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
    let config = |pass: &str| {
        Config::own(
            Backend::WebDav {
                folder: folder.clone(),
                user: String::new(),
                password: String::new(),
            },
            pass.into(),
        )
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

/// Two people share one project through a file in the folder; the rest of
/// their tasks stay their own.
#[test]
fn two_people_share_a_project() {
    let Ok(folder) = std::env::var("DOLISTY_WEBDAV_TEST") else {
        return;
    };
    let address = format!("{folder}/Party.dolisty");
    let _ = std::process::Command::new("curl")
        .args(["-s", "-o", "/dev/null", "-X", "DELETE", &address])
        .status();
    share_party(|project_id| dolisty::core::model::ShareSettings {
        project_id: project_id.into(),
        webdav_url: address.clone(),
        passphrase: "party passphrase".into(),
        ..Default::default()
    });
}

/// The same through an invitation link and the relay (`website/api/share.js`),
/// run locally: `DOLISTY_RELAY_TEST=http://127.0.0.1:8098/api/share`
/// (see `Scripts/test_share_relay.mjs`).
#[test]
fn two_people_share_by_invitation() {
    use dolisty::cloud::invite;
    let Ok(relay) = std::env::var("DOLISTY_RELAY_TEST") else {
        return;
    };
    let mut made = invite::create("");
    let link = invite::link(&made).unwrap();
    made.webdav_url = made.webdav_url.replace(invite::RELAY, &relay);
    share_party(|project_id| {
        let mut s = if project_id.is_empty() {
            invite::parse(&link).unwrap()
        } else {
            made.clone()
        };
        s.project_id = project_id.into();
        s.webdav_url = s.webdav_url.replace(invite::RELAY, &relay);
        s
    });
}

fn share_party(share: impl Fn(&str) -> dolisty::core::model::ShareSettings) {
    use dolisty::cloud::shares::Shares;
    use dolisty::core::ops::AddContext;
    use dolisty::core::parser;
    use std::sync::Arc;
    let now = chrono::Local::now().naive_local();
    let add = |d: &mut AppData, text: &str| {
        d.add_parsed(parser::parse(text, now), &AddContext::default())
            .unwrap()
    };
    let mut ondrej = AppData::default();
    dolisty::core::store::normalise(&mut ondrej);
    ondrej.settings.your_name = "Ondrej".into();
    add(&mut ondrej, "Book venue +Anna #Party");
    add(&mut ondrej, "Private errand #Home");
    let party = ondrej.project_by_name("Party").unwrap().id.clone();
    ondrej.settings.shares.push(share(&party));
    let mut anna = AppData::default();
    dolisty::core::store::normalise(&mut anna);
    anna.settings.your_name = "Anna".into();
    add(&mut anna, "Anna's own task");
    anna.settings.shares.push(share(""));

    let wake: Arc<dyn Fn() + Send + std::marker::Sync> = Arc::new(|| {});
    let mut so = Shares::default();
    let mut sa = Shares::default();
    let until = |what: &str, check: &mut dyn FnMut() -> bool| {
        let start = Instant::now();
        while !check() {
            assert!(
                start.elapsed() < Duration::from_secs(40),
                "{what} took too long"
            );
            std::thread::sleep(Duration::from_millis(200));
        }
    };
    so.tick(&mut ondrej, wake.clone(), &mut |_| {});
    so.publish(&ondrej);
    until("the first upload", &mut || {
        so.tick(&mut ondrej, wake.clone(), &mut |_| {});
        so.status(&ondrej.settings.shares[0])
            .is_some_and(|s| !s.busy && s.last_sync.is_some())
    });
    until("joining", &mut || {
        sa.tick(&mut anna, wake.clone(), &mut |_| {});
        by_title(&anna, "Book venue").is_some()
    });
    assert_eq!(anna.settings.shares[0].project_id, party);
    assert!(by_title(&anna, "Private errand").is_none());
    assert_eq!(
        by_title(&anna, "Book venue").unwrap().assignee.as_deref(),
        Some("Anna")
    );
    // Anna adds a task and finishes the venue; Ondrej sees both.
    std::thread::sleep(Duration::from_millis(20));
    let ctx = AddContext {
        project_id: Some(party.clone()),
        ..AddContext::default()
    };
    anna.add_parsed(parser::parse("Order cake +Ondrej", now), &ctx);
    let venue = by_title(&anna, "Book venue").unwrap().id.clone();
    let t = anna.tasks.iter_mut().find(|t| t.id == venue).unwrap();
    t.is_checked = true;
    t.updated_at = chrono::Utc::now();
    sa.tick(&mut anna, wake.clone(), &mut |_| {});
    sa.publish(&anna);
    until("Anna's changes", &mut || {
        sa.tick(&mut anna, wake.clone(), &mut |_| {});
        so.poke();
        so.tick(&mut ondrej, wake.clone(), &mut |_| {});
        by_title(&ondrej, "Order cake").is_some()
            && by_title(&ondrej, "Book venue").unwrap().is_checked
    });
    assert!(by_title(&ondrej, "Anna's own task").is_none());
    assert!(by_title(&ondrej, "Private errand").is_some());
    let members = &ondrej
        .projects
        .iter()
        .find(|p| p.id == party)
        .unwrap()
        .members;
    assert!(members.contains(&"Anna".to_string()), "{members:?}");
}

/// A file attached on one computer arrives on the other, in pieces the
/// server cannot read, and leaves the server with its task.
#[test]
fn an_attached_file_follows_its_task() {
    use dolisty::core::files::{Files, Transfer};
    let Ok(folder) = std::env::var("DOLISTY_WEBDAV_TEST") else {
        return;
    };
    // A folder of its own, made on the way.
    let folder = format!("{folder}-files");
    let config = || {
        Config::own(
            Backend::WebDav {
                folder: folder.clone(),
                user: String::new(),
                password: String::new(),
            },
            "same passphrase".into(),
        )
    };
    let (home_a, home_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let video: Vec<u8> = (0..9_000_000u32).map(|i| (i * 7 % 251) as u8).collect();
    let name = "044efa49-Záznam obrazovky 2026-12-29 o 14.44.53.mov";
    std::fs::create_dir_all(home_a.path().join("attachments")).unwrap();
    std::fs::write(home_a.path().join("attachments").join(name), &video).unwrap();
    let mut a = device("with a video");
    a.tasks[0].attachments.push(name.into());
    let files_a = Files::new(home_a.path().into());
    let files_b = Files::new(home_b.path().into());
    let mut sa = Sync::start_with_files(config(), &a, Some(files_a.clone()), || {});
    wait_synced(&sa);
    let b = AppData::default();
    let _sb = Sync::start_with_files(config(), &b, Some(files_b.clone()), || {});
    let mut seen = std::collections::BTreeSet::new();
    let start = Instant::now();
    while !files_b.has(name) {
        assert!(start.elapsed() < Duration::from_secs(60), "too slow");
        for (files, way) in [(&files_a, "up"), (&files_b, "down")] {
            if let Some(f) = files.transfer(name).and_then(|t| t.fraction()) {
                seen.insert((way, (f * 100.0) as u32));
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(files_b.read(name, 0, video.len()).unwrap(), video);
    assert_eq!(files_a.transfer(name), Some(Transfer::Sent));
    for way in ["up", "down"] {
        let steps = seen.iter().filter(|(w, _)| *w == way).count();
        assert!(steps > 3, "the bar moves: {seen:?}");
    }
    // Off the task: the pieces go.
    a.tasks[0].attachments.clear();
    a.tasks[0].updated_at = chrono::Utc::now();
    sa.publish(&a);
    let Ok(disk) = std::env::var("DOLISTY_WEBDAV_DISK") else {
        return;
    };
    let left = || {
        std::fs::read_dir(format!("{disk}-files/dolisty.files"))
            .unwrap()
            .count()
    };
    assert!(left() > 20);
    while left() > 0 {
        assert!(start.elapsed() < Duration::from_secs(90), "never removed");
        std::thread::sleep(Duration::from_millis(200));
    }
}
