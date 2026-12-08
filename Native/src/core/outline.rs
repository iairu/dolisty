//! Plain-text outlines: one task per line, `-` (or `*`, `+`, `•`, `1.`,
//! `[ ]`, `[x]`) in front, subtasks indented with tabs or spaces. A line
//! ending in `:` with no dash is a heading: a project at the left edge, a
//! section under a project. Lines without a dash under a task are its notes.
//! Each task line may use quick-add syntax (dates, p1, @tag, {deadline}).
//!
//! The same format is what "Export outline" writes, so it reads back in.

use super::import::{Batch, Incoming};
use super::model::*;
use super::ops::AddContext;
use super::parser;
use chrono::NaiveDateTime;
use std::fmt::Write as _;

/// One line, taken apart.
#[derive(Debug, PartialEq)]
struct Line<'a> {
    /// Width of the leading whitespace, a tab counting as 4.
    indent: usize,
    /// Whether it starts with a list marker.
    bullet: bool,
    /// `[x]` or `[X]`: done.
    checked: bool,
    text: &'a str,
}

fn split(line: &str) -> Option<Line<'_>> {
    let trimmed = line.trim_end();
    let body = trimmed.trim_start();
    if body.is_empty() {
        return None;
    }
    let indent: usize = trimmed[..trimmed.len() - body.len()]
        .chars()
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum();
    let mut text = body;
    let mut bullet = false;
    for marker in ["- ", "* ", "+ ", "• ", "– ", "— "] {
        if let Some(rest) = text.strip_prefix(marker) {
            text = rest.trim_start();
            bullet = true;
            break;
        }
    }
    if !bullet && matches!(text, "-" | "*" | "+" | "•") {
        return None;
    }
    if !bullet {
        // "1." or "1)" numbering.
        let digits = text.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && digits < 4 {
            let rest = &text[digits..];
            if let Some(r) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
                text = r.trim_start();
                bullet = true;
            }
        }
    }
    let mut checked = false;
    for (box_, done) in [
        ("[ ] ", false),
        ("[x] ", true),
        ("[X] ", true),
        ("[] ", false),
    ] {
        if let Some(rest) = text.strip_prefix(box_) {
            text = rest.trim_start();
            checked = done;
            bullet = true;
            break;
        }
    }
    Some(Line {
        indent,
        bullet,
        checked,
        text,
    })
}

/// Whether text looks like a list of several tasks rather than one title.
pub fn is_outline(text: &str) -> bool {
    text.lines().filter(|l| split(l).is_some()).count() > 1
}

/// Read an outline into tasks, ready for `import::apply`.
pub fn parse(text: &str, now: NaiveDateTime) -> Batch {
    let text = text.trim_start_matches('\u{feff}');
    let lines: Vec<Line> = text.lines().filter_map(split).collect();
    let any_bullets = lines.iter().any(|l| l.bullet);
    let mut items: Vec<Incoming> = Vec::new();
    // Open tasks by indent: (indent, index into items).
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut project: Option<(usize, String)> = None;
    let mut section: Option<(usize, String)> = None;
    for line in lines {
        let heading = !line.bullet && line.text.ends_with(':') && line.text.len() > 1;
        if heading {
            let name = line.text.trim_end_matches(':').trim().to_string();
            stack.clear();
            match &project {
                Some((at, _)) if line.indent > *at => section = Some((line.indent, name)),
                _ => {
                    project = Some((line.indent, name));
                    section = None;
                }
            }
            continue;
        }
        while stack.last().is_some_and(|(at, _)| *at >= line.indent) {
            stack.pop();
        }
        // With dashes about, a plain line under a task is part of its notes.
        if any_bullets && !line.bullet {
            if let Some(&(_, i)) = stack.last() {
                let notes = &mut items[i].task.notes;
                if !notes.is_empty() {
                    notes.push('\n');
                }
                notes.push_str(line.text);
                continue;
            }
        }
        let parsed = parser::parse(line.text, now);
        let title = if parsed.title.trim().is_empty() {
            line.text.to_string()
        } else {
            parsed.title.trim().to_string()
        };
        let mut task = Task::new(&title);
        task.priority = parsed.priority.unwrap_or(4);
        task.tags = parsed.tags;
        task.due_date = parsed.due_date;
        task.due_time = parsed.due_time;
        task.deadline = parsed.deadline;
        task.duration = parsed.duration;
        task.is_recurring = parsed.rule.is_some();
        task.recurrence_rule = parsed.rule;
        if line.checked {
            task.is_checked = true;
            task.completed_at = Some(chrono::Utc::now());
        }
        let parent = stack.last().map(|&(_, i)| i);
        let (proj, sect) = match parent {
            Some(i) => (items[i].project.clone(), items[i].section.clone()),
            None => match parsed.project {
                Some(p) => (Some(p), None),
                None => (
                    project.as_ref().map(|p| p.1.clone()),
                    section.as_ref().map(|s| s.1.clone()),
                ),
            },
        };
        let key = format!("line-{}", items.len());
        items.push(Incoming {
            key: key.clone(),
            parent_key: parent.map(|i| items[i].key.clone()),
            project: proj,
            section: sect,
            task,
            ..Default::default()
        });
        stack.push((line.indent, items.len() - 1));
    }
    Batch {
        format: "a text outline",
        items,
    }
}

/// Add pasted lines from the add field: tasks without a heading of their
/// own land where the field was (its project, section, parent and day).
pub fn add(data: &mut AppData, text: &str, ctx: &AddContext, now: NaiveDateTime) -> usize {
    let mut batch = parse(text, now);
    let project = ctx
        .project_id
        .as_deref()
        .and_then(|id| data.project(id))
        .map(|p| p.name.clone());
    let section = ctx
        .section_id
        .as_deref()
        .and_then(|id| data.sections.iter().find(|s| s.id == id))
        .map(|s| s.name.clone());
    for item in &mut batch.items {
        if item.project.is_none() {
            item.project = project.clone();
            item.section = section.clone();
        }
        if item.parent_key.is_none() && item.task.due_date.is_none() {
            item.task.due_date = ctx.due_date;
        }
        if let Some(tag) = &ctx.tag {
            if !item.task.tags.contains(tag) {
                item.task.tags.push(tag.clone());
            }
        }
    }
    let top: Vec<String> = batch
        .items
        .iter()
        .filter(|i| i.parent_key.is_none())
        .map(|i| i.task.id.clone())
        .collect();
    let got = super::import::apply(data, batch);
    if let Some(parent) = &ctx.parent_id {
        let (pid, sid) = data
            .task(parent)
            .map(|p| (p.project_id.clone(), p.section_id.clone()))
            .unwrap_or_default();
        for id in &top {
            if let Some(t) = data.task_mut(id) {
                t.parent_id = Some(parent.clone());
                t.project_id = pid.clone();
                t.section_id = sid.clone();
            }
        }
    }
    got.tasks
}

/// The line a task is written as: its title, then what quick add reads back.
fn task_line(t: &Task) -> String {
    let mut s = String::new();
    s.push_str(if t.is_checked { "- [x] " } else { "- " });
    s.push_str(&t.title.replace(['\n', '\r'], " "));
    if let Some(d) = t.due_date {
        let _ = write!(s, " {}", d.format("%Y-%m-%d"));
        if let Some(time) = &t.due_time {
            let _ = write!(s, " {time}");
        }
    }
    if let Some(d) = t.deadline {
        let _ = write!(s, " {{{}}}", d.format("%Y-%m-%d"));
    }
    if let Some(m) = t.duration {
        let _ = match (m / 60, m % 60) {
            (0, m) => write!(s, " for {m}m"),
            (h, 0) => write!(s, " for {h}h"),
            (h, m) => write!(s, " for {h}h{m}m"),
        };
    }
    if t.priority < 4 {
        let _ = write!(s, " p{}", t.priority);
    }
    for tag in &t.tags {
        let _ = write!(s, " @{tag}");
    }
    s
}

/// Write tasks as an outline: a heading per project (and section), tasks
/// with dashes, subtasks one tab further in, notes under their task.
/// `include_done` keeps finished tasks (as `- [x]`).
pub fn export(data: &AppData, include_done: bool) -> String {
    let mut out = String::new();
    let wanted = |t: &&Task| (include_done || !t.is_checked) && !t.is_note();
    fn write_tree(
        data: &AppData,
        t: &Task,
        depth: usize,
        out: &mut String,
        wanted: &dyn Fn(&&Task) -> bool,
    ) {
        let pad = "\t".repeat(depth);
        let _ = writeln!(out, "{pad}{}", task_line(t));
        for line in t.notes.lines().filter(|l| !l.trim().is_empty()) {
            let _ = writeln!(out, "{pad}\t{}", line.trim());
        }
        let mut kids: Vec<&Task> = data
            .tasks
            .iter()
            .filter(|c| c.parent_id.as_deref() == Some(t.id.as_str()))
            .filter(wanted)
            .collect();
        kids.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        for k in kids {
            write_tree(data, k, depth + 1, out, wanted);
        }
    }
    let top = |project: Option<&str>, section: Option<&str>| -> Vec<&Task> {
        let mut v: Vec<&Task> = data
            .tasks
            .iter()
            .filter(|t| {
                t.parent_id.is_none()
                    && t.project_id.as_deref() == project
                    && t.section_id.as_deref() == section
            })
            .filter(wanted)
            .collect();
        v.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        v
    };
    // Inbox first, without a heading.
    for t in top(None, None) {
        write_tree(data, t, 0, &mut out, &wanted);
    }
    let projects: Vec<&Project> = data
        .groups_sorted()
        .into_iter()
        .flat_map(|g| data.projects_in(&g.id))
        .collect();
    for p in projects {
        let loose = top(Some(&p.id), None);
        let sections = data.sections_of(&p.id);
        let in_sections: Vec<(&Section, Vec<&Task>)> = sections
            .into_iter()
            .map(|s| (s, top(Some(&p.id), Some(&s.id))))
            .filter(|(_, v)| !v.is_empty())
            .collect();
        if loose.is_empty() && in_sections.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        let _ = writeln!(out, "{}:", p.name);
        for t in loose {
            write_tree(data, t, 0, &mut out, &wanted);
        }
        for (s, tasks) in in_sections {
            let _ = writeln!(out, "\t{}:", s.name);
            for t in tasks {
                write_tree(data, t, 1, &mut out, &wanted);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::import::apply;
    use chrono::NaiveDate;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    #[test]
    fn dashes_and_tabs_make_subtasks() {
        let text = "- Plan the trip tomorrow p1\n\t- Book flights\n\t\t- Compare prices\n\t- Book hotel @travel\n- Water plants\n";
        let b = parse(text, now());
        let titles: Vec<&str> = b.items.iter().map(|i| i.task.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Plan the trip",
                "Book flights",
                "Compare prices",
                "Book hotel",
                "Water plants"
            ]
        );
        assert_eq!(b.items[0].task.priority, 1);
        assert_eq!(
            b.items[0].task.due_date,
            NaiveDate::from_ymd_opt(2026, 12, 8)
        );
        assert_eq!(b.items[1].parent_key.as_deref(), Some("line-0"));
        assert_eq!(b.items[2].parent_key.as_deref(), Some("line-1"));
        assert_eq!(b.items[3].parent_key.as_deref(), Some("line-0"));
        assert_eq!(b.items[3].task.tags, ["travel"]);
        assert_eq!(b.items[4].parent_key, None);
    }

    #[test]
    fn spaces_numbers_checkboxes_headings_and_notes() {
        let text = "Home:\n  1. Fix the tap\n     call the plumber first\n  2. [x] Buy bulbs\n  Garden:\n  * Mow\n";
        let b = parse(text, now());
        assert_eq!(b.items.len(), 3);
        assert_eq!(b.items[0].project.as_deref(), Some("Home"));
        assert_eq!(b.items[0].task.notes, "call the plumber first");
        assert!(b.items[1].task.is_checked);
        assert_eq!(b.items[2].section.as_deref(), Some("Garden"));
        assert_eq!(b.items[2].parent_key, None);
    }

    #[test]
    fn plain_indented_lines_are_tasks_too() {
        let b = parse("Groceries\n\tMilk\n\tEggs\n", now());
        assert_eq!(b.items.len(), 3);
        assert_eq!(b.items[2].parent_key.as_deref(), Some("line-0"));
        assert!(is_outline("a\nb"));
        assert!(!is_outline("just one"));
    }

    #[test]
    fn export_reads_back_the_same() {
        let text = "- Inbox thing 2026-12-09 14:30 p2 @a\nWork:\n- Report {2026-12-11} for 1h30m\n\tfigures from Q3\n\t- Draft\n\t- [x] Outline\n\tLater:\n\t- Archive\n";
        let mut d = AppData::default();
        apply(&mut d, parse(text, now()));
        let out = export(&d, true);
        assert_eq!(out, "- Inbox thing 2026-12-09 14:30 p2 @a\n\nWork:\n- Report {2026-12-11} for 1h30m\n\tfigures from Q3\n\t- Draft\n\t- [x] Outline\n\tLater:\n\t- Archive\n");
        let mut again = AppData::default();
        apply(&mut again, parse(&out, now()));
        assert_eq!(export(&again, true), out);
        assert!(!export(&d, false).contains("Outline"));
    }

    #[test]
    fn pasted_lines_land_in_the_open_project() {
        let mut d = AppData::default();
        let pid = d.add_project("Launch", DEFAULT_GROUP);
        let ctx = AddContext {
            project_id: Some(pid.clone()),
            ..Default::default()
        };
        assert_eq!(add(&mut d, "- one\n\t- two\n- three", &ctx, now()), 3);
        assert!(d
            .tasks
            .iter()
            .all(|t| t.project_id.as_deref() == Some(pid.as_str())));
        let one = d
            .tasks
            .iter()
            .find(|t| t.title == "one")
            .unwrap()
            .id
            .clone();
        let two = d.tasks.iter().find(|t| t.title == "two").unwrap();
        assert_eq!(two.parent_id.as_deref(), Some(one.as_str()));
    }
}
