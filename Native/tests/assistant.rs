//! The assistant pane against a stand-in Ollama server on a local port:
//! finding it, listing its models, streaming an answer, and adding the
//! tasks it suggests.

use chrono::NaiveDate;
use dolisty::ollama::{self, Event, Message};
use dolisty::ui::{demo, theme, App};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Answers like Ollama: version, two models, and a chat streamed in
/// chunked NDJSON. Keeps the last chat request it was sent.
struct FakeOllama {
    url: String,
    last_chat: Arc<Mutex<String>>,
}

const ANSWER: [&str; 4] = [
    "Here is a start:\\n",
    "+ Call the plumber tomorrow p2\\n",
    "+ Buy milk today\\n",
    "Good luck!",
];

fn fake_ollama() -> FakeOllama {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let last_chat = Arc::new(Mutex::new(String::new()));
    let keep = last_chat.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let keep = keep.clone();
            std::thread::spawn(move || serve(stream, keep));
        }
    });
    FakeOllama { url, last_chat }
}

fn serve(stream: TcpStream, keep: Arc<Mutex<String>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut length = 0usize;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let mut out = stream;
    let path = first.split_whitespace().nth(1).unwrap_or("").to_string();
    let plain = |out: &mut TcpStream, json: &str| {
        write!(
            out,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{json}",
            json.len()
        )
        .unwrap();
    };
    match path.as_str() {
        "/api/version" => plain(&mut out, r#"{"version":"0.13.1"}"#),
        "/api/tags" => plain(
            &mut out,
            r#"{"models":[{"name":"qwen3:8b","size":1},{"name":"llama3.2:latest","size":2}]}"#,
        ),
        "/api/chat" => {
            *keep.lock().unwrap() = String::from_utf8_lossy(&body).into_owned();
            write!(
                out,
                "HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nTransfer-Encoding: chunked\r\n\r\n"
            )
            .unwrap();
            let mut lines: Vec<String> = ANSWER
                .iter()
                .map(|piece| {
                    format!(
                        "{{\"message\":{{\"role\":\"assistant\",\"content\":\"{piece}\"}},\"done\":false}}\n"
                    )
                })
                .collect();
            lines.push("{\"done\":true}\n".into());
            for line in lines {
                write!(out, "{:x}\r\n{line}\r\n", line.len()).unwrap();
                out.flush().unwrap();
            }
            write!(out, "0\r\n\r\n").unwrap();
        }
        _ => {
            let json = r#"{"error":"not found"}"#;
            write!(
                out,
                "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\n\r\n{json}",
                json.len()
            )
            .unwrap();
        }
    }
}

#[test]
fn the_server_and_its_models_are_found() {
    let fake = fake_ollama();
    let Event::Found(server) = ollama::find(&ollama::candidates(&fake.url)) else {
        panic!("not found");
    };
    assert_eq!(server.version, "0.13.1");
    assert_eq!(server.models, vec!["llama3.2:latest", "qwen3:8b"]);
    assert_eq!(server.found_by, "Settings");
}

#[test]
fn nothing_listening_is_reported() {
    // Bind and drop: the port is free again, and refuses.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    match ollama::find(&ollama::candidates(&format!("127.0.0.1:{port}"))) {
        Event::NotFound(tried) => assert_eq!(tried.len(), 1),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_chat_streams_in() {
    let fake = fake_ollama();
    let chat = ollama::Chat::start(
        fake.url.clone(),
        "qwen3:8b".into(),
        vec![Message::new("user", "hi")],
        || {},
    );
    let mut text = String::new();
    loop {
        match chat.events.recv_timeout(Duration::from_secs(10)).unwrap() {
            Event::Token(t) => text.push_str(&t),
            Event::Done => break,
            other => panic!("{other:?}"),
        }
    }
    assert!(text.starts_with("Here is a start:\n+ Call the plumber"));
    let sent: serde_json::Value = serde_json::from_str(&fake.last_chat.lock().unwrap()).unwrap();
    assert_eq!(sent["model"], "qwen3:8b");
    assert_eq!(sent["stream"], true);
}

fn wait_for(h: &mut Harness<'static, App>, what: &str, done: impl Fn(&App) -> bool) {
    let start = Instant::now();
    while !done(h.state()) {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "waited for {what}"
        );
        std::thread::sleep(Duration::from_millis(20));
        h.run_steps(2);
    }
    h.run_steps(4);
}

#[test]
fn the_pane_answers_and_adds_suggested_tasks() {
    let fake = fake_ollama();
    let noon = NaiveDate::from_ymd_opt(2026, 12, 7)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let mut app = App::new(demo::data(noon), None);
    app.fixed_now = Some(noon);
    app.data.settings.theme = "light".into();
    app.data.settings.assistant.url = fake.url.clone();
    let mut fonts = false;
    let mut h = Harness::builder()
        .with_size((1240.0, 800.0))
        .with_max_steps(40)
        .build_ui_state(
            move |ui, app: &mut App| {
                if !fonts {
                    theme::install_fonts(ui.ctx());
                    fonts = true;
                }
                app.draw(ui)
            },
            app,
        );
    h.run_steps(4);

    // The header button opens the pane, which finds the server.
    h.get_by_label("Assistant").click();
    h.run_steps(4);
    assert!(h.state().data.settings.assistant.open);
    wait_for(&mut h, "the server", |a| a.assistant.server.is_some());
    assert_eq!(h.state().data.settings.assistant.model, "llama3.2:latest");
    assert!(h
        .query_all_by_label_contains("Ollama 0.13.1")
        .next()
        .is_some());

    // Ask, and the answer streams in with two suggested tasks.
    h.get_by_label("Plan my day").click();
    h.run_steps(4);
    wait_for(&mut h, "the answer", |a| !a.assistant.busy());
    assert!(h.query_all_by_label_contains("Good luck!").next().is_some());
    let sent = fake.last_chat.lock().unwrap().clone();
    let sent: serde_json::Value = serde_json::from_str(&sent).unwrap();
    let brief = sent["messages"][0]["content"].as_str().unwrap();
    assert!(brief.contains("Monday, 7 December 2026"), "{brief}");
    assert!(brief.contains("open tasks"), "{brief}");
    assert_eq!(sent["messages"][1]["content"], "Plan my day");

    let before = h.state().data.tasks.len();
    h.get_by_role_and_label(Role::Button, "Add all").click();
    h.run_steps(4);
    let titles: Vec<String> = h
        .state()
        .data
        .tasks
        .iter()
        .map(|t| t.title.clone())
        .collect();
    assert_eq!(titles.len(), before + 2);
    assert!(titles.iter().any(|t| t == "Call the plumber"), "{titles:?}");
    assert!(titles.iter().any(|t| t == "Buy milk"), "{titles:?}");
    assert!(h.query_all_by_label("Added").count() == 2);

    // Sharing tasks can be switched off.
    h.state_mut().data.settings.assistant.share_tasks = false;
    assert!(!h.state_mut().assistant_brief().contains("open tasks"));

    // A to close it again.
    h.get_by_label("Close").click();
    h.run_steps(4);
    assert!(!h.state().data.settings.assistant.open);
}

#[test]
fn proposed_changes_apply_to_the_referenced_tasks() {
    use dolisty::ui::assistant_changes::{proposals, Proposal};
    let noon = NaiveDate::from_ymd_opt(2026, 12, 7)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let mut app = App::new(demo::data(noon), None);
    app.fixed_now = Some(noon);
    let brief = app.assistant_brief();
    assert!(brief.contains("/done t3 t7"), "{brief}");
    // The brief lists each open task with its reference.
    let line = |r: &str| {
        brief
            .lines()
            .find(|l| l.starts_with(&format!("- {r} | ")))
            .unwrap_or_else(|| panic!("no {r} in {brief}"))
            .to_string()
    };
    let id = |app: &App, r: &str| app.assistant_task(r).unwrap();
    let (t1, t2, t3, t4) = (
        id(&app, "t1"),
        id(&app, "t2"),
        id(&app, "t3"),
        id(&app, "t4"),
    );
    assert!(line("t1").contains(app.data.task(&t1).unwrap().display_title()));

    let answer = "Here you go:\n/done t1\n/delete t2\n/priority t3 p1\n/due t4 dec 24 9am\n/move t3 #\"Big Clean Up\"\n/sort priority\n/done t999\n";
    let found = proposals(answer, noon);
    assert_eq!(found.len(), 7);
    assert!(app.assistant_describe(&found[6].1).is_err());
    let before = app.data.tasks.len();
    for (_, p) in &found {
        app.assistant_apply(p);
    }
    for a in std::mem::take(&mut app.actions) {
        app.apply(a);
    }
    assert!(app.data.task(&t1).unwrap().is_checked);
    assert!(app.data.task(&t2).is_none());
    assert!(app.data.tasks.len() < before);
    let t3 = app.data.task(&t3).unwrap().clone();
    assert_eq!(t3.priority, 1);
    assert_eq!(
        app.data.project_name(t3.project_id.as_deref()),
        "Big Clean Up"
    );
    let t4 = app.data.task(&t4).unwrap().clone();
    assert_eq!(t4.due_date.unwrap().to_string(), "2026-12-24");
    assert_eq!(t4.due_time.as_deref(), Some("09:00"));
    assert_eq!(app.sort(), dolisty::core::ops::SortBy::Priority);
    assert!(matches!(found[0].1, Proposal::Change(..)));
    // Edits, tags and subtasks, each one undo step.
    let more = "/notes t3 Bring the receipt\\nAsk about the boiler\n/tag t3 @errand @home\n/untag t3 @home\n/rename t3 Deep clean\n/subtask t3 Scrub the oven tomorrow p2\n";
    let found = proposals(more, noon);
    assert_eq!(found.len(), 5);
    assert!(found[4].1.adds());
    assert!(app
        .assistant_describe(&found[4].1)
        .unwrap()
        .contains("Scrub the oven"));
    for (_, p) in &found {
        assert!(app.assistant_apply(p));
    }
    for a in std::mem::take(&mut app.actions) {
        app.apply(a);
    }
    let t3 = app.data.task(&t3.id).unwrap().clone();
    assert_eq!(t3.notes, "Bring the receipt\nAsk about the boiler");
    assert_eq!(t3.tags, vec!["errand".to_string()]);
    assert_eq!(t3.title, "Deep clean");
    let sub = app
        .data
        .tasks
        .iter()
        .find(|t| t.parent_id.as_deref() == Some(t3.id.as_str()) && t.title == "Scrub the oven")
        .expect("the subtask is added under t3");
    assert_eq!(sub.priority, 2);
    assert_eq!(sub.due_date.unwrap().to_string(), "2026-12-08");
    let sub = sub.id.clone();
    // Each change is its own undo step: the subtask, then the new title.
    app.history.undo(&mut app.data);
    assert!(app.data.task(&sub).is_none());
    app.history.undo(&mut app.data);
    assert_ne!(app.data.task(&t3.id).unwrap().title, "Deep clean");
    app.history.redo(&mut app.data);
    app.history.redo(&mut app.data);
    // References stay the same for the rest of the conversation.
    let again = app.assistant_brief();
    assert!(again.contains("(subtask of t3) Scrub the oven"), "{again}");
    assert!(!again.contains("- t1 | "), "t1 is completed now");
    assert_eq!(app.assistant_task("t3"), Some(t3.id.clone()));
}
