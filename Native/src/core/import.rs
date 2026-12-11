//! Bringing tasks over from other apps: Todoist CSV, TickTick backups,
//! any CSV with a title column (Microsoft To Do, Outlook, Any.do and most
//! spreadsheets), and .ics to-do lists.

use super::model::*;
use super::{ics, parser};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use std::collections::HashMap;

/// Split CSV text into rows of cells: quoted cells, doubled quotes, line
/// breaks inside quotes, and `,` or `;` (or tab) between cells.
pub fn csv(text: &str) -> Vec<Vec<String>> {
    let text = text.trim_start_matches('\u{feff}');
    let head: String = text.lines().take(10).collect::<Vec<_>>().join("\n");
    let delim = [',', ';', '\t']
        .into_iter()
        .rev()
        .max_by_key(|d| head.matches(*d).count())
        .unwrap_or(',');
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' if cell.is_empty() => quoted = true,
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                if !(row.len() == 1 && row[0].is_empty()) {
                    rows.push(std::mem::take(&mut row));
                }
                row.clear();
            }
            c if c == delim => row.push(std::mem::take(&mut cell)),
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// A task as read from another app, before it gets ids here.
#[derive(Debug, Clone, Default)]
pub struct Incoming {
    pub key: String,
    pub parent_key: Option<String>,
    pub group: Option<String>,
    pub project: Option<String>,
    pub section: Option<String>,
    pub task: Task,
    pub comments: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Batch {
    pub format: &'static str,
    pub items: Vec<Incoming>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub tasks: usize,
    pub projects: usize,
    pub sections: usize,
}

fn header_index(header: &[String]) -> HashMap<String, usize> {
    header
        .iter()
        .enumerate()
        .map(|(i, h)| (h.trim().trim_matches('"').to_lowercase(), i))
        .collect()
}

fn cell<'a>(row: &'a [String], idx: &HashMap<String, usize>, names: &[&str]) -> &'a str {
    names
        .iter()
        .find_map(|n| idx.get(*n).and_then(|i| row.get(*i)))
        .map(|s| s.trim())
        .unwrap_or("")
}

/// A date (and maybe a time) written any of the common ways.
pub fn loose_datetime(text: &str, today: NaiveDate) -> Option<(NaiveDate, Option<String>)> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(t)
        .or_else(|_| DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%z"))
        .or_else(|_| DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f%z"))
    {
        let local = dt.with_timezone(&Local).naive_local();
        return Some((local.date(), Some(local.format("%H:%M").to_string())));
    }
    for f in [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%d.%m.%Y %H:%M",
    ] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(t, f) {
            return Some((dt.date(), Some(dt.format("%H:%M").to_string())));
        }
    }
    for f in ["%Y-%m-%d", "%d.%m.%Y", "%Y/%m/%d"] {
        if let Ok(d) = NaiveDate::parse_from_str(t, f) {
            return Some((d, None));
        }
    }
    // 12/10/2026: month first, unless the first number cannot be a month.
    let date_part = t.split_whitespace().next().unwrap_or(t);
    let parts: Vec<&str> = date_part.split('/').collect();
    if parts.len() == 3 {
        let (a, b, y): (u32, u32, i32) = (
            parts[0].parse().ok()?,
            parts[1].parse().ok()?,
            parts[2].parse().ok()?,
        );
        let y = if y < 100 { 2000 + y } else { y };
        let (m, d) = if a > 12 { (b, a) } else { (a, b) };
        let date = NaiveDate::from_ymd_opt(y, m, d)?;
        let time = t.split_whitespace().skip(1).collect::<Vec<_>>().join(" ");
        let time = super::recurrence::parse_time(&time.to_lowercase().replace(":00 ", " "))
            .or_else(|| {
                NaiveTime::parse_from_str(&time, "%H:%M:%S")
                    .ok()
                    .map(|x| x.format("%H:%M").to_string())
            });
        return Some((date, time));
    }
    parser::find_date(t, today).map(|(_, d)| (d, None))
}

fn priority_word(text: &str) -> u8 {
    match text.trim().to_lowercase().as_str() {
        "1" | "p1" | "high" | "urgent" | "!!!" | "important" | "true" | "yes" => 1,
        "2" | "p2" | "medium" | "normal-high" | "!!" => 2,
        "3" | "p3" | "low" | "!" => 3,
        _ => 4,
    }
}

fn truthy(text: &str) -> bool {
    matches!(
        text.trim().to_lowercase().as_str(),
        "true" | "yes" | "1" | "x" | "done" | "completed" | "complete" | "100" | "100%"
    )
}

/// A Todoist project export: one CSV per project, named after it.
pub fn todoist(text: &str, project: &str, now: NaiveDateTime) -> Batch {
    let rows = csv(text);
    let Some((header, rows)) = rows.split_first() else {
        return Batch::default();
    };
    let idx = header_index(header);
    let mut items: Vec<Incoming> = Vec::new();
    let mut section: Option<String> = None;
    // The last task at each indent, for nesting.
    let mut stack: Vec<String> = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let kind = cell(row, &idx, &["type"]).to_lowercase();
        let content = cell(row, &idx, &["content"]);
        match kind.as_str() {
            "section" => {
                section = Some(content.to_string());
                stack.clear();
            }
            "note" | "comment" => {
                if let Some(last) = items.last_mut() {
                    last.comments.push(content.to_string());
                }
            }
            "task" => {
                // Labels are written into the text as @name; the date has
                // its own column, read like quick add.
                let (labels, words): (Vec<&str>, Vec<&str>) = content
                    .split_whitespace()
                    .partition(|w| w.starts_with('@') && w.len() > 1);
                let mut parsed = parser::Parsed {
                    title: words.join(" "),
                    tags: labels.iter().map(|l| l[1..].to_string()).collect(),
                    ..Default::default()
                };
                let date = cell(row, &idx, &["date"]);
                if !date.is_empty() {
                    let when = parser::parse(&format!("x {date}"), now);
                    parsed.due_date = when.due_date;
                    parsed.due_time = when.due_time;
                    parsed.rule = when.rule;
                }
                let mut t = Task::new(if parsed.title.is_empty() {
                    content
                } else {
                    &parsed.title
                });
                t.notes = cell(row, &idx, &["description"]).to_string();
                // "Anna Novak (12345678)": the name without Todoist's id.
                let responsible = cell(row, &idx, &["responsible"]);
                let name = match responsible.rsplit_once(" (") {
                    Some((name, id)) if id.ends_with(')') => name,
                    _ => responsible,
                };
                t.assignee = (!name.trim().is_empty()).then(|| name.trim().to_string());
                // Todoist's file counts 4 as the most urgent.
                t.priority = match cell(row, &idx, &["priority"]) {
                    "4" => 1,
                    "3" => 2,
                    "2" => 3,
                    _ => 4,
                };
                t.tags = parsed.tags;
                t.due_date = parsed.due_date;
                t.due_time = parsed.due_time;
                t.is_recurring = parsed.rule.is_some();
                t.recurrence_rule = parsed.rule;
                let duration = cell(row, &idx, &["duration"]);
                if let Ok(amount) = duration.parse::<u32>() {
                    let unit = cell(row, &idx, &["duration_unit"]).to_lowercase();
                    t.duration = Some(if unit.starts_with("day") {
                        amount * 1440
                    } else {
                        amount
                    });
                }
                let deadline = cell(row, &idx, &["deadline"]);
                if !deadline.is_empty() {
                    t.deadline = loose_datetime(deadline, now.date()).map(|x| x.0);
                }
                let indent: usize = cell(row, &idx, &["indent"]).parse().unwrap_or(1).max(1);
                stack.truncate(indent - 1);
                let key = format!("todoist-{n}");
                items.push(Incoming {
                    key: key.clone(),
                    parent_key: stack.last().cloned(),
                    project: Some(project.to_string()),
                    section: section.clone(),
                    task: t,
                    ..Default::default()
                });
                stack.push(key);
            }
            _ => {}
        }
    }
    Batch {
        format: "Todoist",
        items,
    }
}

/// A TickTick backup (Settings → Backup & Import → Generate backup).
pub fn ticktick(text: &str, now: NaiveDateTime) -> Batch {
    let rows = csv(text);
    let Some(start) = rows.iter().position(|r| {
        let lower: Vec<String> = r.iter().map(|c| c.trim().to_lowercase()).collect();
        lower.iter().any(|c| c == "title") && lower.iter().any(|c| c == "list name")
    }) else {
        return Batch::default();
    };
    let idx = header_index(&rows[start]);
    let mut items = Vec::new();
    for row in &rows[start + 1..] {
        let title = cell(row, &idx, &["title"]);
        if title.is_empty() {
            continue;
        }
        let mut t = Task::new(title);
        t.notes = cell(row, &idx, &["content"]).to_string();
        t.priority = match cell(row, &idx, &["priority"]) {
            "5" => 1,
            "3" => 2,
            "1" => 3,
            _ => 4,
        };
        t.tags = cell(row, &idx, &["tags"])
            .split(',')
            .map(|x| x.trim().replace(' ', "-"))
            .filter(|x| !x.is_empty())
            .collect();
        let all_day = truthy(cell(row, &idx, &["is all day"]));
        let due = cell(row, &idx, &["due date"]);
        let due = if due.is_empty() {
            cell(row, &idx, &["start date"])
        } else {
            due
        };
        if let Some((date, time)) = loose_datetime(due, now.date()) {
            t.due_date = Some(date);
            t.due_time = if all_day { None } else { time };
        }
        let repeat = cell(row, &idx, &["repeat"]);
        if let Some(rule) = ics::rule_from(repeat.trim_start_matches("RRULE:")) {
            t.is_recurring = true;
            t.recurrence_rule = Some(rule);
        }
        if matches!(cell(row, &idx, &["status"]), "1" | "2") {
            t.is_checked = true;
            t.completed_at = loose_datetime(cell(row, &idx, &["completed time"]), now.date())
                .map(|(d, _)| {
                    DateTime::<Utc>::from_naive_utc_and_offset(
                        d.and_hms_opt(12, 0, 0).unwrap_or_default(),
                        Utc,
                    )
                })
                .or(Some(Utc::now()));
        }
        let key = cell(row, &idx, &["taskid"]);
        let parent = cell(row, &idx, &["parentid"]);
        let section = cell(row, &idx, &["column name"]);
        let folder = cell(row, &idx, &["folder name"]);
        let list = cell(row, &idx, &["list name"]);
        items.push(Incoming {
            key: format!("ticktick-{key}"),
            parent_key: (!parent.is_empty()).then(|| format!("ticktick-{parent}")),
            group: (!folder.is_empty()).then(|| folder.to_string()),
            project: (!list.is_empty() && !list.eq_ignore_ascii_case("inbox"))
                .then(|| list.to_string()),
            section: (!section.is_empty()).then(|| section.to_string()),
            task: t,
            comments: Vec::new(),
        });
    }
    Batch {
        format: "TickTick",
        items,
    }
}

/// Any CSV with a title column. Reads the column names Microsoft To Do,
/// Outlook, Any.do, Google Tasks exports and most spreadsheets use.
pub fn generic(text: &str, default_project: Option<&str>, now: NaiveDateTime) -> Batch {
    let rows = csv(text);
    let Some((header, rows)) = rows.split_first() else {
        return Batch::default();
    };
    let idx = header_index(header);
    const TITLE: [&str; 7] = [
        "title",
        "subject",
        "name",
        "task",
        "task name",
        "content",
        "summary",
    ];
    if !TITLE.iter().any(|t| idx.contains_key(*t)) {
        return Batch::default();
    }
    let mut items = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let title = cell(row, &idx, &TITLE);
        if title.is_empty() {
            continue;
        }
        let mut t = Task::new(title);
        t.notes = cell(
            row,
            &idx,
            &["notes", "note", "description", "body", "details"],
        )
        .to_string();
        let due = cell(
            row,
            &idx,
            &[
                "due date",
                "due",
                "duedate",
                "date",
                "due_date",
                "start date",
            ],
        );
        if let Some((date, time)) = loose_datetime(due, now.date()) {
            t.due_date = Some(date);
            t.due_time = time.filter(|x| x != "00:00");
        }
        let time = cell(row, &idx, &["due time", "time"]);
        if let Some(time) = super::recurrence::parse_time(time) {
            t.due_time = Some(time);
        }
        t.priority = priority_word(cell(row, &idx, &["priority", "importance", "important"]));
        t.tags = cell(row, &idx, &["tags", "labels", "categories", "tag"])
            .split([',', ';'])
            .map(|x| x.trim().trim_start_matches('@').replace(' ', "-"))
            .filter(|x| !x.is_empty())
            .collect();
        let status = cell(
            row,
            &idx,
            &[
                "completed",
                "status",
                "done",
                "is completed",
                "% complete",
                "state",
            ],
        );
        let completed_on = cell(
            row,
            &idx,
            &[
                "date completed",
                "completed date",
                "completed at",
                "completeddatetime",
            ],
        );
        if truthy(status) || !completed_on.is_empty() {
            t.is_checked = true;
            t.completed_at = Some(Utc::now());
        }
        let project = cell(
            row,
            &idx,
            &["list", "list name", "project", "folder", "listname"],
        );
        items.push(Incoming {
            key: format!("csv-{n}"),
            project: if project.is_empty() {
                default_project.map(str::to_string)
            } else {
                Some(project.to_string())
            },
            section: Some(cell(row, &idx, &["section"]).to_string()).filter(|s| !s.is_empty()),
            task: t,
            ..Default::default()
        });
    }
    Batch {
        format: "CSV",
        items,
    }
}

/// The to-dos of an .ics file.
pub fn ics_todos(text: &str, project: Option<&str>) -> Batch {
    let parsed = ics::parse(text, "");
    let project = parsed.name.clone().or(project.map(str::to_string));
    Batch {
        format: "iCalendar",
        items: parsed
            .todos
            .into_iter()
            .map(|t| Incoming {
                key: t.id.clone(),
                project: project.clone(),
                task: t,
                ..Default::default()
            })
            .collect(),
    }
}

/// Read a file of any supported kind, by its name and content.
/// Dolisty's own CSV export (`store::export_csv`), older ones included.
/// Rows keep their ids, so reading a file back updates those tasks.
pub fn dolisty_csv(text: &str) -> Batch {
    let rows = csv(text);
    let Some((header, rows)) = rows.split_first() else {
        return Batch::default();
    };
    let idx = header_index(header);
    let mut items = Vec::new();
    for row in rows {
        let title = cell(row, &idx, &["title"]);
        if title.is_empty() {
            continue;
        }
        let mut t = Task::new(title);
        let id = cell(row, &idx, &["id"]);
        if !id.is_empty() {
            t.id = id.to_string();
        }
        t.notes = cell(row, &idx, &["notes"]).to_string();
        t.is_checked = truthy(cell(row, &idx, &["ischecked"]));
        if t.is_checked {
            t.completed_at = Some(
                DateTime::parse_from_rfc3339(cell(row, &idx, &["completedat"]))
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            );
        }
        t.priority = cell(row, &idx, &["priority"])
            .parse::<u8>()
            .ok()
            .filter(|p| (1..=4).contains(p))
            .unwrap_or(4);
        t.due_date = NaiveDate::parse_from_str(cell(row, &idx, &["duedate"]), "%Y-%m-%d").ok();
        t.due_time = super::recurrence::parse_time(cell(row, &idx, &["duetime"]));
        t.deadline = NaiveDate::parse_from_str(cell(row, &idx, &["deadline"]), "%Y-%m-%d").ok();
        t.duration = cell(row, &idx, &["duration"])
            .parse()
            .ok()
            .filter(|m| *m > 0);
        t.recurrence_rule = ics::rule_from(cell(row, &idx, &["repeat"]));
        t.is_recurring = t.recurrence_rule.is_some();
        t.tags = cell(row, &idx, &["tags"])
            .split([',', ';', ' '])
            .map(|x| x.trim().trim_start_matches('@').to_string())
            .filter(|x| !x.is_empty())
            .collect();
        let assignee = cell(row, &idx, &["assignee"]);
        t.assignee = (!assignee.is_empty()).then(|| assignee.to_string());
        let parent = cell(row, &idx, &["parentid"]);
        items.push(Incoming {
            key: t.id.clone(),
            parent_key: (!parent.is_empty()).then(|| parent.to_string()),
            project: Some(cell(row, &idx, &["project"]).to_string()).filter(|s| !s.is_empty()),
            section: Some(cell(row, &idx, &["section"]).to_string()).filter(|s| !s.is_empty()),
            task: t,
            ..Default::default()
        });
    }
    Batch {
        format: "Dolisty CSV",
        items,
    }
}

pub fn read(name: &str, text: &str, now: NaiveDateTime) -> Result<Batch, String> {
    let stem = std::path::Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Imported".into());
    let lower = name.to_lowercase();
    let batch = if lower.ends_with(".ics") || text.trim_start().starts_with("BEGIN:VCALENDAR") {
        ics_todos(text, Some(&stem))
    } else if [".txt", ".md", ".markdown", ".text"]
        .iter()
        .any(|e| lower.ends_with(e))
    {
        super::outline::parse(text, now)
    } else {
        let head = text
            .lines()
            .take(12)
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        let first = head.lines().next().unwrap_or("");
        if first.contains("id") && first.contains("ischecked") {
            dolisty_csv(text)
        } else if head.contains("type") && head.contains("content") && head.contains("indent") {
            todoist(text, &stem, now)
        } else if head.contains("list name") && head.contains("title") {
            ticktick(text, now)
        } else {
            generic(text, Some(&stem), now)
        }
    };
    if batch.items.is_empty() {
        return Err(crate::i18n::tf!(
            "No tasks found in {name}. Dolisty reads Todoist and TickTick exports, .ics files, CSV files with a Title, Subject or Name column, and .txt or .md lists with one task per line.",
            name = name
        ));
    }
    Ok(batch)
}

/// Add what was read. The same file imported twice updates its tasks
/// instead of adding them again, where the file gives tasks lasting ids.
pub fn apply(data: &mut AppData, batch: Batch) -> Summary {
    let mut out = Summary::default();
    let mut keys: HashMap<String, String> = HashMap::new();
    for item in &batch.items {
        let group = item.group.as_ref().map(|name| {
            match data
                .project_groups
                .iter()
                .find(|g| g.name.eq_ignore_ascii_case(name))
            {
                Some(g) => g.id.clone(),
                None => data.add_group(name),
            }
        });
        let project = item
            .project
            .as_ref()
            .map(|name| match data.project_by_name(name) {
                Some(p) => p.id.clone(),
                None => {
                    out.projects += 1;
                    data.add_project(name, group.as_deref().unwrap_or(DEFAULT_GROUP))
                }
            });
        let section = match (&project, &item.section) {
            (Some(pid), Some(name)) => Some(
                match data
                    .sections
                    .iter()
                    .find(|s| s.project_id == *pid && s.name.eq_ignore_ascii_case(name))
                {
                    Some(s) => s.id.clone(),
                    None => {
                        out.sections += 1;
                        data.add_section(pid, name)
                    }
                },
            ),
            _ => None,
        };
        let mut task = item.task.clone();
        task.project_id = project;
        task.section_id = section;
        task.comments = item
            .comments
            .iter()
            .map(|c| Comment {
                text: c.clone(),
                ..Comment::default()
            })
            .collect();
        {
            // A task that is already here (the same .ics UID, or a row of
            // Dolisty's own CSV read back in) is updated, not doubled.
            if let Some(existing) = data.tasks.iter_mut().find(|t| t.id == task.id) {
                // Keep what the file cannot carry.
                let mut task = task.clone();
                if task.comments.is_empty() {
                    task.comments = std::mem::take(&mut existing.comments);
                }
                task.attachments = std::mem::take(&mut existing.attachments);
                task.reminders = std::mem::take(&mut existing.reminders);
                task.someday = existing.someday;
                task.created_date = existing.created_date;
                task.kanban_order = existing.kanban_order;
                task.collapsed = existing.collapsed;
                task.node_layout = existing.node_layout.take();
                task.original_task_id = existing.original_task_id.take();
                task.updated_at = Utc::now();
                keys.insert(item.key.clone(), task.id.clone());
                *existing = task;
                out.tasks += 1;
                continue;
            }
        }
        keys.insert(item.key.clone(), task.id.clone());
        data.log("created", Some(&task), "import");
        data.tasks.push(task);
        out.tasks += 1;
    }
    for item in &batch.items {
        if let (Some(id), Some(parent)) = (
            keys.get(&item.key),
            item.parent_key
                .as_ref()
                .and_then(|p| keys.get(p).or_else(|| data.task(p).map(|t| &t.id)).cloned()),
        ) {
            if let Some(t) = data.task_mut(id) {
                t.parent_id = Some(parent.clone());
            }
        }
    }
    super::store::normalise(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap()
    }

    #[test]
    fn csv_cells_with_quotes_and_line_breaks() {
        let rows = csv("a,b,c\n\"x, y\",\"say \"\"hi\"\"\",\"two\nlines\"\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[1], vec!["x, y", "say \"hi\"", "two\nlines"]);
        assert_eq!(csv("a;b\n1;2")[1], vec!["1", "2"]);
    }

    #[test]
    fn todoist_projects_with_sections_and_subtasks() {
        let text = "TYPE,CONTENT,DESCRIPTION,PRIORITY,INDENT,AUTHOR,RESPONSIBLE,DATE,DATE_LANG,TIMEZONE,DURATION,DURATION_UNIT,DEADLINE,DEADLINE_LANG\n\
            section,Planning,,,,,,,,,,,,\n\
            task,Book venue @calls,Ask for a quote,4,1,Me,,tomorrow,en,Europe/Bratislava,30,minute,2026-12-20,en\n\
            note,Called once already,,,,,,,,,,,,\n\
            task,Compare three,,1,2,Me,Anna Novak (4711),,en,,,,,\n\
            task,Weekly sync,,2,1,Me,,every monday at 10am,en,,,,,\n";
        let batch = read("Wedding.csv", text, now()).unwrap();
        assert_eq!(batch.format, "Todoist");
        let mut d = AppData::default();
        let got = apply(&mut d, batch);
        assert_eq!(
            got,
            Summary {
                tasks: 3,
                projects: 1,
                sections: 1
            }
        );
        let venue = d.tasks.iter().find(|t| t.title == "Book venue").unwrap();
        assert_eq!(venue.priority, 1);
        assert_eq!(venue.tags, vec!["calls"]);
        assert_eq!(venue.due_date, NaiveDate::from_ymd_opt(2026, 12, 8));
        assert_eq!(venue.duration, Some(30));
        assert_eq!(venue.deadline, NaiveDate::from_ymd_opt(2026, 12, 20));
        assert_eq!(venue.comments.len(), 1);
        assert_eq!(venue.assignee, None);
        let compare = d.tasks.iter().find(|t| t.title == "Compare three").unwrap();
        assert_eq!(compare.assignee.as_deref(), Some("Anna Novak"));
        let child = d.tasks.iter().find(|t| t.title == "Compare three").unwrap();
        assert_eq!(child.parent_id.as_deref(), Some(venue.id.as_str()));
        let weekly = d.tasks.iter().find(|t| t.title == "Weekly sync").unwrap();
        assert!(weekly.is_recurring);
        assert_eq!(weekly.due_time.as_deref(), Some("10:00"));
        assert_eq!(d.project_name(venue.project_id.as_deref()), "Wedding");
    }

    #[test]
    fn ticktick_backup() {
        let text = "\"Date: 2026-12-07+0000\"\n\"Version: 7.1\"\n\"Status: \n0 Normal\n1 Completed\n2 Archived\"\n\
            \"Folder Name\",\"List Name\",\"Title\",\"Kind\",\"Tags\",\"Content\",\"Is Check list\",\"Start Date\",\"Due Date\",\"Reminder\",\"Repeat\",\"Priority\",\"Status\",\"Created Time\",\"Completed Time\",\"Order\",\"Timezone\",\"Is All Day\",\"Is Floating\",\"Column Name\",\"Column Order\",\"View Mode\",\"taskId\",\"parentId\"\n\
            \"Home\",\"Chores\",\"Vacuum\",\"TEXT\",\"weekly, house\",\"\",\"N\",\"\",\"2026-12-09T09:00:00+0000\",\"\",\"RRULE:FREQ=WEEKLY;INTERVAL=1\",\"5\",\"0\",\"\",\"\",\"1\",\"UTC\",\"false\",\"false\",\"\",\"\",\"list\",\"10\",\"\"\n\
            \"Home\",\"Chores\",\"Kitchen\",\"TEXT\",\"\",\"\",\"N\",\"\",\"\",\"\",\"\",\"0\",\"2\",\"\",\"2026-12-01T10:00:00+0000\",\"2\",\"UTC\",\"true\",\"false\",\"\",\"\",\"list\",\"11\",\"10\"\n";
        let batch = read("TickTick-backup.csv", text, now()).unwrap();
        assert_eq!(batch.format, "TickTick");
        let mut d = AppData::default();
        apply(&mut d, batch);
        let vacuum = d.tasks.iter().find(|t| t.title == "Vacuum").unwrap();
        assert_eq!(vacuum.priority, 1);
        assert_eq!(vacuum.tags, vec!["weekly", "house"]);
        assert!(vacuum.is_recurring);
        assert_eq!(vacuum.due_date, NaiveDate::from_ymd_opt(2026, 12, 9));
        let kitchen = d.tasks.iter().find(|t| t.title == "Kitchen").unwrap();
        assert!(kitchen.is_checked);
        assert_eq!(kitchen.parent_id.as_deref(), Some(vacuum.id.as_str()));
        assert!(d.project_groups.iter().any(|g| g.name == "Home"));
    }

    #[test]
    fn microsoft_to_do_and_outlook_style_csv() {
        let text = "Subject,Due Date,Notes,Importance,Categories,Date Completed,List\n\
            Renew passport,12/20/2026,Bring photos,High,Admin;Travel,,Errands\n\
            Old thing,03/01/2026,,Normal,,03/02/2026,Errands\n";
        let batch = read("todo-export.csv", text, now()).unwrap();
        assert_eq!(batch.format, "CSV");
        let mut d = AppData::default();
        let got = apply(&mut d, batch);
        assert_eq!(got.tasks, 2);
        let t = d
            .tasks
            .iter()
            .find(|t| t.title == "Renew passport")
            .unwrap();
        assert_eq!(t.due_date, NaiveDate::from_ymd_opt(2026, 12, 20));
        assert_eq!(t.priority, 1);
        assert_eq!(t.tags, vec!["Admin", "Travel"]);
        assert_eq!(d.project_name(t.project_id.as_deref()), "Errands");
        assert!(
            d.tasks
                .iter()
                .find(|t| t.title == "Old thing")
                .unwrap()
                .is_checked
        );
        assert!(read("x.csv", "a,b\n1,2", now()).is_err());
    }

    #[test]
    fn ics_todos_update_on_a_second_import() {
        let text = "BEGIN:VCALENDAR\nX-WR-CALNAME:Reminders\nBEGIN:VTODO\nUID:abc\nSUMMARY:Milk\nEND:VTODO\nEND:VCALENDAR\n";
        let mut d = AppData::default();
        apply(&mut d, read("r.ics", text, now()).unwrap());
        apply(
            &mut d,
            read("r.ics", &text.replace("Milk", "Oat milk"), now()).unwrap(),
        );
        assert_eq!(d.tasks.len(), 1);
        assert_eq!(d.tasks[0].title, "Oat milk");
        assert_eq!(
            d.project_name(d.tasks[0].project_id.as_deref()),
            "Reminders"
        );
    }

    #[test]
    fn dolisty_csv_reads_back_and_updates_in_place() {
        let at = chrono::NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let mut d = AppData::default();
        apply(
            &mut d,
            crate::core::outline::parse(
                "Work:\n- Report, \"final\" 2026-12-09 14:30 {2026-12-11} for 45m p2 @a @b\n\tline one\n\t- [x] Draft\n",
                at,
            ),
        );
        let report = d
            .tasks
            .iter()
            .find(|t| t.title.starts_with("Report"))
            .unwrap()
            .id
            .clone();
        d.task_mut(&report).unwrap().recurrence_rule =
            crate::core::recurrence::parse_recurrence("every week");
        d.task_mut(&report).unwrap().is_recurring = true;
        let text = crate::core::store::export_csv(&d);
        let mut fresh = AppData::default();
        let got = apply(&mut fresh, read("tasks.csv", &text, at).unwrap());
        assert_eq!(got.tasks, 2);
        let a = d.task(&report).unwrap();
        let b = fresh.task(&report).unwrap();
        assert_eq!(
            (
                &a.title,
                &a.notes,
                a.due_date,
                &a.due_time,
                a.deadline,
                a.duration,
                a.priority,
                &a.tags,
                a.recurrence_rule
                    .as_ref()
                    .map(crate::core::recurrence::describe)
            ),
            (
                &b.title,
                &b.notes,
                b.due_date,
                &b.due_time,
                b.deadline,
                b.duration,
                b.priority,
                &b.tags,
                b.recurrence_rule
                    .as_ref()
                    .map(crate::core::recurrence::describe)
            )
        );
        assert_eq!(fresh.project_name(b.project_id.as_deref()), "Work");
        let draft = fresh.tasks.iter().find(|t| t.title == "Draft").unwrap();
        assert!(draft.is_checked);
        assert_eq!(draft.parent_id.as_deref(), Some(report.as_str()));
        // Reading the same file into the same list changes nothing.
        let before = d.tasks.len();
        apply(&mut d, read("tasks.csv", &text, at).unwrap());
        assert_eq!(d.tasks.len(), before);
    }
}
