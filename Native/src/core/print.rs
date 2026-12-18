//! A list as a printable page: plain HTML that every app hands to its
//! printing (the desktop opens it in the browser, which prints it or saves
//! it as a PDF; the phones pass it to the system's print dialog).

use super::model::{AppData, Task};
use super::ops::{self, GroupBy, SortBy, View};
use chrono::{Local, NaiveDate, Utc};
use std::collections::HashSet;

/// One headed part of the page, its tasks with how deep each is nested.
pub struct Section<'a> {
    pub title: String,
    pub tasks: Vec<(u32, &'a Task)>,
}

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// The sections of a view as its list shows them, every subtask included
/// (collapsed ones too: paper does not fold).
pub fn view_sections<'a>(
    data: &'a AppData,
    view: &View,
    group: GroupBy,
    sort: SortBy,
    today: NaiveDate,
    show_completed: bool,
) -> Vec<Section<'a>> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for g in data.grouped(view, group, sort, today, show_completed) {
        let mut tasks = Vec::new();
        for id in &g.task_ids {
            if let Some(t) = data.task(id) {
                with_children(data, t, 0, show_completed, &mut tasks, &mut seen);
            }
        }
        if !tasks.is_empty() {
            out.push(Section {
                title: g.label,
                tasks,
            });
        }
    }
    out
}

fn with_children<'a>(
    data: &'a AppData,
    t: &'a Task,
    depth: u32,
    show_completed: bool,
    out: &mut Vec<(u32, &'a Task)>,
    seen: &mut HashSet<String>,
) {
    if !seen.insert(t.id.clone()) {
        return;
    }
    out.push((depth, t));
    if depth > 8 {
        return;
    }
    let mut kids: Vec<&Task> = data
        .children(&t.id)
        .into_iter()
        .filter(|c| show_completed || !c.is_checked)
        .collect();
    kids.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
    for kid in kids {
        with_children(data, kid, depth + 1, show_completed, out, seen);
    }
}

/// The page. `auto_print` opens the print dialog as soon as a browser
/// shows it.
pub fn html(data: &AppData, title: &str, sections: &[Section], auto_print: bool) -> String {
    let today = ops::today();
    let now = Utc::now();
    let rtl = crate::i18n::current().script.is_rtl();
    let mut body = String::new();
    let mut count = 0;
    for s in sections {
        if !s.title.is_empty() {
            body.push_str(&format!("<h2>{}</h2>\n", esc(&s.title)));
        }
        body.push_str("<ul>\n");
        for (depth, t) in &s.tasks {
            count += 1;
            let mut meta: Vec<String> = Vec::new();
            if let Some(day) = t.due_date {
                let mut due = ops::day_label(day, today);
                if let Some(time) = &t.due_time {
                    due.push(' ');
                    due.push_str(&super::recurrence::format_time(time));
                }
                meta.push(due);
            }
            if let Some(day) = t.deadline {
                meta.push(crate::tf!(
                    "Deadline {date}",
                    date = ops::day_label(day, today)
                ));
            }
            if t.priority >= 1 && t.priority <= 3 {
                meta.push(format!("P{}", t.priority));
            }
            if t.project_id.is_some() {
                let name = data.project_name(t.project_id.as_deref());
                if !name.is_empty() && !s.title.eq_ignore_ascii_case(&name) {
                    meta.push(name);
                }
            }
            for tag in &t.tags {
                meta.push(format!("#{tag}"));
            }
            if let Some(who) = &t.assignee {
                meta.push(format!("+{who}"));
            }
            match data.spent_label(t, now) {
                Some(spent) => meta.push(spent),
                None => {
                    if let Some(m) = t.duration {
                        meta.push(super::parser::format_duration(m));
                    }
                }
            }
            let mark = if t.is_note() {
                "<span class=\"box note\"></span>"
            } else if t.is_checked {
                "<span class=\"box done\">&#10003;</span>"
            } else {
                "<span class=\"box\"></span>"
            };
            let class = if t.is_checked { " class=\"done\"" } else { "" };
            body.push_str(&format!(
                "<li style=\"margin-inline-start:{}em\"{class}>{mark}<div><span class=\"title\">{}</span>",
                depth * 3 / 2,
                esc(t.display_title())
            ));
            if !meta.is_empty() {
                body.push_str(&format!(
                    " <span class=\"meta\">{}</span>",
                    esc(&meta.join(" · "))
                ));
            }
            let notes = t.notes.trim();
            if !notes.is_empty() {
                body.push_str(&format!("<div class=\"notes\">{}</div>", esc(notes)));
            }
            body.push_str("</div></li>\n");
        }
        body.push_str("</ul>\n");
    }
    if count == 0 {
        body.push_str(&format!(
            "<p class=\"empty\">{}</p>",
            esc(crate::i18n::t("Nothing to print"))
        ));
    }
    let printed = crate::tf!(
        "Printed {date}",
        date = Local::now().format("%Y-%m-%d %H:%M")
    );
    let script = if auto_print {
        "<script>window.addEventListener('load',function(){setTimeout(function(){window.print()},200)})</script>"
    } else {
        ""
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="{lang}" dir="{dir}"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<style>
body{{font:11pt/1.4 -apple-system,"Segoe UI",Roboto,"Noto Sans",Helvetica,Arial,sans-serif;color:#111;margin:2em auto;max-width:46em;padding:0 1.5em}}
h1{{font-size:18pt;margin:0 0 .2em}}
.printed{{color:#777;font-size:9pt;margin-bottom:1.2em}}
h2{{font-size:12pt;margin:1.3em 0 .4em;border-bottom:1px solid #ccc;padding-bottom:.15em;break-after:avoid}}
ul{{list-style:none;margin:0;padding:0}}
li{{display:flex;gap:.6em;align-items:flex-start;padding:.22em 0;break-inside:avoid}}
.box{{flex:none;width:.95em;height:.95em;border:1.3px solid #444;border-radius:3px;margin-top:.2em;font-size:9pt;line-height:.95em;text-align:center}}
.box.note{{border-color:transparent}}
li.done .title{{text-decoration:line-through;color:#777}}
.meta{{color:#666;font-size:9pt;margin-inline-start:.4em}}
.notes{{color:#444;font-size:9.5pt;white-space:pre-wrap;margin-top:.1em}}
.empty{{color:#777}}
@media print{{body{{margin:0;max-width:none;padding:0}} @page{{margin:1.6cm}}}}
</style>{script}</head>
<body><h1>{title}</h1><div class="printed">{printed}</div>
{body}</body></html>
"#,
        lang = esc(crate::i18n::current().code),
        dir = if rtl { "rtl" } else { "ltr" },
        title = esc(title),
        printed = esc(&printed),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_a_view_with_subtasks_and_escapes_text() {
        let mut d = AppData::default();
        let mut a = Task::new("Buy <milk> & bread");
        a.notes = "2 litres".into();
        a.tags = vec!["home".into()];
        a.collapsed = true;
        let mut b = Task::new("Check the date");
        b.parent_id = Some(a.id.clone());
        d.tasks = vec![a, b];
        let today = ops::today();
        let sections = view_sections(
            &d,
            &View::Inbox,
            GroupBy::None,
            SortBy::Default,
            today,
            false,
        );
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].tasks.len(), 2);
        assert_eq!(sections[0].tasks[1].0, 1);
        let page = html(&d, "Inbox", &sections, true);
        assert!(page.contains("Buy &lt;milk&gt; &amp; bread"));
        assert!(page.contains("#home"));
        assert!(page.contains("2 litres"));
        assert!(page.contains("Check the date"));
        assert!(page.contains("window.print()"));
        assert!(!html(&d, "Inbox", &sections, false).contains("<script>"));
    }
}
