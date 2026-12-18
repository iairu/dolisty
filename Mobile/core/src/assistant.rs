//! The Ollama assistant's side in Dolisty for the phone and Apple apps:
//! what the model is told, and the lines of its answers the user can apply
//! (new tasks with "+ ", and changes such as "/done t3", "/due t4 fri",
//! "/notes t2 …", "/tag t5 @home" or "/subtask t8 Pack"). The protocol is
//! shared with the desktop's assistant pane: `dolisty::core::assistant`.

use super::*;
use dolisty::core::assistant::{self as protocol, Op, Proposal};

/// One line of an answer the user can apply.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct AssistantLine {
    /// The line's number in the answer, from 0.
    pub line: u32,
    /// The line as written, to pass to `assistant_apply`.
    pub text: String,
    /// What applying it does, in words (or why it cannot).
    pub describe: String,
    pub ok: bool,
}

/// A line of an answer, unless it sorts the list (the phone apps have no
/// sort from here).
fn proposal(line: &str, now: chrono::NaiveDateTime) -> Option<Proposal> {
    protocol::proposal(line, now).filter(|p| !matches!(p, Proposal::Sort(_)))
}

impl State {
    fn assistant_task(&self, r: &str) -> Option<String> {
        protocol::task_of(&self.assistant_refs, &self.data, r)
    }

    fn describe(&self, p: &Proposal) -> Result<String, String> {
        protocol::describe(p, |r| {
            self.assistant_task(r)
                .and_then(|id| self.data.task(&id))
                .map(|t| t.display_title().to_string())
        })
    }
}

#[uniffi::export]
impl Dolisty {
    /// What the model is told before the conversation: how to suggest
    /// tasks and, when `share_tasks`, the open tasks with references and
    /// how to change them. `open_task` is the task on screen, if any.
    pub fn assistant_brief(&self, share_tasks: bool, open_task: Option<String>) -> String {
        let mut st = self.lock();
        let st = &mut *st;
        protocol::brief(
            &st.data,
            &mut st.assistant_refs,
            ops::now(),
            share_tasks,
            open_task.as_deref(),
            false,
        )
    }

    /// The lines of an answer the user can apply, each described.
    pub fn assistant_lines(&self, answer: String) -> Vec<AssistantLine> {
        let st = self.lock();
        let now = ops::now();
        answer
            .lines()
            .enumerate()
            .filter_map(|(i, l)| {
                let p = proposal(l, now)?;
                let (describe, ok) = match st.describe(&p) {
                    Ok(d) => (d, true),
                    Err(e) => (e, false),
                };
                Some(AssistantLine {
                    line: i as u32,
                    text: l.to_string(),
                    describe,
                    ok,
                })
            })
            .collect()
    }

    /// Carry out one line of an answer. False when its tasks are gone.
    pub fn assistant_apply(&self, line: String) -> bool {
        let now = ops::now();
        let Some(p) = proposal(&line, now) else {
            return false;
        };
        let (refs, op) = match p {
            Proposal::Add(text) => return self.add(text, "inbox".into(), None).is_some(),
            Proposal::Subtask(parent, text) => {
                let parent = self.lock().assistant_task(&parent);
                return match parent {
                    Some(parent) => self.add(text, String::new(), Some(parent)).is_some(),
                    None => false,
                };
            }
            Proposal::Sort(_) => return false,
            Proposal::Change(refs, op) => (refs, op),
        };
        let ids: Vec<String> = {
            let st = self.lock();
            refs.iter().filter_map(|r| st.assistant_task(r)).collect()
        };
        if ids.len() != refs.len() || ids.is_empty() {
            return false;
        }
        match op {
            Op::Done => self.bulk(ids, "complete".into()) > 0,
            Op::Delete => self.bulk(ids, "delete".into()) > 0,
            Op::Priority(n) => self.bulk(ids, format!("priority:{n}")) > 0,
            Op::Move(project) => {
                let pid = match project {
                    None => String::new(),
                    Some(name) => {
                        let mut s = self.lock();
                        let found = s.data.project_by_name(&name).map(|p| p.id.clone());
                        match found {
                            Some(id) => id,
                            None => {
                                s.checkpoint(text("Add project"));
                                let id = s
                                    .data
                                    .add_project(&name, dolisty::core::model::DEFAULT_GROUP);
                                s.commit();
                                id
                            }
                        }
                    }
                };
                self.bulk(ids, format!("move:{pid}/")) > 0
            }
            op @ (Op::Due(_) | Op::Rename(_) | Op::Notes(_) | Op::Tag(_) | Op::Untag(_)) => {
                let mut s = self.lock();
                s.checkpoint(text(protocol::edit_label(&op)));
                protocol::edit(&mut s.data, &ids, &op);
                s.commit();
                true
            }
        }
    }

    /// Start the references over (a new conversation).
    pub fn assistant_reset(&self) {
        self.lock().assistant_refs.clear();
    }
}
