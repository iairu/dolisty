//! The Ollama assistant's protocol, shared by every app that has the
//! assistant (the desktop and web pane in `ui::assistant`, and the phone and
//! Apple apps through `Mobile/core`): what the model is told, the lines of
//! its answers the user can act on, and the changes those lines make.
//!
//! The model knows each task by a short reference (`t12`) that stays the
//! same for the whole conversation, and writes one proposal per line:
//!
//! ```text
//! + Buy milk today p2       (a new task, in quick-add syntax)
//! /done t3 t7
//! /delete t9
//! /priority t2 p1
//! /due t4 tomorrow 9am      (or "none")
//! /move t5 #"Home Renovation"   (or Inbox)
//! /rename t6 Call the plumber
//! /notes t6 Ask about the boiler too   (or "none")
//! /tag t3 @errand @home
//! /untag t3 @home
//! /subtask t8 Book flights fri p2
//! /sort priority            (default, priority, date, name)
//! ```
//!
//! Nothing changes until the user applies a line (or Settings allow the
//! assistant to apply its own lines), and every applied line is one undo
//! step. The edits use the same task operations as the MCP server.

use super::model::{AppData, Task};
use super::ops::SortBy;
use super::parser;
use crate::i18n::{mark, tf};
use chrono::{NaiveDate, NaiveDateTime};

/// How many open tasks the model is told about at most.
pub const TASKS_SHARED: usize = 150;

/// What one change does to the tasks it names.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Done,
    Delete,
    Priority(u8),
    /// A date and an optional time; `None` takes the date off.
    Due(Option<(NaiveDate, Option<String>)>),
    /// A project name; `None` is the Inbox.
    Move(Option<String>),
    Rename(String),
    /// The new notes; empty clears them.
    Notes(String),
    /// Tags to add, without the `@`.
    Tag(Vec<String>),
    /// Tags to take off, without the `@`.
    Untag(Vec<String>),
}

/// One line of an answer the user can act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Proposal {
    /// A new task, in quick-add syntax.
    Add(String),
    /// A new subtask of the referenced task, in quick-add syntax.
    Subtask(String, String),
    /// A change to tasks, by their references.
    Change(Vec<String>, Op),
    Sort(SortBy),
}

impl Proposal {
    /// It makes a new task (its button says Add rather than Apply).
    pub fn adds(&self) -> bool {
        matches!(self, Proposal::Add(_) | Proposal::Subtask(..))
    }
}

/// A task reference such as `t12`, with stray punctuation taken off.
fn as_ref(word: &str) -> Option<String> {
    let w = word
        .trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '.' | '`' | '[' | ']' | '(' | ')'))
        .to_ascii_lowercase();
    let digits = w.strip_prefix('t')?;
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(w)
}

/// Tags written as `@word`, `word` or `"two words"`, without the `@`.
fn tags(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split([' ', ',', ';']) {
        let tag = word
            .trim()
            .trim_start_matches('@')
            .trim_matches(|c: char| matches!(c, '"' | '`' | '.' | '(' | ')'));
        if !tag.is_empty() && !out.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
            out.push(tag.to_string());
        }
    }
    out
}

/// Text the model wrote on one line, with `\n` read as a line break.
fn unescape(text: &str) -> String {
    let text = text.trim();
    let text = text
        .strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .unwrap_or(text);
    text.replace("\\n", "\n").trim().to_string()
}

fn says_none(arg: &str) -> bool {
    matches!(
        arg.trim().to_lowercase().as_str(),
        "" | "none" | "no date" | "-" | "clear" | "\"\""
    )
}

/// Reads one line of an answer.
pub fn proposal(line: &str, now: NaiveDateTime) -> Option<Proposal> {
    let mut l = line.trim();
    for bullet in ["- ", "* ", "• ", "`"] {
        l = l.strip_prefix(bullet).unwrap_or(l).trim_start();
    }
    let l = l.trim_end_matches('`').trim();
    if let Some(rest) = l.strip_prefix("+ ") {
        let task = rest.trim().trim_matches('`').trim();
        return (!task.is_empty()).then(|| Proposal::Add(task.to_string()));
    }
    let rest = l.strip_prefix('/')?;
    let (verb, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let verb = verb.to_ascii_lowercase();
    if verb == "sort" {
        let by = match rest.trim().to_ascii_lowercase().as_str() {
            by @ ("priority" | "date" | "name" | "default") => SortBy::from_id(by),
            "due" => SortBy::Date,
            "title" => SortBy::Name,
            _ => return None,
        };
        return Some(Proposal::Sort(by));
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    let refs: Vec<String> = words.iter().map_while(|w| as_ref(w)).collect();
    if refs.is_empty() {
        return None;
    }
    // What follows the references, as written (spaces and all).
    let mut arg = rest.trim_start();
    for _ in 0..refs.len() {
        arg = arg
            .split_once(char::is_whitespace)
            .map_or("", |(_, after)| after)
            .trim_start();
    }
    let arg = arg.trim();
    let op = match verb.as_str() {
        "done" | "complete" | "check" => Op::Done,
        "delete" | "remove" => Op::Delete,
        "priority" | "prio" => {
            let n = arg
                .trim_start_matches(['p', 'P'])
                .trim()
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=4).contains(n))?;
            Op::Priority(n)
        }
        "due" | "date" | "schedule" | "reschedule" => {
            if says_none(arg) {
                Op::Due(None)
            } else {
                let parsed = parser::parse(&format!("x {arg}"), now);
                Op::Due(Some((parsed.due_date?, parsed.due_time)))
            }
        }
        "move" => {
            let lower = arg.to_lowercase();
            if arg.is_empty() || lower == "inbox" || lower == "#inbox" {
                Op::Move(None)
            } else if arg.starts_with('#') {
                Op::Move(Some(parser::parse(&format!("x {arg}"), now).project?))
            } else {
                Op::Move(Some(arg.trim_matches('"').to_string()))
            }
        }
        "rename" | "title" => {
            let title = unescape(arg).replace('\n', " ");
            if title.is_empty() {
                return None;
            }
            Op::Rename(title)
        }
        "notes" | "note" | "describe" | "description" => {
            if says_none(arg) {
                Op::Notes(String::new())
            } else {
                Op::Notes(unescape(arg))
            }
        }
        "tag" | "tags" | "addtag" => Op::Tag(Some(tags(arg)).filter(|t| !t.is_empty())?),
        "untag" | "removetag" => Op::Untag(Some(tags(arg)).filter(|t| !t.is_empty())?),
        "subtask" | "sub" | "addsubtask" => {
            let [parent] = refs.as_slice() else {
                return None;
            };
            let text = arg
                .strip_prefix("+ ")
                .unwrap_or(arg)
                .trim()
                .trim_matches('`');
            if text.trim().is_empty() {
                return None;
            }
            return Some(Proposal::Subtask(parent.clone(), text.trim().to_string()));
        }
        _ => return None,
    };
    Some(Proposal::Change(refs, op))
}

/// Every line of an answer the user can act on, by line number.
pub fn proposals(text: &str, now: NaiveDateTime) -> Vec<(usize, Proposal)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| proposal(l, now).map(|p| (i, p)))
        .collect()
}

/// The short reference of a task in a conversation, made on first use.
pub fn reference(refs: &mut Vec<String>, id: &str) -> String {
    let at = match refs.iter().position(|r| r == id) {
        Some(at) => at,
        None => {
            refs.push(id.to_string());
            refs.len() - 1
        }
    };
    format!("t{}", at + 1)
}

/// The task behind a reference, if it still exists.
pub fn task_of(refs: &[String], data: &AppData, r: &str) -> Option<String> {
    let n: usize = r.strip_prefix('t')?.parse().ok()?;
    let id = refs.get(n.checked_sub(1)?)?;
    data.task(id).map(|_| id.clone())
}

/// How the model is told to change tasks.
fn changes_brief(can_sort: bool) -> String {
    let mut s = String::from(
        "You can also change the user's existing tasks. Each task below has a reference such as t3. \
Write each change on its own line, exactly in one of these forms, and the user applies it \
with one click:\n\
/done t3 t7          (mark tasks as completed)\n\
/delete t9           (delete tasks)\n\
/priority t2 p1      (p1 is the highest, p4 the lowest)\n\
/due t4 tomorrow 9am (reschedule: any date words, with a time if wanted; \"none\" takes the date off)\n\
/move t5 #\"Project Name\"  (or Inbox)\n\
/rename t6 New title\n\
/notes t6 New notes  (replaces the notes; write \\n for a new line; \"none\" clears them)\n\
/tag t3 @errand @home  (adds tags)\n\
/untag t3 @home      (takes tags off)\n\
/subtask t8 Book flights fri p2  (adds a subtask under t8, in quick-add syntax; one line per subtask)\n",
    );
    if can_sort {
        s.push_str(
            "/sort priority       (how the list is sorted: default, priority, date or name)\n",
        );
    }
    s.push_str(
        "Several references can share one line (but /subtask takes one). Only use references \
from the list. To break a task into steps, write one /subtask line per step. Write the lines \
instead of telling the user that you cannot change tasks, and do not claim a change is made \
before the user applies it.\n",
    );
    s
}

/// What the model is told before the conversation: how to suggest tasks
/// and, when `share_tasks`, the open tasks with their references and how
/// to change them. `open_task` is the task on screen, if any; `can_sort`
/// offers `/sort` (the desktop's list can be sorted from here).
pub fn brief(
    data: &AppData,
    refs: &mut Vec<String>,
    now: NaiveDateTime,
    share_tasks: bool,
    open_task: Option<&str>,
    can_sort: bool,
) -> String {
    let mut s = format!(
        "You are the assistant inside Dolisty, a to-do list app. Today is {}. \
         Be brief, concrete and friendly. Answer in the language the user writes in.\n\n\
         When you suggest tasks the user could add, put each one on its own line that \
         starts with \"+ \", followed by the task in Dolisty's quick-add syntax: the title, \
         then optional words such as today, tomorrow, fri, dec 24, at 5pm, every monday, \
         p1 to p4 for priority (p1 is the highest), #Project and @tag. Write a project \
         name that has spaces in double quotes after the #, as in #\"Home Renovation\", \
         and use the user's existing project names when they fit. The user adds those \
         lines with one click.\n",
        now.format("%A, %-d %B %Y, %H:%M")
    );
    if !share_tasks {
        s.push_str(
            "\nThe user has not shared their tasks with you, so you cannot change them; \
             suggest new tasks only.\n",
        );
        return s;
    }
    s.push('\n');
    s.push_str(&changes_brief(can_sort));
    let projects: Vec<String> = data
        .projects
        .iter()
        .map(|p| {
            if p.name.contains(char::is_whitespace) {
                format!("#\"{}\"", p.name)
            } else {
                format!("#{}", p.name)
            }
        })
        .collect();
    if !projects.is_empty() {
        s.push_str(&format!("\nThe user's projects: {}\n", projects.join(", ")));
    }
    let mut open: Vec<&Task> = data.tasks.iter().filter(|t| !t.is_checked).collect();
    open.sort_by_key(|t| (t.due_date.is_none(), t.due_date, t.priority));
    if open.is_empty() {
        s.push_str("\nThe user has no open tasks.\n");
        return s;
    }
    s.push_str(&format!(
        "\nThe user's open tasks ({} in all{}), as reference | title | project | due | priority | tags, \
         and notes when there are any:\n",
        open.len(),
        if open.len() > TASKS_SHARED {
            format!(", the first {TASKS_SHARED} by date")
        } else {
            String::new()
        }
    ));
    for t in open.iter().take(TASKS_SHARED) {
        let due = match (t.due_date, &t.due_time) {
            (Some(d), Some(time)) => format!("{d} {time}"),
            (Some(d), None) => d.to_string(),
            _ => "no date".into(),
        };
        let tags = if t.tags.is_empty() {
            "-".into()
        } else {
            t.tags
                .iter()
                .map(|g| format!("@{g}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let reference = reference(refs, &t.id);
        let parent = match t.parent_id.as_deref() {
            Some(p) if data.task(p).is_some() => {
                format!("(subtask of {}) ", self::reference(refs, p))
            }
            Some(_) => "(subtask) ".into(),
            None => String::new(),
        };
        s.push_str(&format!(
            "- {} | {}{} | {} | {} | p{} | {}",
            reference,
            parent,
            t.display_title(),
            data.project_name(t.project_id.as_deref()),
            due,
            t.priority.clamp(1, 4),
            tags
        ));
        let notes = t.notes.trim();
        if !notes.is_empty() {
            let short: String = notes.chars().take(120).collect();
            let more = if short.len() < notes.len() { "…" } else { "" };
            s.push_str(&format!(" | notes: {}{more}", short.replace('\n', " / ")));
        }
        s.push('\n');
    }
    if let Some(task) = open_task.and_then(|id| data.task(id)) {
        let reference = reference(refs, &task.id);
        s.push_str(&format!(
            "\nThe task open on screen: {reference} | {}",
            task.display_title()
        ));
        if !task.notes.trim().is_empty() {
            s.push_str(&format!(" — notes: {}", task.notes.trim()));
        }
        s.push('\n');
    }
    s
}

/// What a proposal will do, in words, or why it cannot. `title` gives the
/// title of the task behind a reference, when there is one.
pub fn describe(
    proposal: &Proposal,
    title: impl Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let titles = |refs: &[String]| -> Result<String, String> {
        let mut out = Vec::new();
        for r in refs {
            match title(r) {
                Some(t) => out.push(t),
                None => return Err(tf!("Unknown task {reference}", reference = r)),
            }
        }
        Ok(out.join(", "))
    };
    let (refs, op) = match proposal {
        Proposal::Add(text) => return Ok(text.clone()),
        Proposal::Sort(by) => return Ok(tf!("Sort the list by {how}", how = by.label())),
        Proposal::Subtask(parent, text) => {
            let parent = titles(std::slice::from_ref(parent))?;
            return Ok(tf!(
                "Subtask of {task}: {title}",
                task = parent,
                title = text
            ));
        }
        Proposal::Change(refs, op) => (refs, op),
    };
    let tasks = titles(refs)?;
    let at = |tags: &[String]| {
        tags.iter()
            .map(|t| format!("@{t}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    Ok(match op {
        Op::Done => tf!("Complete: {tasks}", tasks = tasks),
        Op::Delete => tf!("Delete: {tasks}", tasks = tasks),
        Op::Priority(n) => tf!("Priority p{n}: {tasks}", n = n, tasks = tasks),
        Op::Due(None) => tf!("No date: {tasks}", tasks = tasks),
        Op::Due(Some((date, time))) => tf!(
            "Due {date}: {tasks}",
            date = match time {
                Some(time) => format!("{date} {time}"),
                None => date.to_string(),
            },
            tasks = tasks
        ),
        Op::Move(None) => tf!("Move to the Inbox: {tasks}", tasks = tasks),
        Op::Move(Some(project)) => tf!(
            "Move to {project}: {tasks}",
            project = project,
            tasks = tasks
        ),
        Op::Rename(title) => tf!("Rename {tasks} to {title}", tasks = tasks, title = title),
        Op::Notes(notes) if notes.is_empty() => tf!("Clear the notes: {tasks}", tasks = tasks),
        Op::Notes(notes) => tf!(
            "Notes of {tasks}: {notes}",
            tasks = tasks,
            notes = notes.replace('\n', " / ")
        ),
        Op::Tag(tags) => tf!("Tag {tasks} with {tags}", tasks = tasks, tags = at(tags)),
        Op::Untag(tags) => tf!("Untag {tags} from {tasks}", tags = at(tags), tasks = tasks),
    })
}

/// The undo step's name for a change made by [`edit`] (English; show it
/// with `t()`).
pub fn edit_label(op: &Op) -> &'static str {
    match op {
        Op::Due(_) => mark("Change date"),
        Op::Rename(_) => mark("Edit title"),
        Op::Notes(_) => mark("Edit notes"),
        Op::Tag(_) | Op::Untag(_) => mark("Edit tags"),
        Op::Done => mark("Complete"),
        Op::Delete => mark("Delete"),
        Op::Priority(_) => mark("Priority"),
        Op::Move(_) => mark("Move task"),
    }
}

/// Makes a change that is a plain edit of each task (a new date, title,
/// notes or tags), the way the MCP server's `update_task` does. False for
/// the other changes, which each app makes with its own actions.
pub fn edit(data: &mut AppData, ids: &[String], op: &Op) -> bool {
    for id in ids {
        match op.clone() {
            Op::Due(when) => data.edit(id, "dueDate", |t| match when {
                Some((date, time)) => {
                    t.due_date = Some(date);
                    t.someday = false;
                    if time.is_some() {
                        t.due_time = time;
                    }
                }
                None => {
                    t.due_date = None;
                    t.due_time = None;
                }
            }),
            Op::Rename(title) => data.edit(id, "title", |t| t.title = title),
            Op::Notes(notes) => data.edit(id, "notes", |t| t.notes = notes),
            Op::Tag(add) => data.edit(id, "tags", |t| {
                for tag in add {
                    if !t.tags.iter().any(|g| g.eq_ignore_ascii_case(&tag)) {
                        t.tags.push(tag);
                    }
                }
            }),
            Op::Untag(off) => data.edit(id, "tags", |t| {
                t.tags
                    .retain(|g| !off.iter().any(|o| o.eq_ignore_ascii_case(g)));
            }),
            Op::Done | Op::Delete | Op::Priority(_) | Op::Move(_) => return false,
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ops::AddContext;

    fn now() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    }

    #[test]
    fn change_lines_are_read() {
        let p = |l: &str| proposal(l, now());
        assert_eq!(
            p("/done t3, t7"),
            Some(Proposal::Change(vec!["t3".into(), "t7".into()], Op::Done))
        );
        assert_eq!(
            p("- `/delete T9`"),
            Some(Proposal::Change(vec!["t9".into()], Op::Delete))
        );
        assert_eq!(
            p("/priority t2 p1"),
            Some(Proposal::Change(vec!["t2".into()], Op::Priority(1)))
        );
        assert_eq!(p("/priority t2 p9"), None);
        let Some(Proposal::Change(_, Op::Due(Some((date, time))))) = p("/due t4 tomorrow 9am")
        else {
            panic!()
        };
        assert_eq!(date.to_string(), "2026-12-08");
        assert_eq!(time.as_deref(), Some("09:00"));
        assert!(matches!(
            p("/reschedule t4 fri"),
            Some(Proposal::Change(_, Op::Due(Some(_))))
        ));
        assert_eq!(
            p("/due t4 none"),
            Some(Proposal::Change(vec!["t4".into()], Op::Due(None)))
        );
        assert_eq!(
            p(r#"/move t5 #"Home Renovation""#),
            Some(Proposal::Change(
                vec!["t5".into()],
                Op::Move(Some("Home Renovation".into()))
            ))
        );
        assert_eq!(
            p("/move t5 Inbox"),
            Some(Proposal::Change(vec!["t5".into()], Op::Move(None)))
        );
        assert_eq!(
            p("/rename t6 Call the plumber"),
            Some(Proposal::Change(
                vec!["t6".into()],
                Op::Rename("Call the plumber".into())
            ))
        );
        assert_eq!(p("/sort priority"), Some(Proposal::Sort(SortBy::Priority)));
        assert_eq!(
            p("+ Buy milk today"),
            Some(Proposal::Add("Buy milk today".into()))
        );
        assert_eq!(p("/done"), None);
        assert_eq!(p("/fly t1"), None);
        assert_eq!(p("Just text, /done t1 in the middle"), None);
    }

    #[test]
    fn notes_tags_and_subtasks_are_read() {
        let p = |l: &str| proposal(l, now());
        assert_eq!(
            p("/notes t2 Ask about the boiler.\\nBring the receipt"),
            Some(Proposal::Change(
                vec!["t2".into()],
                Op::Notes("Ask about the boiler.\nBring the receipt".into())
            ))
        );
        assert_eq!(
            p("/notes t2  two  spaces kept"),
            Some(Proposal::Change(
                vec!["t2".into()],
                Op::Notes("two  spaces kept".into())
            ))
        );
        assert_eq!(
            p("/notes t2 none"),
            Some(Proposal::Change(
                vec!["t2".into()],
                Op::Notes(String::new())
            ))
        );
        assert_eq!(
            p("/tag t1 t3 @errand, home @Errand"),
            Some(Proposal::Change(
                vec!["t1".into(), "t3".into()],
                Op::Tag(vec!["errand".into(), "home".into()])
            ))
        );
        assert_eq!(p("/tag t1"), None);
        assert_eq!(
            p("/untag t1 @home"),
            Some(Proposal::Change(
                vec!["t1".into()],
                Op::Untag(vec!["home".into()])
            ))
        );
        assert_eq!(
            p("- /subtask t8 Book flights fri p2"),
            Some(Proposal::Subtask("t8".into(), "Book flights fri p2".into()))
        );
        assert_eq!(
            p("/sub t8: + Pack"),
            Some(Proposal::Subtask("t8".into(), "Pack".into()))
        );
        assert_eq!(p("/subtask t8 t9 Pack"), None);
        assert_eq!(p("/subtask t8"), None);
        assert!(p("/subtask t8 Pack").unwrap().adds());
        assert!(!p("/done t8").unwrap().adds());
    }

    #[test]
    fn edits_and_the_brief() {
        let mut data = AppData::default();
        let ctx = AddContext::default();
        let a = data
            .add_parsed(parser::parse("Trip #Travel @home", now()), &ctx)
            .unwrap();
        let sub = AddContext {
            parent_id: Some(a.clone()),
            ..Default::default()
        };
        let b = data
            .add_parsed(parser::parse("Book flights", now()), &sub)
            .unwrap();
        data.edit(&b, "notes", |t| t.notes = "Window seat\nNo red-eye".into());

        let mut refs = Vec::new();
        let s = brief(&data, &mut refs, now(), true, Some(&b), false);
        assert!(s.contains("/subtask t8"), "{s}");
        assert!(!s.contains("/sort"), "{s}");
        assert!(s.contains("- t1 | Trip | Travel |"), "{s}");
        assert!(s.contains("- t2 | (subtask of t1) Book flights |"), "{s}");
        assert!(s.contains("notes: Window seat / No red-eye"), "{s}");
        assert!(brief(&data, &mut refs, now(), true, None, true).contains("/sort"));
        assert!(!brief(&data, &mut refs, now(), false, None, true).contains("/done"));
        assert_eq!(task_of(&refs, &data, "t2").as_deref(), Some(b.as_str()));
        assert_eq!(task_of(&refs, &data, "t3"), None);

        let ids = vec![a.clone()];
        assert!(edit(
            &mut data,
            &ids,
            &Op::Tag(vec!["Errand".into(), "HOME".into()])
        ));
        assert_eq!(data.task(&a).unwrap().tags, vec!["home", "Errand"]);
        assert!(edit(&mut data, &ids, &Op::Untag(vec!["home".into()])));
        assert_eq!(data.task(&a).unwrap().tags, vec!["Errand"]);
        assert!(edit(&mut data, &ids, &Op::Notes("Passports".into())));
        assert_eq!(data.task(&a).unwrap().notes, "Passports");
        assert!(edit(&mut data, &ids, &Op::Rename("Holiday".into())));
        assert_eq!(data.task(&a).unwrap().title, "Holiday");
        let day = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        assert!(edit(
            &mut data,
            &ids,
            &Op::Due(Some((day, Some("09:00".into()))))
        ));
        assert_eq!(data.task(&a).unwrap().due_date, Some(day));
        assert_eq!(data.task(&a).unwrap().due_time.as_deref(), Some("09:00"));
        assert!(!edit(&mut data, &ids, &Op::Done));

        let title = |r: &str| {
            task_of(&refs, &data, r).map(|id| data.task(&id).unwrap().display_title().to_string())
        };
        assert_eq!(
            describe(&Proposal::Subtask("t1".into(), "Pack".into()), title).unwrap(),
            "Subtask of Holiday: Pack"
        );
        assert_eq!(
            describe(
                &Proposal::Change(vec!["t1".into()], Op::Tag(vec!["x".into()])),
                title
            )
            .unwrap(),
            "Tag Holiday with @x"
        );
        assert!(describe(&Proposal::Subtask("t9".into(), "Pack".into()), title).is_err());
    }
}
