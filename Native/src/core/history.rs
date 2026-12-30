//! Undo and redo, also after a restart. Settings are not part of it.
//!
//! The newest step keeps a copy of the data as it was before the change.
//! Each older one keeps only what differs from the step after it, so fifty
//! steps take little more room than one. Going back applies a step's
//! difference to the data as it is now, which leaves alone what came in
//! from other devices in the meantime (see [`History::rebase`]).

use super::model::*;
use super::trash::Trashed;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// A record with an id, as every list in the data holds.
trait Listed: Clone + PartialEq {
    fn id(&self) -> &str;
}

macro_rules! listed {
    ($($t:ty),*) => {$(
        impl Listed for $t {
            fn id(&self) -> &str {
                &self.id
            }
        }
    )*};
}
listed!(
    Task,
    Project,
    ProjectGroup,
    Section,
    ActionLog,
    SavedFilter,
    Habit,
    FocusSession,
    Template,
    Trashed
);

/// How to get from a list as it was after a change to the one before it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
struct Diff<T> {
    /// Records the change added.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    added: Vec<String>,
    /// Records it changed, as they were.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    changed: Vec<T>,
    /// Records it removed, each with the id of the one it came after
    /// (`None`: it was the first).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    removed: Vec<(Option<String>, T)>,
    /// All ids in their order, when the change moved records.
    #[serde(skip_serializing_if = "Option::is_none")]
    order: Option<Vec<String>>,
    /// The whole list, when ids in it are not unique.
    #[serde(skip_serializing_if = "Option::is_none")]
    whole: Option<Vec<T>>,
}

impl<T> Default for Diff<T> {
    fn default() -> Self {
        Diff {
            added: Vec::new(),
            changed: Vec::new(),
            removed: Vec::new(),
            order: None,
            whole: None,
        }
    }
}

impl<T: Listed> Diff<T> {
    fn is_empty(&self) -> bool {
        self.added.is_empty()
            && self.changed.is_empty()
            && self.removed.is_empty()
            && self.order.is_none()
            && self.whole.is_none()
    }

    fn between(before: &[T], after: &[T]) -> Diff<T> {
        if before == after {
            return Diff::default();
        }
        // Most changes edit a record or two in place: no need to look every
        // id up then.
        if before.len() == after.len() {
            let mut pairs = before.iter().zip(after);
            let edited: Vec<&T> = pairs
                .clone()
                .filter(|(b, a)| b != a)
                .map(|(b, _)| b)
                .take(9)
                .collect();
            let once = |r: &&T| before.iter().filter(|b| b.id() == r.id()).count() == 1;
            if edited.len() < 9 && pairs.all(|(b, a)| b.id() == a.id()) && edited.iter().all(once) {
                return Diff {
                    changed: edited.into_iter().cloned().collect(),
                    ..Diff::default()
                };
            }
        }
        let old: HashMap<&str, &T> = before.iter().map(|r| (r.id(), r)).collect();
        let new: HashMap<&str, &T> = after.iter().map(|r| (r.id(), r)).collect();
        if old.len() < before.len() || new.len() < after.len() {
            return Diff {
                whole: Some(before.to_vec()),
                ..Diff::default()
            };
        }
        let mut diff = Diff::default();
        let mut previous: Option<&str> = None;
        for r in before {
            match new.get(r.id()) {
                Some(now) if *now == r => {}
                Some(_) => diff.changed.push(r.clone()),
                None => diff.removed.push((previous.map(str::to_string), r.clone())),
            }
            previous = Some(r.id());
        }
        diff.added = after
            .iter()
            .filter(|r| !old.contains_key(r.id()))
            .map(|r| r.id().to_string())
            .collect();
        let moved = before
            .iter()
            .filter(|r| new.contains_key(r.id()))
            .map(Listed::id)
            .ne(after
                .iter()
                .filter(|r| old.contains_key(r.id()))
                .map(Listed::id));
        if moved {
            diff.order = Some(before.iter().map(|r| r.id().to_string()).collect());
        }
        diff
    }

    /// The list before the change, from the one now. Records that this
    /// change did not touch are taken as they are now.
    fn apply(&self, now: &[T]) -> Vec<T> {
        if self.is_empty() {
            return now.to_vec();
        }
        if let Some(whole) = &self.whole {
            return whole.clone();
        }
        let added: HashSet<&str> = self.added.iter().map(String::as_str).collect();
        let changed: HashMap<&str, &T> = self.changed.iter().map(|r| (r.id(), r)).collect();
        let kept: Vec<&T> = now
            .iter()
            .filter(|r| !added.contains(r.id()))
            .map(|r| *changed.get(r.id()).unwrap_or(&r))
            .collect();
        let mut present: HashSet<&str> = kept.iter().map(|r| r.id()).collect();
        // Put the removed ones back after the record they followed.
        let mut after: HashMap<Option<&str>, Vec<&T>> = HashMap::new();
        let mut loose = Vec::new();
        for (previous, r) in &self.removed {
            if !present.insert(r.id()) {
                continue; // Back already.
            }
            match previous.as_deref() {
                Some(id) if !present.contains(id) || id == r.id() => loose.push(r),
                previous => after.entry(previous).or_default().push(r),
            }
        }
        let mut out: Vec<&T> = Vec::with_capacity(kept.len() + self.removed.len());
        let first = after.remove(&None).unwrap_or_default();
        for r in first.into_iter().chain(kept).chain(loose) {
            // The record, then what followed it, and what followed that.
            let mut next = vec![r];
            while let Some(r) = next.pop() {
                out.push(r);
                if let Some(more) = after.remove(&Some(r.id())) {
                    next.extend(more.into_iter().rev());
                }
            }
        }
        if let Some(order) = &self.order {
            // Records that came in since stay behind the one they follow.
            let place: HashMap<&str, usize> = order
                .iter()
                .enumerate()
                .map(|(i, id)| (id.as_str(), i))
                .collect();
            let mut at = 0;
            let mut placed: Vec<(usize, &T)> = out
                .into_iter()
                .map(|r| {
                    at = place.get(r.id()).copied().unwrap_or(at);
                    (at, r)
                })
                .collect();
            placed.sort_by_key(|(at, _)| *at);
            out = placed.into_iter().map(|(_, r)| r).collect();
        }
        out.into_iter().cloned().collect()
    }
}

/// The lists undo covers: `$snapshot field = $data field`.
macro_rules! lists {
    ($($field:ident = $data:ident: $t:ty),* $(,)?) => {
        #[derive(Clone, Debug, PartialEq)]
        struct Snapshot {
            $($field: Vec<$t>,)*
        }

        #[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
        #[serde(default)]
        struct Delta {
            $(#[serde(skip_serializing_if = "Diff::is_empty")]
            $field: Diff<$t>,)*
        }

        impl Snapshot {
            fn take(d: &AppData) -> Snapshot {
                Snapshot { $($field: d.$data.clone(),)* }
            }
            fn put(self, d: &mut AppData) {
                $(d.$data = self.$field;)*
            }
            /// What leads from `after` back to this.
            fn since(&self, after: &Snapshot) -> Delta {
                Delta { $($field: Diff::between(&self.$field, &after.$field),)* }
            }
            fn since_data(&self, after: &AppData) -> Delta {
                Delta { $($field: Diff::between(&self.$field, &after.$data),)* }
            }
        }

        impl Delta {
            fn apply(&self, after: &Snapshot) -> Snapshot {
                Snapshot { $($field: self.$field.apply(&after.$field),)* }
            }
            fn apply_data(&self, after: &AppData) -> Snapshot {
                Snapshot { $($field: self.$field.apply(&after.$data),)* }
            }
        }
    };
}
lists!(
    tasks = tasks: Task,
    projects = projects: Project,
    groups = project_groups: ProjectGroup,
    sections = sections: Section,
    logs = action_logs: ActionLog,
    filters = filters: SavedFilter,
    habits = habits: Habit,
    focus = focus_sessions: FocusSession,
    templates = templates: Template,
    trash = trash: Trashed,
);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Step {
    label: String,
    at: DateTime<Utc>,
    /// The step deleted something for good: it and those before it are not
    /// written to the disk.
    #[serde(skip)]
    for_good: bool,
    /// Against the step after it; the newest step has `Stack::top` instead.
    delta: Delta,
}

/// Steps, oldest first. The data before the newest one is kept whole.
#[derive(Default)]
struct Stack {
    steps: Vec<Step>,
    top: Option<Snapshot>,
}

impl Stack {
    fn push(&mut self, label: &str, data: &AppData) {
        let now = Snapshot::take(data);
        if let (Some(top), Some(last)) = (self.top.take(), self.steps.last_mut()) {
            last.delta = top.since(&now);
        }
        self.top = Some(now);
        self.steps.push(Step {
            label: label.into(),
            at: Utc::now(),
            for_good: false,
            delta: Delta::default(),
        });
        if self.steps.len() > LIMIT {
            self.steps.remove(0);
        }
    }

    fn pop(&mut self) -> Option<(String, Snapshot)> {
        let step = self.steps.pop()?;
        let top = self.top.take()?;
        if let Some(last) = self.steps.last_mut() {
            self.top = Some(std::mem::take(&mut last.delta).apply(&top));
        }
        Some((step.label, top))
    }

    fn clear(&mut self) {
        *self = Stack::default();
    }

    /// The steps with the newest one as a difference to `data` too.
    fn against<'a>(&'a self, data: &AppData) -> Vec<Cow<'a, Step>> {
        let mut out: Vec<Cow<Step>> = self.steps.iter().map(Cow::Borrowed).collect();
        if let (Some(last), Some(top)) = (out.last_mut(), &self.top) {
            last.to_mut().delta = top.since_data(data);
        }
        out
    }

    fn from_steps(mut steps: Vec<Step>, data: &AppData) -> Stack {
        let top = steps
            .last_mut()
            .map(|last| std::mem::take(&mut last.delta).apply_data(data));
        Stack { steps, top }
    }
}

impl AppData {
    /// Take the tasks and all that an undo step holds from older data. The
    /// settings, and what sync knows to be deleted, stay.
    pub fn go_back(&mut self, older: AppData) {
        Snapshot::take(&older).put(self);
        super::store::normalise(self);
    }
}

const LIMIT: usize = 50;
/// Steps are kept on the disk as long as deleted tasks are in the trash.
const DAYS: i64 = super::trash::KEEP_DAYS;
/// The largest file of steps. The browser's storage is small.
#[cfg(target_arch = "wasm32")]
const FILE_LIMIT: usize = 200_000;
#[cfg(not(target_arch = "wasm32"))]
const FILE_LIMIT: usize = 8_000_000;

/// The first line of the saved steps.
const HEAD: &str = "{\"dolistyUndo\":1}";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Line<'a> {
    Undo(Cow<'a, Step>),
    Redo(Cow<'a, Step>),
}

/// The data at a moment, see [`History::mark`].
pub struct Mark(Snapshot);

#[derive(Default)]
pub struct History {
    undo: Stack,
    redo: Stack,
}

impl History {
    /// Call before a change, with a few words saying what is about to happen.
    pub fn checkpoint(&mut self, label: &str, data: &AppData) {
        self.undo.push(label, data);
        self.redo.clear();
    }
    /// Drop the last checkpoint when the change it guarded did not happen.
    pub fn discard(&mut self) {
        self.undo.pop();
    }
    /// The last change deleted something for good. It can be undone until
    /// Dolisty closes; what was deleted is not written to the disk again.
    pub fn deleted_for_good(&mut self) {
        if let Some(step) = self.undo.steps.last_mut() {
            step.for_good = true;
        }
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.steps.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.steps.is_empty()
    }
    /// Returns what was undone.
    pub fn undo(&mut self, data: &mut AppData) -> Option<String> {
        step(&mut self.undo, &mut self.redo, data, "undo")
    }
    pub fn redo(&mut self, data: &mut AppData) -> Option<String> {
        step(&mut self.redo, &mut self.undo, data, "redo")
    }

    /// Before changes from another device are merged in: what
    /// [`History::rebase`] needs after it. `None` without steps.
    pub fn mark(&self, data: &AppData) -> Option<Mark> {
        (self.can_undo() || self.can_redo()).then(|| Mark(Snapshot::take(data)))
    }

    /// The data changed by itself since `mark`: changes from another device
    /// were merged in. Undo leaves those alone from now on, except in
    /// records the undone change had touched too.
    pub fn rebase(&mut self, mark: Option<Mark>, now: &AppData) {
        let Some(Mark(before)) = mark else {
            return;
        };
        for stack in [&mut self.undo, &mut self.redo] {
            if let Some(top) = &mut stack.top {
                *top = top.since(&before).apply_data(now);
            }
        }
    }

    /// The steps for the disk, for the next start with `data`; empty when
    /// there are none. The oldest go when there are too many.
    pub fn save(&self, data: &AppData) -> Vec<u8> {
        self.save_within(data, FILE_LIMIT, Utc::now())
    }

    fn save_within(&self, data: &AppData, limit: usize, now: DateTime<Utc>) -> Vec<u8> {
        let mut lines = Vec::new();
        let mut room = limit;
        for (stack, undo) in [(&self.undo, true), (&self.redo, false)] {
            let from = lines.len();
            for step in stack.against(data).into_iter().rev() {
                if step.for_good || now - step.at > Duration::days(DAYS) {
                    break;
                }
                let line = if undo {
                    Line::Undo(step)
                } else {
                    Line::Redo(step)
                };
                let Ok(line) = serde_json::to_string(&line) else {
                    break;
                };
                if line.len() >= room {
                    break;
                }
                room -= line.len() + 1;
                lines.push(line);
            }
            lines[from..].reverse();
        }
        if lines.is_empty() {
            return Vec::new();
        }
        lines.insert(0, HEAD.into());
        lines.join("\n").into_bytes()
    }

    /// The steps as they were saved. Anything unreadable gives none: undo
    /// is a convenience, and must not keep Dolisty from starting.
    pub fn load(bytes: &[u8], data: &AppData) -> History {
        History::read(bytes, data, Utc::now()).unwrap_or_default()
    }

    fn read(bytes: &[u8], data: &AppData, now: DateTime<Utc>) -> Option<History> {
        let text = std::str::from_utf8(bytes).ok()?;
        let mut lines = text.lines();
        if lines.next()? != HEAD {
            return None;
        }
        let (mut undo, mut redo) = (Vec::new(), Vec::new());
        for line in lines {
            match serde_json::from_str(line).ok()? {
                Line::Undo(step) => undo.push(step.into_owned()),
                Line::Redo(step) => redo.push(step.into_owned()),
            }
        }
        // Steps are apart by days at most; the newest old one ends the row.
        for steps in [&mut undo, &mut redo] {
            let old = |s: &Step| now - s.at > Duration::days(DAYS);
            let from = steps.iter().rposition(old).map_or(0, |i| i + 1);
            steps.drain(..from.max(steps.len().saturating_sub(LIMIT)));
        }
        Some(History {
            undo: Stack::from_steps(undo, data),
            redo: Stack::from_steps(redo, data),
        })
    }
}

/// Go back one step in `from`, and note the way forward in `to`.
fn step(from: &mut Stack, to: &mut Stack, data: &mut AppData, what: &str) -> Option<String> {
    let for_good = from.steps.last()?.for_good;
    let (label, before) = from.pop()?;
    to.push(&label, data);
    if let Some(last) = to.steps.last_mut() {
        last.for_good = for_good;
    }
    before.put(data);
    data.action_logs.push(ActionLog {
        action_type: what.into(),
        task_name: label.clone(),
        ..Default::default()
    });
    Some(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(d: &AppData) -> Vec<&str> {
        d.tasks.iter().map(|t| t.title.as_str()).collect()
    }

    /// The data and steps as the next start reads them.
    fn restart(h: &History, d: &AppData) -> (History, AppData) {
        let data: AppData = serde_json::from_str(&serde_json::to_string(d).unwrap()).unwrap();
        (History::load(&h.save(d), &data), data)
    }

    #[test]
    fn undo_then_redo_restores_both_ways() {
        let mut d = AppData::default();
        let mut h = History::default();
        assert!(h.undo(&mut d).is_none());
        h.checkpoint("Add task", &d);
        d.tasks.push(Task::new("one"));
        h.checkpoint("Delete task", &d);
        d.tasks.clear();
        assert_eq!(h.undo(&mut d).as_deref(), Some("Delete task"));
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(h.undo(&mut d).as_deref(), Some("Add task"));
        assert!(d.tasks.is_empty());
        assert_eq!(h.redo(&mut d).as_deref(), Some("Add task"));
        assert_eq!(d.tasks.len(), 1);
        // A new change forgets what could have been redone.
        h.checkpoint("Rename", &d);
        assert!(!h.can_redo());
    }

    #[test]
    fn keeps_the_last_fifty_steps() {
        let mut d = AppData::default();
        let mut h = History::default();
        for i in 0..60 {
            h.checkpoint(&format!("step {i}"), &d);
            d.tasks.push(Task::new("x"));
        }
        let mut n = 0;
        while h.undo(&mut d).is_some() {
            n += 1;
        }
        assert_eq!(n, LIMIT);
    }

    /// Random changes, undone and redone with restarts in between, always
    /// give exactly the data there was.
    #[test]
    fn every_step_comes_back_exactly() {
        let mut seed = 7u32;
        let mut random = |n: usize| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as usize % n.max(1)
        };
        for round in 0..40 {
            let mut d = AppData::default();
            let mut h = History::default();
            let mut states = vec![d.tasks.clone()];
            for i in 0..12 {
                h.checkpoint(&format!("{i}"), &d);
                for _ in 0..=random(4) {
                    let len = d.tasks.len();
                    match random(5) {
                        0 | 1 => d
                            .tasks
                            .insert(random(len + 1), Task::new(&format!("task {i}"))),
                        2 if len > 0 => {
                            d.tasks.remove(random(len));
                        }
                        3 if len > 0 => d.tasks[random(len)].title += "!",
                        _ if len > 1 => d.tasks.swap(random(len), random(len)),
                        _ => {}
                    }
                }
                if random(6) == 0 {
                    // A copy with the same id twice, as a broken import may.
                    if let Some(t) = d.tasks.first().cloned() {
                        d.tasks.push(t);
                    }
                }
                states.push(d.tasks.clone());
            }
            if round % 2 == 0 {
                (h, d) = restart(&h, &d);
            }
            for want in states.iter().rev().skip(1) {
                h.undo(&mut d).unwrap();
                assert_eq!(&d.tasks, want);
                if random(3) == 0 {
                    (h, d) = restart(&h, &d);
                }
            }
            for want in states.iter().skip(1) {
                h.redo(&mut d).unwrap();
                assert_eq!(&d.tasks, want);
            }
            assert!(!h.can_redo() && h.can_undo());
        }
    }

    #[test]
    fn changes_from_another_device_survive_an_undo() {
        let mut d = AppData::default();
        for title in ["a", "b", "c"] {
            d.tasks.push(Task::new(title));
        }
        let mut h = History::default();
        h.checkpoint("Rename", &d);
        d.tasks[0].title = "a, renamed".into();
        h.checkpoint("Delete", &d);
        d.tasks.remove(1);
        // The phone renames c and adds a task.
        let before = h.mark(&d);
        d.tasks[1].title = "c, from the phone".into();
        d.tasks.push(Task::new("from the phone"));
        h.rebase(before, &d);
        h.undo(&mut d);
        assert_eq!(
            titles(&d),
            ["a, renamed", "b", "c, from the phone", "from the phone"]
        );
        h.undo(&mut d);
        assert_eq!(titles(&d)[0], "a");
        assert_eq!(d.tasks.len(), 4);
        h.redo(&mut d);
        h.redo(&mut d);
        assert_eq!(
            titles(&d),
            ["a, renamed", "c, from the phone", "from the phone"]
        );
    }

    #[test]
    fn a_task_added_while_closed_stays() {
        let mut d = AppData::default();
        let mut h = History::default();
        h.checkpoint("Add task", &d);
        d.tasks.push(Task::new("mine"));
        let saved = h.save(&d);
        d.tasks.push(Task::new("from the command line"));
        let mut h = History::load(&saved, &d);
        h.undo(&mut d);
        assert_eq!(titles(&d), ["from the command line"]);
    }

    #[test]
    fn what_was_deleted_for_good_is_not_saved() {
        let mut d = AppData::default();
        d.tasks.push(Task::new("Secret plan"));
        let mut h = History::default();
        h.checkpoint("Rename", &d);
        d.tasks[0].title = "Secret plan 2".into();
        h.checkpoint("Empty trash", &d);
        d.tasks.clear();
        h.deleted_for_good();
        assert!(h.save(&d).is_empty());
        h.checkpoint("Add task", &d);
        d.tasks.push(Task::new("Buy milk"));
        let text = String::from_utf8(h.save(&d)).unwrap();
        assert!(text.contains("Add task") && !text.contains("Secret"));
        // Until Dolisty closes it can still be undone, and done again.
        h.undo(&mut d);
        h.undo(&mut d);
        assert_eq!(titles(&d), ["Secret plan 2"]);
        h.redo(&mut d);
        assert!(!String::from_utf8(h.save(&d)).unwrap().contains("Secret"));
    }

    #[test]
    fn old_and_oversized_steps_are_left_out() {
        let mut d = AppData::default();
        let mut h = History::default();
        for i in 0..10 {
            h.checkpoint(&format!("step {i}"), &d);
            d.tasks.push(Task::new("x"));
        }
        let now = Utc::now();
        let all = h.save_within(&d, usize::MAX, now);
        let part = h.save_within(&d, all.len() / 2, now);
        assert!(part.len() <= all.len() / 2 + HEAD.len());
        let text = String::from_utf8(part).unwrap();
        assert!(text.contains("step 9") && !text.contains("step 0"));
        let later = now + Duration::days(DAYS + 1);
        assert!(h.save_within(&d, usize::MAX, later).is_empty());
        assert!(!History::read(&all, &d, later).unwrap().can_undo());
        // A file cut short, or not one at all, gives no steps.
        assert!(!History::load(&all[..all.len() - 5], &d).can_undo());
        assert!(!History::load(b"{}", &d).can_undo());
        assert!(!History::load(b"", &d).can_undo());
    }
}
