//! The rest of the desktop app for the phone and Mac apps: every record
//! as JSON (the screens read the whole data once per change and edit
//! records by patching them), views with any grouping and sorting, undo,
//! statistics, karma, focus, import and export, templates, the mind map
//! and attachments. Rules that matter for every Dolisty (repeats, karma,
//! sync stamps, the data format) stay here in Rust.

use super::*;
use dolisty::core::model::{FocusSession, NodeLayout};
use dolisty::core::ops::Target;
use dolisty::core::{filter, ics, import, mindmap, outline, stats};
use serde_json::Value;

/// A headed part of a list, with what dropping a task on it changes.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Column {
    pub key: String,
    pub title: String,
    pub overdue: bool,
    /// `date:2026-12-24`, `date:` (no date), `project:<id>`, `project:`
    /// (Inbox), `section:<id>`, `section:`, `priority:2`, or empty.
    pub target: String,
    pub tasks: Vec<TaskRow>,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct AchievementInfo {
    pub id: String,
    pub title: String,
    pub description: String,
    pub value: u32,
    pub target: u32,
    pub unlocked: bool,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct DayCount {
    /// `YYYY-MM-DD`.
    pub day: String,
    pub count: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct NameCount {
    pub name: String,
    pub count: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct StatsInfo {
    pub per_day: Vec<DayCount>,
    pub focus_per_day: Vec<DayCount>,
    pub per_project: Vec<NameCount>,
    pub completed: u32,
    /// Closed as "won't do"; not counted in `completed`.
    pub cancelled: u32,
    pub created: u32,
    pub on_time: u32,
    pub with_due: u32,
    pub open: u32,
    pub overdue: u32,
    pub focus_minutes: u32,
    /// 0 = Sunday; `None` before anything is done.
    pub best_weekday: Option<u32>,
    pub week: u32,
    pub daily_goal: u32,
    pub weekly_goal: u32,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct UndoInfo {
    pub can_undo: bool,
    pub can_redo: bool,
}

fn target_string(t: &Target) -> String {
    match t {
        Target::Nothing => String::new(),
        Target::Date(d) => format!(
            "date:{}",
            d.map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        ),
        Target::Project(p) => format!("project:{}", p.clone().unwrap_or_default()),
        Target::Section(s) => format!("section:{}", s.clone().unwrap_or_default()),
        Target::Priority(p) => format!("priority:{p}"),
    }
}

fn target_of(s: &str) -> Option<Target> {
    let (kind, rest) = s.split_once(':')?;
    let some = |r: &str| (!r.is_empty()).then(|| r.to_string());
    Some(match kind {
        "date" => Target::Date(parse_day(rest)),
        "project" => Target::Project(some(rest)),
        "section" => Target::Section(some(rest)),
        "priority" => Target::Priority(rest.parse().ok()?),
        _ => return None,
    })
}

/// Edit one record of a list of records by its `id`.
fn patch_in<T: serde::Serialize + serde::de::DeserializeOwned>(
    list: &mut [T],
    id: &str,
    patch: &Value,
) -> bool {
    for item in list.iter_mut() {
        let Ok(mut v) = serde_json::to_value(&*item) else {
            continue;
        };
        if v.get("id").and_then(Value::as_str) != Some(id) {
            continue;
        }
        if let (Some(obj), Some(p)) = (v.as_object_mut(), patch.as_object()) {
            for (k, x) in p {
                if k != "id" {
                    obj.insert(k.clone(), x.clone());
                }
            }
        }
        return match serde_json::from_value(v) {
            Ok(new) => {
                *item = new;
                true
            }
            Err(_) => false,
        };
    }
    false
}

fn create_in<T: serde::Serialize + serde::de::DeserializeOwned>(
    list: &mut Vec<T>,
    json: &Value,
) -> Option<String> {
    let mut v = json.clone();
    let obj = v.as_object_mut()?;
    let id = match obj.get("id").and_then(Value::as_str) {
        Some(id) if !id.is_empty() => id.to_string(),
        _ => dolisty::core::model::new_id(),
    };
    obj.insert("id".into(), Value::String(id.clone()));
    let now = chrono::Utc::now().to_rfc3339();
    for key in ["createdDate", "updatedAt"] {
        obj.entry(key).or_insert(Value::String(now.clone()));
    }
    let item: T = serde_json::from_value(v).ok()?;
    list.push(item);
    Some(id)
}

/// An attached file as a task shows it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct AttachmentState {
    pub here: bool,
    /// 0 to 1 while it is on its way.
    pub progress: Option<f32>,
    /// "Uploading 40%", "Not on this device yet" and the like.
    pub label: Option<String>,
}

impl State {
    /// With cloud sync on, a new file's progress shows at once.
    fn show_upload(&self, stored: &str) {
        if self.cloud.is_some() {
            let total = self.files.size(stored).unwrap_or(0);
            self.files.set(
                stored,
                dolisty::core::files::Transfer::Sending { done: 0, total },
            );
        }
    }

    pub(crate) fn checkpoint(&mut self, label: &str) {
        self.history.checkpoint(label, &self.data);
    }

    fn columns(
        &self,
        list_id: &str,
        group: GroupBy,
        sort: SortBy,
        show_completed: bool,
        with_empty: bool,
    ) -> Vec<Column> {
        let today = ops::today();
        if list_id == "logbook" {
            return self
                .logbook(today)
                .into_iter()
                .map(|s| Column {
                    key: s.title.clone(),
                    title: s.title,
                    overdue: false,
                    target: String::new(),
                    tasks: s.tasks,
                })
                .collect();
        }
        let Some(view) = view_of(list_id) else {
            return Vec::new();
        };
        let list_project = match &view {
            View::Project(id) => Some(id.clone()),
            _ => None,
        };
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for g in self.data.grouped(&view, group, sort, today, show_completed) {
            let mut rows = Vec::new();
            for id in &g.task_ids {
                if let Some(t) = self.data.task(id) {
                    self.rows_with_children(
                        t,
                        0,
                        list_project.as_deref(),
                        today,
                        show_completed,
                        &mut rows,
                        &mut seen,
                    );
                }
            }
            if rows.is_empty() && !with_empty {
                continue;
            }
            out.push(Column {
                key: g.key,
                title: g.label,
                overdue: g.overdue,
                target: target_string(&g.target),
                tasks: rows,
            });
        }
        out
    }
}

#[uniffi::export]
impl Dolisty {
    // -- Every record -----------------------------------------------------------

    /// The whole data as Dolisty's JSON (the same as data.json).
    pub fn data_json(&self) -> String {
        serde_json::to_string(&self.lock().data).unwrap_or_default()
    }

    /// Add a record: `kind` is task, project, group, section, filter,
    /// habit, focus or template; `json` its fields (camelCase, as in
    /// data.json; missing ones take their defaults). Returns its id.
    pub fn create_record(&self, kind: String, json: String, label: String) -> Option<String> {
        let value: Value = serde_json::from_str(&json).ok()?;
        let mut s = self.lock();
        s.checkpoint(&label);
        let d = &mut s.data;
        let id = match kind.as_str() {
            "task" => create_in(&mut d.tasks, &value),
            "project" => create_in(&mut d.projects, &value),
            "group" => create_in(&mut d.project_groups, &value),
            "section" => create_in(&mut d.sections, &value),
            "filter" => create_in(&mut d.filters, &value),
            "habit" => create_in(&mut d.habits, &value),
            "focus" => create_in(&mut d.focus_sessions, &value),
            "template" => create_in(&mut d.templates, &value),
            _ => None,
        };
        if id.is_some() {
            if kind == "task" {
                let task = id.as_deref().and_then(|i| s.data.task(i)).cloned();
                s.data.log("created", task.as_ref(), "");
            }
            s.commit();
        } else {
            s.history.discard();
        }
        id
    }

    /// Change some fields of a record (see [`Dolisty::create_record`]).
    pub fn patch_record(&self, kind: String, id: String, json: String, label: String) -> bool {
        let Ok(patch) = serde_json::from_str::<Value>(&json) else {
            return false;
        };
        let mut s = self.lock();
        s.checkpoint(&label);
        let d = &mut s.data;
        let ok = match kind.as_str() {
            "task" => patch_in(&mut d.tasks, &id, &patch),
            "project" => patch_in(&mut d.projects, &id, &patch),
            "group" => patch_in(&mut d.project_groups, &id, &patch),
            "section" => patch_in(&mut d.sections, &id, &patch),
            "filter" => patch_in(&mut d.filters, &id, &patch),
            "habit" => patch_in(&mut d.habits, &id, &patch),
            "focus" => patch_in(&mut d.focus_sessions, &id, &patch),
            "template" => patch_in(&mut d.templates, &id, &patch),
            _ => false,
        };
        if ok {
            s.commit();
        } else {
            s.history.discard();
        }
        ok
    }

    /// Delete a record, as the desktop does: a project's tasks go to the
    /// Inbox, a section's tasks stay in the project, a group's projects
    /// move to the default group.
    pub fn delete_record(&self, kind: String, id: String, label: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(&label);
        let d = &mut s.data;
        let before = serde_json::to_string(&*d).map(|x| x.len()).unwrap_or(0);
        match kind.as_str() {
            "task" => {
                d.delete_task(&id);
            }
            "project" => d.delete_project(&id),
            "group" => d.delete_group(&id),
            "section" => d.delete_section(&id),
            "filter" => d.filters.retain(|x| x.id != id),
            "habit" => d.habits.retain(|x| x.id != id),
            "focus" => d.focus_sessions.retain(|x| x.id != id),
            "template" => d.templates.retain(|x| x.id != id),
            _ => {}
        }
        let changed = serde_json::to_string(&s.data).map(|x| x.len()).unwrap_or(0) != before;
        if changed {
            s.commit();
        } else {
            s.history.discard();
        }
        changed
    }

    /// Change some settings (camelCase keys of `settings` in data.json).
    /// Sync and cloud settings are left alone: they have their own calls.
    pub fn patch_settings(&self, json: String) -> bool {
        let Ok(Value::Object(patch)) = serde_json::from_str::<Value>(&json) else {
            return false;
        };
        let mut s = self.lock();
        let Ok(mut v) = serde_json::to_value(&s.data.settings) else {
            return false;
        };
        if let Some(obj) = v.as_object_mut() {
            for (k, x) in patch {
                if k != "sync" && k != "cloud" {
                    obj.insert(k, x);
                }
            }
        }
        match serde_json::from_value(v) {
            Ok(settings) => {
                s.data.settings = settings;
                s.commit();
                true
            }
            Err(_) => false,
        }
    }

    // -- Views ------------------------------------------------------------------

    /// A list grouped by `group` (none, date, project, section, priority)
    /// and sorted by `sort` (default, date, priority, name). `with_empty`
    /// keeps empty groups, such as a project's empty sections on a board.
    pub fn columns(
        &self,
        list_id: String,
        group: String,
        sort: String,
        show_completed: bool,
        with_empty: bool,
    ) -> Vec<Column> {
        let mut s = self.lock();
        // `query:@work & @home`: an unsaved filter, such as several tags
        // at once. It is added for the moment of reading and taken out.
        let mut out = if let Some(query) = list_id.strip_prefix("query:") {
            s.data.filters.push(dolisty::core::model::SavedFilter {
                id: "__query".into(),
                query: query.to_string(),
                ..Default::default()
            });
            let out = s.columns(
                "filter:__query",
                GroupBy::from_id(&group),
                SortBy::from_id(&sort),
                show_completed,
                with_empty,
            );
            s.data.filters.retain(|f| f.id != "__query");
            out
        } else {
            s.columns(
                &list_id,
                GroupBy::from_id(&group),
                SortBy::from_id(&sort),
                show_completed,
                with_empty,
            )
        };
        drop(s);
        // Every priority is a column on a board, so tasks can be dropped on an empty one.
        if with_empty && group == "priority" {
            for pr in 1..=4u8 {
                let target = format!("priority:{pr}");
                if !out.iter().any(|c| c.target == target) {
                    let title = if pr == 4 {
                        text("No priority").to_string()
                    } else {
                        tf!("Priority {n}", n = pr)
                    };
                    out.push(Column {
                        key: pr.to_string(),
                        title,
                        overdue: false,
                        target,
                        tasks: Vec::new(),
                    });
                }
            }
            out.sort_by(|a, b| a.target.cmp(&b.target));
        }
        // A project's sections without tasks are columns too on a board.
        if with_empty && group == "section" {
            if let Some(View::Project(pid)) = view_of(&list_id) {
                let s = self.lock();
                for sec in s.data.sections_of(&pid) {
                    if !out
                        .iter()
                        .any(|c| c.target == format!("section:{}", sec.id))
                    {
                        out.push(Column {
                            key: format!("s{}", sec.sort_order),
                            title: sec.name.clone(),
                            overdue: false,
                            target: format!("section:{}", sec.id),
                            tasks: Vec::new(),
                        });
                    }
                }
                let order: Vec<String> = s
                    .data
                    .sections_of(&pid)
                    .iter()
                    .map(|x| format!("section:{}", x.id))
                    .collect();
                out.sort_by_key(|c| {
                    order
                        .iter()
                        .position(|o| *o == c.target)
                        .map(|p| p + 1)
                        .unwrap_or(0)
                });
            }
        }
        out
    }

    /// Drop a task on a column (see [`Column::target`]).
    pub fn drop_on(&self, id: String, target: String) -> bool {
        let Some(t) = target_of(&target) else {
            return false;
        };
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        s.checkpoint(text("Move task"));
        s.data.apply_target(&id, &t);
        s.commit();
        true
    }

    /// Move a task to a project (or the Inbox) and section.
    pub fn move_to(
        &self,
        id: String,
        project_id: Option<String>,
        section_id: Option<String>,
    ) -> bool {
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        s.checkpoint(text("Move task"));
        s.data.move_task(&id, project_id, section_id);
        s.commit();
        true
    }

    /// Put a task under another one (`None`: back to the top level).
    pub fn set_parent(&self, id: String, parent_id: Option<String>) -> bool {
        let mut s = self.lock();
        s.checkpoint(text("Move task"));
        let ok = s.data.set_parent(&id, parent_id.as_deref());
        if ok {
            s.commit();
        } else {
            s.history.discard();
        }
        ok
    }

    /// Put `id` just before `before_id` (or last with `None`) among its
    /// siblings in the manual order.
    pub fn reorder(&self, id: String, before_id: Option<String>) -> bool {
        let mut s = self.lock();
        let Some(t) = s.data.task(&id).cloned() else {
            return false;
        };
        let mut siblings: Vec<(String, f64)> = s
            .data
            .tasks
            .iter()
            .filter(|x| {
                x.id != id
                    && x.parent_id == t.parent_id
                    && x.project_id == t.project_id
                    && x.section_id == t.section_id
            })
            .map(|x| (x.id.clone(), x.kanban_order))
            .collect();
        siblings.sort_by(|a, b| a.1.total_cmp(&b.1));
        let at = before_id
            .as_ref()
            .and_then(|b| siblings.iter().position(|x| &x.0 == b))
            .unwrap_or(siblings.len());
        siblings.insert(at, (id.clone(), 0.0));
        s.checkpoint(text("Move task"));
        for (i, (sid, _)) in siblings.iter().enumerate() {
            if let Some(x) = s.data.task_mut(sid) {
                x.kanban_order = i as f64;
            }
        }
        s.commit();
        true
    }

    /// One change to many tasks, undone as one: `complete`, `cancel`
    /// (won't do), `delete`,
    /// `someday`, `priority:N`, or a drop target (`project:<id>`,
    /// `section:<id>`, `date:YYYY-MM-DD`), or `move:<project>/<section>`.
    /// Returns how many changed.
    pub fn bulk(&self, ids: Vec<String>, action: String) -> u32 {
        let mut s = self.lock();
        let label = match action.as_str() {
            "complete" => text("Complete task").to_string(),
            "cancel" => text("Won't do").to_string(),
            "delete" => text("Delete the selected tasks").to_string(),
            "someday" => text("Move to Someday").to_string(),
            a if a.starts_with("priority:") => text("Priority").to_string(),
            _ => text("Move task").to_string(),
        };
        s.checkpoint(&label);
        let now = ops::now();
        let today = ops::today();
        let mut n = 0u32;
        for id in &ids {
            let Some(t) = s.data.task(id) else { continue };
            let checked = t.is_checked;
            match action.as_str() {
                "complete" => {
                    if !checked {
                        s.data.toggle(id, now);
                        n += 1;
                    }
                }
                "cancel" => {
                    if !checked {
                        s.data.cancel(id, now);
                        n += 1;
                    }
                }
                "delete" => n += (s.data.delete_task(id) > 0) as u32,
                "someday" => {
                    s.data.edit(id, "someday", |t| {
                        t.someday = true;
                        t.due_date = None;
                        t.due_time = None;
                    });
                    n += 1;
                }
                a => {
                    if let Some(rest) = a.strip_prefix("move:") {
                        // move:<project>/<section>, either may be empty.
                        let (p, sec) = rest.split_once('/').unwrap_or((rest, ""));
                        let p = (!p.is_empty()).then(|| p.to_string());
                        let sec = (!sec.is_empty()).then(|| sec.to_string());
                        s.data.move_task(id, p, sec);
                        n += 1;
                    } else if let Some(p) = a
                        .strip_prefix("priority:")
                        .and_then(|p| p.parse::<u8>().ok())
                    {
                        s.data.edit(id, "priority", |t| t.priority = p.clamp(1, 4));
                        n += 1;
                    } else if let Some(target) = target_of(a) {
                        s.data.apply_target(id, &target);
                        n += 1;
                    }
                }
            }
        }
        if n > 0 {
            if action == "complete" {
                karma::unlock_new(&mut s.data, today);
            }
            s.commit();
        } else {
            s.history.discard();
        }
        n
    }

    /// Add a comment to a task.
    pub fn add_comment(&self, id: String, text_: String, author: String) -> bool {
        let body = text_.trim().to_string();
        if body.is_empty() {
            return false;
        }
        let mine = self.lock().data.settings.your_name.trim().to_string();
        let author = if mine.is_empty() { author } else { mine };
        self.edit(&id, "comments", |t| {
            t.comments.push(dolisty::core::model::Comment {
                text: body,
                author,
                ..Default::default()
            })
        })
    }

    pub fn delete_comment(&self, id: String, comment_id: String) -> bool {
        self.edit(&id, "comments", |t| {
            t.comments.retain(|c| c.id != comment_id)
        })
    }

    /// Rename a tag on every task (merging when the new name is taken).
    pub fn rename_tag(&self, old: String, new: String) -> bool {
        let new = new.trim().trim_start_matches('@').replace(' ', "-");
        if new.is_empty() || new == old {
            return false;
        }
        let mut s = self.lock();
        s.checkpoint(&text("Rename tag"));
        let mut changed = false;
        for t in &mut s.data.tasks {
            if let Some(i) = t.tags.iter().position(|x| *x == old) {
                if t.tags.contains(&new) {
                    t.tags.remove(i);
                } else {
                    t.tags[i] = new.clone();
                }
                changed = true;
            }
        }
        if changed {
            s.commit();
        } else {
            s.history.discard();
        }
        changed
    }

    /// Take a tag off every task.
    pub fn delete_tag(&self, tag: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(&text("Delete tag"));
        let mut changed = false;
        for t in &mut s.data.tasks {
            let before = t.tags.len();
            t.tags.retain(|x| *x != tag);
            changed |= t.tags.len() != before;
        }
        if changed {
            s.commit();
        } else {
            s.history.discard();
        }
        changed
    }

    /// Every tag with its count of open tasks.
    pub fn tag_counts(&self) -> Vec<NameCount> {
        self.lock()
            .data
            .tags()
            .into_iter()
            .map(|(name, n)| NameCount {
                name,
                count: n as u32,
            })
            .collect()
    }

    /// An error for a saved filter's query, or `None` when it reads.
    pub fn check_query(&self, query: String) -> Option<String> {
        filter::parse(&query, ops::today()).err()
    }

    pub fn set_duration(&self, id: String, minutes: Option<u32>) -> bool {
        self.edit(&id, "duration", |t| t.duration = minutes.filter(|m| *m > 0))
    }

    /// "1h 30m", "45m", "2h": `None` when not understood.
    pub fn parse_duration(&self, text: String) -> Option<u32> {
        parser::parse(&format!("x for {text}"), ops::now()).duration
    }

    // -- Undo -------------------------------------------------------------------

    pub fn undo_info(&self) -> UndoInfo {
        let s = self.lock();
        UndoInfo {
            can_undo: s.history.can_undo(),
            can_redo: s.history.can_redo(),
        }
    }

    /// Returns what was undone.
    pub fn undo(&self) -> Option<String> {
        let mut s = self.lock();
        let st = &mut *s;
        let label = st.history.undo(&mut st.data)?;
        st.commit();
        Some(label)
    }

    pub fn redo(&self) -> Option<String> {
        let mut s = self.lock();
        let st = &mut *s;
        let label = st.history.redo(&mut st.data)?;
        st.commit();
        Some(label)
    }

    // -- Karma, focus, statistics -----------------------------------------------

    pub fn achievements(&self) -> Vec<AchievementInfo> {
        let s = self.lock();
        karma::progress(&s.data, ops::today())
            .into_iter()
            .map(|(a, value, unlocked)| AchievementInfo {
                id: a.id.into(),
                title: text(a.title).into(),
                description: text(a.description).into(),
                value: value.min(a.target),
                target: a.target,
                unlocked,
            })
            .collect()
    }

    /// Statistics over the last `days` days.
    pub fn stats(&self, days: u32) -> StatsInfo {
        let s = self.lock();
        let today = ops::today();
        let st = stats::stats(&s.data, today, days.clamp(1, 366) as i64);
        let k = karma::karma(&s.data, today);
        let days = |v: Vec<(NaiveDate, u32)>| {
            v.into_iter()
                .map(|(d, c)| DayCount {
                    day: d.format("%Y-%m-%d").to_string(),
                    count: c,
                })
                .collect()
        };
        StatsInfo {
            per_day: days(st.per_day),
            focus_per_day: days(st.focus_per_day),
            per_project: st
                .per_project
                .into_iter()
                .map(|(n, c)| NameCount { name: n, count: c })
                .collect(),
            completed: st.completed,
            cancelled: st.cancelled,
            created: st.created,
            on_time: st.on_time.0,
            with_due: st.on_time.1,
            open: st.open,
            overdue: st.overdue,
            focus_minutes: st.focus_minutes,
            best_weekday: st.best_weekday,
            week: k.week,
            daily_goal: karma::DAILY_GOAL,
            weekly_goal: karma::WEEKLY_GOAL,
        }
    }

    /// How long a focus period (or, with `work` off, a break) lasts, for the
    /// timer's notification, which runs without the screens.
    pub fn focus_length(&self, work: bool) -> u32 {
        let s = self.lock();
        let st = &s.data.settings;
        if work {
            st.focus_minutes
        } else {
            st.break_minutes
        }
        .max(1)
    }

    /// A finished focus period on `task_id` (or none): it earns karma and
    /// counts in the statistics.
    pub fn add_focus(&self, task_id: Option<String>, minutes: u32) {
        let mut s = self.lock();
        let name = task_id
            .as_deref()
            .and_then(|id| s.data.task(id))
            .map(|t| t.display_title().to_string())
            .unwrap_or_default();
        s.checkpoint(text("Focus"));
        s.data.focus_sessions.push(FocusSession {
            id: dolisty::core::model::new_id(),
            task_id,
            task_name: name,
            started_at: chrono::Utc::now() - chrono::Duration::minutes(minutes as i64),
            minutes,
            ..FocusSession::default()
        });
        karma::unlock_new(&mut s.data, ops::today());
        s.commit();
    }

    /// Tick a habit done (or not) on a day (`YYYY-MM-DD`).
    pub fn toggle_habit(&self, id: String, day: String) -> bool {
        let Some(day) = parse_day(&day) else {
            return false;
        };
        let mut s = self.lock();
        s.checkpoint(text("Tick habit"));
        let Some(h) = s.data.habits.iter_mut().find(|h| h.id == id) else {
            s.history.discard();
            return false;
        };
        h.toggle(day);
        s.commit();
        true
    }

    pub fn habit_streak(&self, id: String) -> u32 {
        let s = self.lock();
        s.data
            .habits
            .iter()
            .find(|h| h.id == id)
            .map(|h| h.streak(ops::today()))
            .unwrap_or(0)
    }

    // -- Import, export, templates ----------------------------------------------

    /// Bring in a file: Todoist or TickTick CSV, any CSV with a title
    /// column, .ics, a .txt or .md list, or a Dolisty/2DoListy backup.
    /// Returns what happened, to show.
    pub fn import_file(&self, name: String, text_: String) -> String {
        if name.to_lowercase().ends_with(".json") || text_.trim_start().starts_with('{') {
            let mut s = self.lock();
            s.checkpoint(text("Import"));
            return match dolisty::core::store::import_json(&mut s.data, &text_) {
                Ok(got) => {
                    s.commit();
                    tf!(
                        "Imported {added} new and {updated} updated tasks, {projects} new projects.",
                        added = got.tasks_added,
                        updated = got.tasks_updated,
                        projects = got.projects
                    )
                }
                Err(e) => {
                    s.history.discard();
                    e
                }
            };
        }
        match import::read(&name, &text_, ops::now()) {
            Ok(batch) => {
                let mut s = self.lock();
                s.checkpoint(text("Import"));
                let got = import::apply(&mut s.data, batch);
                s.commit();
                tf!(
                    "Imported {tasks} tasks, {projects} projects and {sections} sections.",
                    tasks = got.tasks,
                    projects = got.projects,
                    sections = got.sections
                )
            }
            Err(e) => e,
        }
    }

    /// Several pasted lines (a dashed or indented list) as tasks with
    /// subtasks, where quick add was. Returns how many were added.
    pub fn add_pasted(&self, text_: String, list_id: String, parent_id: Option<String>) -> u32 {
        let mut ctx = AddContext {
            parent_id,
            ..AddContext::default()
        };
        match view_of(&list_id) {
            Some(View::Project(id)) => ctx.project_id = Some(id),
            Some(View::Today) => ctx.due_date = Some(ops::today()),
            Some(View::Tag(tag)) => ctx.tag = Some(tag),
            _ => {}
        }
        let mut s = self.lock();
        s.checkpoint(text("Add pasted tasks"));
        let n = outline::add(&mut s.data, &text_, &ctx, ops::now());
        if n > 0 {
            s.commit();
        } else {
            s.history.discard();
        }
        n as u32
    }

    /// Whether text looks like a list to add as several tasks.
    pub fn is_outline(&self, text_: String) -> bool {
        text_.trim().lines().count() > 1 && outline::is_outline(&text_)
    }

    /// `csv` (imports back into Dolisty), `outline` (open tasks as a
    /// dashed list) or `ics` (tasks with dates, for calendar apps).
    pub fn export_as(&self, format: String) -> String {
        let s = self.lock();
        match format.as_str() {
            "csv" => dolisty::core::store::export_csv(&s.data),
            "outline" => outline::export(&s.data, false),
            "ics" => ics::export(&s.data),
            _ => dolisty::core::store::export_json(&s.data),
        }
    }

    /// Save a task (and its subtasks) or a project as a template.
    pub fn save_template(&self, kind: String, id: String) -> Option<String> {
        let mut s = self.lock();
        let mut tpl = if kind == "project" {
            s.data.template_of_project(&id)?
        } else {
            s.data.template_of_task(&id)?
        };
        s.checkpoint(text("Save template"));
        tpl.id = dolisty::core::model::new_id();
        let tid = tpl.id.clone();
        s.data.templates.push(tpl);
        s.commit();
        Some(tid)
    }

    /// Make a template's tasks, starting `start` (`YYYY-MM-DD`). A task
    /// template lands in `project_id`. Returns the first new task, or the
    /// new project as `project:<id>`.
    pub fn use_template(
        &self,
        id: String,
        start: String,
        project_id: Option<String>,
    ) -> Option<String> {
        let start = parse_day(&start).unwrap_or_else(ops::today);
        let mut s = self.lock();
        s.checkpoint(text("Use template"));
        let (project, made) = s.data.use_template(&id, start, project_id);
        if project.is_none() && made.is_empty() {
            s.history.discard();
            return None;
        }
        s.commit();
        project
            .map(|p| format!("project:{p}"))
            .or_else(|| made.first().cloned())
    }

    // -- Mind map and attachments -----------------------------------------------

    /// The task's mind map as JSON (`nodes`, `connections`), in line with
    /// its title and subtasks.
    pub fn mind_map(&self, id: String) -> Option<String> {
        let s = self.lock();
        let t = s.data.task(&id)?;
        let subs: Vec<(String, String)> = s
            .data
            .children(&id)
            .iter()
            .map(|c| (c.id.clone(), c.display_title().to_string()))
            .collect();
        let layout = mindmap::sync(t.node_layout.clone(), t.display_title(), &subs);
        serde_json::to_string(&layout).ok()
    }

    pub fn set_mind_map(&self, id: String, json: String) -> bool {
        let Ok(layout) = serde_json::from_str::<NodeLayout>(&json) else {
            return false;
        };
        let mut s = self.lock();
        if s.data.task(&id).is_none() {
            return false;
        }
        s.checkpoint(text("Edit mind map"));
        // A node's title edited on the map renames its subtask.
        for n in &layout.nodes {
            if let Some(sub) = &n.sub_task_id {
                if let Some(t) = s.data.task_mut(sub) {
                    if !n.title.trim().is_empty() && t.display_title() != n.title {
                        t.title = if t.is_note() {
                            format!("!{}", n.title)
                        } else {
                            n.title.clone()
                        };
                    }
                }
            }
        }
        if let Some(t) = s.data.task_mut(&id) {
            t.node_layout = Some(layout);
        }
        s.commit();
        true
    }

    /// Copy a file into the attachments folder and add it to the task.
    /// Returns the stored name.
    pub fn attach(&self, id: String, path: String) -> Option<String> {
        let mut s = self.lock();
        s.data.task(&id)?;
        let stored = s.store.attach(std::path::Path::new(&path)).ok()?;
        s.checkpoint(text("Edit task"));
        s.show_upload(&stored);
        let name = stored.clone();
        s.data
            .edit(&id, "attachments", |t| t.attachments.push(name));
        s.commit();
        Some(stored)
    }

    pub fn attach_bytes(&self, id: String, name: String, bytes: Vec<u8>) -> Option<String> {
        let mut s = self.lock();
        s.data.task(&id)?;
        let stored = s.store.attach_bytes(&name, &bytes).ok()?;
        s.checkpoint(text("Edit task"));
        s.show_upload(&stored);
        let n = stored.clone();
        s.data.edit(&id, "attachments", |t| t.attachments.push(n));
        s.commit();
        Some(stored)
    }

    /// Where a stored attachment is on disk.
    pub fn attachment_path(&self, stored: String) -> String {
        self.lock()
            .store
            .attachment_path(&stored)
            .to_string_lossy()
            .into_owned()
    }

    /// Whether an attached file is on this device, and how far it is on
    /// its way to or from the others.
    pub fn attachment_state(&self, stored: String) -> AttachmentState {
        let s = self.lock();
        AttachmentState {
            here: s.files.has(&stored),
            progress: s.files.transfer(&stored).and_then(|t| t.fraction()),
            label: s.files.label(&stored),
        }
    }

    /// Fetch a file that is not here yet. Returns what to tell the person.
    pub fn fetch_attachment(&self, stored: String) -> String {
        let s = self.lock();
        s.files
            .explain_missing(&stored, s.cloud.is_some(), s.sync.is_some())
    }

    pub fn detach(&self, id: String, stored: String) -> bool {
        let mut s = self.lock();
        s.checkpoint(text("Edit task"));
        let ok = s
            .data
            .task(&id)
            .is_some_and(|t| t.attachments.contains(&stored));
        if !ok {
            s.history.discard();
            return false;
        }
        s.data.edit(&id, "attachments", |t| {
            t.attachments.retain(|a| a != &stored)
        });
        let still_used = s.data.tasks.iter().any(|t| t.attachments.contains(&stored));
        if !still_used {
            s.store.remove_attachment(&stored);
        }
        s.commit();
        true
    }

    /// The text the core shows for `key` in the current language (any
    /// text of the shared catalogs).
    pub fn translate(&self, key: String) -> String {
        dolisty::i18n::t_dyn(&key)
    }

    /// A plural text by its English forms, with `{n}` filled in:
    /// translate_n("Done. {n} task planned.", "Done. {n} tasks planned.", 3).
    pub fn translate_n(&self, one: String, other: String, n: i64) -> String {
        dolisty::i18n::plural(intern(one), intern(other), n, &[])
    }

    /// The 20-colour palette projects are coloured from.
    pub fn palette(&self) -> Vec<String> {
        dolisty::core::model::PROJECT_COLOURS
            .iter()
            .map(|c| c.to_string())
            .collect()
    }

    /// Events of a calendar file (.ics), for the calendar view: JSON list
    /// of `{title, start, end, allDay, location}`.
    pub fn calendar_events(&self, text_: String, source: String) -> String {
        let parsed = ics::parse(&text_, &source);
        serde_json::to_string(&parsed.events).unwrap_or_else(|_| "[]".into())
    }
}

/// The plural lookup wants texts that live for the whole run; the few the
/// screens ask for are kept once each.
fn intern(s: String) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static KEPT: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut kept = KEPT
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(found) = kept.get(s.as_str()) {
        return found;
    }
    let leaked: &'static str = Box::leak(s.into_boxed_str());
    kept.insert(leaked);
    leaked
}

#[uniffi::export]
impl Dolisty {
    /// Settings → Delete all data, as on the desktop: every task, project,
    /// habit, attachment and all karma go; the settings stay, except that
    /// sync stops so paired devices cannot send the tasks straight back.
    /// Cannot be undone.
    pub fn clear_all(&self) {
        let mut s = self.lock();
        s.read_again();
        if s.store.unreadable() {
            s.note = Some(text(dolisty::core::store::UNREADABLE_NOTE).into());
            return;
        }
        s.sync = None;
        s.cloud = None;
        let mut settings = s.data.settings.clone();
        settings.sync.enabled = false;
        settings.cloud.enabled = false;
        s.store.remove_all_attachments();
        s.data = AppData {
            settings,
            ..AppData::default()
        };
        s.history = History::default();
        s.assistant_refs.clear();
        // Saved first: saving keeps a copy of what was there before.
        s.commit();
        s.store.remove_good_copies();
    }
}
