//! Finding a setting by its name: the search field on the Settings page
//! (and the command palette) look through this table, scroll to the setting
//! and light it up for a moment.
//!
//! A new setting gets a line in [`SETTINGS`] and a `.named("…")` with the
//! same English text on what is drawn for it. A test checks that each line
//! leads somewhere.

use super::app::App;
use super::palette::{plain, score};
use super::theme;
use crate::i18n::{mark, t};
use eframe::egui::{self, CornerRadius, Id, Key, Stroke, StrokeKind};

pub struct Setting {
    /// The heading it is under.
    pub section: &'static str,
    /// Its name on the page; the section's for the section itself.
    pub name: &'static str,
    /// More English words it is found by.
    words: &'static str,
    has: Has,
}

/// Where a setting exists.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Has {
    Everywhere,
    /// Not in the web app.
    Desktop,
    /// Where computers can sync over the network.
    Network,
    /// Where a system-wide shortcut can be set.
    Hotkey,
}

impl Setting {
    pub fn shown(&self) -> bool {
        match self.has {
            Has::Everywhere => true,
            Has::Desktop => !crate::WEB,
            Has::Network => crate::net::AVAILABLE,
            Has::Hotkey => crate::hotkey::AVAILABLE,
        }
    }

    /// What it is found by besides its name: other words, its section and
    /// the English name.
    pub(crate) fn others(&self) -> String {
        plain(&format!("{} {} {}", self.words, self.name, t(self.section)))
    }
}

const fn set(
    section: &'static str,
    name: &'static str,
    words: &'static str,
    has: Has,
) -> Setting {
    Setting {
        section,
        name,
        words,
        has,
    }
}

use Has::{Desktop, Everywhere, Hotkey, Network};

const LOOKS: &str = mark("Appearance");
const GAME: &str = mark("Game mode");
const PREFERENCES: &str = mark("Preferences");
const PROFILES: &str = mark("Profiles");
const AUTO_EXPORT: &str = mark("Auto export");
const REMINDERS: &str = mark("Reminders and focus");
const SYNC: &str = mark("Sync between computers");
const CALENDARS: &str = mark("Calendars");
const CALENDAR_SYNC: &str = mark("Calendar sync");
const HOTKEY: &str = mark("Quick add from anywhere");
const CLOUD: &str = mark("Cloud sync");
const SHARED: &str = mark("Shared projects");
const ASSISTANT: &str = mark("Assistant");
const INTEGRATIONS: &str = mark("Integrations");
const TERMINAL: &str = mark("Terminal command");
const DATA: &str = mark("Data");
const LOCK: &str = mark("App lock");
const CAPTURE: &str = mark("Save from other apps");
const HELP: &str = mark("Help");
const SHORTCUTS: &str = mark("Keyboard shortcuts");
const ABOUT: &str = mark("About");
const DANGER: &str = mark("Danger zone");

pub static SETTINGS: &[Setting] = &[
    set(LOOKS, LOOKS, "look design", Everywhere),
    set(LOOKS, "Language", "translation", Everywhere),
    set(LOOKS, "Theme", "color colour dark light", Everywhere),
    set(LOOKS, "Light theme", "color colour", Everywhere),
    set(LOOKS, "Dark theme", "color colour night", Everywhere),
    set(LOOKS, "Interface zoom", "text size bigger smaller scale", Everywhere),
    set(LOOKS, "Font", "typeface letters text", Desktop),
    set(LOOKS, "Smooth font", "cleartype antialiasing sharp blurry text", Everywhere),
    set(LOOKS, "Compact mode", "layout rows density", Everywhere),
    set(LOOKS, "Show keyboard hints on buttons", "shortcuts keys", Everywhere),
    set(LOOKS, "Animations", "motion accessibility reduce", Everywhere),
    set(LOOKS, "Background picture", "image photo wallpaper", Everywhere),
    set(GAME, GAME, "karma levels points achievements", Everywhere),
    set(GAME, "Sparkle when a task is completed", "animation effect", Everywhere),
    set(PREFERENCES, PREFERENCES, "", Everywhere),
    set(PREFERENCES, "Default view", "start list board calendar", Everywhere),
    set(PREFERENCES, "Default sort", "order", Everywhere),
    set(PREFERENCES, "Default grouping", "group", Everywhere),
    set(PREFERENCES, "Week starts on", "monday sunday first day", Everywhere),
    set(PREFERENCES, "Calendar snapping", "drag minutes", Everywhere),
    set(PREFERENCES, "Ask before deleting tasks", "confirm delete", Everywhere),
    set(PREFERENCES, "Reminders", "notifications", Everywhere),
    set(PREFERENCES, "Play a sound with each reminder", "mute", Everywhere),
    set(PREFERENCES, "Skip reminders of tasks completed before their time", "done", Everywhere),
    set(PREFERENCES, "Play a sound when a task is completed", "mute", Everywhere),
    set(PROFILES, PROFILES, "work home switch", Everywhere),
    set(AUTO_EXPORT, AUTO_EXPORT, "backup", Desktop),
    set(AUTO_EXPORT, "Write a backup file on a timer", "save encrypt password days keep folder", Desktop),
    set(AUTO_EXPORT, "Restore a backup…", "recover new computer", Desktop),
    set(REMINDERS, REMINDERS, "", Everywhere),
    set(REMINDERS, "Tasks with only a date", "remind time notification", Everywhere),
    set(REMINDERS, "Focus timer", "pomodoro work break minutes", Everywhere),
    set(REMINDERS, "Planning", "plan my day", Everywhere),
    set(SYNC, SYNC, "network lan", Network),
    set(SYNC, "Sync with my other computers", "network lan", Network),
    set(SYNC, "Sync code", "password", Network),
    set(SYNC, "This computer's name", "device", Network),
    set(SYNC, "Other computers", "address ip peers", Network),
    set(CALENDARS, CALENDARS, "ics", Everywhere),
    set(CALENDARS, "Keep an .ics copy", "outlook thunderbird export", Desktop),
    set(CALENDARS, "Show events from", "ics google outlook subscribe", Everywhere),
    set(CALENDAR_SYNC, CALENDAR_SYNC, "google icloud caldav fastmail nextcloud", Everywhere),
    set(CALENDAR_SYNC, "Calendar events", "google caldav", Everywhere),
    set(CALENDAR_SYNC, "Days kept in step", "google caldav range", Everywhere),
    set(CALENDAR_SYNC, "Send edits after", "google caldav delay seconds", Everywhere),
    set(HOTKEY, HOTKEY, "global shortcut hotkey", Hotkey),
    set(HOTKEY, "Command line", "terminal cli", Hotkey),
    set(CLOUD, CLOUD, "dropbox webdav nextcloud encrypted passphrase", Everywhere),
    set(SHARED, SHARED, "share people team", Everywhere),
    set(SHARED, "Your name", "assign", Everywhere),
    set(ASSISTANT, ASSISTANT, "ai ollama model", Everywhere),
    set(ASSISTANT, "Ollama address", "ai server url", Everywhere),
    set(
        ASSISTANT,
        "Tell the model about my open tasks, so it can plan with them",
        "ai privacy",
        Everywhere,
    ),
    set(
        ASSISTANT,
        "Apply the assistant's changes without asking (Undo still takes them back)",
        "ai confirm",
        Everywhere,
    ),
    set(INTEGRATIONS, INTEGRATIONS, "claude mcp webhooks zapier slack", Everywhere),
    set(TERMINAL, TERMINAL, "cli path command line", Desktop),
    set(DATA, DATA, "export import backup csv json folder restore earlier day", Everywhere),
    set(LOCK, LOCK, "passcode password security encrypt", Everywhere),
    set(CAPTURE, CAPTURE, "browser extension bookmark email", Everywhere),
    set(HELP, HELP, "feedback support github problem reports crash error", Everywhere),
    set(ABOUT, ABOUT, "version update", Everywhere),
    set(ABOUT, "Look for a new version once a day", "update check download", Desktop),
    set(SHORTCUTS, SHORTCUTS, "keys hotkeys change", Everywhere),
    set(DANGER, DANGER, "delete erase everything reset", Everywhere),
];

/// The setting being gone to.
#[derive(Clone)]
struct Target {
    name: &'static str,
    /// When it was asked for, and when it first came on screen.
    asked: f64,
    found: Option<f64>,
}

fn target_id() -> Id {
    Id::unique("setting-target")
}

/// How long a setting that was gone to stays lit, in seconds.
const LIT: f64 = 2.4;

pub(crate) trait Named {
    /// Says which entry of [`SETTINGS`] this is (its English name), for the
    /// search to scroll to and light up.
    fn named(self, name: &'static str) -> Self;
}

impl Named for egui::Response {
    fn named(self, name: &'static str) -> Self {
        let Some(mut target) = self.ctx.data(|d| d.get_temp::<Target>(target_id())) else {
            return self;
        };
        if target.name != name {
            return self;
        }
        let now = self.ctx.input(|i| i.time);
        let since = *target.found.get_or_insert_with(|| {
            self.scroll_to_me(Some(egui::Align::Center));
            if self.sense.is_focusable() {
                self.request_focus();
            }
            now
        });
        if now - since > LIT {
            self.ctx.data_mut(|d| d.remove::<Target>(target_id()));
            return self;
        }
        self.ctx.data_mut(|d| d.insert_temp(target_id(), target));
        let style = self.ctx.global_style();
        let moves = style.animation_time > 0.0;
        // Two soft flashes, or a still frame where nothing may move.
        let strength = if moves {
            let wave = (((now - since) * std::f64::consts::PI / LIT * 4.0).cos() * 0.5 + 0.5) as f32;
            0.35 + 0.65 * wave
        } else {
            1.0
        };
        let colour = style.visuals.selection.stroke.color;
        // Clipped to what of the page is on screen.
        let painter = self
            .ctx
            .layer_painter(self.layer_id)
            .with_clip_rect(self.interact_rect.expand(6.0));
        painter.rect(
            self.rect.expand2(egui::vec2(5.0, 3.0)),
            CornerRadius::same(6),
            colour.gamma_multiply(0.18 * strength),
            Stroke::new(1.5, colour.gamma_multiply(strength)),
            StrokeKind::Inside,
        );
        if moves {
            self.ctx.request_repaint();
        } else {
            self.ctx
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        self
    }
}

/// Opens Settings at this setting and lights it up.
pub(crate) fn open(app: &mut App, ctx: &egui::Context, setting: &Setting) {
    let now = ctx.input(|i| i.time);
    app.open_settings_at(ctx, t(setting.section));
    ctx.data_mut(|d| {
        d.insert_temp(
            target_id(),
            Target {
                name: setting.name,
                asked: now,
                found: None,
            },
        )
    });
}

impl App {
    /// Opens Settings at an entry of [`SETTINGS`].
    pub fn open_setting(&mut self, ctx: &egui::Context, index: usize) {
        open(self, ctx, &SETTINGS[index]);
    }
}

/// The setting lit up on the page now.
pub fn lit(ctx: &egui::Context) -> Option<&'static str> {
    ctx.data(|d| d.get_temp::<Target>(target_id()))
        .filter(|t| t.found.is_some())
        .map(|t| t.name)
}

/// Drops a setting that never came on screen, so that it does not light up
/// some other day.
pub(crate) fn forget_old(ctx: &egui::Context) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| {
        let old = d
            .get_temp::<Target>(target_id())
            .is_some_and(|t| t.found.is_none() && now - t.asked > 3.0);
        if old {
            d.remove::<Target>(target_id());
        }
    });
}

/// The settings the words find, best first.
pub fn search(query: &str) -> Vec<&'static Setting> {
    let query = plain(query);
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(i32, &Setting)> = SETTINGS
        .iter()
        .filter(|s| s.shown())
        .filter_map(|s| Some((score(&words, &plain(t(s.name)), &s.others())?, s)))
        .collect();
    found.sort_by_key(|(score, _)| -score);
    found.into_iter().map(|(_, s)| s).take(12).collect()
}

fn query_id() -> Id {
    Id::unique("settings-search-text")
}

/// The search field with what it finds under it. Gives the setting picked,
/// and whether something is being searched for.
pub(crate) fn field(ui: &mut egui::Ui, p: &theme::Pal) -> (Option<&'static Setting>, bool) {
    let mut query = ui
        .data(|d| d.get_temp::<String>(query_id()))
        .unwrap_or_default();
    let edit = ui.add(
        egui::TextEdit::singleline(&mut query)
            .hint_text(t("Search settings"))
            .desired_width(f32::INFINITY)
            .id(Id::unique("settings-search")),
    );
    let mut picked = None;
    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    let searching = !query.trim().is_empty();
    if searching {
        let found = search(&query);
        if found.is_empty() {
            ui.label(egui::RichText::new(t("Nothing found.")).color(p.muted));
        }
        for (i, setting) in found.into_iter().enumerate() {
            let row = super::pages::nav_entry(ui, p, t(setting.name), false);
            let row = if setting.name == setting.section {
                row
            } else {
                row.on_hover_text(format!("{}: {}", t(setting.section), t(setting.name)))
            };
            if row.clicked() || (enter && i == 0) {
                picked = Some(setting);
            }
        }
    }
    if picked.is_some() {
        query.clear();
    }
    ui.data_mut(|d| d.insert_temp(query_id(), query));
    (picked, searching)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn first(query: &str) -> &'static str {
        search(query).first().map(|s| s.name).unwrap_or_default()
    }

    #[test]
    fn settings_are_found_by_name_and_by_other_words() {
        assert_eq!(first("dark theme"), "Dark theme");
        assert_eq!(first("pomodoro"), "Focus timer");
        assert_eq!(first("reduce motion"), "Animations");
        assert_eq!(first("dropbox"), "Cloud sync");
        assert!(search("xyzzy").is_empty() && search("  ").is_empty());
    }

    #[test]
    fn the_english_name_works_in_every_language() {
        crate::i18n::set("sk");
        assert_eq!(first("week starts"), "Week starts on");
        assert_eq!(first("tyzden"), "Week starts on");
        crate::i18n::set("en");
    }
}
