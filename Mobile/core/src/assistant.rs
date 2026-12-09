//! The Ollama assistant's side in Dolisty for the Apple apps: what the
//! model is told, and the lines of its answers the user can apply (new
//! tasks with "+ ", and changes such as "/done t3"). The same protocol as
//! the desktop's assistant pane (Native/src/ui/assistant_changes.rs).

use super::*;

const TASKS_SHARED: usize = 150;

const BRIEF: &str = "\
You can also change the user's existing tasks. Each task below has a reference such as t3. \
Write each change on its own line, exactly in one of these forms, and the user applies it \
with one click:\n\
/done t3 t7          (mark tasks as completed)\n\
/delete t9           (delete tasks)\n\
/priority t2 p1      (p1 is the highest, p4 the lowest)\n\
/due t4 tomorrow 9am (any date words; \"none\" takes the date off)\n\
/move t5 #\"Project Name\"  (or Inbox)\n\
/rename t6 New title\n\
Several references can share one line. Only use references from the list. Write the lines \
instead of telling the user that you cannot change tasks, and do not claim a change is made \
before the user applies it.\n";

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

#[derive(Clone, Debug, PartialEq)]
enum Op {
    Done,
    Delete,
    Priority(u8),
    Due(Option<(NaiveDate, Option<String>)>),
    Move(Option<String>),
    Rename(String),
}

#[derive(Clone, Debug, PartialEq)]
enum Proposal {
    Add(String),
    Change(Vec<String>, Op),
}

fn as_ref(word: &str) -> Option<String> {
    let w = word
        .trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '`' | '[' | ']' | '(' | ')'))
        .to_ascii_lowercase();
    let digits = w.strip_prefix('t')?;
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(w)
}

fn proposal(line: &str, now: chrono::NaiveDateTime) -> Option<Proposal> {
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
        "priority" | "prio" => Op::Priority(
            arg.trim_start_matches(['p', 'P']).trim().parse::<u8>().ok().filter(|n| (1..=4).contains(n))?,
        ),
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

impl State {
    fn assistant_ref(&mut self, id: &str) -> String {
        let at = match self.assistant_refs.iter().position(|r| r == id) {
            Some(at) => at,
            None => {
                self.assistant_refs.push(id.to_string());
                self.assistant_refs.len() - 1
            }
        };
        format!("t{}", at + 1)
    }

    fn assistant_task(&self, r: &str) -> Option<String> {
        let n: usize = r.strip_prefix('t')?.parse().ok()?;
        let id = self.assistant_refs.get(n.checked_sub(1)?)?;
        self.data.task(id).map(|_| id.clone())
    }

    fn describe(&self, p: &Proposal) -> Result<String, String> {
        let (refs, op) = match p {
            Proposal::Add(text) => return Ok(text.clone()),
            Proposal::Change(refs, op) => (refs, op),
        };
        let mut titles = Vec::new();
        for r in refs {
            match self.assistant_task(r) {
                Some(id) => titles.push(self.data.task(&id).map(|t| t.display_title().to_string()).unwrap_or_default()),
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
            Op::Move(Some(project)) => tf!("Move to {project}: {tasks}", project = project, tasks = tasks),
            Op::Rename(title) => tf!("Rename {tasks} to {title}", tasks = tasks, title = title),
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
        let now = ops::now();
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
            s.push_str("\nThe user has not shared their tasks with you, so you cannot change them; suggest new tasks only.\n");
            return s;
        }
        s.push('\n');
        s.push_str(BRIEF);
        let projects: Vec<String> = st
            .data
            .projects
            .iter()
            .map(|p| if p.name.contains(char::is_whitespace) { format!("#\"{}\"", p.name) } else { format!("#{}", p.name) })
            .collect();
        if !projects.is_empty() {
            s.push_str(&format!("\nThe user's projects: {}\n", projects.join(", ")));
        }
        let mut open: Vec<Task> = st.data.tasks.iter().filter(|t| !t.is_checked).cloned().collect();
        open.sort_by_key(|t| (t.due_date.is_none(), t.due_date, t.priority));
        if open.is_empty() {
            s.push_str("\nThe user has no open tasks.\n");
            return s;
        }
        s.push_str(&format!(
            "\nThe user's open tasks ({} in all{}), as reference | title | project | due | priority | tags:\n",
            open.len(),
            if open.len() > TASKS_SHARED { format!(", the first {TASKS_SHARED} by date") } else { String::new() }
        ));
        for t in open.iter().take(TASKS_SHARED) {
            let due = match (t.due_date, &t.due_time) {
                (Some(d), Some(time)) => format!("{d} {time}"),
                (Some(d), None) => d.to_string(),
                _ => "no date".into(),
            };
            let tags = if t.tags.is_empty() { "-".into() } else { t.tags.iter().map(|g| format!("@{g}")).collect::<Vec<_>>().join(" ") };
            let reference = st.assistant_ref(&t.id);
            let project = st.data.project_name(t.project_id.as_deref());
            s.push_str(&format!(
                "- {} | {}{} | {} | {} | p{} | {}\n",
                reference,
                if t.parent_id.is_some() { "(subtask) " } else { "" },
                t.display_title(),
                project,
                due,
                t.priority.clamp(1, 4),
                tags
            ));
        }
        if let Some(task) = open_task.as_deref().and_then(|id| st.data.task(id)).cloned() {
            let reference = st.assistant_ref(&task.id);
            s.push_str(&format!("\nThe task open on screen: {reference} | {}\n", task.display_title()));
        }
        s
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
                Some(AssistantLine { line: i as u32, text: l.to_string(), describe, ok })
            })
            .collect()
    }

    /// Carry out one line of an answer. False when its tasks are gone.
    pub fn assistant_apply(&self, line: String) -> bool {
        let now = ops::now();
        let Some(p) = proposal(&line, now) else { return false };
        let (refs, op) = match p {
            Proposal::Add(text) => return self.add(text, "inbox".into(), None).is_some(),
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
            Op::Due(when) => {
                let mut s = self.lock();
                s.checkpoint(text("Change date"));
                for id in &ids {
                    let when = when.clone();
                    s.data.edit(id, "dueDate", |t| match when {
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
                s.commit();
                true
            }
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
                                let id = s.data.add_project(&name, dolisty::core::model::DEFAULT_GROUP);
                                s.commit();
                                id
                            }
                        }
                    }
                };
                self.bulk(ids, format!("move:{pid}/")) > 0
            }
            Op::Rename(title) => {
                let mut s = self.lock();
                s.checkpoint(text("Edit title"));
                for id in &ids {
                    let title = title.clone();
                    s.data.edit(id, "title", |t| t.title = title);
                }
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
