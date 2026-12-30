//! Everything the interface does to the data: adding, ticking off, moving
//! and deleting tasks, and the questions the views ask of it.

use super::model::*;
use super::parser::Parsed;
use super::recurrence;
use crate::i18n::LocalFormat;
use crate::i18n::{t, tf, tn};
use chrono::{Duration, Local, NaiveDate, NaiveDateTime, Utc};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Which list the main pane shows.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Inbox,
    Today,
    Upcoming,
    Project(String),
    Tag(String),
    Search(String),
    /// Tasks parked for some day.
    Someday,
    /// A saved filter, by id.
    Filter(String),
}

impl View {
    /// The view as Settings keep it (calendar sync, live .ics files).
    pub fn sync_id(&self) -> String {
        match self {
            View::Inbox => "inbox".into(),
            View::Today => "today".into(),
            View::Upcoming => "upcoming".into(),
            View::Someday => "someday".into(),
            View::Project(id) => format!("project:{id}"),
            View::Tag(tag) => format!("tag:{tag}"),
            View::Search(q) => format!("search:{q}"),
            View::Filter(id) => format!("filter:{id}"),
        }
    }

    /// The view a `sync_id` names; `None` for every task (an empty id).
    pub fn from_sync_id(id: &str) -> Option<View> {
        let (kind, rest) = id.split_once(':').unwrap_or((id, ""));
        Some(match kind {
            "inbox" => View::Inbox,
            "today" => View::Today,
            "upcoming" => View::Upcoming,
            "someday" => View::Someday,
            "project" => View::Project(rest.into()),
            "tag" => View::Tag(rest.into()),
            "search" => View::Search(rest.into()),
            "filter" => View::Filter(rest.into()),
            _ => return None,
        })
    }

    /// Views whose tasks come and go as the days pass.
    pub fn by_date(&self) -> bool {
        matches!(self, View::Today | View::Upcoming)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupBy {
    None,
    Date,
    Project,
    Section,
    Priority,
    /// By the title's first letter.
    Name,
}

impl GroupBy {
    /// Every grouping, the same choices as Sort by offers (with None in
    /// place of Default).
    pub const ALL: [GroupBy; 6] = [
        GroupBy::Date,
        GroupBy::Project,
        GroupBy::Section,
        GroupBy::Priority,
        GroupBy::Name,
        GroupBy::None,
    ];
    pub fn label(self) -> &'static str {
        match self {
            GroupBy::None => t("None"),
            GroupBy::Date => t("Date"),
            GroupBy::Project => t("Project"),
            GroupBy::Section => t("Section"),
            GroupBy::Priority => t("Priority"),
            GroupBy::Name => t("Name"),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            GroupBy::None => "none",
            GroupBy::Date => "date",
            GroupBy::Project => "project",
            GroupBy::Section => "section",
            GroupBy::Priority => "priority",
            GroupBy::Name => "name",
        }
    }
    pub fn from_id(id: &str) -> GroupBy {
        GroupBy::ALL
            .into_iter()
            .find(|g| g.id() == id)
            .unwrap_or(GroupBy::Date)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortBy {
    Default,
    Priority,
    Date,
    Name,
    Project,
    Section,
}

impl SortBy {
    /// Every order, the same choices as Group by offers (with Default in
    /// place of None).
    pub const ALL: [SortBy; 6] = [
        SortBy::Default,
        SortBy::Date,
        SortBy::Project,
        SortBy::Section,
        SortBy::Priority,
        SortBy::Name,
    ];
    pub fn label(self) -> &'static str {
        match self {
            SortBy::Default => t("Default"),
            SortBy::Priority => t("Priority"),
            SortBy::Date => t("Date"),
            SortBy::Name => t("Name"),
            SortBy::Project => t("Project"),
            SortBy::Section => t("Section"),
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            SortBy::Default => "default",
            SortBy::Priority => "priority",
            SortBy::Date => "date",
            SortBy::Name => "name",
            SortBy::Project => "project",
            SortBy::Section => "section",
        }
    }
    pub fn from_id(id: &str) -> SortBy {
        SortBy::ALL
            .into_iter()
            .find(|g| g.id() == id)
            .unwrap_or(SortBy::Default)
    }
}

/// Where a new task lands when the typed text does not say.
#[derive(Clone, Debug, Default)]
pub struct AddContext {
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_id: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub tag: Option<String>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Toggled {
    pub completed: bool,
    /// The follow-up created for a repeating task.
    pub next_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub key: String,
    pub label: String,
    pub overdue: bool,
    /// What dropping a task on this group changes.
    pub target: Target,
    pub task_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Nothing,
    Date(Option<NaiveDate>),
    Project(Option<String>),
    Section(Option<String>),
    Priority(u8),
}

pub fn day_label(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => t("Today").into(),
        1 => t("Tomorrow").into(),
        -1 => t("Yesterday").into(),
        2..=6 => date.lformat(crate::i18n::t("%A")).to_string(),
        _ if date.format("%Y").to_string() == today.format("%Y").to_string() => {
            date.lformat(crate::i18n::t("%-d %b")).to_string()
        }
        _ => date.lformat(crate::i18n::t("%-d %b %Y")).to_string(),
    }
}

/// Tasks by id and by parent, for whoever looks up many of them at once:
/// [`AppData::task`] and [`AppData::children`] go through all tasks for
/// each. It borrows the data, so it is made anew where it is needed.
pub struct Index<'a> {
    by_id: HashMap<&'a str, &'a Task>,
    children: HashMap<&'a str, Vec<&'a Task>>,
}

impl<'a> Index<'a> {
    pub fn task(&self, id: &str) -> Option<&'a Task> {
        self.by_id.get(id).copied()
    }

    /// As [`AppData::children`].
    pub fn children(&self, id: &str) -> &[&'a Task] {
        self.children.get(id).map(Vec::as_slice).unwrap_or_default()
    }

    /// As [`AppData::subtask_progress`].
    pub fn subtask_progress(&self, id: &str) -> (usize, usize) {
        if self.children(id).is_empty() {
            return (0, 0);
        }
        let mut seen: HashSet<&str> = HashSet::new();
        let mut done = 0;
        let mut queue = self.children(id).to_vec();
        while let Some(t) = queue.pop() {
            if seen.insert(&t.id) {
                done += usize::from(t.is_checked);
                queue.extend(self.children(&t.id));
            }
        }
        (done, seen.len())
    }

    /// As [`AppData::blockers`].
    pub fn blockers(&self, t: &Task) -> Vec<&'a Task> {
        t.blocked_by
            .iter()
            .filter_map(|id| self.task(id))
            .filter(|b| !b.is_checked)
            .collect()
    }
}

/// How many open tasks the sidebar shows beside its lists.
#[derive(Debug, Default, PartialEq)]
pub struct Counts {
    pub inbox: usize,
    pub today: usize,
    pub upcoming: usize,
    pub someday: usize,
    /// By project id; those without open tasks are not in it.
    pub projects: HashMap<String, usize>,
}

impl AppData {
    pub fn index(&self) -> Index<'_> {
        let mut by_id = HashMap::with_capacity(self.tasks.len());
        let mut children: HashMap<&str, Vec<&Task>> = HashMap::new();
        for t in &self.tasks {
            by_id.entry(t.id.as_str()).or_insert(t);
            if let Some(parent) = t.parent_id.as_deref() {
                children.entry(parent).or_default().push(t);
            }
        }
        for list in children.values_mut() {
            list.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        }
        Index { by_id, children }
    }

    /// [`AppData::count`] of all the sidebar's own lists, in one go.
    pub fn counts(&self, today: NaiveDate) -> Counts {
        let archived: HashSet<&str> = self
            .projects
            .iter()
            .filter(|p| p.archived)
            .map(|p| p.id.as_str())
            .collect();
        let mut projects: HashMap<&str, usize> = HashMap::new();
        let mut counts = Counts::default();
        for t in self.tasks.iter().filter(|t| !t.is_checked && !t.is_note()) {
            let project = t.project_id.as_deref();
            if let Some(id) = project.filter(|_| !t.not_started(today)) {
                *projects.entry(id).or_default() += 1;
            }
            if project.is_some_and(|id| archived.contains(id)) {
                continue;
            }
            let add = |count: &mut usize, view: View| {
                *count += usize::from(self.shows(t, &view, today, None));
            };
            add(&mut counts.inbox, View::Inbox);
            add(&mut counts.today, View::Today);
            add(&mut counts.upcoming, View::Upcoming);
            add(&mut counts.someday, View::Someday);
        }
        counts.projects = projects
            .into_iter()
            .map(|(id, count)| (id.to_string(), count))
            .collect();
        counts
    }

    pub fn task(&self, id: &str) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }
    pub fn task_mut(&mut self, id: &str) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }
    pub fn project(&self, id: &str) -> Option<&Project> {
        self.projects.iter().find(|p| p.id == id)
    }
    pub fn project_name(&self, id: Option<&str>) -> String {
        id.and_then(|id| self.project(id))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| t("Inbox").into())
    }
    /// Every name tasks can be assigned to: you, the members of shared
    /// projects and anyone already assigned, without repeats.
    pub fn people(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let names = std::iter::once(self.settings.your_name.trim().to_string())
            .chain(self.projects.iter().flat_map(|p| p.members.iter().cloned()))
            .chain(self.tasks.iter().filter_map(|t| t.assignee.clone()));
        for name in names {
            let name = name.trim().to_string();
            if !name.is_empty() && !out.iter().any(|n| n.to_lowercase() == name.to_lowercase()) {
                out.push(name);
            }
        }
        out
    }

    /// How a typed name is written for an assignee: the spelling of someone
    /// already known ("anna" or "Anna" for "Anna Novak"), else as typed with
    /// a capital first letter.
    pub fn member_name(&self, typed: &str) -> String {
        let typed = typed.trim();
        let key = typed.to_lowercase();
        let people = self.people();
        if let Some(found) = people.iter().find(|n| n.to_lowercase() == key) {
            return found.clone();
        }
        if let Some(found) = people.iter().find(|n| {
            n.split_whitespace()
                .next()
                .is_some_and(|first| first.to_lowercase() == key)
        }) {
            return found.clone();
        }
        let mut chars = typed.chars();
        match chars.next() {
            Some(c) => c.to_uppercase().chain(chars).collect(),
            None => String::new(),
        }
    }

    pub fn project_by_name(&self, name: &str) -> Option<&Project> {
        let key = name.to_lowercase();
        self.projects
            .iter()
            .find(|p| p.name.to_lowercase() == key)
            .or_else(|| {
                self.projects.iter().find(|p| {
                    p.name.to_lowercase().replace(' ', "-") == key
                        || p.name.to_lowercase().replace(' ', "") == key
                })
            })
    }

    pub fn children(&self, id: &str) -> Vec<&Task> {
        let mut out: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.parent_id.as_deref() == Some(id))
            .collect();
        out.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        out
    }
    /// Every task below `id`, at any depth.
    pub fn descendants(&self, id: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut queue = vec![id.to_string()];
        while let Some(parent) = queue.pop() {
            for t in self
                .tasks
                .iter()
                .filter(|t| t.parent_id.as_deref() == Some(parent.as_str()))
            {
                if !out.contains(&t.id) {
                    out.push(t.id.clone());
                    queue.push(t.id.clone());
                }
            }
        }
        out
    }
    /// (done, total) over all descendants.
    pub fn subtask_progress(&self, id: &str) -> (usize, usize) {
        let ids = self.descendants(id);
        let done = ids
            .iter()
            .filter(|i| self.task(i).is_some_and(|t| t.is_checked))
            .count();
        (done, ids.len())
    }

    pub fn log(&mut self, action: &str, task: Option<&Task>, field: &str) {
        let entry = ActionLog {
            task_id: task.map(|t| t.id.clone()),
            project_id: task.and_then(|t| t.project_id.clone()),
            action_type: action.to_string(),
            task_name: task.map(|t| t.title.clone()).unwrap_or_default(),
            project_name: task
                .map(|t| self.project_name(t.project_id.as_deref()))
                .unwrap_or_default(),
            field_changed: field.to_string(),
            ..ActionLog::default()
        };
        self.action_logs.push(entry);
    }
    fn log_plain(&mut self, action: &str, name: &str, field: &str) {
        self.action_logs.push(ActionLog {
            action_type: action.into(),
            task_name: name.into(),
            field_changed: field.into(),
            ..ActionLog::default()
        });
    }

    /// Add what quick add understood. A `#name` that matches no project makes one.
    /// Every project's name, for quick add to recognise names with spaces.
    pub fn project_names(&self) -> Vec<String> {
        self.projects.iter().map(|p| p.name.clone()).collect()
    }

    pub fn add_parsed(&mut self, parsed: Parsed, ctx: &AddContext) -> Option<String> {
        if parsed.title.trim().is_empty() {
            return None;
        }
        let mut task = Task::new(parsed.title.trim());
        task.priority = parsed.priority.unwrap_or(4);
        task.tags = parsed.tags;
        if let Some(tag) = &ctx.tag {
            if !task.tags.contains(tag) {
                task.tags.push(tag.clone());
            }
        }
        task.due_date = parsed.due_date.or(ctx.due_date);
        task.due_time = parsed.due_time;
        task.deadline = parsed.deadline;
        task.duration = parsed.duration;
        task.assignee = parsed.assignee.map(|name| self.member_name(&name));
        task.start_date = parsed.start_date;
        task.is_recurring = parsed.rule.is_some();
        task.recurrence_rule = parsed.rule;
        task.parent_id = ctx.parent_id.clone();
        task.project_id = ctx.project_id.clone();
        task.section_id = ctx.section_id.clone();
        if let Some(parent) = ctx.parent_id.as_deref().and_then(|p| self.task(p)) {
            task.project_id = parent.project_id.clone();
            task.section_id = parent.section_id.clone();
        } else if let Some(name) = parsed.project {
            let id = match self.project_by_name(&name) {
                Some(p) => p.id.clone(),
                None => self.add_project(&name, DEFAULT_GROUP),
            };
            if task.project_id.as_deref() != Some(id.as_str()) {
                task.section_id = None;
            }
            task.project_id = Some(id);
        }
        task.kanban_order = self
            .tasks
            .iter()
            .map(|t| t.kanban_order)
            .fold(Utc::now().timestamp_millis() as f64, f64::max)
            + 1.0;
        let id = task.id.clone();
        self.log("created", Some(&task), "");
        self.tasks.push(task);
        Some(id)
    }

    /// Tick a task off or back on. Ticking a repeating task makes its follow-up.
    pub fn toggle(&mut self, id: &str, now: NaiveDateTime) -> Toggled {
        let Some(index) = self.tasks.iter().position(|t| t.id == id) else {
            return Toggled::default();
        };
        let stamp = Utc::now();
        let checked = !self.tasks[index].is_checked;
        let was_cancelled = std::mem::take(&mut self.tasks[index].cancelled);
        self.tasks[index].is_checked = checked;
        self.tasks[index].updated_at = stamp;
        self.tasks[index].completed_at = checked.then_some(stamp);
        let snapshot = self.tasks[index].clone();
        if checked {
            // Finishing a task stops its timer.
            super::timer::settle(&mut self.tasks[index], stamp);
            self.log("completed", Some(&snapshot), "");
            let next = recurrence::next_occurrence(&snapshot, now);
            let next_id = next.as_ref().map(|t| t.id.clone());
            if let Some(mut next) = next {
                // The finished copy stops repeating; the new one carries the rule.
                self.tasks[index].is_recurring = false;
                next.parent_id = snapshot.parent_id.clone();
                self.tasks.push(next);
            }
            Toggled {
                completed: true,
                next_id,
            }
        } else {
            // Karma earned for this task goes away with the tick. A
            // cancelled task earned none.
            if was_cancelled {
                self.log("uncompleted", Some(&snapshot), "cancelled");
                return Toggled::default();
            }
            if let Some(pos) = self
                .action_logs
                .iter()
                .rposition(|l| l.action_type == "completed" && l.task_id.as_deref() == Some(id))
            {
                let gone = self.action_logs.remove(pos);
                self.bury([gone.id]);
            }
            self.log("uncompleted", Some(&snapshot), "");
            Toggled::default()
        }
    }

    /// Close an open task without doing it ("won't do"). It leaves the
    /// lists like a ticked one but earns no karma. A repeating task moves on
    /// to its next date. Ticking it again reopens it.
    pub fn cancel(&mut self, id: &str, now: NaiveDateTime) -> Toggled {
        let Some(index) = self.tasks.iter().position(|t| t.id == id) else {
            return Toggled::default();
        };
        if self.tasks[index].is_checked {
            return Toggled::default();
        }
        let stamp = Utc::now();
        let task = &mut self.tasks[index];
        task.is_checked = true;
        task.cancelled = true;
        task.completed_at = Some(stamp);
        task.updated_at = stamp;
        let snapshot = task.clone();
        self.log("cancelled", Some(&snapshot), "");
        let next = recurrence::next_occurrence(&snapshot, now);
        let next_id = next.as_ref().map(|t| t.id.clone());
        if let Some(mut next) = next {
            self.tasks[index].is_recurring = false;
            next.parent_id = snapshot.parent_id.clone();
            self.tasks.push(next);
        }
        Toggled {
            completed: false,
            next_id,
        }
    }

    /// The open tasks that must be done before this one.
    pub fn blockers(&self, t: &Task) -> Vec<&Task> {
        t.blocked_by
            .iter()
            .filter_map(|id| self.task(id))
            .filter(|b| !b.is_checked)
            .collect()
    }
    /// Whether an open task waits on another open task.
    pub fn is_blocked(&self, t: &Task) -> bool {
        !t.is_checked
            && t.blocked_by
                .iter()
                .any(|id| self.task(id).is_some_and(|b| !b.is_checked))
    }
    /// The tasks that wait on this one, open or not.
    pub fn blocking(&self, id: &str) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|t| t.blocked_by.iter().any(|b| b == id))
            .collect()
    }
    /// Whether `blocker` can be made to block `id`: not itself, and not a
    /// task that already waits on `id` (directly or further down the chain).
    pub fn can_block(&self, id: &str, blocker: &str) -> bool {
        if id == blocker || self.task(id).is_none() || self.task(blocker).is_none() {
            return false;
        }
        let mut seen: HashSet<&str> = HashSet::new();
        let mut queue = vec![blocker];
        while let Some(at) = queue.pop() {
            if at == id {
                return false;
            }
            if !seen.insert(at) {
                continue;
            }
            if let Some(t) = self.task(at) {
                queue.extend(t.blocked_by.iter().map(String::as_str));
            }
        }
        true
    }
    /// Make `blocker` a task `id` waits on. Refuses loops.
    pub fn add_blocker(&mut self, id: &str, blocker: &str) -> bool {
        if !self.can_block(id, blocker)
            || self
                .task(id)
                .is_some_and(|t| t.blocked_by.iter().any(|b| b == blocker))
        {
            return false;
        }
        let blocker = blocker.to_string();
        self.edit(id, "blockedBy", |t| t.blocked_by.push(blocker));
        true
    }
    pub fn remove_blocker(&mut self, id: &str, blocker: &str) -> bool {
        if !self
            .task(id)
            .is_some_and(|t| t.blocked_by.iter().any(|b| b == blocker))
        {
            return false;
        }
        self.edit(id, "blockedBy", |t| t.blocked_by.retain(|b| b != blocker));
        true
    }
    /// Open tasks that could block `id`, best matches for `needle` first.
    pub fn blocker_candidates(&self, id: &str, needle: &str, limit: usize) -> Vec<&Task> {
        let needle = needle.trim().to_lowercase();
        let Some(task) = self.task(id) else {
            return Vec::new();
        };
        let mut out: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| !t.is_checked && !t.is_note() && !task.blocked_by.contains(&t.id))
            .filter(|t| needle.is_empty() || t.title.to_lowercase().contains(&needle))
            .filter(|t| self.can_block(id, &t.id))
            .collect();
        // Tasks of the same project first, then by title.
        out.sort_by_key(|t| {
            (
                t.project_id != task.project_id,
                t.display_title().to_lowercase(),
            )
        });
        out.truncate(limit);
        out
    }

    /// Put a finished project away, or bring it back.
    pub fn archive_project(&mut self, id: &str, archived: bool) {
        let Some(project) = self.projects.iter_mut().find(|p| p.id == id) else {
            return;
        };
        if project.archived == archived {
            return;
        }
        project.archived = archived;
        project.updated_at = Utc::now();
        let name = project.name.clone();
        self.log_plain(
            if archived { "archived" } else { "unarchived" },
            &name,
            "project",
        );
    }
    /// Whether a project is archived.
    pub fn is_archived(&self, project_id: Option<&str>) -> bool {
        project_id
            .and_then(|id| self.project(id))
            .is_some_and(|p| p.archived)
    }
    /// Archived projects, by name.
    pub fn archived_projects(&self) -> Vec<&Project> {
        let mut out: Vec<&Project> = self.projects.iter().filter(|p| p.archived).collect();
        out.sort_by_key(|p| p.name.to_lowercase());
        out
    }

    /// Delete a task and everything nested under it. Returns how many went.
    pub fn delete_task(&mut self, id: &str) -> usize {
        let Some(task) = self.task(id).cloned() else {
            return 0;
        };
        let mut gone: HashSet<String> = self.descendants(id).into_iter().collect();
        gone.insert(id.to_string());
        let mut nested = Vec::new();
        self.tasks.retain(|t| {
            if !gone.contains(&t.id) {
                return true;
            }
            if t.id != id {
                nested.push(t.clone());
            }
            false
        });
        let stamp = Utc::now();
        for t in self
            .tasks
            .iter_mut()
            .filter(|t| t.blocked_by.iter().any(|b| gone.contains(b)))
        {
            t.blocked_by.retain(|b| !gone.contains(b));
            t.updated_at = stamp;
        }
        self.bury(gone.iter().cloned());
        self.log("deleted", Some(&task), "");
        // A running timer stops with it, keeping the time.
        let mut kept = task;
        super::timer::settle(&mut kept, Utc::now());
        self.put_in_trash(kept, nested);
        gone.len()
    }

    pub fn duplicate_task(&mut self, id: &str) -> Option<String> {
        let source = self.task(id)?.clone();
        let stamp = Utc::now();
        let copy = Task {
            id: new_id(),
            is_checked: false,
            cancelled: false,
            completed_at: None,
            created_date: stamp,
            updated_at: stamp,
            kanban_order: source.kanban_order + 0.5,
            comments: Vec::new(),
            time_spent: 0,
            timer_started: None,
            ..source
        };
        let new_id = copy.id.clone();
        self.log("created", Some(&copy), "");
        self.tasks.push(copy);
        Some(new_id)
    }

    /// Move a task (and its subtasks) to another project or section. Moving
    /// to a different place also lifts it out of its parent.
    pub fn move_task(&mut self, id: &str, project_id: Option<String>, section_id: Option<String>) {
        let mut ids = self.descendants(id);
        ids.push(id.to_string());
        let stamp = Utc::now();
        for t in self.tasks.iter_mut().filter(|t| ids.contains(&t.id)) {
            t.project_id = project_id.clone();
            t.section_id = section_id.clone();
            t.updated_at = stamp;
            if t.id == id {
                t.parent_id = None;
            }
        }
        if let Some(t) = self.task(id).cloned() {
            self.log("moved", Some(&t), "project");
        }
    }

    /// Make `id` a subtask of `parent` (or a top-level task with `None`).
    /// Refuses to put a task under itself or its own subtasks.
    pub fn set_parent(&mut self, id: &str, parent: Option<&str>) -> bool {
        if let Some(parent) = parent {
            if parent == id || self.descendants(id).iter().any(|d| d == parent) {
                return false;
            }
            let Some((project, section)) = self
                .task(parent)
                .map(|p| (p.project_id.clone(), p.section_id.clone()))
            else {
                return false;
            };
            let mut ids = self.descendants(id);
            ids.push(id.to_string());
            for t in self.tasks.iter_mut().filter(|t| ids.contains(&t.id)) {
                t.project_id = project.clone();
                t.section_id = section.clone();
            }
        }
        match self.task_mut(id) {
            Some(t) => {
                t.parent_id = parent.map(str::to_string);
                t.updated_at = Utc::now();
                true
            }
            None => false,
        }
    }

    /// Change a task in place and stamp it.
    pub fn edit(&mut self, id: &str, field: &str, change: impl FnOnce(&mut Task)) {
        let Some(task) = self.task_mut(id) else {
            return;
        };
        let old_title = task.display_title().to_string();
        change(task);
        task.updated_at = Utc::now();
        let snapshot = task.clone();
        if snapshot.display_title() != old_title {
            // `[[Old title]]` elsewhere follows the rename.
            self.rename_links(id, &old_title, snapshot.display_title());
        }
        self.log(
            if field == "title" {
                "renamed"
            } else {
                "updated"
            },
            Some(&snapshot),
            field,
        );
    }

    /// Give a project a new colour, a `#RRGGBB` hex.
    pub fn recolour_project(&mut self, id: &str, colour: &str) {
        if let Some(pr) = self.projects.iter_mut().find(|pr| pr.id == id) {
            if !pr.color.eq_ignore_ascii_case(colour) {
                pr.color = colour.to_string();
                pr.updated_at = Utc::now();
            }
        }
    }

    pub fn add_project(&mut self, name: &str, group: &str) -> String {
        let palette = [
            "#E8321F", "#E07B00", "#2468D8", "#6D4AE8", "#1E9E6A", "#C2378A", "#6B6163",
        ];
        let project = Project {
            name: name.trim().to_string(),
            color: palette[self.projects.len() % palette.len()].into(),
            parent_id: Some(group.to_string()),
            ..Project::default()
        };
        let id = project.id.clone();
        self.log_plain("created", &project.name, "project");
        self.projects.push(project);
        id
    }
    /// Delete a project. Its tasks go back to the Inbox.
    pub fn delete_project(&mut self, id: &str) {
        let Some(name) = self.project(id).map(|p| p.name.clone()) else {
            return;
        };
        for t in self
            .tasks
            .iter_mut()
            .filter(|t| t.project_id.as_deref() == Some(id))
        {
            t.project_id = None;
            t.section_id = None;
        }
        let sections: Vec<String> = self
            .sections
            .iter()
            .filter(|s| s.project_id == id)
            .map(|s| s.id.clone())
            .collect();
        self.sections.retain(|s| s.project_id != id);
        self.projects.retain(|p| p.id != id);
        self.bury(sections.into_iter().chain([id.to_string()]));
        self.log_plain("deleted", &name, "project");
    }
    pub fn add_group(&mut self, name: &str) -> String {
        let group = ProjectGroup {
            name: name.trim().to_string(),
            ..ProjectGroup::default()
        };
        let id = group.id.clone();
        self.project_groups.push(group);
        id
    }
    /// Delete a group. Its projects move to the Default group, which stays.
    pub fn delete_group(&mut self, id: &str) {
        if id == DEFAULT_GROUP {
            return;
        }
        for p in self
            .projects
            .iter_mut()
            .filter(|p| p.parent_id.as_deref() == Some(id))
        {
            p.parent_id = Some(DEFAULT_GROUP.into());
        }
        self.project_groups.retain(|g| g.id != id);
        self.bury([id.to_string()]);
    }
    pub fn groups_sorted(&self) -> Vec<&ProjectGroup> {
        let mut out: Vec<&ProjectGroup> = self.project_groups.iter().collect();
        out.sort_by(|a, b| {
            (a.id != DEFAULT_GROUP)
                .cmp(&(b.id != DEFAULT_GROUP))
                .then(a.sort_order.total_cmp(&b.sort_order))
        });
        out
    }
    pub fn projects_in(&self, group: &str) -> Vec<&Project> {
        let known: HashSet<&str> = self.project_groups.iter().map(|g| g.id.as_str()).collect();
        let mut out: Vec<&Project> = self
            .projects
            .iter()
            .filter(|p| !p.archived)
            .filter(|p| match p.parent_id.as_deref() {
                Some(g) if known.contains(g) => g == group,
                _ => group == DEFAULT_GROUP,
            })
            .collect();
        out.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
        out
    }
    pub fn add_section(&mut self, project_id: &str, name: &str) -> String {
        let section = Section {
            name: name.trim().to_string(),
            project_id: project_id.to_string(),
            ..Section::default()
        };
        let id = section.id.clone();
        self.sections.push(section);
        id
    }
    pub fn delete_section(&mut self, id: &str) {
        for t in self
            .tasks
            .iter_mut()
            .filter(|t| t.section_id.as_deref() == Some(id))
        {
            t.section_id = None;
        }
        self.sections.retain(|s| s.id != id);
        self.bury([id.to_string()]);
    }
    pub fn sections_of(&self, project_id: &str) -> Vec<&Section> {
        let mut out: Vec<&Section> = self
            .sections
            .iter()
            .filter(|s| s.project_id == project_id)
            .collect();
        out.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
        out
    }

    /// Tags on open tasks, with how many tasks carry each.
    pub fn tags(&self) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for t in &self.tasks {
            for tag in &t.tags {
                *counts.entry(tag.clone()).or_default() += usize::from(!t.is_checked);
            }
        }
        counts.into_iter().collect()
    }

    /// The saved filter's query, read once per view.
    pub fn filter_query(&self, id: &str, today: NaiveDate) -> Option<super::filter::Query> {
        let f = self.filters.iter().find(|f| f.id == id)?;
        super::filter::parse(&f.query, today).ok()
    }

    fn matches(
        &self,
        t: &Task,
        view: &View,
        today: NaiveDate,
        query: Option<&super::filter::Query>,
    ) -> bool {
        // A project put away shows only in its own list and in search.
        if self.is_archived(t.project_id.as_deref())
            && !matches!(view, View::Project(id) if t.project_id.as_deref() == Some(id.as_str()))
            && !matches!(view, View::Search(_))
        {
            return false;
        }
        self.shows(t, view, today, query)
    }

    /// [`AppData::matches`] for a task whose project is not archived.
    fn shows(
        &self,
        t: &Task,
        view: &View,
        today: NaiveDate,
        query: Option<&super::filter::Query>,
    ) -> bool {
        // A task that starts later waits in Upcoming (and search) until then.
        if t.not_started(today)
            && !matches!(view, View::Upcoming | View::Search(_))
            && !query.is_some_and(|q| q.wants_not_started())
        {
            return false;
        }
        match view {
            View::Inbox => t.project_id.is_none() && !t.someday,
            View::Today => {
                t.due_date.is_some_and(|d| d <= today) || t.deadline.is_some_and(|d| d <= today)
            }
            View::Upcoming => {
                t.due_date.is_some_and(|d| d >= today)
                    || t.deadline.is_some_and(|d| d >= today)
                    || t.not_started(today)
            }
            View::Project(id) => t.project_id.as_deref() == Some(id.as_str()),
            View::Tag(tag) => t.tags.iter().any(|x| x == tag),
            View::Search(q) => {
                let q = q.to_lowercase();
                !q.trim().is_empty()
                    && (t.title.to_lowercase().contains(&q)
                        || t.notes.to_lowercase().contains(&q)
                        || t.tags.iter().any(|x| x.to_lowercase().contains(&q)))
            }
            View::Someday => t.someday,
            View::Filter(_) => query.is_some_and(|q| {
                q.matches(self, t, today.and_hms_opt(12, 0, 0).unwrap_or_default())
            }),
        }
    }

    /// Tells whether a task shows in a view (finished ones included).
    pub fn in_view<'a>(&'a self, view: &'a View, today: NaiveDate) -> impl Fn(&Task) -> bool + 'a {
        let query = self.query_for(view, today);
        move |t| self.matches(t, view, today, query.as_ref())
    }

    fn query_for(&self, view: &View, today: NaiveDate) -> Option<super::filter::Query> {
        match view {
            View::Filter(id) => self.filter_query(id, today),
            _ => None,
        }
    }

    pub fn view_tasks(&self, view: &View, today: NaiveDate, show_completed: bool) -> Vec<&Task> {
        let query = self.query_for(view, today);
        let show_completed = show_completed || query.as_ref().is_some_and(|q| q.wants_completed());
        let hit: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| {
                self.matches(t, view, today, query.as_ref()) && (show_completed || !t.is_checked)
            })
            .collect();
        let ids: HashSet<&str> = hit.iter().map(|t| t.id.as_str()).collect();
        hit.into_iter()
            .filter(|t| t.parent_id.as_deref().is_none_or(|p| !ids.contains(p)))
            .collect()
    }

    pub fn count(&self, view: &View, today: NaiveDate) -> usize {
        let query = self.query_for(view, today);
        self.tasks
            .iter()
            .filter(|t| {
                !t.is_checked && !t.is_note() && self.matches(t, view, today, query.as_ref())
            })
            .count()
    }

    pub fn sort_tasks(&self, tasks: &mut [&Task], sort: SortBy) {
        match sort {
            SortBy::Default => tasks.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order)),
            SortBy::Priority => tasks.sort_by(|a, b| {
                a.priority
                    .cmp(&b.priority)
                    .then(a.kanban_order.total_cmp(&b.kanban_order))
            }),
            SortBy::Date => tasks.sort_by(|a, b| {
                let key = |t: &Task| (t.due_date.is_none(), t.due_date, t.due_time.clone());
                key(a)
                    .cmp(&key(b))
                    .then(a.kanban_order.total_cmp(&b.kanban_order))
            }),
            SortBy::Name => tasks.sort_by_key(|t| t.display_title().to_lowercase()),
            SortBy::Project => {
                // Tasks outside any project first, then by project name.
                let key = |t: &Task| match t.project_id.as_deref() {
                    None => (false, String::new()),
                    Some(id) => (true, self.project_name(Some(id)).to_lowercase()),
                };
                tasks.sort_by(|a, b| {
                    key(a)
                        .cmp(&key(b))
                        .then(a.kanban_order.total_cmp(&b.kanban_order))
                })
            }
            SortBy::Section => {
                // Tasks outside any section first, then in the sections' order.
                let key = |t: &Task| {
                    t.section_id
                        .as_deref()
                        .and_then(|id| self.sections.iter().find(|s| s.id == id))
                        .map(section_key)
                        .unwrap_or_else(|| "0".into())
                };
                tasks.sort_by(|a, b| {
                    key(a)
                        .cmp(&key(b))
                        .then(a.kanban_order.total_cmp(&b.kanban_order))
                })
            }
        }
    }

    /// Split a view's tasks into headed groups, each sorted.
    pub fn grouped(
        &self,
        view: &View,
        group: GroupBy,
        sort: SortBy,
        today: NaiveDate,
        show_completed: bool,
    ) -> Vec<Group> {
        let tasks = self.view_tasks(view, today, show_completed);
        struct Bucket<'a> {
            key: String,
            label: String,
            overdue: bool,
            target: Target,
            tasks: Vec<&'a Task>,
        }
        let mut buckets: Vec<Bucket> = Vec::new();
        for &t in &tasks {
            let (key, label, overdue, target) = match group {
                GroupBy::None => ("all".to_string(), String::new(), false, Target::Nothing),
                GroupBy::Date => match t.due_date.or(t.start_date.filter(|_| t.not_started(today)))
                {
                    Some(d) if d < today && !t.is_checked => (
                        "0".into(),
                        crate::i18n::t("Overdue").into(),
                        true,
                        Target::Nothing,
                    ),
                    Some(d) => (
                        format!("1{}", d.format("%Y%m%d")),
                        day_label(d, today),
                        false,
                        Target::Date(Some(d)),
                    ),
                    None => (
                        "9".into(),
                        crate::i18n::t("No date").into(),
                        false,
                        Target::Date(None),
                    ),
                },
                GroupBy::Project => {
                    let name = self.project_name(t.project_id.as_deref());
                    let order = if t.project_id.is_none() {
                        "0".to_string()
                    } else {
                        format!("1{}", name.to_lowercase())
                    };
                    (order, name, false, Target::Project(t.project_id.clone()))
                }
                GroupBy::Section => match t
                    .section_id
                    .as_deref()
                    .and_then(|id| self.sections.iter().find(|s| s.id == id))
                {
                    Some(s) => (
                        section_key(s),
                        s.name.clone(),
                        false,
                        Target::Section(Some(s.id.clone())),
                    ),
                    None => (
                        "0".into(),
                        crate::i18n::t("No section").into(),
                        false,
                        Target::Section(None),
                    ),
                },
                GroupBy::Priority => (
                    t.priority.to_string(),
                    if t.priority >= 4 {
                        crate::i18n::t("No priority").into()
                    } else {
                        tf!("Priority {n}", n = t.priority)
                    },
                    false,
                    Target::Priority(t.priority),
                ),
                GroupBy::Name => {
                    let letter = t
                        .display_title()
                        .trim()
                        .chars()
                        .next()
                        .filter(|c| c.is_alphabetic())
                        .map(|c| c.to_uppercase().collect::<String>());
                    match letter {
                        Some(l) => (format!("1{}", l.to_lowercase()), l, false, Target::Nothing),
                        None => ("0".into(), "#".into(), false, Target::Nothing),
                    }
                }
            };
            match buckets.iter_mut().find(|b| b.key == key) {
                Some(b) => b.tasks.push(t),
                None => buckets.push(Bucket {
                    key,
                    label,
                    overdue,
                    target,
                    tasks: vec![t],
                }),
            }
        }
        // A project view shows its empty sections too, so tasks can be dropped in.
        if let (GroupBy::Section, View::Project(id)) = (group, view) {
            if !buckets.iter().any(|b| b.key == "0") {
                buckets.push(Bucket {
                    key: "0".into(),
                    label: t("No section").into(),
                    overdue: false,
                    target: Target::Section(None),
                    tasks: Vec::new(),
                });
            }
            for s in self.sections_of(id) {
                let key = section_key(s);
                if !buckets.iter().any(|b| b.key == key) {
                    buckets.push(Bucket {
                        key,
                        label: s.name.clone(),
                        overdue: false,
                        target: Target::Section(Some(s.id.clone())),
                        tasks: Vec::new(),
                    });
                }
            }
        }
        buckets.sort_by(|a, b| a.key.cmp(&b.key));
        buckets
            .into_iter()
            .map(|mut b| {
                self.sort_tasks(
                    &mut b.tasks,
                    if group == GroupBy::Date && sort == SortBy::Default {
                        SortBy::Date
                    } else {
                        sort
                    },
                );
                Group {
                    key: b.key,
                    label: b.label,
                    overdue: b.overdue,
                    target: b.target,
                    task_ids: b.tasks.into_iter().map(|t| t.id.clone()).collect(),
                }
            })
            .collect()
    }

    /// Apply what a board column or list group stands for to a task.
    pub fn apply_target(&mut self, id: &str, target: &Target) {
        match target {
            Target::Nothing => {}
            Target::Date(date) => self.edit(id, "dueDate", |t| t.due_date = *date),
            Target::Priority(p) => self.edit(id, "priority", |t| t.priority = *p),
            // A project or a section is a place: a subtask dropped there
            // comes out of its parent as a task of its own, even when it
            // already sits in that place.
            Target::Project(project) => match self.task(id) {
                Some(t) if t.project_id != *project => self.move_task(id, project.clone(), None),
                Some(t) if t.parent_id.is_some() => {
                    self.set_parent(id, None);
                }
                _ => {}
            },
            Target::Section(section) => match self.task(id) {
                Some(t) if t.section_id != *section => {
                    let project = t.project_id.clone();
                    self.move_task(id, project, section.clone());
                }
                Some(t) if t.parent_id.is_some() => {
                    self.set_parent(id, None);
                }
                _ => {}
            },
        }
    }

    /// Tasks due at or before `now` that carry a time and are still open.
    pub fn due_now(&self, now: NaiveDateTime) -> Vec<&Task> {
        self.tasks
            .iter()
            .filter(|t| !t.is_checked && !self.is_archived(t.project_id.as_deref()))
            .filter(|t| match (t.due_date, t.due_time.as_deref()) {
                (Some(date), Some(time)) => chrono::NaiveTime::parse_from_str(time, "%H:%M")
                    .ok()
                    .is_some_and(|tm| {
                        let due = date.and_time(tm);
                        due <= now && now - due < Duration::hours(12)
                    }),
                _ => false,
            })
            .collect()
    }
}

impl AppData {
    /// Whether a task's reminders still come: it is not a note, and it is
    /// still open (or Settings want reminders of done tasks too).
    pub fn reminds(&self, t: &Task) -> bool {
        !t.is_note()
            && (!t.is_checked || !self.settings.skip_done_reminders)
            && !t.cancelled
            && !self.is_archived(t.project_id.as_deref())
    }

    /// The tasks whose reminders still come, by id. A reminder of any other
    /// task, handed to the system before, is taken back.
    pub fn reminding(&self) -> std::collections::HashSet<String> {
        self.tasks
            .iter()
            .filter(|t| self.reminds(t))
            .map(|t| t.id.clone())
            .collect()
    }

    /// Reminders whose time has come in the last 12 hours, as (task id, a
    /// key naming this one reminder). A task reminds at its due time, or at
    /// each of its own reminders before it; a task with a date but no time
    /// reminds at the default reminder time, if Settings set one.
    pub fn reminders_due(&self, now: NaiveDateTime) -> Vec<(String, String)> {
        self.reminder_times(now - Duration::hours(12), now)
            .into_iter()
            .filter(|(_, _, at)| *at > now - Duration::hours(12))
            .map(|(id, key, _)| (id, key))
            .collect()
    }

    /// Every reminder from `from` to `until` (both included), as (task id,
    /// a key naming this one reminder, when). Phones use it to hand the
    /// coming reminders to the system ahead of time.
    pub fn reminder_times(
        &self,
        from: NaiveDateTime,
        until: NaiveDateTime,
    ) -> Vec<(String, String, NaiveDateTime)> {
        let default_time = recurrence::parse_time(&self.settings.default_reminder_time)
            .and_then(|t| chrono::NaiveTime::parse_from_str(&t, "%H:%M").ok());
        let mut out = Vec::new();
        for t in self.tasks.iter().filter(|t| self.reminds(t)) {
            let Some(date) = t.due_date else {
                continue;
            };
            let time = t
                .due_time
                .as_deref()
                .and_then(|x| chrono::NaiveTime::parse_from_str(x, "%H:%M").ok())
                .or(default_time);
            let Some(time) = time else {
                continue;
            };
            let due = date.and_time(time);
            let offsets: &[i32] = if t.reminders.is_empty() {
                &[0]
            } else {
                &t.reminders
            };
            for &before in offsets {
                let at = super::recurrence::later(due, Duration::minutes(-i64::from(before)));
                if at >= from && at <= until {
                    out.push((
                        t.id.clone(),
                        format!("{}@{}", t.id, at.format("%Y%m%d%H%M")),
                        at,
                    ));
                }
            }
        }
        out.sort_by_key(|(_, _, at)| *at);
        out
    }
}

/// "30 minutes before", "1 day before", "At the due time".
pub fn describe_reminder(before: i32) -> String {
    match before {
        0 => t("At the due time").into(),
        b if b % 1440 == 0 => tn!("{n} day before", "{n} days before", b / 1440),
        b if b % 60 == 0 => tn!("{n} hour before", "{n} hours before", b / 60),
        b => tn!("{n} minute before", "{n} minutes before", b),
    }
}

/// Minutes before the due time, from "30m", "2h", "1d", "30 minutes".
pub fn parse_reminder(text: &str) -> Option<i32> {
    let t = text.trim().to_lowercase();
    let t = t.trim_end_matches(" before").trim();
    if t == "0" || t == "at time" || t == "on time" {
        return Some(0);
    }
    let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
    let n: i32 = digits.parse().ok()?;
    let unit = t[digits.len()..].trim();
    let minutes = match unit {
        "" | "m" | "min" | "mins" | "minute" | "minutes" => n,
        "h" | "hr" | "hrs" | "hour" | "hours" => n * 60,
        "d" | "day" | "days" => n * 1440,
        "w" | "week" | "weeks" => n * 10080,
        _ => return None,
    };
    (0..=60 * 24 * 30).contains(&minutes).then_some(minutes)
}

fn section_key(s: &Section) -> String {
    format!("1{:020.0}{}", s.sort_order.max(0.0), s.id)
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}
pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::parser::parse;

    fn at() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap()
    }
    fn add(d: &mut AppData, text: &str) -> String {
        d.add_parsed(parse(text, at()), &AddContext::default())
            .unwrap()
    }

    #[test]
    fn quick_add_fills_the_task_and_makes_missing_projects() {
        let mut d = AppData::default();
        let id = add(&mut d, "Buy milk tmrw p1 #Personal @errand");
        let t = d.task(&id).unwrap().clone();
        assert_eq!((t.title.as_str(), t.priority), ("Buy milk", 1));
        assert_eq!(d.project_name(t.project_id.as_deref()), "Personal");
        assert_eq!(t.tags, vec!["errand"]);
        add(&mut d, "Second #personal");
        assert_eq!(d.projects.len(), 1, "the same project, whatever the case");
        assert!(d
            .add_parsed(parse("   ", at()), &AddContext::default())
            .is_none());
        assert_eq!(
            d.action_logs
                .iter()
                .filter(|l| l.action_type == "created" && l.task_id.is_some())
                .count(),
            2
        );
    }

    #[test]
    fn a_cancelled_task_leaves_the_lists_without_karma() {
        let mut d = AppData::default();
        let id = add(&mut d, "Call the bank today every week");
        let done = d.cancel(&id, at());
        let next = done.next_id.expect("a repeating task moves on");
        let t = d.task(&id).unwrap();
        assert!(t.is_checked && t.cancelled && !t.is_recurring);
        assert!(!d.task(&next).unwrap().cancelled);
        assert_eq!(crate::core::karma::karma(&d, at().date()).completed, 0);
        assert!(!d
            .view_tasks(&View::Today, at().date(), false)
            .iter()
            .any(|t| t.id == id));
        // Ticking it again reopens it.
        d.toggle(&id, at());
        let t = d.task(&id).unwrap();
        assert!(!t.is_checked && !t.cancelled);
        // A ticked task cannot be cancelled.
        d.toggle(&id, at());
        assert!(d.cancel(&id, at()).next_id.is_none());
        assert!(!d.task(&id).unwrap().cancelled);
        assert_eq!(crate::core::karma::karma(&d, at().date()).completed, 1);
    }

    #[test]
    fn a_task_waits_on_its_blockers_and_loops_are_refused() {
        let mut d = AppData::default();
        let a = add(&mut d, "Get the quote");
        let b = add(&mut d, "Sign the contract");
        let c = add(&mut d, "Start the work");
        assert!(d.add_blocker(&b, &a));
        assert!(d.add_blocker(&c, &b));
        assert!(!d.add_blocker(&b, &a), "already there");
        assert!(!d.add_blocker(&a, &c), "a loop");
        assert!(!d.add_blocker(&a, &a), "itself");
        assert!(d.is_blocked(d.task(&b).unwrap()));
        assert_eq!(d.blocking(&a).len(), 1);
        assert!(d.blocker_candidates(&a, "", 10).is_empty());
        d.toggle(&a, at());
        assert!(!d.is_blocked(d.task(&b).unwrap()));
        assert!(d.is_blocked(d.task(&c).unwrap()));
        let q = crate::core::filter::parse("blocked", at().date()).unwrap();
        assert!(q.matches(&d, d.task(&c).unwrap(), at()));
        d.delete_task(&b);
        assert!(d.task(&c).unwrap().blocked_by.is_empty());
        assert!(!d.remove_blocker(&c, &b));
    }

    #[test]
    fn the_index_and_the_counts_say_what_the_single_questions_do() {
        let mut d = AppData::default();
        let today = at().date();
        let home = d.add_project("Home", DEFAULT_GROUP);
        let old = d.add_project("Old", DEFAULT_GROUP);
        let mut ids: Vec<String> = Vec::new();
        for (i, when) in ["", "today", "friday", "start:friday", "yesterday"]
            .iter()
            .cycle()
            .take(60)
            .enumerate()
        {
            let id = add(&mut d, &format!("Task {i} {when}"));
            let parent = (i % 3 == 0 && i > 6).then(|| ids[i - 5].clone());
            let project = [None, Some(&home), Some(&old)][i % 7 % 3].cloned();
            let task = d.task_mut(&id).unwrap();
            task.project_id = project;
            task.parent_id = parent;
            task.someday = i % 11 == 0;
            task.is_checked = i % 4 == 0;
            task.kanban_order = (i * 7 % 13) as f64;
            ids.push(id);
        }
        d.archive_project(&old, true);
        // Two tasks under each other, as a merge could leave them.
        d.task_mut(&ids[1]).unwrap().parent_id = Some(ids[2].clone());
        d.task_mut(&ids[2]).unwrap().parent_id = Some(ids[1].clone());
        let index = d.index();
        for id in &ids {
            assert_eq!(index.task(id), d.task(id));
            assert_eq!(index.children(id), d.children(id));
            assert_eq!(index.subtask_progress(id), d.subtask_progress(id), "{id}");
        }
        let counts = d.counts(today);
        assert_eq!(counts.inbox, d.count(&View::Inbox, today));
        assert_eq!(counts.today, d.count(&View::Today, today));
        assert_eq!(counts.upcoming, d.count(&View::Upcoming, today));
        assert_eq!(counts.someday, d.count(&View::Someday, today));
        assert!(counts.inbox > 0 && counts.today > 0 && counts.upcoming > 0 && counts.someday > 0);
        for id in [home, old] {
            assert!(counts.projects[&id] > 0);
            assert_eq!(counts.projects[&id], d.count(&View::Project(id), today));
        }
    }

    #[test]
    fn a_task_that_starts_later_waits_in_upcoming() {
        let mut d = AppData::default();
        let id = add(&mut d, "Renew passport start:friday");
        let today = at().date();
        let ids = |d: &AppData, v: &View| -> Vec<String> {
            d.view_tasks(v, today, false)
                .iter()
                .map(|t| t.id.clone())
                .collect()
        };
        assert!(!ids(&d, &View::Inbox).contains(&id));
        assert_eq!(d.count(&View::Inbox, today), 0);
        assert!(ids(&d, &View::Upcoming).contains(&id));
        assert!(ids(&d, &View::Search("passport".into())).contains(&id));
        let groups = d.grouped(
            &View::Upcoming,
            GroupBy::Date,
            SortBy::Default,
            today,
            false,
        );
        assert_eq!(groups[0].key, "120261211");
        // On its start date it shows again.
        let friday = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        assert!(d
            .view_tasks(&View::Inbox, friday, false)
            .iter()
            .any(|t| t.id == id));
    }

    #[test]
    fn an_archived_project_keeps_its_tasks_out_of_other_lists() {
        let mut d = AppData::default();
        let id = add(&mut d, "Pack boxes today #Move");
        let project = d.task(&id).unwrap().project_id.clone().unwrap();
        d.archive_project(&project, true);
        let today = at().date();
        assert!(d.view_tasks(&View::Today, today, false).is_empty());
        assert_eq!(
            d.view_tasks(&View::Project(project.clone()), today, false)
                .len(),
            1
        );
        assert!(d.projects_in(DEFAULT_GROUP).is_empty());
        assert_eq!(d.archived_projects().len(), 1);
        assert!(!d.reminds(d.task(&id).unwrap()));
        d.archive_project(&project, false);
        assert_eq!(d.view_tasks(&View::Today, today, false).len(), 1);
    }

    #[test]
    fn subtasks_follow_their_parent() {
        let mut d = AppData::default();
        let parent = add(&mut d, "Plan trip #Travel");
        let ctx = AddContext {
            parent_id: Some(parent.clone()),
            ..Default::default()
        };
        let child = d.add_parsed(parse("Book flights", at()), &ctx).unwrap();
        let grandchild = d
            .add_parsed(
                parse("Compare prices", at()),
                &AddContext {
                    parent_id: Some(child.clone()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            d.task(&grandchild).unwrap().project_id,
            d.task(&parent).unwrap().project_id
        );
        assert_eq!(d.descendants(&parent).len(), 2);
        assert_eq!(d.subtask_progress(&parent), (0, 2));
        d.toggle(&grandchild, at());
        assert_eq!(d.subtask_progress(&parent), (1, 2));
        // A task cannot go under its own subtask.
        assert!(!d.set_parent(&parent, Some(&grandchild)));
        d.move_task(&parent, None, None);
        assert!(d.task(&grandchild).unwrap().project_id.is_none());
        assert_eq!(d.delete_task(&parent), 3);
        assert!(d.tasks.is_empty());
    }

    #[test]
    fn a_subtask_dropped_on_a_place_comes_out_of_its_parent() {
        let mut d = AppData::default();
        let parent = add(&mut d, "Plan trip #Travel");
        let project = d.task(&parent).unwrap().project_id.clone();
        let sub = |d: &mut AppData, text: &str| {
            d.add_parsed(
                parse(text, at()),
                &AddContext {
                    parent_id: Some(parent.clone()),
                    ..Default::default()
                },
            )
            .unwrap()
        };
        // Onto its own project (no section): out of the parent, still there.
        let a = sub(&mut d, "Book flights");
        d.apply_target(&a, &Target::Section(None));
        let t = d.task(&a).unwrap();
        assert!(t.parent_id.is_none());
        assert_eq!(t.project_id, project);
        // Grouped by project, onto the same project.
        let b = sub(&mut d, "Pack");
        let grandchild = d
            .add_parsed(
                parse("Charger", at()),
                &AddContext {
                    parent_id: Some(b.clone()),
                    ..Default::default()
                },
            )
            .unwrap();
        d.apply_target(&b, &Target::Project(project.clone()));
        assert!(d.task(&b).unwrap().parent_id.is_none());
        // Its own subtasks come along.
        assert_eq!(
            d.task(&grandchild).unwrap().parent_id.as_deref(),
            Some(b.as_str())
        );
        // A date or a priority is not a place: the subtask stays under its parent.
        let c = sub(&mut d, "Visa");
        d.apply_target(&c, &Target::Priority(1));
        let t = d.task(&c).unwrap();
        assert_eq!(
            (t.priority, t.parent_id.as_deref()),
            (1, Some(parent.as_str()))
        );
    }

    #[test]
    fn ticking_gives_karma_and_unticking_takes_it_back() {
        let mut d = AppData::default();
        let id = add(&mut d, "One");
        assert!(d.toggle(&id, at()).completed);
        assert_eq!(
            d.action_logs
                .iter()
                .filter(|l| l.action_type == "completed")
                .count(),
            1
        );
        assert!(d.task(&id).unwrap().completed_at.is_some());
        assert!(!d.toggle(&id, at()).completed);
        assert_eq!(
            d.action_logs
                .iter()
                .filter(|l| l.action_type == "completed")
                .count(),
            0
        );
    }

    #[test]
    fn a_repeating_task_comes_back() {
        let mut d = AppData::default();
        let id = add(&mut d, "Water plants every 3 days");
        let got = d.toggle(&id, at());
        let next = d.task(got.next_id.as_deref().unwrap()).unwrap();
        assert_eq!(next.due_date, NaiveDate::from_ymd_opt(2026, 12, 10));
        assert!(next.is_recurring && !next.is_checked);
        assert!(!d.task(&id).unwrap().is_recurring);
        assert_eq!(d.tasks.len(), 2);
    }

    #[test]
    fn views_and_counts() {
        let mut d = AppData::default();
        add(&mut d, "inbox item");
        add(&mut d, "late 1.12.2026 #Work");
        add(&mut d, "now today #Work @deep");
        add(&mut d, "soon tomorrow");
        let done = add(&mut d, "done today");
        d.toggle(&done, at());
        let today = at().date();
        assert_eq!(d.count(&View::Inbox, today), 2);
        assert_eq!(d.count(&View::Today, today), 2);
        assert_eq!(d.count(&View::Upcoming, today), 2);
        assert_eq!(d.count(&View::Tag("deep".into()), today), 1);
        assert_eq!(d.view_tasks(&View::Today, today, true).len(), 3);
        assert_eq!(
            d.view_tasks(&View::Search("SOON".into()), today, false)
                .len(),
            1
        );
        assert_eq!(d.tags(), vec![("deep".to_string(), 1)]);

        let work = d.project_by_name("work").unwrap().id.clone();
        let groups = d.grouped(
            &View::Project(work),
            GroupBy::Date,
            SortBy::Default,
            today,
            false,
        );
        assert_eq!(
            groups.iter().map(|g| g.label.as_str()).collect::<Vec<_>>(),
            vec!["Overdue", "Today"]
        );
        assert!(groups[0].overdue);
        let groups = d.grouped(
            &View::Upcoming,
            GroupBy::Priority,
            SortBy::Name,
            today,
            false,
        );
        assert_eq!(groups.len(), 1);
    }

    #[test]
    fn sort_and_group_offer_the_same_choices() {
        let groups: Vec<&str> = GroupBy::ALL
            .iter()
            .map(|g| g.id())
            .filter(|id| *id != "none")
            .collect();
        let mut sorts: Vec<&str> = SortBy::ALL
            .iter()
            .map(|s| s.id())
            .filter(|id| *id != "default")
            .collect();
        let mut g = groups.clone();
        g.sort();
        sorts.sort();
        assert_eq!(g, sorts);
        for id in groups {
            assert_eq!(GroupBy::from_id(id).id(), id);
            assert_eq!(SortBy::from_id(id).id(), id);
        }
    }

    #[test]
    fn group_by_name_and_sort_by_project() {
        let mut d = AppData::default();
        add(&mut d, "banana #Zoo");
        add(&mut d, "apple #Art");
        add(&mut d, "avocado");
        add(&mut d, "42 things");
        let today = at().date();
        let mut tasks: Vec<&Task> = d.tasks.iter().collect();
        d.sort_tasks(&mut tasks, SortBy::Project);
        let titles: Vec<&str> = tasks.iter().map(|t| t.display_title()).collect();
        // No project first, then Art, then Zoo.
        assert_eq!(titles[2], "apple");
        assert_eq!(titles[3], "banana");
        let mut d2 = AppData::default();
        add(&mut d2, "avocado");
        add(&mut d2, "apple");
        add(&mut d2, "banana");
        add(&mut d2, "42 things");
        let groups = d2.grouped(&View::Inbox, GroupBy::Name, SortBy::Name, today, false);
        assert_eq!(
            groups.iter().map(|g| g.label.as_str()).collect::<Vec<_>>(),
            vec!["#", "A", "B"]
        );
        assert_eq!(groups[1].task_ids.len(), 2);
    }

    #[test]
    fn each_page_keeps_its_own_view_options() {
        use crate::core::model::Settings;
        let mut s = Settings {
            default_sort: "priority".into(),
            show_completed: true,
            calendar_colour: "priority".into(),
            ..Default::default()
        };
        // Pages without their own choice follow the old global ones.
        assert_eq!(s.sort_for("today"), "priority");
        assert!(s.show_completed_for("inbox"));
        assert_eq!(s.colour_for("project:x"), "priority");
        s.view_prefs_mut("today").sort = Some("name".into());
        s.view_prefs_mut("today").show_completed = Some(false);
        s.view_prefs_mut("search:abc").group_by = Some("name".into());
        assert_eq!(s.sort_for("today"), "name");
        assert!(!s.show_completed_for("today"));
        assert_eq!(s.sort_for("inbox"), "priority");
        assert_eq!(s.group_for("search:other"), "name");
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.view_prefs, s.view_prefs);
        // Settings saved before view options were per page still load.
        let old: Settings = serde_json::from_str(r#"{"showCompleted":true}"#).unwrap();
        assert!(old.show_completed_for("today"));
    }

    #[test]
    fn deleting_a_project_keeps_its_tasks() {
        let mut d = AppData::default();
        let id = add(&mut d, "Task #Temp");
        let project = d.task(&id).unwrap().project_id.clone().unwrap();
        let section = d.add_section(&project, "Doing");
        d.move_task(&id, Some(project.clone()), Some(section));
        d.delete_project(&project);
        let t = d.task(&id).unwrap();
        assert!(t.project_id.is_none() && t.section_id.is_none());
        assert!(d.sections.is_empty());
    }

    #[test]
    fn groups_keep_default_first_and_undeletable() {
        let mut d = AppData::default();
        let g = d.add_group("Personal");
        let p = d.add_project("Art", &g);
        d.delete_group(DEFAULT_GROUP);
        assert_eq!(d.groups_sorted()[0].id, DEFAULT_GROUP);
        d.delete_group(&g);
        assert_eq!(d.projects_in(DEFAULT_GROUP)[0].id, p);
    }

    #[test]
    fn early_and_default_reminders() {
        let mut d = AppData::default();
        let id = add(&mut d, "Meeting at 10:30am");
        assert!(d.reminders_due(at()).is_empty(), "10:30 is not here yet");
        d.task_mut(&id).unwrap().reminders = vec![30, 0];
        let due = d.reminders_due(at());
        assert_eq!(due.len(), 1, "30 minutes before is 10:00");
        add(&mut d, "Dated only today");
        assert_eq!(d.reminders_due(at()).len(), 1);
        d.settings.default_reminder_time = "9am".into();
        assert_eq!(d.reminders_due(at()).len(), 2);
        assert_eq!(parse_reminder("2h"), Some(120));
        assert_eq!(parse_reminder("1 day before"), Some(1440));
        assert_eq!(parse_reminder("soon"), None);
        assert_eq!(describe_reminder(120), "2 hours before");
        assert_eq!(describe_reminder(1), "1 minute before");
    }

    #[test]
    fn tasks_done_early_skip_their_reminders() {
        let mut d = AppData::default();
        let id = add(&mut d, "Meeting at 10:30am");
        let later = at() + Duration::hours(2);
        assert_eq!(d.reminder_times(at(), later).len(), 1);
        assert!(d.reminding().contains(&id));
        d.task_mut(&id).unwrap().is_checked = true;
        assert!(
            d.reminder_times(at(), later).is_empty(),
            "done before 10:30"
        );
        assert!(
            !d.reminding().contains(&id),
            "handed-over ones are taken back"
        );
        d.settings.skip_done_reminders = false;
        assert_eq!(
            d.reminder_times(at(), later).len(),
            1,
            "Settings want it anyway"
        );
        assert!(d.reminding().contains(&id));
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert!(
            old.skip_done_reminders,
            "on for data from before the setting"
        );
    }

    #[test]
    fn timed_tasks_come_due() {
        let mut d = AppData::default();
        add(&mut d, "Call at 9:30am");
        add(&mut d, "Later at 11am");
        assert_eq!(d.due_now(at()).len(), 1);
    }
}
