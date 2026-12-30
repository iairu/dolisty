//! `dolisty <command>`: add, list and finish tasks from a terminal or a
//! script. Commands work on the same data file as the window; a window that
//! is open notices the change and merges it in.

use crate::core::model::AppData;
use crate::core::ops::{self, AddContext, View};
use crate::core::store::{self, Store};
use crate::core::sync::Tracker;
use crate::core::{filter, ics, import, parser};
use chrono::NaiveDateTime;
use std::fmt::Write as _;

pub const HELP: &str = "\
Usage: dolisty [command]

With no command, Dolisty opens its window.

Commands:
  add <text>            Add a task. Quick-add syntax works: dates, times,
                        #project, @tag, +name, p1-p4, {deadline},
                        \"for 30m\".
  list [what]           List open tasks. `what` is today (default), inbox,
                        upcoming, someday, all, or a filter query such as
                        \"p1 | (today & @work)\".
  done <id>             Complete a task. The id is the first characters
                        shown by `list`.
  import <file>         Import a Todoist, TickTick, Microsoft To Do / Outlook
                        CSV, an .ics file, a .txt/.md list or a Dolisty
                        backup or CSV.
  export-ics <file>     Write tasks with dates to an iCalendar file.
  export-csv <file>     Write every task to a CSV file (import reads it back).
  export-txt <file>     Write open tasks as a dashed, tab-indented list.
  add-list [file]       Add a dashed or indented list, from a file or from
                        standard input when no file is given.
  help                  This text.
  --version             The version.
";

const COMMANDS: [&str; 10] = [
    "add",
    "add-list",
    "list",
    "done",
    "import",
    "export-ics",
    "export-csv",
    "export-txt",
    "help",
    "--help",
];

/// Whether the arguments ask for a command rather than the window.
pub fn wants(args: &[String]) -> bool {
    args.first().is_some_and(|a| COMMANDS.contains(&a.as_str()))
}

/// Run a command against the data file. Prints and returns the exit code.
pub fn main(args: &[String]) -> i32 {
    let store = Store::patient(store::data_dir(), store::PATIENCE);
    if store.needs_passcode() {
        eprintln!(
            "{} {}",
            crate::i18n::t(store::LOCKED_NOTE),
            crate::i18n::tf!("Set {name} to the passcode to use it from here.", name = store::PASSCODE_ENV)
        );
        return 1;
    }
    let (mut data, note) = store.load();
    if let Some(note) = note {
        eprintln!("{note}");
    }
    if store.unreadable() {
        return 1;
    }
    let mut tracker = Tracker::new(&data);
    let reminding = data.reminding();
    match run(&mut data, args, ops::now()) {
        Ok(Outcome { text, changed }) => {
            if changed {
                tracker.stamp(&mut data);
                if let Err(e) = store.save(&data) {
                    eprintln!("Could not save: {e}");
                    return 1;
                }
                crate::take_back_reminders(&reminding, &data);
            }
            print!("{text}");
            0
        }
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub text: String,
    pub changed: bool,
}

fn short(id: &str) -> &str {
    &id[..id.len().min(8)]
}

/// The work of a command, without touching the disk (testable).
pub fn run(data: &mut AppData, args: &[String], now: NaiveDateTime) -> Result<Outcome, String> {
    let today = now.date();
    let rest = args.get(1..).unwrap_or_default().join(" ");
    match args.first().map(String::as_str) {
        Some("add") => {
            if rest.trim().is_empty() {
                return Err("Nothing to add. Try: dolisty add \"Call Anna tomorrow 9am\"".into());
            }
            let parsed = parser::parse_in(&rest, now, &data.project_names());
            let id = data
                .add_parsed(parsed, &AddContext::default())
                .ok_or("Nothing to add.")?;
            let t = data.task(&id).ok_or("Lost the new task.")?;
            Ok(Outcome {
                text: format!("Added {}  {}\n", short(&id), line(data, t, today)),
                changed: true,
            })
        }
        Some("add-list") => {
            let path = rest.trim();
            let body = if path.is_empty() || path == "-" {
                let mut s = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)
                    .map_err(|e| format!("Could not read the list: {e}"))?;
                s
            } else {
                std::fs::read_to_string(path).map_err(|e| format!("Could not read {path}: {e}"))?
            };
            let n = crate::core::outline::add(data, &body, &AddContext::default(), now);
            Ok(Outcome {
                text: format!("Added {n} tasks.\n"),
                changed: n > 0,
            })
        }
        Some("list") => {
            let what = rest.trim();
            let tasks: Vec<&crate::core::model::Task> = match what {
                "" | "today" => data.view_tasks(&View::Today, today, false),
                "inbox" => data.view_tasks(&View::Inbox, today, false),
                "upcoming" => data.view_tasks(&View::Upcoming, today, false),
                "someday" => data.view_tasks(&View::Someday, today, false),
                "all" => data.tasks.iter().filter(|t| !t.is_checked).collect(),
                query => {
                    let q = filter::parse(query, today)?;
                    let completed = q.wants_completed();
                    data.tasks
                        .iter()
                        .filter(|t| (completed || !t.is_checked) && q.matches(data, t, now))
                        .collect()
                }
            };
            let mut tasks = tasks;
            data.sort_tasks(&mut tasks, ops::SortBy::Date);
            let mut text = String::new();
            for t in &tasks {
                let _ = writeln!(text, "{}  {}", short(&t.id), line(data, t, today));
            }
            if tasks.is_empty() {
                text.push_str("Nothing here.\n");
            }
            Ok(Outcome {
                text,
                changed: false,
            })
        }
        Some("done") => {
            let key = rest.trim();
            if key.is_empty() {
                return Err("Which task? Give the id shown by `dolisty list`.".into());
            }
            let hits: Vec<String> = data
                .tasks
                .iter()
                .filter(|t| !t.is_checked && t.id.starts_with(key))
                .map(|t| t.id.clone())
                .collect();
            let id = match hits.as_slice() {
                [one] => one.clone(),
                [] => return Err(format!("No open task has an id starting with {key}.")),
                _ => {
                    return Err(format!(
                        "{} tasks start with {key}; give more of the id.",
                        hits.len()
                    ))
                }
            };
            let title = data.task(&id).map(|t| t.title.clone()).unwrap_or_default();
            let got = data.toggle(&id, now);
            let mut text = format!("Done: {title}\n");
            if let Some(next) = got.next_id.as_deref().and_then(|n| data.task(n)) {
                let _ = writeln!(text, "Next: {}", line(data, next, today));
            }
            Ok(Outcome {
                text,
                changed: true,
            })
        }
        Some("import") => {
            let path = rest.trim();
            let bytes = std::fs::read(path).map_err(|e| format!("Could not read {path}: {e}"))?;
            let body = String::from_utf8_lossy(&bytes);
            if path.to_lowercase().ends_with(".json") {
                let got = store::import_json(data, &body)?;
                return Ok(Outcome {
                    text: format!(
                        "Imported {} new and {} updated tasks, {} new projects.\n",
                        got.tasks_added, got.tasks_updated, got.projects
                    ),
                    changed: true,
                });
            }
            let name = std::path::Path::new(path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let batch = import::read(&name, &body, now)?;
            let format = batch.format;
            let got = import::apply(data, batch);
            Ok(Outcome {
                text: format!(
                    "Imported {} tasks from {format}, {} new projects.\n",
                    got.tasks, got.projects
                ),
                changed: true,
            })
        }
        Some(cmd @ ("export-ics" | "export-csv" | "export-txt")) => {
            let path = rest.trim();
            let ext = &cmd[7..];
            if path.is_empty() {
                return Err(format!("Where to? Try: dolisty {cmd} tasks.{ext}"));
            }
            let body = match ext {
                "ics" => ics::export(data),
                "csv" => store::export_csv(data),
                _ => crate::core::outline::export(data, false),
            };
            std::fs::write(path, body).map_err(|e| format!("Could not write {path}: {e}"))?;
            Ok(Outcome {
                text: format!("Wrote {path}\n"),
                changed: false,
            })
        }
        _ => Ok(Outcome {
            text: HELP.into(),
            changed: false,
        }),
    }
}

fn line(data: &AppData, t: &crate::core::model::Task, today: chrono::NaiveDate) -> String {
    let mut s = t.title.clone();
    if let Some(d) = t.due_date {
        let _ = write!(s, "  [{}", ops::day_label(d, today));
        if let Some(time) = &t.due_time {
            let _ = write!(s, " {time}");
        }
        s.push(']');
    }
    if let Some(d) = t.deadline {
        let _ = write!(s, "  {{deadline {}}}", ops::day_label(d, today));
    }
    if let Some(m) = t.duration {
        let _ = write!(s, "  ({})", parser::format_duration(m));
    }
    if t.priority < 4 {
        let _ = write!(s, "  p{}", t.priority);
    }
    if let Some(p) = t.project_id.as_deref() {
        let _ = write!(s, "  #{}", data.project_name(Some(p)));
    }
    for tag in &t.tags {
        let _ = write!(s, "  @{tag}");
    }
    if let Some(name) = &t.assignee {
        let _ = write!(s, "  +{name}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &[&str]) -> Vec<String> {
        s.iter().map(|a| a.to_string()).collect()
    }

    fn at() -> NaiveDateTime {
        chrono::NaiveDate::from_ymd_opt(2026, 3, 4)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    }

    #[test]
    fn add_list_done() {
        let mut d = AppData::default();
        let out = run(&mut d, &args(&["add", "Pay", "rent", "today", "p1"]), at()).unwrap();
        assert!(out.changed && out.text.contains("Pay rent"), "{}", out.text);
        let listed = run(&mut d, &args(&["list"]), at()).unwrap();
        assert!(listed.text.contains("Pay rent") && listed.text.contains("p1"));
        let id = d.tasks[0].id[..6].to_string();
        let done = run(&mut d, &args(&["done", &id]), at()).unwrap();
        assert!(done.text.starts_with("Done: Pay rent"));
        assert!(d.tasks[0].is_checked);
        assert!(run(&mut d, &args(&["list"]), at())
            .unwrap()
            .text
            .contains("Nothing"));
    }

    #[test]
    fn list_by_query() {
        let mut d = AppData::default();
        run(&mut d, &args(&["add", "A", "@work"]), at()).unwrap();
        run(&mut d, &args(&["add", "B", "@home"]), at()).unwrap();
        let out = run(&mut d, &args(&["list", "@work"]), at()).unwrap();
        assert!(out.text.contains('A') && !out.text.contains("  B"));
        assert!(run(&mut d, &args(&["list", "(("]), at()).is_err());
    }

    #[test]
    fn wants_only_commands() {
        assert!(wants(&args(&["add", "x"])));
        assert!(!wants(&args(&[])));
        assert!(!wants(&args(&["--something"])));
    }
}
