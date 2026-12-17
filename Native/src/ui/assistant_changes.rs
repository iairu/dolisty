//! The assistant's proposals in the desktop and web pane: completing,
//! deleting, re-prioritising, rescheduling, moving, renaming, re-noting and
//! tagging the user's tasks, adding subtasks, and sorting the list.
//!
//! The protocol itself (what the model is told and how its lines read) is
//! shared with the phone and Apple apps in `crate::core::assistant`. Each
//! line shows in the pane with a button; nothing changes until the user
//! presses it, unless Settings allow the assistant to apply its changes
//! straight away. Every change is one undo step.

use super::app::{Action, App};
use crate::core::assistant as protocol;
pub use crate::core::assistant::{proposal, proposals, Op, Proposal};
use crate::core::ops::AddContext;
use crate::i18n::t;

impl App {
    /// The short reference of a task in this conversation, made on first use.
    pub fn assistant_ref(&mut self, id: &str) -> String {
        protocol::reference(&mut self.assistant.refs, id)
    }

    /// The task id behind a reference, if it still exists.
    pub fn assistant_task(&self, r: &str) -> Option<String> {
        protocol::task_of(&self.assistant.refs, &self.data, r)
    }

    /// What a proposal will do, in words, or why it cannot.
    pub fn assistant_describe(&self, proposal: &Proposal) -> Result<String, String> {
        protocol::describe(proposal, |r| {
            self.assistant_task(r)
                .and_then(|id| self.data.task(&id))
                .map(|t| t.display_title().to_string())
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
            Proposal::Subtask(parent, text) => {
                let Some(parent) = self.assistant_task(parent) else {
                    return false;
                };
                let projects = self.data.project_names();
                let text = super::assistant::quote_project(text, self.now(), &projects);
                self.act(Action::Add(
                    text,
                    AddContext {
                        parent_id: Some(parent),
                        ..Default::default()
                    },
                ));
                return true;
            }
            Proposal::Sort(by) => {
                self.set_sort(*by);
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
            Op::Move(project) => {
                let project = project.map(|name| match self.data.project_by_name(&name) {
                    Some(p) => p.id.clone(),
                    None => self
                        .data
                        .add_project(&name, crate::core::model::DEFAULT_GROUP),
                });
                self.act(Action::Move(ids, project, None));
            }
            op @ (Op::Due(_) | Op::Rename(_) | Op::Notes(_) | Op::Tag(_) | Op::Untag(_)) => {
                self.checkpoint(t(protocol::edit_label(&op)));
                protocol::edit(&mut self.data, &ids, &op);
                self.touch();
            }
        }
        true
    }
}
