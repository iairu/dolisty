//! Templates: a task with its subtasks, or a whole project, kept to be
//! made again. Dates are kept as days after the day the template is used.

use super::model::*;
use chrono::{Duration, NaiveDate, Utc};

impl AppData {
    fn template_task(&self, t: &Task, base: Option<NaiveDate>) -> TemplateTask {
        TemplateTask {
            title: t.title.clone(),
            notes: t.notes.clone(),
            priority: t.priority,
            tags: t.tags.clone(),
            day_offset: match (t.due_date, base) {
                (Some(d), Some(b)) => Some((d - b).num_days()),
                (Some(_), None) => Some(0),
                _ => None,
            },
            time: t.due_time.clone(),
            duration: t.duration,
            section: t
                .section_id
                .as_deref()
                .and_then(|id| self.sections.iter().find(|s| s.id == id))
                .map(|s| s.name.clone()),
            recurrence_rule: t.recurrence_rule.clone().filter(|_| t.is_recurring),
            children: self
                .children(&t.id)
                .into_iter()
                .filter(|c| !c.is_checked)
                .map(|c| self.template_task(c, base))
                .collect(),
        }
    }

    /// A template of a task and its open subtasks.
    pub fn template_of_task(&self, id: &str) -> Option<Template> {
        let t = self.task(id)?;
        Some(Template {
            name: t.display_title().to_string(),
            kind: "task".into(),
            tasks: vec![self.template_task(t, t.due_date)],
            ..Template::default()
        })
    }

    /// A template of a project: its sections and open tasks.
    pub fn template_of_project(&self, id: &str) -> Option<Template> {
        let p = self.project(id)?;
        let tops: Vec<&Task> = self
            .tasks
            .iter()
            .filter(|t| {
                t.project_id.as_deref() == Some(id) && t.parent_id.is_none() && !t.is_checked
            })
            .collect();
        let base = tops.iter().filter_map(|t| t.due_date).min();
        let mut tops = tops;
        tops.sort_by(|a, b| a.kanban_order.total_cmp(&b.kanban_order));
        Some(Template {
            name: p.name.clone(),
            kind: "project".into(),
            sections: self
                .sections_of(id)
                .iter()
                .map(|s| s.name.clone())
                .collect(),
            tasks: tops.iter().map(|t| self.template_task(t, base)).collect(),
            ..Template::default()
        })
    }

    fn make_from(
        &mut self,
        tt: &TemplateTask,
        start: NaiveDate,
        project: Option<&str>,
        section: Option<String>,
        parent: Option<&str>,
        made: &mut Vec<String>,
    ) {
        let mut t = Task::new(&tt.title);
        t.notes = tt.notes.clone();
        t.priority = tt.priority;
        t.tags = tt.tags.clone();
        t.due_date = tt.day_offset.map(|d| start + Duration::days(d));
        t.due_time = tt.time.clone().filter(|_| t.due_date.is_some());
        t.duration = tt.duration;
        t.is_recurring = tt.recurrence_rule.is_some();
        t.recurrence_rule = tt.recurrence_rule.clone();
        t.project_id = project.map(str::to_string);
        t.section_id = match (&tt.section, project) {
            (Some(name), Some(pid)) => self
                .sections
                .iter()
                .find(|s| s.project_id == pid && s.name == *name)
                .map(|s| s.id.clone()),
            _ => section.clone(),
        };
        t.parent_id = parent.map(str::to_string);
        t.kanban_order = Utc::now().timestamp_millis() as f64 + made.len() as f64;
        let id = t.id.clone();
        self.log("created", Some(&t), "template");
        self.tasks.push(t);
        made.push(id.clone());
        for child in &tt.children {
            self.make_from(child, start, project, section.clone(), Some(&id), made);
        }
    }

    /// Make the template's tasks, starting on `start`. A project template
    /// makes a new project; a task template lands in `project` (or the Inbox).
    /// Returns the new project's id, if one was made, and the new tasks.
    pub fn use_template(
        &mut self,
        id: &str,
        start: NaiveDate,
        project: Option<String>,
    ) -> (Option<String>, Vec<String>) {
        let Some(tpl) = self.templates.iter().find(|t| t.id == id).cloned() else {
            return (None, Vec::new());
        };
        let mut made = Vec::new();
        let new_project = if tpl.kind == "project" {
            let mut name = tpl.name.clone();
            let mut n = 2;
            while self.project_by_name(&name).is_some() {
                name = format!("{} {n}", tpl.name);
                n += 1;
            }
            let pid = self.add_project(&name, DEFAULT_GROUP);
            for (i, s) in tpl.sections.iter().enumerate() {
                let sid = self.add_section(&pid, s);
                if let Some(sec) = self.sections.iter_mut().find(|x| x.id == sid) {
                    sec.sort_order = i as f64;
                }
            }
            Some(pid)
        } else {
            None
        };
        let target = new_project.clone().or(project);
        for tt in &tpl.tasks {
            self.make_from(tt, start, target.as_deref(), None, None, &mut made);
        }
        (new_project, made)
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::*;
    use crate::core::ops::AddContext;
    use crate::core::parser::parse;
    use chrono::NaiveDate;

    #[test]
    fn a_project_template_makes_a_fresh_copy() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap();
        let mut d = AppData::default();
        let first = d
            .add_parsed(
                parse("Book hall today #Event p1", now),
                &AddContext::default(),
            )
            .unwrap();
        let pid = d.task(&first).unwrap().project_id.clone().unwrap();
        d.add_section(&pid, "Week before");
        d.add_parsed(
            parse("Call caterer in 3 days at 10am", now),
            &AddContext {
                parent_id: Some(first.clone()),
                ..Default::default()
            },
        );
        let tpl = d.template_of_project(&pid).unwrap();
        assert_eq!(tpl.sections, vec!["Week before"]);
        assert_eq!(tpl.tasks[0].children[0].day_offset, Some(3));
        let tid = tpl.id.clone();
        d.templates.push(tpl);
        let start = NaiveDate::from_ymd_opt(2027, 1, 10).unwrap();
        let (project, made) = d.use_template(&tid, start, None);
        let project = project.unwrap();
        assert_eq!(d.project(&project).unwrap().name, "Event 2");
        assert_eq!(made.len(), 2);
        let child = d.task(&made[1]).unwrap();
        assert_eq!(child.due_date, NaiveDate::from_ymd_opt(2027, 1, 13));
        assert_eq!(child.due_time.as_deref(), Some("10:00"));
        assert_eq!(child.parent_id.as_deref(), Some(made[0].as_str()));
        assert_eq!(d.sections_of(&project).len(), 1);
    }
}
