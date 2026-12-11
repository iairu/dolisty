//! Shared projects while they run: one encrypted file per shared project in
//! a WebDAV folder the members can all reach, kept in step with the
//! project's records here (see `core::share` for what goes in it).

use super::{Config, Status, Sync};
use crate::core::model::{AppData, ShareSettings};
use crate::core::share;
use std::collections::HashSet;
use std::sync::Arc;

type Wake = Arc<dyn Fn() + Send + std::marker::Sync>;

struct Run {
    config: Config,
    /// The project, once known (a person who joins learns it from the file).
    project_id: String,
    sync: Sync,
    /// Every record id the file has held, so deletions are shared.
    seen: HashSet<String>,
}

/// The shared projects that are on.
#[derive(Default)]
pub struct Shares {
    runs: Vec<Run>,
}

/// What a share's settings ask the file sync for; `None` while incomplete.
pub fn config_of(s: &ShareSettings) -> Option<Config> {
    if s.webdav_url.trim().is_empty() || s.passphrase.trim().is_empty() {
        return None;
    }
    Some(Config::shared(
        &s.webdav_url,
        s.webdav_user.clone(),
        s.webdav_password.clone(),
        s.passphrase.clone(),
    ))
}

/// What a tick brought in.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Took {
    /// Records changed here.
    pub data: bool,
    /// A joined share learned its project (Settings changed).
    pub settings: bool,
}

impl Shares {
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// Start and stop shares to match Settings, then take in what arrived.
    pub fn tick(
        &mut self,
        data: &mut AppData,
        wake: Wake,
        before_merge: &mut dyn FnMut(&mut AppData),
    ) -> Took {
        let wanted: Vec<(Config, String)> = data
            .settings
            .shares
            .iter()
            .filter_map(|s| config_of(s).map(|c| (c, s.project_id.clone())))
            .collect();
        self.runs
            .retain(|r| wanted.iter().any(|(c, _)| *c == r.config));
        for (config, project_id) in wanted {
            if self.runs.iter().any(|r| r.config == config) {
                continue;
            }
            let doc = if project_id.is_empty() {
                Default::default()
            } else {
                share::doc_for(data, &project_id, &HashSet::new())
            };
            let w = wake.clone();
            self.runs.push(Run {
                sync: Sync::start_doc(config.clone(), doc, move || w()),
                config,
                project_id,
                seen: HashSet::new(),
            });
        }
        let mut took = Took::default();
        for run in &mut self.runs {
            let docs = run.sync.received();
            if !docs.is_empty() {
                before_merge(data);
            }
            for doc in docs {
                if run.project_id.is_empty() {
                    let Some(p) = share::project_of(&doc) else {
                        continue;
                    };
                    run.project_id = p.id.clone();
                    for s in &mut data.settings.shares {
                        if config_of(s).as_ref() == Some(&run.config) {
                            s.project_id = run.project_id.clone();
                        }
                    }
                    took.settings = true;
                }
                run.seen.extend(share::ids(&doc).map(String::from));
                let merged = share::take(data, &run.project_id, doc);
                took.data |= merged.any();
            }
            // Say who is in it: you join the members the first time.
            let me = data.settings.your_name.trim().to_string();
            if !me.is_empty() {
                if let Some(p) = data.projects.iter_mut().find(|p| p.id == run.project_id) {
                    if !p.members.iter().any(|m| m.eq_ignore_ascii_case(&me)) {
                        p.members.push(me);
                        p.updated_at = chrono::Utc::now();
                        took.data = true;
                    }
                }
            }
        }
        took
    }

    /// Hand each share its project's records as they are now.
    pub fn publish(&mut self, data: &AppData) {
        for run in &mut self.runs {
            if run.project_id.is_empty() {
                continue;
            }
            let doc = share::doc_for(data, &run.project_id, &run.seen);
            run.seen.extend(share::ids(&doc).map(String::from));
            run.sync.publish_doc(doc);
        }
    }

    /// How the share of this project is doing.
    pub fn status(&self, settings: &ShareSettings) -> Option<Status> {
        let config = config_of(settings)?;
        self.runs
            .iter()
            .find(|r| r.config == config)
            .map(|r| r.sync.status())
    }

    pub fn poke(&self) {
        for r in &self.runs {
            r.sync.poke();
        }
    }
}
