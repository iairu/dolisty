//! Settings profiles: named sets of the settings that say how Dolisty looks
//! and behaves, such as one for work and one for home.
//!
//! The settings in use belong to the active profile, so there is nothing to
//! save by hand: a switch puts them away in it and takes out the other
//! profile's. Sign-ins, sync, folders and the language are the same in every
//! profile. The profiles go to your other devices with the settings; which
//! one is active is each device's own choice.

use super::model::{new_id, Settings};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The profile everybody starts with. It is not in the list until a second
/// one is made.
pub const DEFAULT: &str = "default";

/// The settings a profile keeps, by their name in the data file. Everything
/// else stays as it is in a switch; a new setting joins only when it is
/// listed here, so no password ends up in a profile by accident.
pub const KEPT: &[&str] = &[
    "theme",
    "lastLightTheme",
    "lastDarkTheme",
    "background",
    "backgroundStrength",
    "fontSize",
    "interfaceZoom",
    "interfaceFont",
    "smoothFont",
    "compactMode",
    "keyboardHints",
    "gameMode",
    "sparkles",
    "animations",
    "animationsAlways",
    "confirmDelete",
    "notifications",
    "notificationMode",
    "notificationSound",
    "skipDoneReminders",
    "completionSound",
    "defaultView",
    "defaultSort",
    "defaultGroupBy",
    "firstDayOfWeek",
    "calendarSnapMinutes",
    "calendarColour",
    "showCompleted",
    "defaultReminderTime",
    "focusMinutes",
    "breakMinutes",
    "planDayPrompt",
    "reviewDay",
];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Profile {
    pub id: String,
    /// Empty for the first profile until it is renamed: shown as "Default".
    pub name: String,
    /// Its settings as they were when it was last left.
    pub settings: Map<String, Value>,
}

impl Profile {
    pub fn label(&self) -> &str {
        if self.name.is_empty() {
            crate::i18n::t("Default")
        } else {
            &self.name
        }
    }
}

fn object(s: &Settings) -> Map<String, Value> {
    match serde_json::to_value(s) {
        Ok(Value::Object(map)) => map,
        _ => Map::new(),
    }
}

/// `s` with the kept settings in `values`. A value this version cannot read
/// (from a newer Dolisty) is left out, not the whole profile.
fn with(s: &Settings, values: &Map<String, Value>) -> Settings {
    let mut all = object(s);
    let mut out = s.clone();
    for (key, value) in values {
        if !KEPT.contains(&key.as_str()) {
            continue;
        }
        let before = all.insert(key.clone(), value.clone());
        match serde_json::from_value(Value::Object(all.clone())) {
            Ok(read) => out = read,
            Err(_) => match before {
                Some(before) => {
                    all.insert(key.clone(), before);
                }
                None => {
                    all.remove(key);
                }
            },
        }
    }
    out
}

impl Settings {
    /// The id of the profile in use.
    pub fn active_profile(&self) -> &str {
        if self.profile.is_empty() {
            DEFAULT
        } else {
            &self.profile
        }
    }

    /// The settings in use, as the active profile would keep them.
    pub fn profile_values(&self) -> Map<String, Value> {
        let mut all = object(self);
        all.retain(|key, _| KEPT.contains(&key.as_str()));
        all
    }

    /// Put the settings in use away in the active profile.
    pub(crate) fn keep_profile(&mut self) {
        let values = self.profile_values();
        let active = self.active_profile().to_string();
        if let Some(p) = self.profiles.iter_mut().find(|p| p.id == active) {
            p.settings = values;
        }
    }

    /// A new profile that starts as a copy of the one in use, which it
    /// then replaces. Returns its id.
    pub fn add_profile(&mut self, name: &str) -> String {
        if self.profiles.is_empty() {
            self.profile = DEFAULT.into();
            self.profiles.push(Profile {
                id: DEFAULT.into(),
                ..Profile::default()
            });
        }
        self.keep_profile();
        let id = new_id();
        self.profiles.push(Profile {
            id: id.clone(),
            name: name.trim().into(),
            settings: self.profile_values(),
        });
        self.profile = id.clone();
        id
    }

    /// Use another profile. Returns whether there was a switch.
    pub fn switch_profile(&mut self, id: &str) -> bool {
        if id == self.active_profile() {
            return false;
        }
        let Some(values) = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.settings.clone())
        else {
            return false;
        };
        self.keep_profile();
        *self = with(self, &values);
        self.profile = id.into();
        true
    }

    pub fn rename_profile(&mut self, id: &str, name: &str) {
        if let Some(p) = self.profiles.iter_mut().find(|p| p.id == id) {
            p.name = name.trim().into();
        }
    }

    /// Delete a profile. The one in use gives way to the first of the
    /// others; the last one left cannot be deleted.
    pub fn delete_profile(&mut self, id: &str) {
        if self.profiles.len() < 2 || !self.profiles.iter().any(|p| p.id == id) {
            return;
        }
        if self.active_profile() == id {
            if let Some(next) = self.profiles.iter().find(|p| p.id != id) {
                let next = next.id.clone();
                self.switch_profile(&next);
            }
        }
        self.profiles.retain(|p| p.id != id);
    }

    /// After settings came from another device, where the profile `sender`
    /// is in use: this device goes on in its own profile, unless that one was
    /// deleted there. `mine` are this device's settings from before, and
    /// `sent` says whether the other device had profiles to send.
    pub(crate) fn follow_profile(&mut self, sender: &str, mine: &Settings, sent: bool) {
        let device_only = |key: &str| super::sync::DEVICE_ONLY.contains(&key);
        let mut before = mine.clone();
        before.keep_profile();
        let arrived = self.profile_values();
        for p in &mut self.profiles {
            if !sent {
                // It knows of no profiles yet: its settings are the default's.
                if p.id == sender {
                    p.settings = arrived.clone();
                }
            }
            // Each profile keeps what is this device's own.
            if let Some(own) = before.profiles.iter().find(|m| m.id == p.id) {
                for (key, value) in own.settings.iter().filter(|(k, _)| device_only(k)) {
                    p.settings.insert(key.clone(), value.clone());
                }
            }
        }
        let own = mine.active_profile();
        for id in [own, sender] {
            if let Some(p) = self.profiles.iter().find(|p| p.id == id) {
                let (id, values) = (p.id.clone(), p.settings.clone());
                *self = with(self, &values);
                self.profile = id;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kept_setting_exists() {
        let all = object(&Settings::default());
        for key in KEPT {
            assert!(all.contains_key(*key), "no setting named {key}");
        }
    }

    #[test]
    fn a_switch_swaps_looks_and_leaves_sign_ins() {
        let mut s = Settings {
            theme: "light".into(),
            ..Settings::default()
        };
        let work = s.add_profile(" Work ");
        assert_eq!(s.active_profile(), work);
        assert_eq!(s.profiles[1].name, "Work");
        s.theme = "nord".into();
        s.game_mode = false;
        s.cloud.dropbox_token = "token".into();
        assert!(s.switch_profile(DEFAULT));
        assert_eq!((s.theme.as_str(), s.game_mode), ("light", true));
        assert_eq!(s.cloud.dropbox_token, "token");
        // What is changed now belongs to the default profile.
        s.focus_minutes = 50;
        assert!(s.switch_profile(&work));
        assert_eq!((s.theme.as_str(), s.game_mode), ("nord", false));
        assert_eq!(s.focus_minutes, 25);
        assert!(!s.switch_profile(&work) && !s.switch_profile("gone"));
        s.switch_profile(DEFAULT);
        assert_eq!(s.focus_minutes, 50);
        let kept = serde_json::to_string(&s.profiles).unwrap();
        assert!(!kept.contains("token"));
    }

    #[test]
    fn deleting_the_active_profile_goes_back_to_another() {
        let mut s = Settings::default();
        s.delete_profile(DEFAULT);
        let work = s.add_profile("Work");
        s.theme = "nord".into();
        s.delete_profile(&work);
        assert_eq!(s.active_profile(), DEFAULT);
        assert_eq!(s.theme, "system");
        assert_eq!(s.profiles.len(), 1);
        s.delete_profile(DEFAULT);
        assert_eq!(s.profiles.len(), 1);
    }

    #[test]
    fn a_value_from_a_newer_version_does_not_spoil_the_rest() {
        let mut s = Settings::default();
        let work = s.add_profile("Work");
        s.theme = "nord".into();
        s.switch_profile(DEFAULT);
        let kept = &mut s.profiles[1].settings;
        kept.insert("focusMinutes".into(), "long".into());
        kept.insert("dropboxToken".into(), "no".into());
        assert!(s.switch_profile(&work));
        assert_eq!((s.theme.as_str(), s.focus_minutes), ("nord", 25));
    }
}
