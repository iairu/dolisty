//! Merging two copies of the data, for sync between computers and for
//! changes another program made to the data file.
//!
//! Every record carries the time it last changed. A merge keeps, for each
//! record, the copy that changed last; a deletion is remembered as a
//! tombstone and wins over any copy older than it.

use super::model::*;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// What one computer sends another: everything but its settings and
/// calendar files.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncDoc {
    pub tasks: Vec<Task>,
    pub projects: Vec<Project>,
    pub project_groups: Vec<ProjectGroup>,
    pub sections: Vec<Section>,
    pub action_logs: Vec<ActionLog>,
    pub unlocked_achievements: Vec<String>,
    pub filters: Vec<SavedFilter>,
    pub habits: Vec<Habit>,
    pub focus_sessions: Vec<FocusSession>,
    pub templates: Vec<Template>,
    pub tombstones: Vec<Tombstone>,
    /// Settings shared between your own devices through cloud sync; never
    /// sent to the people a project is shared with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<SharedSettings>,
}

/// Settings as they go to your other devices: everything but what belongs
/// to one device (see [`DEVICE_ONLY`]).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SharedSettings {
    pub updated_at: DateTime<Utc>,
    pub settings: serde_json::Value,
}

/// Settings each device keeps for itself: how it reaches the cloud and the
/// other computers, files and programs on it, its window.
pub const DEVICE_ONLY: &[&str] = &[
    "cloud",
    "sync",
    "icsExport",
    // The folder is one of this computer, and each writes its own backups.
    "autoExport",
    "sidebarOpen",
    "assistant",
    "mcp",
    "planDayLast",
    "lockAfterMinutes",
    "updatedAt",
    "globalHotkey",
    "closeToTray",
    // Each device posts only its own changes; synced webhooks would post
    // every change once per device.
    "webhooks",
    // Each page's sort, grouping, completed tasks and colours, as the
    // phones keep them: chosen on the device you look at.
    "viewPrefs",
    // One computer reads the mail folder; the others would race it.
    "mailInbox",
    // The picture is a file on this device.
    "background",
    "backgroundStrength",
    // Each device picks its profile; the profiles themselves are shared.
    "profile",
];

/// In shared settings: the id of the profile in use on the device that
/// sent them.
const IN_PROFILE: &str = "inProfile";

fn is_address(path: &str) -> bool {
    let p = path.trim().to_ascii_lowercase();
    ["https://", "http://", "webcal://", "webcals://"]
        .iter()
        .any(|s| p.starts_with(s))
}

impl SharedSettings {
    /// What of these settings goes to the other devices, if they were ever
    /// changed. Calendar syncs go without their links; live .ics files and
    /// calendar files on this computer stay here.
    pub fn of(s: &Settings) -> Option<SharedSettings> {
        let updated_at = s.updated_at?;
        let mut v = serde_json::to_value(s).ok()?;
        let obj = v.as_object_mut()?;
        for k in DEVICE_ONLY {
            obj.remove(*k);
        }
        let syncs: Vec<CalDavSettings> = s
            .calendar_syncs
            .iter()
            .filter(|c| c.service != "file")
            .map(|c| CalDavSettings {
                links: Vec::new(),
                ..c.clone()
            })
            .collect();
        obj.insert("calendarSyncs".into(), serde_json::to_value(syncs).ok()?);
        let feeds: Vec<&String> = s.calendar_files.iter().filter(|f| is_address(f)).collect();
        obj.insert("calendarFiles".into(), serde_json::to_value(feeds).ok()?);
        // The profiles, the one in use as it is now and named in "inProfile".
        if !s.profiles.is_empty() {
            let mut kept = s.clone();
            kept.keep_profile();
            for p in &mut kept.profiles {
                p.settings.retain(|k, _| !DEVICE_ONLY.contains(&k.as_str()));
            }
            obj.insert("profiles".into(), serde_json::to_value(kept.profiles).ok()?);
        }
        obj.insert(IN_PROFILE.into(), s.active_profile().into());
        Some(SharedSettings {
            updated_at,
            settings: v,
        })
    }

    /// These settings, taken into a device's own: what belongs to the
    /// device stays, and so does which task is which calendar item.
    pub fn apply(&self, local: &Settings) -> Settings {
        let Ok(mut v) = serde_json::to_value(local) else {
            return local.clone();
        };
        if let (Some(obj), Some(theirs)) = (v.as_object_mut(), self.settings.as_object()) {
            for (k, val) in theirs {
                if !DEVICE_ONLY.contains(&k.as_str()) {
                    obj.insert(k.clone(), val.clone());
                }
            }
        }
        let mut out: Settings = serde_json::from_value(v).unwrap_or_else(|_| local.clone());
        let mut syncs: Vec<CalDavSettings> = out
            .calendar_syncs
            .into_iter()
            .filter(|c| c.service != "file")
            .map(|mut c| {
                if let Some(mine) = local.calendar_syncs.iter().find(|m| m.id == c.id) {
                    c.links = mine.links.clone();
                    // The other device could not open its sign-ins (see
                    // `core::secrets`), or they come from a backup: that is
                    // no sign-out here.
                    if c.password.is_empty() && c.google_refresh_token.is_empty() {
                        c.password = mine.password.clone();
                        c.google_client_secret = mine.google_client_secret.clone();
                        c.google_refresh_token = mine.google_refresh_token.clone();
                    }
                }
                c
            })
            .collect();
        syncs.extend(
            local
                .calendar_syncs
                .iter()
                .filter(|c| c.service == "file")
                .cloned(),
        );
        out.calendar_syncs = syncs;
        let mut files: Vec<String> = local
            .calendar_files
            .iter()
            .filter(|f| !is_address(f))
            .cloned()
            .collect();
        for f in out.calendar_files {
            if is_address(&f) && !files.contains(&f) {
                files.push(f);
            }
        }
        out.calendar_files = files;
        // Without "inProfile" they come from a Dolisty that knows no
        // profiles, and count for the one in use here.
        if let Some(sender) = self.settings.get(IN_PROFILE).and_then(|v| v.as_str()) {
            out.follow_profile(sender, local, self.settings.get("profiles").is_some());
        }
        out.updated_at = Some(self.updated_at);
        out
    }
}

impl SyncDoc {
    /// Your own data with its settings, for your own cloud storage.
    pub fn with_settings(d: &AppData) -> SyncDoc {
        SyncDoc {
            settings: SharedSettings::of(&d.settings),
            ..SyncDoc::of(d)
        }
    }

    pub fn of(d: &AppData) -> SyncDoc {
        SyncDoc {
            tasks: d.tasks.clone(),
            projects: d.projects.clone(),
            project_groups: d.project_groups.clone(),
            sections: d.sections.clone(),
            action_logs: d.action_logs.clone(),
            unlocked_achievements: d.unlocked_achievements.clone(),
            filters: d.filters.clone(),
            habits: d.habits.clone(),
            focus_sessions: d.focus_sessions.clone(),
            templates: d.templates.clone(),
            tombstones: d.tombstones.clone(),
            settings: None,
        }
    }
    pub fn from_data(d: AppData) -> SyncDoc {
        SyncDoc {
            tasks: d.tasks,
            projects: d.projects,
            project_groups: d.project_groups,
            sections: d.sections,
            action_logs: d.action_logs,
            unlocked_achievements: d.unlocked_achievements,
            filters: d.filters,
            habits: d.habits,
            focus_sessions: d.focus_sessions,
            templates: d.templates,
            tombstones: d.tombstones,
            settings: d.shared_settings,
        }
    }
}

/// A record that can be merged: an id and the time it last changed.
pub trait Record: Clone + Serialize {
    fn rid(&self) -> &str;
    fn stamp(&self) -> DateTime<Utc>;
    fn set_stamp(&mut self, at: DateTime<Utc>);
}

macro_rules! record {
    ($t:ty, $field:ident) => {
        impl Record for $t {
            fn rid(&self) -> &str {
                &self.id
            }
            fn stamp(&self) -> DateTime<Utc> {
                self.$field
            }
            fn set_stamp(&mut self, at: DateTime<Utc>) {
                self.$field = at;
            }
        }
    };
}
record!(Task, updated_at);
record!(Project, updated_at);
record!(ProjectGroup, updated_at);
record!(Section, updated_at);
record!(SavedFilter, updated_at);
record!(Habit, updated_at);
record!(FocusSession, updated_at);
record!(Template, updated_at);

impl Record for ActionLog {
    fn rid(&self) -> &str {
        &self.id
    }
    fn stamp(&self) -> DateTime<Utc> {
        self.timestamp
    }
    // A log entry never changes; its time is when it happened.
    fn set_stamp(&mut self, _: DateTime<Utc>) {}
}

/// How many records a merge added, changed or removed here.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Merged {
    pub added: usize,
    pub changed: usize,
    pub removed: usize,
}

impl Merged {
    pub fn any(&self) -> bool {
        self.added + self.changed + self.removed > 0
    }
    fn add(&mut self, other: Merged) {
        self.added += other.added;
        self.changed += other.changed;
        self.removed += other.removed;
    }
}

fn merge_vec<T: Record>(
    local: &mut Vec<T>,
    remote: Vec<T>,
    graves: &HashMap<String, DateTime<Utc>>,
) -> Merged {
    let mut out = Merged::default();
    let index: HashMap<String, usize> = local
        .iter()
        .enumerate()
        .map(|(i, r)| (r.rid().to_string(), i))
        .collect();
    for r in remote {
        match index.get(r.rid()) {
            Some(&i) => {
                if r.stamp() > local[i].stamp() {
                    local[i] = r;
                    out.changed += 1;
                }
            }
            None => {
                if graves.get(r.rid()).is_none_or(|dead| r.stamp() > *dead) {
                    local.push(r);
                    out.added += 1;
                }
            }
        }
    }
    let before = local.len();
    local.retain(|r| graves.get(r.rid()).is_none_or(|dead| r.stamp() > *dead));
    out.removed = before - local.len();
    out
}

/// Bring `remote` into `local`. Both sides end up the same when each
/// merges the other's copy.
pub fn merge(local: &mut AppData, remote: SyncDoc) -> Merged {
    let mut graves: HashMap<String, DateTime<Utc>> = HashMap::new();
    for t in local.tombstones.iter().chain(remote.tombstones.iter()) {
        let e = graves.entry(t.id.clone()).or_insert(t.deleted_at);
        if t.deleted_at > *e {
            *e = t.deleted_at;
        }
    }
    let mut out = Merged::default();
    // Settings: the newer copy wins.
    if let Some(theirs) = remote.settings {
        if local
            .shared_settings
            .as_ref()
            .is_none_or(|mine| theirs.updated_at > mine.updated_at)
        {
            local.shared_settings = Some(theirs);
        }
    }
    out.add(merge_vec(&mut local.tasks, remote.tasks, &graves));
    out.add(merge_vec(&mut local.projects, remote.projects, &graves));
    out.add(merge_vec(
        &mut local.project_groups,
        remote.project_groups,
        &graves,
    ));
    out.add(merge_vec(&mut local.sections, remote.sections, &graves));
    out.add(merge_vec(
        &mut local.action_logs,
        remote.action_logs,
        &graves,
    ));
    out.add(merge_vec(&mut local.filters, remote.filters, &graves));
    out.add(merge_vec(&mut local.habits, remote.habits, &graves));
    out.add(merge_vec(
        &mut local.focus_sessions,
        remote.focus_sessions,
        &graves,
    ));
    out.add(merge_vec(&mut local.templates, remote.templates, &graves));
    for a in remote.unlocked_achievements {
        if !local.unlocked_achievements.contains(&a) {
            local.unlocked_achievements.push(a);
        }
    }
    local.action_logs.sort_by_key(|l| l.timestamp);
    // Keep tombstones for records that are still gone; forget old ones.
    let alive: HashSet<String> = all_ids(local).into_keys().collect();
    let horizon = Utc::now() - Duration::days(180);
    let mut stones: Vec<Tombstone> = graves
        .into_iter()
        .filter(|(id, at)| !alive.contains(id) && *at > horizon)
        .map(|(id, deleted_at)| Tombstone { id, deleted_at })
        .collect();
    stones.sort_by(|a, b| a.id.cmp(&b.id));
    local.tombstones = stones;
    super::store::normalise(local);
    out
}

/// Put what was added in `made`, an empty start made while the data file
/// could not be read, into the saved data. Its settings are left out.
pub fn carry_over(saved: &mut AppData, mut made: AppData) {
    // The Default group is made at every empty start: the saved one counts.
    made.project_groups
        .retain(|g| g.id != crate::core::model::DEFAULT_GROUP);
    made.shared_settings = None;
    saved.trash.append(&mut made.trash);
    merge(saved, SyncDoc::from_data(made));
}

fn hash_of<T: Record>(r: &T) -> u64 {
    let mut copy = r.clone();
    copy.set_stamp(DateTime::<Utc>::UNIX_EPOCH);
    let mut h = DefaultHasher::new();
    serde_json::to_string(&copy)
        .unwrap_or_default()
        .hash(&mut h);
    h.finish()
}

fn hashes<T: Record>(v: &[T], out: &mut HashMap<String, u64>) {
    for r in v {
        out.insert(r.rid().to_string(), hash_of(r));
    }
}

fn all_ids(d: &AppData) -> HashMap<String, u64> {
    let mut out = HashMap::new();
    hashes(&d.tasks, &mut out);
    hashes(&d.projects, &mut out);
    hashes(&d.project_groups, &mut out);
    hashes(&d.sections, &mut out);
    hashes(&d.action_logs, &mut out);
    hashes(&d.filters, &mut out);
    hashes(&d.habits, &mut out);
    hashes(&d.focus_sessions, &mut out);
    hashes(&d.templates, &mut out);
    out
}

/// Notices which records changed since it last looked, stamps them, and
/// remembers the ones that went away. With it, no edit anywhere in the app
/// has to remember to stamp its record.
#[derive(Default)]
pub struct Tracker {
    seen: HashMap<String, u64>,
}

impl Tracker {
    pub fn new(d: &AppData) -> Tracker {
        Tracker { seen: all_ids(d) }
    }
    /// Look again without stamping anything (after a merge).
    pub fn reset(&mut self, d: &AppData) {
        self.seen = all_ids(d);
    }
    /// Stamp what changed and bury what is gone. Returns whether anything did.
    pub fn stamp(&mut self, d: &mut AppData) -> bool {
        let now = Utc::now();
        let mut any = false;
        let mut touched: HashSet<String> = HashSet::new();
        let current = all_ids(d);
        for (id, h) in &current {
            if self.seen.get(id) != Some(h) {
                touched.insert(id.clone());
            }
        }
        fn bump<T: Record>(v: &mut [T], ids: &HashSet<String>, now: DateTime<Utc>) {
            for r in v.iter_mut().filter(|r| ids.contains(r.rid())) {
                if r.stamp() < now {
                    r.set_stamp(now);
                }
            }
        }
        if !touched.is_empty() {
            any = true;
            bump(&mut d.tasks, &touched, now);
            bump(&mut d.projects, &touched, now);
            bump(&mut d.project_groups, &touched, now);
            bump(&mut d.sections, &touched, now);
            bump(&mut d.filters, &touched, now);
            bump(&mut d.habits, &touched, now);
            bump(&mut d.focus_sessions, &touched, now);
            bump(&mut d.templates, &touched, now);
            // A record that is here again is no longer deleted.
            d.tombstones.retain(|t| !touched.contains(&t.id));
        }
        let gone: Vec<String> = self
            .seen
            .keys()
            .filter(|id| !current.contains_key(*id))
            .filter(|id| !d.tombstones.iter().any(|t| t.id == **id))
            .cloned()
            .collect();
        if !gone.is_empty() {
            any = true;
            d.bury(gone);
        }
        self.seen = current;
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Going back to an earlier day reaches the other device, and nothing
    /// of the present comes back from it.
    #[test]
    fn going_back_wins_on_the_other_device_too() {
        let task = |id: &str, title: &str| Task {
            id: id.into(),
            title: title.into(),
            ..Task::default()
        };
        let older = AppData {
            tasks: vec![task("deleted", "Deleted since"), task("edited", "Before")],
            ..AppData::default()
        };
        let mut here = older.clone();
        let mut tracker = Tracker::new(&here);
        here.tasks.remove(0);
        here.tasks[0].title = "After".into();
        here.tasks.push(task("new", "New since"));
        here.settings.theme = "dark".into();
        tracker.stamp(&mut here);
        let mut there = here.clone();
        std::thread::sleep(std::time::Duration::from_millis(5));

        here.go_back(older);
        tracker.stamp(&mut here);
        assert_eq!(here.settings.theme, "dark");
        // What the other device still has comes in, then goes the other way.
        merge(&mut here, SyncDoc::of(&there));
        merge(&mut there, SyncDoc::of(&here));
        for d in [&here, &there] {
            let mut titles: Vec<&str> = d.tasks.iter().map(|t| t.title.as_str()).collect();
            titles.sort();
            assert_eq!(titles, ["Before", "Deleted since"]);
        }
    }

    fn task(id: &str, title: &str, secs: i64) -> Task {
        Task {
            id: id.into(),
            title: title.into(),
            updated_at: DateTime::<Utc>::from_timestamp(1_700_000_000 + secs, 0).unwrap(),
            ..Task::default()
        }
    }

    #[test]
    fn the_newer_copy_wins_both_ways() {
        let mut a = AppData::default();
        let mut b = AppData::default();
        a.tasks = vec![task("1", "old", 0), task("2", "only a", 0)];
        b.tasks = vec![task("1", "new", 10), task("3", "only b", 0)];
        let from_a = SyncDoc::of(&a);
        let got = merge(&mut a, SyncDoc::of(&b));
        assert_eq!(got.added, 1);
        assert!(got.changed >= 1);
        merge(&mut b, from_a);
        let titles = |d: &AppData| {
            let mut t: Vec<String> = d.tasks.iter().map(|t| t.title.clone()).collect();
            t.sort();
            t
        };
        assert_eq!(titles(&a), vec!["new", "only a", "only b"]);
        assert_eq!(titles(&a), titles(&b));
        assert!(
            !merge(&mut a, SyncDoc::of(&b)).any(),
            "a second merge changes nothing"
        );
    }

    #[test]
    fn deletions_travel_and_later_edits_survive_them() {
        let mut a = AppData {
            tasks: vec![task("1", "keep", 0), task("2", "delete me", 0)],
            ..Default::default()
        };
        let mut b = AppData::default();
        merge(&mut b, SyncDoc::of(&a));
        let mut tracker = Tracker::new(&a);
        a.tasks.retain(|t| t.id != "2");
        assert!(tracker.stamp(&mut a));
        assert_eq!(a.tombstones.len(), 1);
        let got = merge(&mut b, SyncDoc::of(&a));
        assert_eq!(got.removed, 1);
        assert_eq!(b.tasks.len(), 1);
        // An edit made after the deletion brings the task back.
        let mut revived = task("2", "edited later", 0);
        revived.updated_at = Utc::now() + Duration::seconds(5);
        b.tasks.push(revived);
        merge(&mut a, SyncDoc::of(&b));
        assert!(a.task("2").is_some());
        assert!(a.tombstones.is_empty());
    }

    #[test]
    fn the_tracker_stamps_only_what_changed() {
        let mut d = AppData {
            tasks: vec![task("1", "a", 0), task("2", "b", 0)],
            ..Default::default()
        };
        let mut tracker = Tracker::new(&d);
        assert!(!tracker.stamp(&mut d));
        d.tasks[0].title = "changed".into();
        assert!(tracker.stamp(&mut d));
        assert!(d.tasks[0].updated_at > d.tasks[1].updated_at);
        let stamp = d.tasks[0].updated_at;
        assert!(!tracker.stamp(&mut d));
        assert_eq!(d.tasks[0].updated_at, stamp);
    }

    #[test]
    fn unticking_on_one_computer_takes_the_karma_away_on_the_other() {
        let mut a = AppData::default();
        let id = a
            .add_parsed(
                crate::core::parser::parse("Task", chrono::Local::now().naive_local()),
                &Default::default(),
            )
            .unwrap();
        a.toggle(&id, chrono::Local::now().naive_local());
        let mut b = AppData::default();
        merge(&mut b, SyncDoc::of(&a));
        assert_eq!(
            crate::core::karma::karma(&b, crate::core::ops::today()).completed,
            1
        );
        let mut tracker = Tracker::new(&a);
        a.toggle(&id, chrono::Local::now().naive_local());
        tracker.stamp(&mut a);
        merge(&mut b, SyncDoc::of(&a));
        assert_eq!(
            crate::core::karma::karma(&b, crate::core::ops::today()).completed,
            0
        );
        assert!(!b.task(&id).unwrap().is_checked);
    }

    #[test]
    fn settings_travel_between_your_devices() {
        use chrono::TimeZone;
        let at = |m| Utc.with_ymd_and_hms(2026, 12, 11, 12, m, 0).unwrap();
        // The laptop syncs Google calendars with projects and uses Dropbox.
        let mut laptop = Settings {
            theme: "nord".into(),
            calendar_events_as_tasks: true,
            ..Settings::default()
        };
        laptop.cloud.provider = "dropbox".into();
        laptop.cloud.dropbox_token = "laptop-token".into();
        laptop.calendar_files = vec![
            "/home/me/work.ics".into(),
            "https://example.com/feed.ics".into(),
        ];
        laptop.calendar_syncs = vec![
            CalDavSettings {
                id: "g1".into(),
                enabled: true,
                service: "google".into(),
                user: "me@gmail.com".into(),
                password: "app pass word here".into(),
                calendar_url: "https://www.google.com/calendar/dav/me@gmail.com/events/".into(),
                view: "project:work".into(),
                links: vec![CalDavLink {
                    task_id: "t".into(),
                    ..CalDavLink::default()
                }],
                ..CalDavSettings::default()
            },
            CalDavSettings {
                id: "f1".into(),
                service: "file".into(),
                calendar_url: "/home/me/upcoming.ics".into(),
                ..CalDavSettings::default()
            },
        ];
        assert!(
            SharedSettings::of(&laptop).is_none(),
            "never changed: nothing to share"
        );
        laptop.updated_at = Some(at(5));
        let shared = SharedSettings::of(&laptop).unwrap();
        let text = serde_json::to_string(&shared).unwrap();
        assert!(
            !text.contains("laptop-token"),
            "how a device reaches the cloud stays there"
        );
        assert!(!text.contains("/home/me"), "files on the laptop stay there");
        assert!(
            text.contains("app pass word here"),
            "the sign-in goes, inside the encrypted file"
        );

        // The desktop has its own Dropbox sign-in, a live file and links.
        let mut desk = Settings {
            calendar_files: vec!["C:/cal.ics".into()],
            ..Settings::default()
        };
        desk.cloud.dropbox_token = "desk-token".into();
        desk.calendar_syncs = vec![CalDavSettings {
            id: "f2".into(),
            service: "file".into(),
            calendar_url: "C:/up.ics".into(),
            ..CalDavSettings::default()
        }];
        desk.updated_at = Some(at(1));
        let after = shared.apply(&desk);
        assert_eq!(after.theme, "nord");
        assert!(after.calendar_events_as_tasks);
        assert_eq!(after.cloud.dropbox_token, "desk-token");
        assert_eq!(after.updated_at, Some(at(5)));
        let ids: Vec<&str> = after.calendar_syncs.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["g1", "f2"]);
        assert!(
            after.calendar_syncs[0].links.is_empty(),
            "each device keeps its own links"
        );
        assert_eq!(
            after.calendar_files,
            vec!["C:/cal.ics", "https://example.com/feed.ics"]
        );

        // Profiles go along, but each device stays in its own.
        let work = laptop.add_profile("Work");
        laptop.theme = "dracula".into();
        laptop.background = "laptop.jpg".into();
        let shared_profiles = SharedSettings::of(&laptop).unwrap();
        assert!(!serde_json::to_string(&shared_profiles)
            .unwrap()
            .contains("laptop.jpg"));
        desk.background = "desk.jpg".into();
        let mut after = shared_profiles.apply(&desk);
        assert_eq!(after.theme, "nord", "the default profile, not Work");
        assert_eq!(after.background, "desk.jpg");
        assert!(after.switch_profile(&work));
        assert_eq!(after.theme, "dracula");
        after.background = "desk-work.jpg".into();
        after.updated_at = Some(at(6));
        // Back on the laptop, a change made in Work arrives, and its own
        // picture stays.
        after.focus_minutes = 40;
        let back = SharedSettings::of(&after).unwrap().apply(&laptop);
        assert_eq!(back.active_profile(), work);
        assert_eq!((back.focus_minutes, back.background.as_str()), (40, "laptop.jpg"));
        // Deleted on the laptop: the desk goes on in the one used there.
        laptop.delete_profile(&work);
        let after = SharedSettings::of(&laptop).unwrap().apply(&after);
        assert_eq!((after.active_profile(), after.theme.as_str()), ("default", "nord"));

        // Merging copies keeps the newer settings.
        let mut merged = AppData::default();
        merge(
            &mut merged,
            SyncDoc {
                settings: Some(shared.clone()),
                ..SyncDoc::default()
            },
        );
        let older = SharedSettings {
            updated_at: at(2),
            settings: serde_json::json!({"theme": "sakura"}),
        };
        merge(
            &mut merged,
            SyncDoc {
                settings: Some(older),
                ..SyncDoc::default()
            },
        );
        assert_eq!(SyncDoc::from_data(merged).settings, Some(shared));
    }
}
