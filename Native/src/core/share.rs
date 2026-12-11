//! Shared projects: one project, its sections and its tasks, kept in a file
//! that several people can open (see `crate::cloud`, which stores it, and
//! `Settings.shares`, which says where).
//!
//! Each person keeps their own data; the shared file holds only the
//! project's records. What arrives is merged into the project alone, so a
//! deletion in the file can never touch anything outside it.

use super::model::*;
use super::sync::{self, Merged, SyncDoc};
use chrono::Duration;
use std::collections::HashSet;

/// Whether a task belongs to the shared project.
fn in_project(t: &Task, project_id: &str) -> bool {
    t.project_id.as_deref() == Some(project_id)
}

/// The project's records to put in the shared file.
///
/// `seen` holds the ids already in the file (from what was read or sent
/// before): a deletion is shared only for those, and a task moved out of
/// the project is shared as gone, so it leaves the others' copies too.
pub fn doc_for(data: &AppData, project_id: &str, seen: &HashSet<String>) -> SyncDoc {
    let Some(project) = data.projects.iter().find(|p| p.id == project_id) else {
        // The project was deleted here: share that, if the file knew it.
        return SyncDoc {
            tombstones: data
                .tombstones
                .iter()
                .filter(|s| seen.contains(&s.id))
                .cloned()
                .collect(),
            ..SyncDoc::default()
        };
    };
    let mut project = project.clone();
    // Where it sits in the sidebar is each person's own choice.
    project.parent_id = Some(DEFAULT_GROUP.into());
    project.is_favorite = false;
    let tasks: Vec<Task> = data
        .tasks
        .iter()
        .filter(|t| in_project(t, project_id))
        .cloned()
        .collect();
    let sections: Vec<Section> = data
        .sections
        .iter()
        .filter(|s| s.project_id == project_id)
        .cloned()
        .collect();
    let mut tombstones: Vec<Tombstone> = data
        .tombstones
        .iter()
        .filter(|s| seen.contains(&s.id))
        .cloned()
        .collect();
    // Moved out: gone from the shared project, a moment before the move so
    // the moved copy itself still wins wherever it is.
    for t in &data.tasks {
        if !in_project(t, project_id) && seen.contains(&t.id) {
            tombstones.push(Tombstone {
                id: t.id.clone(),
                deleted_at: t.updated_at - Duration::milliseconds(1),
            });
        }
    }
    for s in &data.sections {
        if s.project_id != project_id && seen.contains(&s.id) {
            tombstones.push(Tombstone {
                id: s.id.clone(),
                deleted_at: s.updated_at - Duration::milliseconds(1),
            });
        }
    }
    SyncDoc {
        tasks,
        projects: vec![project],
        sections,
        tombstones,
        ..SyncDoc::default()
    }
}

/// Every record id in a shared file, to remember as `seen`.
pub fn ids(doc: &SyncDoc) -> impl Iterator<Item = &str> {
    doc.tasks
        .iter()
        .map(|t| t.id.as_str())
        .chain(doc.projects.iter().map(|p| p.id.as_str()))
        .chain(doc.sections.iter().map(|s| s.id.as_str()))
}

/// The project a shared file holds: the one most of its tasks are in.
pub fn project_of(doc: &SyncDoc) -> Option<&Project> {
    let mut best: Option<(&Project, usize)> = None;
    for p in &doc.projects {
        let n = doc.tasks.iter().filter(|t| in_project(t, &p.id)).count();
        if best.is_none_or(|(_, m)| n > m) {
            best = Some((p, n));
        }
    }
    best.map(|(p, _)| p)
}

/// Bring a shared file's copy of the project into `data`. Only the
/// project, its sections and its tasks change; the sidebar place and the
/// star stay as they are here.
pub fn take(data: &mut AppData, project_id: &str, remote: SyncDoc) -> Merged {
    let here = data.projects.iter().find(|p| p.id == project_id).cloned();
    // The project's records as they are here.
    let mut part = AppData {
        projects: here.iter().cloned().collect(),
        sections: data
            .sections
            .iter()
            .filter(|s| s.project_id == project_id)
            .cloned()
            .collect(),
        tasks: data
            .tasks
            .iter()
            .filter(|t| in_project(t, project_id))
            .cloned()
            .collect(),
        ..AppData::default()
    };
    let outside: HashSet<String> = data
        .tasks
        .iter()
        .filter(|t| !in_project(t, project_id))
        .map(|t| t.id.clone())
        .chain(
            data.sections
                .iter()
                .filter(|s| s.project_id != project_id)
                .map(|s| s.id.clone()),
        )
        .collect();
    let incoming = SyncDoc {
        projects: remote
            .projects
            .into_iter()
            .filter(|p| p.id == project_id)
            .map(|mut p| {
                match &here {
                    Some(h) => {
                        p.parent_id = h.parent_id.clone();
                        p.is_favorite = h.is_favorite;
                        p.sort_order = h.sort_order;
                    }
                    None => p.parent_id = Some(DEFAULT_GROUP.into()),
                }
                p
            })
            .collect(),
        sections: remote
            .sections
            .into_iter()
            .filter(|s| s.project_id == project_id)
            .collect(),
        tasks: remote
            .tasks
            .into_iter()
            .filter(|t| in_project(t, project_id))
            .collect(),
        tombstones: remote.tombstones,
        ..SyncDoc::default()
    };
    let before: HashSet<String> = part
        .tasks
        .iter()
        .map(|t| t.id.clone())
        .chain(part.sections.iter().map(|s| s.id.clone()))
        .chain(part.projects.iter().map(|p| p.id.clone()))
        .collect();
    let mut out = sync::merge(&mut part, incoming);
    // A record that is here outside the project: the copy here wins if it
    // changed last (it was moved out), otherwise the shared copy comes back.
    let newer_here = |id: &str, stamp| {
        data.tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.updated_at >= stamp)
            .or_else(|| {
                data.sections
                    .iter()
                    .find(|s| s.id == id)
                    .map(|s| s.updated_at >= stamp)
            })
            .unwrap_or(false)
    };
    part.tasks
        .retain(|t| !outside.contains(&t.id) || !newer_here(&t.id, t.updated_at));
    part.sections
        .retain(|s| !outside.contains(&s.id) || !newer_here(&s.id, s.updated_at));
    let kept: HashSet<String> = part
        .tasks
        .iter()
        .map(|t| t.id.clone())
        .chain(part.sections.iter().map(|s| s.id.clone()))
        .chain(part.projects.iter().map(|p| p.id.clone()))
        .collect();
    // What went away from the project here is remembered as deleted, so it
    // also goes from this person's other devices.
    for s in &part.tombstones {
        if before.contains(&s.id)
            && !kept.contains(&s.id)
            && !data.tombstones.iter().any(|x| x.id == s.id)
        {
            data.tombstones.push(s.clone());
        }
    }
    // Put the project's records back, in their places.
    data.tasks
        .retain(|t| !in_project(t, project_id) && !kept.contains(&t.id));
    data.sections
        .retain(|s| s.project_id != project_id && !kept.contains(&s.id));
    data.projects.retain(|p| p.id != project_id);
    data.tasks.extend(part.tasks);
    data.sections.extend(part.sections);
    let at = here
        .as_ref()
        .and_then(|h| {
            data.projects
                .iter()
                .position(|p| p.sort_order > h.sort_order)
        })
        .unwrap_or(data.projects.len());
    for (i, p) in part.projects.into_iter().enumerate() {
        data.projects.insert((at + i).min(data.projects.len()), p);
    }
    out.removed = before.difference(&kept).count();
    super::store::normalise(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ops::AddContext;
    use crate::core::parser;
    use chrono::Utc;

    fn add(d: &mut AppData, text: &str) -> String {
        let now = Utc::now().naive_local();
        d.add_parsed(parser::parse(text, now), &AddContext::default())
            .unwrap()
    }

    fn party() -> (AppData, String) {
        let mut d = AppData::default();
        crate::core::store::normalise(&mut d);
        add(&mut d, "Book venue +Anna #Party");
        add(&mut d, "Order cake #Party");
        add(&mut d, "Private thing #Home");
        let id = d.project_by_name("Party").unwrap().id.clone();
        (d, id)
    }

    #[test]
    fn only_the_project_is_shared() {
        let (d, id) = party();
        let doc = doc_for(&d, &id, &HashSet::new());
        assert_eq!(doc.projects.len(), 1);
        assert_eq!(doc.tasks.len(), 2);
        assert!(doc
            .tasks
            .iter()
            .all(|t| t.project_id.as_deref() == Some(id.as_str())));
        assert!(doc.tombstones.is_empty());
        assert_eq!(project_of(&doc).unwrap().name, "Party");
    }

    #[test]
    fn joining_brings_the_project() {
        let (mine, id) = party();
        let doc = doc_for(&mine, &id, &HashSet::new());
        let mut theirs = AppData::default();
        crate::core::store::normalise(&mut theirs);
        add(&mut theirs, "Their own task");
        let got = take(&mut theirs, &id, doc);
        assert_eq!(got.added, 3);
        assert_eq!(theirs.tasks.len(), 3);
        let p = theirs.projects.iter().find(|p| p.id == id).unwrap();
        assert_eq!(p.parent_id.as_deref(), Some(DEFAULT_GROUP));
        let venue = theirs
            .tasks
            .iter()
            .find(|t| t.title == "Book venue")
            .unwrap();
        assert_eq!(venue.assignee.as_deref(), Some("Anna"));
    }

    #[test]
    fn deletions_stay_inside_the_project() {
        let (mut mine, id) = party();
        let mut theirs = AppData::default();
        take(&mut theirs, &id, doc_for(&mine, &id, &HashSet::new()));
        let theirs_own = add(&mut theirs, "Not shared");
        // A tombstone for a record outside the project changes nothing.
        let mut doc = doc_for(&mine, &id, &HashSet::new());
        doc.tombstones.push(Tombstone {
            id: theirs_own.clone(),
            deleted_at: Utc::now() + Duration::days(1),
        });
        take(&mut theirs, &id, doc);
        assert!(theirs.task(&theirs_own).is_some());
        // Deleting a shared task here removes it there.
        let cake = mine
            .tasks
            .iter()
            .find(|t| t.title == "Order cake")
            .unwrap()
            .id
            .clone();
        let seen: HashSet<String> = mine.tasks.iter().map(|t| t.id.clone()).collect();
        mine.tasks.retain(|t| t.id != cake);
        mine.tombstones.push(Tombstone {
            id: cake.clone(),
            deleted_at: Utc::now() + Duration::seconds(1),
        });
        let got = take(&mut theirs, &id, doc_for(&mine, &id, &seen));
        assert_eq!(got.removed, 1);
        assert!(theirs.task(&cake).is_none());
        assert!(theirs.tombstones.iter().any(|s| s.id == cake));
    }

    #[test]
    fn a_task_moved_out_leaves_the_others() {
        let (mut mine, id) = party();
        let mut theirs = AppData::default();
        let first = doc_for(&mine, &id, &HashSet::new());
        let seen: HashSet<String> = ids(&first).map(String::from).collect();
        take(&mut theirs, &id, first.clone());
        let home = mine.project_by_name("Home").unwrap().id.clone();
        let venue = mine
            .tasks
            .iter()
            .find(|t| t.title == "Book venue")
            .unwrap()
            .id
            .clone();
        let t = mine.tasks.iter_mut().find(|t| t.id == venue).unwrap();
        t.project_id = Some(home.clone());
        t.updated_at = Utc::now() + Duration::seconds(1);
        let doc = doc_for(&mine, &id, &seen);
        take(&mut theirs, &id, doc);
        assert!(theirs.task(&venue).is_none());
        // The file still holds the old copy until someone writes it again;
        // taking it back keeps the move here.
        take(&mut mine, &id, first);
        assert_eq!(
            mine.task(&venue).unwrap().project_id.as_deref(),
            Some(home.as_str())
        );
        assert_eq!(mine.tasks.iter().filter(|t| t.id == venue).count(), 1);
    }

    #[test]
    fn newest_edit_wins_both_ways() {
        let (mut mine, id) = party();
        let mut theirs = AppData::default();
        take(&mut theirs, &id, doc_for(&mine, &id, &HashSet::new()));
        let cake = mine
            .tasks
            .iter()
            .find(|t| t.title == "Order cake")
            .unwrap()
            .id
            .clone();
        let t = theirs.tasks.iter_mut().find(|t| t.id == cake).unwrap();
        t.is_checked = true;
        t.assignee = Some("Ondrej".into());
        t.updated_at = Utc::now() + Duration::seconds(2);
        take(&mut mine, &id, doc_for(&theirs, &id, &HashSet::new()));
        let t = mine.task(&cake).unwrap();
        assert!(t.is_checked);
        assert_eq!(t.assignee.as_deref(), Some("Ondrej"));
        assert!(mine.project_by_name("Home").is_some());
    }
}
