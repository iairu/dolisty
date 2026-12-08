//! What the assistant may propose besides new tasks: completing, deleting,
//! re-prioritising, rescheduling, moving and renaming the user's tasks, and
//! sorting the list.
//!
//! The model knows each task by a short reference (`t12`) that stays the
//! same for the whole conversation, and writes one change per line:
//!
//! ```text
//! /done t3 t7
//! /delete t9
//! /priority t2 p1
//! /due t4 tomorrow 9am      (or "none")
//! /move t5 #"Home Renovation"   (or Inbox)
//! /rename t6 Call the plumber
//! /sort priority            (default, priority, date, name)
//! ```
//!
//! Each line shows in the pane with an Apply button; nothing changes until
//! the user presses it, unless Settings allow the assistant to apply its
//! changes straight away. Every change is one undo step.

use super::app::{Action, App};
use crate::core::ops::SortBy;
use crate::core::parser;
use crate::i18n::{t, tf};
use chrono::NaiveDateTime;

/// What one change does.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Done,
    Delete,
    Priority(u8),
    /// A date and an optional time; `None` takes the date off.
    Due(Option<(chrono::NaiveDate, Option<String>)>),
    /// A project name; `None` is the Inbox.
    Move(Option<String>),
    Rename(String),
}

/// One line of an answer the user can act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Proposal {
    /// A new task, in quick-add syntax.
    Add(String),
    /// A change to tasks, by their references.
    Change(Vec<String>, Op),
    Sort(SortBy),
}

/// A task reference such as `t12`, with stray punctuation taken off.
fn as_ref(word: &str) -> Option<String> {
    let w = word
        .trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '`' | '[' | ']' | '(' | ')'))
        .to_ascii_lowercase();
    let digits = w.strip_prefix('t')?;
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(w)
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
        let by = rest.trim().to_ascii_lowercase();
        let by = match by.as_str() {
            "priority" | "date" | "name" | "default" => SortBy::from_id(&by),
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
    let arg = words[refs.len()..].join(" ");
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
        "due" | "date" | "schedule" => {
            if arg.is_empty() || matches!(arg.to_lowercase().as_str(), "none" | "no date" | "-") {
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
            if arg.is_empty() {
                return None;
            }
            Op::Rename(arg.trim_matches('"').to_string())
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

/// Tells the model how to propose changes.
pub const BRIEF: &str = "\
You can also change the user's existing tasks. Each task below has a reference such as t3. \
Write each change on its own line, exactly in one of these forms, and the user applies it \
with one click:\n\
/done t3 t7          (mark tasks as completed)\n\
/delete t9           (delete tasks)\n\
/priority t2 p1      (p1 is the highest, p4 the lowest)\n\
/due t4 tomorrow 9am (any date words; \"none\" takes the date off)\n\
/move t5 #\"Project Name\"  (or Inbox)\n\
/rename t6 New title\n\
/sort priority       (how the list is sorted: default, priority, date or name)\n\
Several references can share one line. Only use references from the list. Write the lines \
instead of telling the user that you cannot change tasks, and do not claim a change is made \
before the user applies it.\n";

impl App {
    /// The short reference of a task in this conversation, made on first use.
    pub fn assistant_ref(&mut self, id: &str) -> String {
        let refs = &mut self.assistant.refs;
        let at = match refs.iter().position(|r| r == id) {
            Some(at) => at,
            None => {
                refs.push(id.to_string());
                refs.len() - 1
            }
        };
        format!("t{}", at + 1)
    }

    /// The task id behind a reference, if it still exists.
    pub fn assistant_task(&self, r: &str) -> Option<String> {
        let n: usize = r.strip_prefix('t')?.parse().ok()?;
        let id = self.assistant.refs.get(n.checked_sub(1)?)?;
        self.data.task(id).map(|_| id.clone())
    }

    /// What a proposal will do, in words, or why it cannot.
    pub fn assistant_describe(&self, proposal: &Proposal) -> Result<String, String> {
        let Proposal::Change(refs, op) = proposal else {
            return Ok(match proposal {
                Proposal::Add(text) => text.clone(),
                Proposal::Sort(by) => tf!("Sort the list by {how}", how = by.label()),
                Proposal::Change(..) => unreachable!(),
            });
        };
        let mut titles = Vec::new();
        for r in refs {
            match self.assistant_task(r) {
                Some(id) => titles.push(
                    self.data
                        .task(&id)
                        .map(|t| t.display_title().to_string())
                        .unwrap_or_default(),
                ),
                None => return Err(tf!("Unknown task {reference}", reference = r)),
            }
        }
        let tasks = titles.join(", ");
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
            Op::Move(Some(project)) => {
                tf!(
                    "Move to {project}: {tasks}",
                    project = project,
                    tasks = tasks
                )
            }
            Op::Rename(title) => tf!("Rename {tasks} to {title}", tasks = tasks, title = title),
        })
    }

    /// Carry a proposal out. False when its tasks are gone.
    pub fn assistant_apply(&mut self, proposal: &Proposal) -> bool {
        let (refs, op) = match proposal {
            Proposal::Add(text) => {
                let projects = self.data.project_names();
                let text = super::assistant::quote_project(text, self.now(), &projects);
                self.act(Action::Add(text, Default::default()));
                return true;
            }
            Proposal::Sort(by) => {
                self.sort = *by;
                return true;
            }
            Proposal::Change(refs, op) => (refs, op),
        };
        let ids: Vec<String> = refs.iter().filter_map(|r| self.assistant_task(r)).collect();
        if ids.len() != refs.len() || ids.is_empty() {
            return false;
        }
        match op.clone() {
            Op::Done => self.act(Action::Complete(ids)),
            Op::Delete => self.act(Action::Delete(ids)),
            Op::Priority(n) => self.act(Action::Priority(ids, n)),
            Op::Due(when) => {
                self.checkpoint(t("Change date"));
                for id in &ids {
                    let when = when.clone();
                    self.data.edit(id, "dueDate", |t| match when {
                        Some((date, time)) => {
                            t.due_date = Some(date);
                            if time.is_some() {
                                t.due_time = time;
                            }
                        }
                        None => {
                            t.due_date = None;
                            t.due_time = None;
                        }
                    });
                }
                self.touch();
            }
            Op::Move(project) => {
                let project = project.map(|name| match self.data.project_by_name(&name) {
                    Some(p) => p.id.clone(),
                    None => self
                        .data
                        .add_project(&name, crate::core::model::DEFAULT_GROUP),
                });
                self.act(Action::Move(ids, project, None));
            }
            Op::Rename(title) => {
                for id in &ids {
                    let title = title.clone();
                    self.edit_task(id, "title", |t| t.title = title);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
