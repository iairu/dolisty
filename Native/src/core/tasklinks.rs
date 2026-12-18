//! Links between tasks: `[[Task title]]` in a task's title or notes points
//! to the task with that title. The task it points to lists the linking
//! task under "Linked from" (a backlink).
//!
//! A link names a task by its title, so it reads well as plain text and in
//! every app. Renaming a task rewrites the links to it (see
//! [`AppData::rename_links`]). When two tasks share a title, an open one is
//! picked before a completed one, then the oldest.

use super::model::{AppData, Task};

/// The titles named by `[[…]]` in `text`, in order, each once.
pub fn titles(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            break;
        };
        let inner = after[..end].trim();
        // `[[a [[b]]` names b.
        let inner = inner.rsplit("[[").next().unwrap_or(inner).trim();
        if !inner.is_empty()
            && !inner.contains('\n')
            && !out.iter().any(|t| t.eq_ignore_ascii_case(inner))
        {
            out.push(inner.to_string());
        }
        rest = &after[end + 2..];
    }
    out
}

/// Where the `[[…]]` links of `text` are, as byte ranges of the whole
/// `[[title]]`, with the title. For drawing them as links.
pub fn spans(text: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find("[[").map(|i| i + from) {
        let Some(end) = text[start + 2..].find("]]").map(|i| i + start + 2) else {
            break;
        };
        let inner = &text[start + 2..end];
        if let Some(inner_start) = inner.rfind("[[") {
            // `[[a [[b]]`: only the inner one is a link.
            from = start + 2 + inner_start;
            continue;
        }
        let title = inner.trim();
        if !title.is_empty() && !title.contains('\n') {
            out.push((start..end + 2, title.to_string()));
        }
        from = end + 2;
    }
    out
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// What a link in a task points to.
#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    /// The title as written between the brackets.
    pub title: String,
    /// The task it names, if there is one.
    pub id: Option<String>,
}

impl AppData {
    /// The task a `[[title]]` names.
    pub fn task_by_title(&self, title: &str) -> Option<&Task> {
        self.tasks
            .iter()
            .filter(|t| same(t.display_title(), title))
            .min_by_key(|t| (t.is_checked, t.created_date))
    }

    /// The links written in a task's title and notes.
    pub fn links_of(&self, id: &str) -> Vec<Link> {
        let Some(t) = self.task(id) else {
            return Vec::new();
        };
        let mut names = titles(&t.title);
        for n in titles(&t.notes) {
            if !names.iter().any(|m| same(m, &n)) {
                names.push(n);
            }
        }
        names
            .into_iter()
            .map(|title| Link {
                id: self
                    .task_by_title(&title)
                    .map(|t| t.id.clone())
                    .filter(|found| found != id),
                title,
            })
            .collect()
    }

    /// The tasks that link to this one, oldest first.
    pub fn backlinks(&self, id: &str) -> Vec<&Task> {
        let Some(target) = self.task(id) else {
            return Vec::new();
        };
        let name = target.display_title();
        if name.trim().is_empty() {
            return Vec::new();
        }
        let mut out: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.id != id)
            .filter(|t| {
                titles(&t.title)
                    .iter()
                    .chain(titles(&t.notes).iter())
                    .any(|n| same(n, name))
            })
            // Only when the link resolves here, not to another task with
            // the same title.
            .filter(|_| self.task_by_title(name).is_some_and(|found| found.id == id))
            .collect();
        out.sort_by_key(|t| t.created_date);
        out
    }

    /// After a task was renamed from `old` to `new`, rewrite `[[old]]` in
    /// every other task to `[[new]]`. Returns how many tasks changed.
    pub fn rename_links(&mut self, id: &str, old: &str, new: &str) -> usize {
        let (old, new) = (old.trim(), new.trim());
        if old.is_empty() || new.is_empty() || old == new || new.contains("]]") {
            return 0;
        }
        // Another task still answers to the old title: leave the links.
        if self
            .tasks
            .iter()
            .any(|t| t.id != id && same(t.display_title(), old))
        {
            return 0;
        }
        let rewrite = |text: &str| -> Option<String> {
            let found = spans(text);
            if !found.iter().any(|(_, t)| same(t, old)) {
                return None;
            }
            let mut out = String::with_capacity(text.len());
            let mut at = 0;
            for (range, title) in found {
                if same(&title, old) {
                    out.push_str(&text[at..range.start]);
                    out.push_str("[[");
                    out.push_str(new);
                    out.push_str("]]");
                    at = range.end;
                }
            }
            out.push_str(&text[at..]);
            Some(out)
        };
        let changed: Vec<(String, Option<String>, Option<String>)> = self
            .tasks
            .iter()
            .filter(|t| t.id != id)
            .filter_map(|t| {
                let title = rewrite(&t.title);
                let notes = rewrite(&t.notes);
                (title.is_some() || notes.is_some()).then(|| (t.id.clone(), title, notes))
            })
            .collect();
        let n = changed.len();
        for (other, title, notes) in changed {
            self.edit(&other, "notes", |t| {
                if let Some(title) = title {
                    t.title = title;
                }
                if let Some(notes) = notes {
                    t.notes = notes;
                }
            });
        }
        n
    }

    /// Titles of other tasks starting with or containing `typed`, for
    /// completing a `[[` as it is typed. Open tasks first.
    pub fn link_suggestions(&self, typed: &str, except: &str, limit: usize) -> Vec<String> {
        let typed = typed.trim().to_lowercase();
        let mut found: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| t.id != except && !t.display_title().trim().is_empty())
            .filter(|t| t.display_title().to_lowercase().contains(&typed))
            .collect();
        found.sort_by_key(|t| {
            (
                t.is_checked,
                !t.display_title().to_lowercase().starts_with(&typed),
                t.display_title().len(),
            )
        });
        let mut out: Vec<String> = Vec::new();
        for t in found {
            let title = t.display_title().to_string();
            if !out.iter().any(|o| same(o, &title)) {
                out.push(title);
            }
            if out.len() == limit {
                break;
            }
        }
        out
    }
}

/// The `[[` being typed at the end of `text`, if any: what follows it.
pub fn open_link(text: &str) -> Option<&str> {
    let start = text.rfind("[[")?;
    let after = &text[start + 2..];
    (!after.contains("]]") && !after.contains('\n')).then_some(after)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> AppData {
        let mut d = AppData::default();
        for (id, title, notes) in [
            (
                "a",
                "Plan trip",
                "Needs [[Book flights]] and [[book hotel]]. [[Nowhere]]",
            ),
            ("b", "Book flights", ""),
            ("c", "Book hotel", "After [[Book flights]]"),
        ] {
            let mut t = Task::new(title);
            t.id = id.into();
            t.notes = notes.into();
            d.tasks.push(t);
        }
        d
    }

    #[test]
    fn reads_link_titles() {
        assert_eq!(
            titles("a [[One]] b [[two ]] [[one]] [[]] [[x"),
            ["One", "two"]
        );
        assert_eq!(titles("[[a [[b]]"), ["b"]);
        let s = "see [[One]] and [[Two]]";
        let found = spans(s);
        assert_eq!(&s[found[1].0.clone()], "[[Two]]");
        assert_eq!(open_link("see [[Boo"), Some("Boo"));
        assert_eq!(open_link("see [[Boo]] x"), None);
    }

    #[test]
    fn links_resolve_by_title_and_backlinks_point_back() {
        let d = data();
        let links = d.links_of("a");
        assert_eq!(links.len(), 3);
        assert_eq!(links[0].id.as_deref(), Some("b"));
        assert_eq!(links[1].id.as_deref(), Some("c"), "any letter case");
        assert_eq!(links[2].id, None);
        let back: Vec<&str> = d.backlinks("b").iter().map(|t| t.id.as_str()).collect();
        assert_eq!(back, ["a", "c"]);
        assert!(d.backlinks("a").is_empty());
    }

    #[test]
    fn renaming_a_task_rewrites_the_links_to_it() {
        let mut d = data();
        d.task_mut("b").unwrap().title = "Book cheap flights".into();
        assert_eq!(d.rename_links("b", "Book flights", "Book cheap flights"), 2);
        assert!(d
            .task("a")
            .unwrap()
            .notes
            .contains("[[Book cheap flights]] and [[book hotel]]"));
        assert_eq!(d.task("c").unwrap().notes, "After [[Book cheap flights]]");
        assert_eq!(d.backlinks("b").len(), 2);
    }

    #[test]
    fn suggests_titles_for_a_link_being_typed() {
        let d = data();
        assert_eq!(
            d.link_suggestions("book", "a", 5),
            ["Book hotel", "Book flights"]
        );
        assert_eq!(d.link_suggestions("hot", "c", 5), Vec::<String>::new());
    }
}
