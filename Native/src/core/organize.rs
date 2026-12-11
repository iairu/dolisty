//! Adding and editing the things tasks are organised by (projects, groups,
//! sections, saved filters and habits): the rules every Dolisty follows,
//! the desktop window and the phone core alike.

use super::model::{AppData, Habit, SavedFilter, DEFAULT_GROUP};

/// Colours new filters take in turn when none is picked.
pub const FILTER_COLOURS: [&str; 5] = ["#2468D8", "#6D4AE8", "#1E9E6A", "#C2378A", "#E07B00"];
/// Colours new habits take in turn when none is picked.
pub const HABIT_COLOURS: [&str; 5] = ["#1E9E6A", "#2468D8", "#6D4AE8", "#E07B00", "#C2378A"];

/// A habit's weekdays (0 = Sunday … 6 = Saturday) as kept: sorted, once
/// each, and empty for every day (all seven picked is every day too).
pub fn habit_days(days: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = days.iter().copied().filter(|d| *d < 7).collect();
    out.sort_unstable();
    out.dedup();
    if out.len() == 7 {
        out.clear();
    }
    out
}

fn colour_or(picked: Option<&str>, palette: &[&str], n: usize) -> String {
    match picked.map(str::trim).filter(|c| !c.is_empty()) {
        Some(c) => c.to_string(),
        None => palette[n % palette.len()].to_string(),
    }
}

impl AppData {
    /// A new project in a group (an unknown group is Default), with its
    /// colour if one was picked. Returns its id, or `None` for no name.
    pub fn new_project(&mut self, name: &str, colour: Option<&str>, group: &str) -> Option<String> {
        if name.trim().is_empty() {
            return None;
        }
        let group = if self.project_groups.iter().any(|g| g.id == group) {
            group
        } else {
            DEFAULT_GROUP
        };
        let id = self.add_project(name, group);
        if let Some(c) = colour.map(str::trim).filter(|c| !c.is_empty()) {
            self.recolour_project(&id, c);
        }
        Some(id)
    }

    /// Rename, recolour or move a project to another group.
    pub fn edit_project(&mut self, id: &str, name: &str, colour: &str, group: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let group = if self.project_groups.iter().any(|g| g.id == group) {
            group.to_string()
        } else {
            DEFAULT_GROUP.to_string()
        };
        let Some(p) = self.projects.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        p.name = name.to_string();
        if !colour.trim().is_empty() {
            p.color = colour.trim().to_string();
        }
        p.parent_id = Some(group);
        true
    }

    pub fn rename_group(&mut self, id: &str, name: &str) -> bool {
        let name = name.trim();
        match self.project_groups.iter_mut().find(|g| g.id == id) {
            Some(g) if !name.is_empty() => {
                g.name = name.to_string();
                true
            }
            _ => false,
        }
    }

    pub fn rename_section(&mut self, id: &str, name: &str) -> bool {
        let name = name.trim();
        match self.sections.iter_mut().find(|s| s.id == id) {
            Some(s) if !name.is_empty() => {
                s.name = name.to_string();
                true
            }
            _ => false,
        }
    }

    /// A new saved filter; without a colour it takes the next one in turn.
    pub fn new_filter(&mut self, name: &str, query: &str, colour: Option<&str>) -> Option<String> {
        if name.trim().is_empty() {
            return None;
        }
        let f = SavedFilter {
            name: name.trim().to_string(),
            query: query.trim().to_string(),
            color: colour_or(colour, &FILTER_COLOURS, self.filters.len()),
            ..SavedFilter::default()
        };
        let id = f.id.clone();
        self.filters.push(f);
        Some(id)
    }

    pub fn edit_filter(&mut self, id: &str, name: &str, query: &str, colour: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let Some(f) = self.filters.iter_mut().find(|f| f.id == id) else {
            return false;
        };
        f.name = name.to_string();
        f.query = query.trim().to_string();
        if !colour.trim().is_empty() {
            f.color = colour.trim().to_string();
        }
        true
    }

    /// A new habit on some weekdays (see [`habit_days`]); without a colour
    /// it takes the next one in turn.
    pub fn new_habit(&mut self, name: &str, colour: Option<&str>, days: &[u8]) -> Option<String> {
        if name.trim().is_empty() {
            return None;
        }
        let h = Habit {
            name: name.trim().to_string(),
            color: colour_or(colour, &HABIT_COLOURS, self.habits.len()),
            days_of_week: habit_days(days),
            ..Habit::default()
        };
        let id = h.id.clone();
        self.habits.push(h);
        Some(id)
    }

    pub fn edit_habit(&mut self, id: &str, name: &str, colour: &str, days: &[u8]) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let Some(h) = self.habits.iter_mut().find(|h| h.id == id) else {
            return false;
        };
        h.name = name.to_string();
        if !colour.trim().is_empty() {
            h.color = colour.trim().to_string();
        }
        h.days_of_week = habit_days(days);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn habit_days_are_kept_one_way() {
        assert_eq!(habit_days(&[3, 1, 1, 9]), vec![1, 3]);
        assert!(habit_days(&[0, 1, 2, 3, 4, 5, 6]).is_empty());
        assert!(habit_days(&[]).is_empty());
    }

    #[test]
    fn projects_filters_and_habits() {
        let mut d = AppData::default();
        assert!(d.new_project("  ", None, DEFAULT_GROUP).is_none());
        let p = d
            .new_project("Work", Some("#123456"), "no such group")
            .unwrap();
        let pr = d.project(&p).unwrap();
        assert_eq!(pr.color, "#123456");
        assert_eq!(pr.parent_id.as_deref(), Some(DEFAULT_GROUP));
        let g = d.add_group("Life");
        assert!(d.edit_project(&p, "Job", "", &g));
        assert_eq!(d.project(&p).unwrap().name, "Job");
        assert_eq!(d.project(&p).unwrap().color, "#123456");
        assert_eq!(
            d.project(&p).unwrap().parent_id.as_deref(),
            Some(g.as_str())
        );
        assert!(d.rename_group(&g, "Home") && !d.rename_group(&g, " "));

        let f = d.new_filter("Urgent", "p1 ", None).unwrap();
        assert_eq!(d.filters[0].color, FILTER_COLOURS[0]);
        assert_eq!(d.filters[0].query, "p1");
        assert!(d.edit_filter(&f, "Very urgent", "p1 & today", "#000000"));
        assert_eq!(d.filters[0].color, "#000000");

        let h = d.new_habit("Read", None, &[0, 1, 2, 3, 4, 5, 6]).unwrap();
        assert!(d.habits[0].days_of_week.is_empty());
        assert!(d.edit_habit(&h, "Read more", "", &[5, 1]));
        assert_eq!(d.habits[0].days_of_week, vec![1, 5]);
    }
}
