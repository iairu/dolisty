//! Shared projects and assignees for the phone and Mac apps: who a task is
//! for, your name, and sharing a project through a WebDAV file (see
//! `dolisty::cloud::shares`).

use super::*;
use dolisty::core::model::ShareSettings;

/// A shared project, as Settings and the project screen show it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct ShareInfo {
    /// Empty until a joined project has been read.
    pub project_id: String,
    pub project_name: String,
    pub address: String,
    pub user: String,
    pub members: Vec<String>,
    pub busy: bool,
    /// "Last synced at 10:42:05."
    pub last_sync: Option<String>,
    pub error: Option<String>,
}

#[uniffi::export]
impl Dolisty {
    /// Assign a task to someone, or to nobody with `None`. A typed name
    /// takes the spelling of someone already known ("anna" → "Anna").
    pub fn set_assignee(&self, id: String, name: Option<String>) -> bool {
        let name = {
            let s = self.lock();
            name.map(|n| n.trim().trim_start_matches('+').trim().to_string())
                .filter(|n| !n.is_empty())
                .map(|n| s.data.member_name(&n))
        };
        self.edit(&id, "assignee", |t| t.assignee = name)
    }

    /// Everyone a task can be assigned to: you, the members of shared
    /// projects and anyone assigned before.
    pub fn people(&self) -> Vec<String> {
        self.lock().data.people()
    }

    /// How the others in a shared project see you.
    pub fn your_name(&self) -> String {
        self.lock().data.settings.your_name.clone()
    }

    pub fn set_your_name(&self, name: String) {
        let mut s = self.lock();
        s.data.settings.your_name = name.trim().to_string();
        s.commit();
    }

    /// The shared projects on this device.
    pub fn shares(&self) -> Vec<ShareInfo> {
        let s = self.lock();
        s.data
            .settings
            .shares
            .iter()
            .map(|share| {
                let status = s.shares.status(share).unwrap_or_default();
                let project = s.data.project(&share.project_id);
                ShareInfo {
                    project_id: share.project_id.clone(),
                    project_name: if project.is_some() {
                        s.data.project_name(Some(&share.project_id))
                    } else {
                        dolisty::i18n::t("Waiting for the project…").to_string()
                    },
                    address: share.webdav_url.clone(),
                    user: share.webdav_user.clone(),
                    members: project.map(|p| p.members.clone()).unwrap_or_default(),
                    busy: status.busy,
                    last_sync: status
                        .last_sync
                        .map(|at| tf!("Last synced at {time}.", time = at.format("%H:%M:%S"))),
                    error: status.error,
                }
            })
            .collect()
    }

    /// Share a project through a file at `address` (a WebDAV file or
    /// folder address), or join one with an empty `project_id`. Checks the
    /// server: call it off the main thread. Returns an error, or `None`.
    pub fn share_project(
        &self,
        project_id: String,
        address: String,
        user: String,
        password: String,
        passphrase: String,
    ) -> Option<String> {
        if let Some(e) = passphrase_problem(&passphrase) {
            return Some(e);
        }
        let address = address.trim().to_string();
        if address.is_empty() {
            return Some(dolisty::i18n::t("Type the file's address.").into());
        }
        let user = user.trim().to_string();
        let (folder, file) = cloud::split_address(&address);
        if let Err(e) = pollster::block_on(cloud::webdav_check_file(
            folder.to_string(),
            file.to_string(),
            user.clone(),
            password.clone(),
        )) {
            return Some(e);
        }
        let settings = ShareSettings {
            project_id: project_id.clone(),
            webdav_url: address,
            webdav_user: user,
            webdav_password: password,
            passphrase: passphrase.trim().to_string(),
        };
        let mut s = self.lock();
        let me = s.data.settings.your_name.trim().to_string();
        if project_id.is_empty() {
            s.data.settings.shares.push(settings);
        } else {
            let shares = &mut s.data.settings.shares;
            match shares.iter_mut().find(|x| x.project_id == project_id) {
                Some(x) => *x = settings,
                None => shares.push(settings),
            }
            if !me.is_empty() {
                if let Some(p) = s.data.projects.iter_mut().find(|p| p.id == project_id) {
                    if !p.members.iter().any(|m| m.eq_ignore_ascii_case(&me)) {
                        p.members.push(me);
                    }
                }
            }
        }
        s.commit();
        s.tick();
        None
    }

    /// Stop sharing a project on this device. Its tasks stay.
    pub fn stop_share(&self, project_id: String) {
        let mut s = self.lock();
        s.data
            .settings
            .shares
            .retain(|x| x.project_id != project_id);
        s.commit();
        s.tick();
    }

    /// Look at the shared files now.
    pub fn share_sync_now(&self) {
        let mut s = self.lock();
        s.tick();
        s.shares.poke();
    }
}
