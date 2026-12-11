//! Adding and editing projects, groups, sections, saved filters and
//! habits, with the desktop's own rules (`Native/src/core/organize.rs`):
//! the phone screens pass what was typed and picked, nothing else.

use crate::Dolisty;
use dolisty::i18n::t as text;

/// A group of projects for the drawer: Default first, then the others in
/// their order, each with its projects in order.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ProjectGroupItem {
    pub id: String,
    pub name: String,
    pub project_ids: Vec<String>,
}

/// Weekday numbers from the screens (0 = Sunday … 6 = Saturday); others are dropped.
fn weekdays(days: &[i32]) -> Vec<u8> {
    days.iter()
        .filter(|d| (0..7).contains(*d))
        .map(|d| *d as u8)
        .collect()
}

impl Dolisty {
    /// Run one change as one undo step; save it when it says it changed something.
    fn organize<T>(
        &self,
        label: &str,
        change: impl FnOnce(&mut dolisty::core::model::AppData) -> Option<T>,
    ) -> Option<T> {
        let mut s = self.lock();
        s.checkpoint(label);
        let out = change(&mut s.data);
        if out.is_some() {
            s.commit();
        } else {
            s.history.discard();
        }
        out
    }
}

#[uniffi::export]
impl Dolisty {
    /// A new project in a group (an unknown group is Default), with its
    /// colour if one was picked (`#RRGGBB`). Returns its id.
    pub fn new_project(
        &self,
        name: String,
        colour: Option<String>,
        group_id: String,
    ) -> Option<String> {
        self.organize(text("Add project"), |d| {
            d.new_project(&name, colour.as_deref(), &group_id)
        })
    }

    /// Rename, recolour (empty keeps the colour) or move a project.
    pub fn edit_project(&self, id: String, name: String, colour: String, group_id: String) -> bool {
        self.organize(text("Edit"), |d| {
            d.edit_project(&id, &name, &colour, &group_id).then_some(())
        })
        .is_some()
    }

    pub fn new_group(&self, name: String) -> Option<String> {
        self.organize(text("Add group"), |d| {
            (!name.trim().is_empty()).then(|| d.add_group(&name))
        })
    }

    pub fn rename_group(&self, id: String, name: String) -> bool {
        self.organize(text("Rename group"), |d| {
            d.rename_group(&id, &name).then_some(())
        })
        .is_some()
    }

    /// The project groups in the drawer's order, each with its projects.
    pub fn project_groups(&self) -> Vec<ProjectGroupItem> {
        let s = self.lock();
        let d = &s.data;
        let mut groups: Vec<ProjectGroupItem> = d
            .groups_sorted()
            .into_iter()
            .map(|g| ProjectGroupItem {
                id: g.id.clone(),
                name: g.name.clone(),
                project_ids: d.projects_in(&g.id).iter().map(|p| p.id.clone()).collect(),
            })
            .collect();
        let default = dolisty::core::model::DEFAULT_GROUP;
        if !groups.iter().any(|g| g.id == default) {
            groups.insert(
                0,
                ProjectGroupItem {
                    id: default.into(),
                    name: text("Default").into(),
                    project_ids: d
                        .projects_in(default)
                        .iter()
                        .map(|p| p.id.clone())
                        .collect(),
                },
            );
        }
        groups
    }

    pub fn new_section(&self, project_id: String, name: String) -> Option<String> {
        self.organize(text("Add section"), |d| {
            (!name.trim().is_empty() && d.project(&project_id).is_some())
                .then(|| d.add_section(&project_id, &name))
        })
    }

    pub fn rename_section(&self, id: String, name: String) -> bool {
        self.organize(text("Rename section"), |d| {
            d.rename_section(&id, &name).then_some(())
        })
        .is_some()
    }

    /// A new saved filter; without a colour it takes the next one in turn.
    pub fn new_filter(
        &self,
        name: String,
        query: String,
        colour: Option<String>,
    ) -> Option<String> {
        self.organize(text("Save filter"), |d| {
            d.new_filter(&name, &query, colour.as_deref())
        })
    }

    pub fn edit_filter(&self, id: String, name: String, query: String, colour: String) -> bool {
        self.organize(text("Edit filter"), |d| {
            d.edit_filter(&id, &name, &query, &colour).then_some(())
        })
        .is_some()
    }

    /// A new habit on some weekdays (0 = Sunday … 6 = Saturday; none or all
    /// seven is every day); without a colour it takes the next one in turn.
    pub fn new_habit(
        &self,
        name: String,
        colour: Option<String>,
        days: Vec<i32>,
    ) -> Option<String> {
        let days = weekdays(&days);
        self.organize(text("Add habit"), |d| {
            d.new_habit(&name, colour.as_deref(), &days)
        })
    }

    pub fn edit_habit(&self, id: String, name: String, colour: String, days: Vec<i32>) -> bool {
        let days = weekdays(&days);
        self.organize(text("Edit"), |d| {
            d.edit_habit(&id, &name, &colour, &days).then_some(())
        })
        .is_some()
    }
}
