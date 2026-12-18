//! Saved filters: a small query language for smart lists.
//!
//! Conditions are joined with `&` (and), `|` (or) and `!` (not), and can be
//! grouped with brackets: `(today | overdue) & p1`, `@work & !#Errands`.
//!
//! Conditions:
//! - dates: `today`, `tomorrow`, `overdue`, `no date`, `next 7 days`,
//!   `this week`, `date: friday`, `date before: 20.12.`, `date after: today`
//! - deadlines: `deadline`, `no deadline`, `deadline before: friday`
//! - `p1` … `p4`, `no priority`
//! - `#Project`, `/Section`, `@tag`, `no tags`
//! - `recurring`, `someday`, `subtask`, `has notes`, `has files`,
//!   `has comments`, `has time`, `no time`, `duration`, `completed`
//! - `assigned: Anna`, `assigned to me`, `assigned`, `unassigned`, `+Anna`
//! - `search: words`, or any other words: tasks whose text holds them

use super::model::{AppData, Task};
use super::parser;
use crate::i18n::{mark, t, tf};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};

#[derive(Debug, Clone, PartialEq)]
pub enum Query {
    And(Box<Query>, Box<Query>),
    Or(Box<Query>, Box<Query>),
    Not(Box<Query>),
    Term(Term),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    All,
    Today,
    Tomorrow,
    Overdue,
    NoDate,
    NextDays(i64),
    ThisWeek,
    NextWeek,
    DateOn(NaiveDate),
    DateBefore(NaiveDate),
    DateAfter(NaiveDate),
    Deadline,
    DeadlineBefore(NaiveDate),
    Priority(u8),
    Project(String),
    Section(String),
    Tag(String),
    NoTags,
    Recurring,
    Someday,
    Subtask,
    HasNotes,
    HasFiles,
    HasComments,
    HasTime,
    Duration,
    Completed,
    Cancelled,
    Blocked,
    NotStarted,
    /// Assigned to this name, or to you when it is `me`.
    Assigned(String),
    /// Assigned to anyone.
    AnyAssignee,
    Unassigned,
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    And,
    Or,
    Not,
    Open,
    Close,
    Atom(String),
}

fn tokens(text: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut atom = String::new();
    let flush = |atom: &mut String, out: &mut Vec<Tok>| {
        let t = atom.trim();
        if !t.is_empty() {
            out.push(Tok::Atom(t.to_string()));
        }
        atom.clear();
    };
    for c in text.chars() {
        let tok = match c {
            '&' => Some(Tok::And),
            '|' => Some(Tok::Or),
            '(' => Some(Tok::Open),
            ')' => Some(Tok::Close),
            // `!` only means "not" at the start of a condition.
            '!' if atom.trim().is_empty() => Some(Tok::Not),
            _ => None,
        };
        match tok {
            Some(tok) => {
                flush(&mut atom, &mut out);
                out.push(tok);
            }
            None => atom.push(c),
        }
    }
    flush(&mut atom, &mut out);
    out
}

struct Parser<'a> {
    toks: &'a [Tok],
    at: usize,
    today: NaiveDate,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }
    fn or(&mut self) -> Result<Query, String> {
        let mut left = self.and()?;
        while self.peek() == Some(&Tok::Or) {
            self.at += 1;
            let right = self.and()?;
            left = Query::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }
    fn and(&mut self) -> Result<Query, String> {
        let mut left = self.unary()?;
        while self.peek() == Some(&Tok::And) {
            self.at += 1;
            let right = self.unary()?;
            left = Query::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }
    fn unary(&mut self) -> Result<Query, String> {
        match self.peek().cloned() {
            Some(Tok::Not) => {
                self.at += 1;
                Ok(Query::Not(Box::new(self.unary()?)))
            }
            Some(Tok::Open) => {
                self.at += 1;
                let inner = self.or()?;
                if self.peek() != Some(&Tok::Close) {
                    return Err(t("A bracket is not closed.").into());
                }
                self.at += 1;
                Ok(inner)
            }
            Some(Tok::Atom(text)) => {
                self.at += 1;
                term(&text, self.today).map(Query::Term)
            }
            Some(Tok::Close) => Err(t("A closing bracket has no opening one.").into()),
            Some(Tok::And | Tok::Or) | None => Err(t("A condition is missing.").into()),
        }
    }
}

fn date_of(text: &str, today: NaiveDate) -> Result<NaiveDate, String> {
    parser::find_date(text.trim(), today)
        .map(|(_, d)| d)
        .ok_or_else(|| tf!("\"{text}\" is not a date.", text = text.trim()))
}

fn term(text: &str, today: NaiveDate) -> Result<Term, String> {
    let lower = text.trim().to_lowercase();
    let lower = lower.as_str();
    if let Some((key, value)) = lower.split_once(':') {
        let value = value.trim();
        return Ok(match key.trim() {
            "date" | "due" => Term::DateOn(date_of(value, today)?),
            "date before" | "due before" => Term::DateBefore(date_of(value, today)?),
            "date after" | "due after" => Term::DateAfter(date_of(value, today)?),
            "deadline before" => Term::DeadlineBefore(date_of(value, today)?),
            "search" => Term::Text(value.to_string()),
            "assigned" | "assigned to" | "assignee" => Term::Assigned(value.to_string()),
            other => {
                return Err(tf!(
                    "\"{condition}:\" is not a known condition.",
                    condition = other
                ))
            }
        });
    }
    if let Some(rest) = lower.strip_prefix('#') {
        return Ok(Term::Project(
            rest.trim_start_matches('#').trim().to_string(),
        ));
    }
    if let Some(rest) = lower.strip_prefix('@') {
        return Ok(Term::Tag(rest.trim().to_string()));
    }
    if let Some(rest) = lower.strip_prefix('+') {
        return Ok(Term::Assigned(rest.trim().to_string()));
    }
    if let Some(rest) = lower.strip_prefix("assigned to ") {
        return Ok(Term::Assigned(rest.trim().to_string()));
    }
    if let Some(rest) = lower.strip_prefix('/') {
        return Ok(Term::Section(rest.trim().to_string()));
    }
    if let Some(n) = lower
        .strip_prefix("next ")
        .unwrap_or(lower)
        .strip_suffix(" days")
        .and_then(|n| n.trim().parse::<i64>().ok())
    {
        return Ok(Term::NextDays(n));
    }
    Ok(match lower {
        "all" | "*" => Term::All,
        "today" => Term::Today,
        "tomorrow" => Term::Tomorrow,
        "overdue" | "od" => Term::Overdue,
        "no date" | "no due date" => Term::NoDate,
        "this week" => Term::ThisWeek,
        "next week" => Term::NextWeek,
        "deadline" | "has deadline" => Term::Deadline,
        "p1" | "p2" | "p3" | "p4" => Term::Priority(lower[1..].parse().unwrap_or(4)),
        "no priority" => Term::Priority(4),
        "no tags" | "no labels" => Term::NoTags,
        "recurring" | "repeating" => Term::Recurring,
        "someday" => Term::Someday,
        "subtask" | "subtasks" => Term::Subtask,
        "has notes" | "notes" => Term::HasNotes,
        "has files" | "files" | "attachments" => Term::HasFiles,
        "has comments" | "comments" => Term::HasComments,
        "has time" => Term::HasTime,
        "duration" | "has duration" => Term::Duration,
        "completed" | "done" => Term::Completed,
        "cancelled" | "canceled" | "won't do" | "wont do" => Term::Cancelled,
        "blocked" | "waiting" => Term::Blocked,
        "not started" | "starts later" | "deferred" => Term::NotStarted,
        "assigned" | "has assignee" => Term::AnyAssignee,
        "unassigned" | "no assignee" => Term::Unassigned,
        _ => Term::Text(lower.to_string()),
    })
}

/// Read a query. An empty query matches everything.
pub fn parse(text: &str, today: NaiveDate) -> Result<Query, String> {
    let toks = tokens(text);
    if toks.is_empty() {
        return Ok(Query::Term(Term::All));
    }
    // "no deadline" and "no time" read as negations.
    let toks: Vec<Tok> = toks
        .into_iter()
        .flat_map(|t| match &t {
            Tok::Atom(a) if a.eq_ignore_ascii_case("no deadline") => {
                vec![Tok::Not, Tok::Atom("deadline".into())]
            }
            Tok::Atom(a) if a.eq_ignore_ascii_case("no time") => {
                vec![Tok::Not, Tok::Atom("has time".into())]
            }
            _ => vec![t],
        })
        .collect();
    let mut p = Parser {
        toks: &toks,
        at: 0,
        today,
    };
    let q = p.or()?;
    if p.at < toks.len() {
        return Err(t("Join conditions with & or |.").into());
    }
    Ok(q)
}

impl Query {
    /// Whether the query asks for completed tasks, so the view shows them.
    pub fn wants_completed(&self) -> bool {
        match self {
            Query::And(a, b) | Query::Or(a, b) => a.wants_completed() || b.wants_completed(),
            Query::Not(_) => false,
            Query::Term(t) => matches!(t, Term::Completed | Term::Cancelled),
        }
    }

    /// Whether the query asks for tasks whose start date is still ahead,
    /// which the lists otherwise leave out.
    pub fn wants_not_started(&self) -> bool {
        match self {
            Query::And(a, b) | Query::Or(a, b) => a.wants_not_started() || b.wants_not_started(),
            Query::Not(_) => false,
            Query::Term(t) => *t == Term::NotStarted,
        }
    }

    pub fn matches(&self, data: &AppData, t: &Task, now: NaiveDateTime) -> bool {
        match self {
            Query::And(a, b) => a.matches(data, t, now) && b.matches(data, t, now),
            Query::Or(a, b) => a.matches(data, t, now) || b.matches(data, t, now),
            Query::Not(a) => !a.matches(data, t, now),
            Query::Term(term) => term_matches(term, data, t, now.date()),
        }
    }
}

fn week_of(day: NaiveDate, first_dow: u8) -> NaiveDate {
    let back = (day.weekday().num_days_from_sunday() as i64 - first_dow as i64).rem_euclid(7);
    day - Duration::days(back)
}

fn term_matches(term: &Term, data: &AppData, t: &Task, today: NaiveDate) -> bool {
    let due = t.due_date;
    match term {
        Term::All => true,
        Term::Today => due == Some(today),
        Term::Tomorrow => due == Some(today + Duration::days(1)),
        Term::Overdue => due.is_some_and(|d| d < today) && !t.is_checked,
        Term::NoDate => due.is_none(),
        Term::NextDays(n) => due.is_some_and(|d| d >= today && d < today + Duration::days(*n)),
        Term::ThisWeek | Term::NextWeek => {
            let start = week_of(today, data.settings.first_day_of_week)
                + Duration::days(if *term == Term::NextWeek { 7 } else { 0 });
            due.is_some_and(|d| d >= start && d < start + Duration::days(7))
        }
        Term::DateOn(day) => due == Some(*day),
        Term::DateBefore(day) => due.is_some_and(|d| d < *day),
        Term::DateAfter(day) => due.is_some_and(|d| d > *day),
        Term::Deadline => t.deadline.is_some(),
        Term::DeadlineBefore(day) => t.deadline.is_some_and(|d| d < *day),
        Term::Priority(p) => t.priority == *p,
        Term::Project(name) => {
            let project = data.project_name(t.project_id.as_deref()).to_lowercase();
            project == *name
                || project.replace(' ', "-") == *name
                || project.replace(' ', "") == *name
        }
        Term::Section(name) => t
            .section_id
            .as_deref()
            .and_then(|id| data.sections.iter().find(|s| s.id == id))
            .is_some_and(|s| s.name.to_lowercase() == *name),
        Term::Tag(tag) => t.tags.iter().any(|x| x.to_lowercase() == *tag),
        Term::NoTags => t.tags.is_empty(),
        Term::Recurring => t.is_recurring,
        Term::Someday => t.someday,
        Term::Subtask => t.parent_id.is_some(),
        Term::HasNotes => !t.notes.trim().is_empty(),
        Term::HasFiles => !t.attachments.is_empty(),
        Term::HasComments => !t.comments.is_empty(),
        Term::HasTime => t.due_time.is_some(),
        Term::Duration => t.duration.is_some(),
        Term::Completed => t.is_checked,
        Term::Cancelled => t.cancelled,
        Term::Blocked => data.is_blocked(t),
        Term::NotStarted => t.not_started(today),
        Term::Assigned(name) => t.assignee.as_deref().is_some_and(|a| {
            let a = a.to_lowercase();
            let me = data.settings.your_name.trim().to_lowercase();
            if name == "me" || name == "myself" {
                !me.is_empty() && a == me
            } else {
                a == *name || a.split_whitespace().next() == Some(name.as_str())
            }
        }),
        Term::AnyAssignee => t.assignee.is_some(),
        Term::Unassigned => t.assignee.is_none(),
        Term::Text(words) => {
            let hay = format!("{} {} {}", t.title, t.notes, t.tags.join(" ")).to_lowercase();
            words.split_whitespace().all(|w| hay.contains(w))
        }
    }
}

/// Ready-made filters offered when making a new one.
pub const EXAMPLES: [(&str, &str); 7] = [
    (mark("Urgent"), "(today | overdue) & (p1 | p2)"),
    (mark("This week"), "this week | overdue"),
    (
        mark("Deadlines soon"),
        "deadline before: in 7 days & !completed",
    ),
    (mark("Quick wins"), "duration & !p1"),
    (mark("Undated"), "no date & !someday & !subtask"),
    (mark("Waiting"), "@waiting"),
    (mark("Assigned to me"), "assigned to me & !completed"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ops::AddContext;

    fn now() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap()
    }
    fn data() -> AppData {
        let mut d = AppData::default();
        for text in [
            "Pay rent today p1 #Home",
            "Old bill 1.12.2026 p2 #Home @money",
            "Read book",
            "Plan trip tomorrow #Travel @fun {friday}",
            "Gym every monday",
        ] {
            d.add_parsed(parser::parse(text, now()), &AddContext::default());
        }
        d
    }
    fn hits(d: &AppData, q: &str) -> Vec<String> {
        let q = parse(q, now().date()).unwrap();
        d.tasks
            .iter()
            .filter(|t| q.matches(d, t, now()))
            .map(|t| t.title.clone())
            .collect()
    }

    #[test]
    fn conditions_combine() {
        let d = data();
        assert_eq!(hits(&d, "today | overdue").len(), 3);
        assert_eq!(hits(&d, "(today | overdue) & p1"), vec!["Pay rent"]);
        assert_eq!(hits(&d, "#home & !@money"), vec!["Pay rent"]);
        assert_eq!(hits(&d, "no date"), vec!["Read book"]);
        assert_eq!(hits(&d, "deadline"), vec!["Plan trip"]);
        assert_eq!(hits(&d, "no deadline").len(), 4);
        assert_eq!(hits(&d, "recurring"), vec!["Gym"]);
        assert_eq!(hits(&d, "next 3 days").len(), 3);
        assert_eq!(hits(&d, "date before: today"), vec!["Old bill"]);
        assert_eq!(hits(&d, "search: trip"), vec!["Plan trip"]);
        assert_eq!(hits(&d, "book"), vec!["Read book"]);
        assert_eq!(hits(&d, "").len(), 5);
    }

    #[test]
    fn assignees() {
        let mut d = data();
        d.settings.your_name = "Ondrej".into();
        for text in [
            "Book venue +Anna",
            "Order cake +ondrej",
            "Send invites +Anna",
        ] {
            d.add_parsed(parser::parse(text, now()), &AddContext::default());
        }
        assert_eq!(
            hits(&d, "assigned: anna"),
            vec!["Book venue", "Send invites"]
        );
        assert_eq!(hits(&d, "+Anna & !search: book"), vec!["Send invites"]);
        assert_eq!(hits(&d, "assigned to me"), vec!["Order cake"]);
        assert_eq!(hits(&d, "assigned").len(), 3);
        assert_eq!(hits(&d, "unassigned").len(), 5);
    }

    #[test]
    fn mistakes_are_explained() {
        assert!(parse("today &", now().date()).is_err());
        assert!(parse("(today", now().date()).is_err());
        assert!(parse("date: someday soon", now().date()).is_err());
        assert!(
            parse("today p1", now().date()).is_ok(),
            "two words are one search"
        );
        assert!(parse("!completed & p1", now().date()).is_ok());
        assert!(!parse("p1", now().date()).unwrap().wants_completed());
        assert!(parse("completed | p1", now().date())
            .unwrap()
            .wants_completed());
    }

    #[test]
    fn the_examples_read() {
        for (_, q) in EXAMPLES {
            parse(q, now().date()).unwrap();
        }
    }
}
