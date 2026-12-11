//! Webhooks: tell other services when tasks change. Zapier, Make, n8n,
//! Pipedream, Home Assistant and any server of your own get a JSON
//! description of the task; IFTTT, Slack and Discord addresses get the
//! shape those services expect, so no glue is needed in between.
//!
//! Only changes made on this device are sent (changes that arrive by sync
//! were sent by the device they were made on, if it has webhooks), and
//! nothing is sent through a Dolisty server: the app posts straight to the
//! address. This module is the pure part: which changes happened, what to
//! send for each, and the signature. Sending is the front end's job.

use crate::core::model::{AppData, Task};
use chrono::NaiveDateTime;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::Sha256;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// A task was added.
pub const ADDED: &str = "task.added";
/// A task was ticked off.
pub const COMPLETED: &str = "task.completed";
/// A ticked task was opened again.
pub const REOPENED: &str = "task.reopened";
/// Anything else about a task changed: its title, date, project, notes…
pub const UPDATED: &str = "task.updated";
/// A task was deleted.
pub const DELETED: &str = "task.deleted";
/// Sent by the "Send a test" button.
pub const TEST: &str = "test";

/// Every event a webhook can ask for, in the order Settings shows them.
pub const EVENTS: [&str; 5] = [ADDED, COMPLETED, REOPENED, UPDATED, DELETED];

/// At most this many changes are sent after one save, so that ticking off
/// a whole project does not flood a service. The rest are left out.
pub const MAX_PER_SAVE: usize = 50;

/// One address that hears about changes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Webhook {
    pub id: String,
    /// What the person calls it ("Zapier: done tasks to Sheets").
    pub name: String,
    pub url: String,
    pub enabled: bool,
    /// Which of [`EVENTS`] it hears about. Empty: all of them.
    pub events: Vec<String>,
    /// Only tasks in this project (by id). `None`: every project.
    pub project_id: Option<String>,
    /// Signs each request with HMAC-SHA256 in `X-Dolisty-Signature`, so
    /// the receiving end can tell it came from this Dolisty.
    pub secret: String,
}

impl Default for Webhook {
    fn default() -> Self {
        Webhook {
            id: uuid::Uuid::new_v4().to_string(),
            name: String::new(),
            url: String::new(),
            enabled: true,
            events: vec![ADDED.into(), COMPLETED.into()],
            project_id: None,
            secret: String::new(),
        }
    }
}

impl Webhook {
    pub fn wants(&self, event: &str) -> bool {
        self.events.is_empty() || self.events.iter().any(|e| e == event)
    }

    /// Whether the address can be posted to: `https://`, or `http://` for
    /// a machine on the local network (n8n or Home Assistant at home).
    pub fn usable(&self) -> bool {
        valid_url(&self.url)
    }
}

pub fn valid_url(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    let rest = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"));
    rest.is_some_and(|r| {
        let host = r.split(['/', '?', '#']).next().unwrap_or("");
        !host.is_empty() && !host.contains(' ')
    })
}

/// The kind of service an address belongs to, which decides the shape of
/// the body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Dolisty's own JSON: Zapier, Make, n8n, Pipedream, Home Assistant…
    Json,
    /// `maker.ifttt.com/trigger/…`: `value1`, `value2`, `value3`.
    Ifttt,
    /// `hooks.slack.com/…`: a message in `text`.
    Slack,
    /// `discord.com/api/webhooks/…`: a message in `content`.
    Discord,
}

impl Kind {
    pub fn of(url: &str) -> Kind {
        let u = url.trim().to_ascii_lowercase();
        let rest = u.split_once("://").map(|(_, r)| r).unwrap_or(&u);
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        let path = &rest[host.len()..];
        if host == "maker.ifttt.com" {
            Kind::Ifttt
        } else if host == "hooks.slack.com" {
            Kind::Slack
        } else if (host == "discord.com"
            || host == "discordapp.com"
            || host.ends_with(".discord.com"))
            && path.starts_with("/api/webhooks/")
        {
            Kind::Discord
        } else {
            Kind::Json
        }
    }

    /// The service's name, to show next to the address.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Kind::Json => None,
            Kind::Ifttt => Some("IFTTT"),
            Kind::Slack => Some("Slack"),
            Kind::Discord => Some("Discord"),
        }
    }
}

/// What a task looked like at the last look, enough to tell what changed
/// and to describe a task after it is deleted.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    hash: u64,
    checked: bool,
    title: String,
    project_id: Option<String>,
}

/// The tasks as they were at the last look.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot(HashMap<String, Seen>);

impl Snapshot {
    pub fn of(data: &AppData) -> Snapshot {
        Snapshot(
            data.tasks
                .iter()
                .map(|t| {
                    (
                        t.id.clone(),
                        Seen {
                            hash: content_hash(t),
                            checked: t.is_checked,
                            title: t.title.clone(),
                            project_id: t.project_id.clone(),
                        },
                    )
                })
                .collect(),
        )
    }
}

/// A hash of what a person would call the task's content: moving it on a
/// board, folding its subtasks or laying out its mind map is not a change.
fn content_hash(t: &Task) -> u64 {
    let mut v = serde_json::to_value(t).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        for key in ["kanbanOrder", "collapsed", "_nodeLayout", "updatedAt"] {
            o.remove(key);
        }
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.to_string().hash(&mut h);
    h.finish()
}

/// Something that happened to one task.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub event: &'static str,
    pub task_id: String,
    /// The title, for a task that is gone.
    pub title: String,
    pub project_id: Option<String>,
}

/// What changed between the last look and now, in the order of the tasks.
pub fn changes(before: &Snapshot, data: &AppData) -> Vec<Change> {
    let mut out = Vec::new();
    for t in &data.tasks {
        let event = match before.0.get(&t.id) {
            None => ADDED,
            Some(seen) if seen.checked != t.is_checked => {
                if t.is_checked {
                    COMPLETED
                } else {
                    REOPENED
                }
            }
            Some(seen) if seen.hash != content_hash(t) => UPDATED,
            Some(_) => continue,
        };
        out.push(Change {
            event,
            task_id: t.id.clone(),
            title: t.title.clone(),
            project_id: t.project_id.clone(),
        });
    }
    let now: std::collections::HashSet<&str> = data.tasks.iter().map(|t| t.id.as_str()).collect();
    let mut gone: Vec<_> = before
        .0
        .iter()
        .filter(|(id, _)| !now.contains(id.as_str()))
        .collect();
    gone.sort_by(|a, b| a.1.title.cmp(&b.1.title));
    for (id, seen) in gone {
        out.push(Change {
            event: DELETED,
            task_id: id.clone(),
            title: seen.title.clone(),
            project_id: seen.project_id.clone(),
        });
    }
    out
}

/// Whether a webhook wants to hear about a change.
pub fn matches(hook: &Webhook, change: &Change) -> bool {
    hook.enabled
        && hook.usable()
        && hook.wants(change.event)
        && hook
            .project_id
            .as_ref()
            .is_none_or(|p| change.project_id.as_ref() == Some(p))
}

/// The task as the JSON body describes it.
pub fn task_json(data: &AppData, t: &Task) -> Value {
    let parent = t.parent_id.as_deref().and_then(|id| data.task(id));
    json!({
        "id": t.id,
        "title": t.title,
        "notes": t.notes,
        "completed": t.is_checked,
        "completedAt": t.completed_at.map(|d| d.to_rfc3339()),
        "priority": t.priority,
        "dueDate": t.due_date.map(|d| d.format("%Y-%m-%d").to_string()),
        "dueTime": t.due_time,
        "deadline": t.deadline.map(|d| d.format("%Y-%m-%d").to_string()),
        "durationMinutes": t.duration,
        "projectId": t.project_id,
        "project": t.project_id.as_deref().and_then(|id| data.project(id)).map(|p| p.name.clone()),
        "tags": t.tags,
        "assignee": t.assignee,
        "parentId": t.parent_id,
        "parentTitle": parent.map(|p| p.title.clone()),
        "recurring": t.is_recurring,
        "createdAt": t.created_date.to_rfc3339(),
    })
}

/// The words a chat message uses; the caller translates them.
pub struct Words<'a> {
    pub added: &'a str,
    pub completed: &'a str,
    pub reopened: &'a str,
    pub updated: &'a str,
    pub deleted: &'a str,
    pub test: &'a str,
}

impl Words<'_> {
    fn for_event(&self, event: &str) -> String {
        match event {
            ADDED => self.added,
            COMPLETED => self.completed,
            REOPENED => self.reopened,
            DELETED => self.deleted,
            TEST => self.test,
            _ => self.updated,
        }
        .to_string()
    }
}

/// The body to post for a change, shaped for the service at `url`.
pub fn body(
    url: &str,
    change: &Change,
    data: &AppData,
    device: &str,
    now: NaiveDateTime,
    words: &Words,
) -> Value {
    let task = data.task(&change.task_id);
    let project = change
        .project_id
        .as_deref()
        .and_then(|id| data.project(id))
        .map(|p| p.name.clone());
    let title = task
        .map(|t| t.title.clone())
        .unwrap_or(change.title.clone());
    let what = words.for_event(change.event);
    let line = match &project {
        Some(p) => format!("{what}: {title} ({p})"),
        None => format!("{what}: {title}"),
    };
    match Kind::of(url) {
        Kind::Ifttt => json!({
            "value1": title,
            "value2": change.event,
            "value3": task
                .and_then(|t| t.due_date)
                .map(|d| d.format("%Y-%m-%d").to_string())
                .or(project)
                .unwrap_or_default(),
        }),
        Kind::Slack => json!({ "text": line }),
        Kind::Discord => json!({ "content": line, "allowed_mentions": { "parse": [] } }),
        Kind::Json => {
            let task = match task {
                Some(t) => task_json(data, t),
                None => json!({
                    "id": change.task_id,
                    "title": change.title,
                    "projectId": change.project_id,
                    "project": project,
                }),
            };
            json!({
                "event": change.event,
                "occurredAt": now.format("%Y-%m-%dT%H:%M:%S").to_string(),
                "source": "dolisty",
                "device": device,
                "summary": line,
                "task": task,
            })
        }
    }
}

/// A change for the "Send a test" button: the first open task, or a made-up one.
pub fn test_change(data: &AppData) -> Change {
    match data.tasks.iter().find(|t| !t.is_checked) {
        Some(t) => Change {
            event: TEST,
            task_id: t.id.clone(),
            title: t.title.clone(),
            project_id: t.project_id.clone(),
        },
        None => Change {
            event: TEST,
            task_id: String::new(),
            title: "Dolisty".into(),
            project_id: None,
        },
    }
}

/// `sha256=<hex>`: HMAC-SHA256 of the body with the webhook's secret.
pub fn signature(secret: &str, body: &[u8]) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes())
        .expect("HMAC takes a key of any length");
    mac.update(body);
    let bytes = mac.finalize().into_bytes();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256={hex}")
}

/// A random secret for signing.
pub fn new_secret() -> String {
    let mut bytes = [0u8; 24];
    let _ = getrandom::fill(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The headers sent with each request, besides `Content-Type`.
pub fn headers(hook: &Webhook, event: &str, body: &[u8]) -> Vec<(String, String)> {
    let mut h = vec![
        ("X-Dolisty-Event".to_string(), event.to_string()),
        ("X-Dolisty-Webhook".to_string(), hook.id.clone()),
    ];
    if !hook.secret.is_empty() {
        h.push((
            "X-Dolisty-Signature".to_string(),
            signature(&hook.secret, body),
        ));
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::model::Project;

    fn data() -> AppData {
        let mut d = AppData::default();
        d.projects.push(Project {
            id: "p1".into(),
            name: "Work".into(),
            ..Default::default()
        });
        for (id, title, project) in [("a", "Write report", Some("p1")), ("b", "Buy milk", None)] {
            d.tasks.push(Task {
                id: id.into(),
                title: title.into(),
                project_id: project.map(String::from),
                ..Default::default()
            });
        }
        d
    }

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 11)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    }

    const WORDS: Words = Words {
        added: "Added",
        completed: "Completed",
        reopened: "Reopened",
        updated: "Changed",
        deleted: "Deleted",
        test: "Test",
    };

    #[test]
    fn finds_each_kind_of_change() {
        let mut d = data();
        let before = Snapshot::of(&d);
        assert!(changes(&before, &d).is_empty());
        d.tasks[0].is_checked = true;
        d.tasks[1].title = "Buy oat milk".into();
        d.tasks.push(Task {
            id: "c".into(),
            title: "New".into(),
            ..Default::default()
        });
        let events: Vec<_> = changes(&before, &d)
            .into_iter()
            .map(|c| (c.event, c.task_id))
            .collect();
        assert_eq!(
            events,
            vec![
                (COMPLETED, "a".to_string()),
                (UPDATED, "b".to_string()),
                (ADDED, "c".to_string())
            ]
        );
        let before = Snapshot::of(&d);
        d.tasks[0].is_checked = false;
        d.tasks.retain(|t| t.id != "b");
        let got = changes(&before, &d);
        assert_eq!(got[0].event, REOPENED);
        assert_eq!(got[1].event, DELETED);
        assert_eq!(got[1].title, "Buy oat milk");
    }

    #[test]
    fn moving_and_folding_is_not_a_change() {
        let mut d = data();
        let before = Snapshot::of(&d);
        d.tasks[0].kanban_order = 42.0;
        d.tasks[0].collapsed = true;
        d.tasks[0].updated_at = chrono::Utc::now();
        assert!(changes(&before, &d).is_empty());
    }

    #[test]
    fn hooks_pick_their_events_and_project() {
        let d = data();
        let mut hook = Webhook {
            url: "https://hooks.zapier.com/hooks/catch/1/abc/".into(),
            events: vec![COMPLETED.into()],
            ..Default::default()
        };
        let done = Change {
            event: COMPLETED,
            task_id: "a".into(),
            title: "Write report".into(),
            project_id: Some("p1".into()),
        };
        let added = Change {
            event: ADDED,
            ..done.clone()
        };
        assert!(matches(&hook, &done));
        assert!(!matches(&hook, &added));
        hook.project_id = Some("p2".into());
        assert!(!matches(&hook, &done));
        hook.project_id = Some("p1".into());
        hook.enabled = false;
        assert!(!matches(&hook, &done));
        hook.enabled = true;
        hook.url = "ftp://example.com".into();
        assert!(!matches(&hook, &done));
        let _ = d;
    }

    #[test]
    fn bodies_fit_the_service() {
        let d = data();
        let c = Change {
            event: COMPLETED,
            task_id: "a".into(),
            title: "Write report".into(),
            project_id: Some("p1".into()),
        };
        let json = body(
            "https://n8n.home.lan/webhook/x",
            &c,
            &d,
            "Laptop",
            now(),
            &WORDS,
        );
        assert_eq!(json["event"], "task.completed");
        assert_eq!(json["task"]["title"], "Write report");
        assert_eq!(json["task"]["project"], "Work");
        assert_eq!(json["device"], "Laptop");
        assert_eq!(json["occurredAt"], "2026-12-11T12:00:00");
        let slack = body(
            "https://hooks.slack.com/services/T/B/x",
            &c,
            &d,
            "",
            now(),
            &WORDS,
        );
        assert_eq!(slack["text"], "Completed: Write report (Work)");
        let discord = body(
            "https://discord.com/api/webhooks/1/x",
            &c,
            &d,
            "",
            now(),
            &WORDS,
        );
        assert_eq!(discord["content"], "Completed: Write report (Work)");
        let ifttt = body(
            "https://maker.ifttt.com/trigger/done/with/key/k",
            &c,
            &d,
            "",
            now(),
            &WORDS,
        );
        assert_eq!(ifttt["value1"], "Write report");
        assert_eq!(ifttt["value2"], "task.completed");
        assert_eq!(ifttt["value3"], "Work");
        // A deleted task is described from what was seen of it.
        let gone = Change {
            event: DELETED,
            task_id: "zz".into(),
            title: "Old".into(),
            project_id: None,
        };
        let json = body("https://example.com/h", &gone, &d, "", now(), &WORDS);
        assert_eq!(json["task"]["title"], "Old");
    }

    #[test]
    fn webhooks_stay_on_their_device() {
        let s = crate::core::model::Settings {
            updated_at: Some(chrono::Utc::now()),
            webhooks: vec![Webhook {
                url: "https://example.com/h".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let shared = crate::core::sync::SharedSettings::of(&s).unwrap();
        assert!(shared.settings.get("webhooks").is_none());
        let other = crate::core::model::Settings::default();
        assert!(shared.apply(&other).webhooks.is_empty());
    }

    #[test]
    fn kinds_and_addresses() {
        assert_eq!(
            Kind::of("https://maker.ifttt.com/trigger/a/with/key/b"),
            Kind::Ifttt
        );
        assert_eq!(Kind::of("https://hooks.slack.com/services/a"), Kind::Slack);
        assert_eq!(
            Kind::of("https://discord.com/api/webhooks/1/2"),
            Kind::Discord
        );
        assert_eq!(Kind::of("https://discord.com/channels/1"), Kind::Json);
        assert_eq!(Kind::of("https://hook.eu1.make.com/abc"), Kind::Json);
        assert!(valid_url("http://192.168.1.5:5678/webhook/dolisty"));
        assert!(valid_url(" https://hooks.zapier.com/x "));
        assert!(!valid_url("hooks.zapier.com/x"));
        assert!(!valid_url("https://"));
    }

    #[test]
    fn signs_like_github_does() {
        // HMAC-SHA256("It's a Secret to Everybody", "Hello, World!"), the
        // example in GitHub's webhook documentation.
        assert_eq!(
            signature("It's a Secret to Everybody", b"Hello, World!"),
            "sha256=757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17"
        );
        let hook = Webhook {
            secret: "s".into(),
            ..Default::default()
        };
        assert!(headers(&hook, ADDED, b"{}")
            .iter()
            .any(|(k, _)| k == "X-Dolisty-Signature"));
        assert_eq!(new_secret().len(), 48);
    }
}
