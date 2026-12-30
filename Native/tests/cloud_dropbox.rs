//! Cloud sync against a stand-in for Dropbox on this machine: the steps of
//! the first round, and a change elsewhere that arrives by long poll.

use dolisty::cloud::{Backend, Config, Step, Sync};
use dolisty::core::model::{AppData, Task};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// The app folder: how often it changed, and the sync file in it.
#[derive(Default)]
struct Folder {
    state: Mutex<(u64, Vec<u8>)>,
    changed: Condvar,
}

fn answer(mut stream: TcpStream, folder: &Folder) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let path = line.split(' ').nth(1).unwrap_or("").to_string();
    let mut length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        let header = header.trim().to_ascii_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(n) = header.strip_prefix("content-length:") {
            length = n.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let mut send = |status: u16, extra: &str, body: &[u8]| {
        write!(
            stream,
            "HTTP/1.1 {status} OK\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n",
            body.len()
        )?;
        // In two halves, so that a download has a middle.
        let (a, b) = body.split_at(body.len() / 2);
        stream.write_all(a)?;
        stream.flush()?;
        if path.ends_with("/download") {
            std::thread::sleep(Duration::from_millis(300));
        }
        stream.write_all(b)
    };
    let (rev, file) = folder.state.lock().unwrap().clone();
    let meta = format!("{{\"rev\":\"{rev}\"}}");
    match path.as_str() {
        "/oauth2/token" => send(200, "", b"{\"access_token\":\"t\"}"),
        "/2/files/get_metadata" if rev == 0 => send(409, "", b"{}"),
        "/2/files/get_metadata" => send(200, "", meta.as_bytes()),
        "/2/files/download" => send(200, &format!("Dropbox-API-Result: {meta}\r\n"), &file),
        "/2/files/upload" => {
            let mut state = folder.state.lock().unwrap();
            state.0 += 1;
            state.1 = body;
            folder.changed.notify_all();
            send(200, "", format!("{{\"rev\":\"{}\"}}", state.0).as_bytes())
        }
        "/2/files/list_folder/get_latest_cursor" => {
            send(200, "", format!("{{\"cursor\":\"{rev}\"}}").as_bytes())
        }
        "/2/files/list_folder/longpoll" => {
            let v: serde_json::Value = serde_json::from_slice(&body)?;
            let seen: u64 = v["cursor"].as_str().unwrap().parse().unwrap();
            let state = folder.state.lock().unwrap();
            let (state, _) = folder
                .changed
                .wait_timeout_while(state, Duration::from_secs(20), |s| s.0 == seen)
                .unwrap();
            let changes = state.0 != seen;
            drop(state);
            send(200, "", format!("{{\"changes\":{changes}}}").as_bytes())
        }
        _ => send(404, "", b"{}"),
    }
}

fn device(title: &str) -> AppData {
    let mut data = AppData::default();
    data.tasks.push(Task::new(title));
    data
}

fn wait_for<T>(what: &str, seconds: u64, mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = f() {
            return found;
        }
        assert!(
            start.elapsed() < Duration::from_secs(seconds),
            "{what}: not within {seconds} seconds"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_change_elsewhere_arrives_within_seconds() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    // The only test in this program, so nothing else reads it meanwhile.
    std::env::set_var("DOLISTY_DROPBOX_TEST_SERVER", &address);
    let folder: Arc<Folder> = Arc::default();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let folder = folder.clone();
            std::thread::spawn(move || answer(stream, &folder));
        }
    });
    let config = || {
        let backend = Backend::Dropbox {
            refresh_token: "r".into(),
            app_key: String::new(),
        };
        Config::own(backend, "a good passphrase".into())
    };

    let a = Sync::start(config(), &device("From A"), || {});
    a.listen();
    assert!(a.status().step.is_some(), "there is a step at once");
    wait_for("the first round", 30, || a.status().last_sync);
    assert_eq!(a.status().step, None);

    // The second device has something to download, and says how far it is.
    let mut data = device("From B");
    let mut b = Sync::start(config(), &data, || {});
    let mut steps: Vec<Step> = Vec::new();
    wait_for("the second device", 30, || {
        let status = b.status();
        if let Some(step) = status.step.filter(|s| steps.last() != Some(s)) {
            steps.push(step);
        }
        status.last_sync
    });
    assert!(
        steps
            .iter()
            .any(|s| matches!(s, Step::Receiving(part) if *part > 0.1 && *part < 0.9)),
        "{steps:?}"
    );
    assert!(steps.contains(&Step::Opening), "{steps:?}");
    assert!(steps.windows(2).all(|w| w[0].fraction() < w[1].fraction()));

    // What B writes now reaches A long before its next look, 30 seconds on.
    wait_for("B's first tasks", 10, || a.received().pop());
    data.tasks.push(Task::new("Just now"));
    b.publish(&data);
    assert!(b.status().unsent);
    let start = Instant::now();
    wait_for("the change", 12, || {
        a.received()
            .iter()
            .any(|d| d.tasks.iter().any(|t| t.title == "Just now"))
            .then_some(())
    });
    eprintln!("arrived after {:?}", start.elapsed());
    wait_for("the end of sending", 5, || (!b.status().unsent).then_some(()));
}
