//! Every command with its shortcut, the changes the person made to the
//! shortcuts, and matching the keys pressed against them. The command
//! palette, the shortcut list and the key hints all read this table.
//!
//! A shortcut is written the way it is shown: `G I` is G and then I,
//! `Ctrl+Shift+L` is one press. Ctrl stands for ⌘ on a Mac.

use super::app::{Action, App, Dialog, Export, Mode, Page, Prompt};
use crate::core::model::DEFAULT_GROUP;
use crate::core::ops::View;
use crate::i18n::mark;
use eframe::egui::{self, Event, Key};
use std::collections::BTreeMap;

/// Where a command's shortcut works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    /// On the pages, with no dialog over them and no text field in use.
    Page,
    /// Also over a dialog or an open task, but not while typing.
    Dialogs,
    /// Always, also while typing (single letters still type).
    Always,
}

pub struct Command {
    /// Kept in the settings: never change one.
    pub id: &'static str,
    pub name: &'static str,
    /// The shortcuts it comes with; the first one is shown.
    pub keys: &'static [&'static str],
    pub when: When,
    pub run: fn(&mut App),
}

const fn cmd(
    id: &'static str,
    name: &'static str,
    keys: &'static [&'static str],
    when: When,
    run: fn(&mut App),
) -> Command {
    Command {
        id,
        name,
        keys,
        when,
        run,
    }
}

/// The shortcuts of a command that the browser has its own of.
const fn keys(desktop: &'static [&'static str]) -> &'static [&'static str] {
    if crate::WEB {
        &[]
    } else {
        desktop
    }
}

/// A Mac's Delete key is Backspace.
const DELETE: &[&str] = if cfg!(target_os = "macos") {
    &["Del", "Backspace"]
} else {
    &["Del"]
};

pub static COMMANDS: &[Command] = &[
    cmd("palette", mark("Command palette"), &["Ctrl+K"], When::Always, App::toggle_palette),
    cmd("quick-add", mark("Quick add"), &["Q"], When::Page, App::open_quick_add),
    cmd("add-field", mark("Type in the add field"), &["N"], When::Page, |a| {
        a.page = Page::Tasks;
        a.focus_quick = true;
    }),
    cmd("search", mark("Search"), &["/"], When::Page, App::start_search),
    cmd("inbox", mark("Go to Inbox"), &["G I"], When::Page, |a| a.act(Action::Go(View::Inbox))),
    cmd("today", mark("Go to Today"), &["G T"], When::Page, |a| a.act(Action::Go(View::Today))),
    cmd("upcoming", mark("Go to Upcoming"), &["G U"], When::Page, |a| {
        a.act(Action::Go(View::Upcoming))
    }),
    cmd("someday", mark("Someday"), &[], When::Page, |a| a.act(Action::Go(View::Someday))),
    cmd("karma", mark("Karma & Activity"), &["G K"], When::Page, |a| {
        a.act(Action::GoPage(Page::Karma))
    }),
    cmd("history", mark("History Log"), &["G H"], When::Page, |a| {
        a.act(Action::GoPage(Page::History))
    }),
    cmd("tags", mark("Tags"), &["G L"], When::Page, |a| a.act(Action::GoPage(Page::Labels))),
    cmd("review", mark("Weekly review"), &["G W"], When::Page, |a| {
        a.act(Action::GoPage(Page::Review))
    }),
    cmd("focus", mark("Focus"), &[], When::Page, |a| a.act(Action::GoPage(Page::Focus))),
    cmd("habits", mark("Habits"), &[], When::Page, |a| a.act(Action::GoPage(Page::Habits))),
    cmd("stats", mark("Statistics"), &[], When::Page, |a| a.act(Action::GoPage(Page::Stats))),
    cmd("logbook", mark("Logbook"), &[], When::Page, |a| a.act(Action::GoPage(Page::Logbook))),
    cmd("templates", mark("Templates"), &[], When::Page, |a| {
        a.act(Action::GoPage(Page::Templates))
    }),
    cmd("trash", mark("Trash"), &[], When::Page, |a| a.act(Action::GoPage(Page::Trash))),
    cmd("integrations", mark("Integrations"), &[], When::Page, |a| {
        a.act(Action::GoPage(Page::Integrations))
    }),
    cmd("settings", mark("Settings"), &[","], When::Page, |a| {
        a.act(Action::GoPage(Page::Settings))
    }),
    cmd("list", mark("List view"), &["V L"], When::Page, |a| a.act(Action::SetMode(Mode::List))),
    cmd("board", mark("Board view"), &["V B"], When::Page, |a| {
        a.act(Action::SetMode(Mode::Board))
    }),
    cmd("calendar", mark("Calendar view"), &["V C"], When::Page, |a| {
        a.act(Action::SetMode(Mode::Calendar))
    }),
    cmd("matrix", mark("Priority matrix"), &["V M"], When::Page, |a| {
        a.act(Action::SetMode(Mode::Matrix))
    }),
    cmd("timeline", mark("Timeline"), &["V T"], When::Page, |a| {
        a.act(Action::SetMode(Mode::Timeline))
    }),
    cmd("new-project", mark("New project"), &["C P"], When::Page, |a| {
        a.act(Action::Ask(Prompt::NewProject(DEFAULT_GROUP.into()), String::new()))
    }),
    cmd("new-group", mark("New project group"), &["C G"], When::Page, |a| {
        a.act(Action::Ask(Prompt::NewGroup, String::new()))
    }),
    cmd("new-filter", mark("New filter"), &[], When::Page, |a| a.act(Action::EditFilter(None))),
    cmd("plan-day", mark("Plan my day"), &[], When::Page, |a| a.act(Action::PlanDay)),
    cmd("completed", mark("Show or hide completed tasks"), &["H"], When::Page, App::toggle_completed),
    cmd("sidebar", mark("Show or hide the sidebar"), &["M"], When::Page, App::toggle_sidebar),
    cmd("assistant", mark("Show or hide the assistant"), &["A"], When::Page, App::toggle_assistant),
    cmd("theme", mark("Switch between the light and dark theme"), &[], When::Page, App::flip_theme),
    // A browser zooms its pages with these keys itself.
    cmd("zoom-in", mark("Zoom in"), keys(&["Ctrl++", "Ctrl+="]), When::Always, |a| a.zoom_by(1)),
    cmd("zoom-out", mark("Zoom out"), keys(&["Ctrl+-"]), When::Always, |a| a.zoom_by(-1)),
    cmd("zoom-reset", mark("Normal size"), keys(&["Ctrl+0"]), When::Always, |a| a.set_zoom(100)),
    cmd("undo", mark("Undo"), &["Ctrl+Z"], When::Dialogs, |a| a.act(Action::Undo)),
    cmd("redo", mark("Redo"), &["Ctrl+Y", "Ctrl+Shift+Z"], When::Dialogs, |a| a.act(Action::Redo)),
    cmd("delete", mark("Delete the selected tasks"), DELETE, When::Page, |a| {
        if !a.selected.is_empty() {
            a.act(Action::AskDelete(a.selected.iter().cloned().collect()));
        }
    }),
    cmd("print", mark("Print or save as PDF…"), &["Ctrl+P"], When::Page, |a| a.act(Action::Print)),
    cmd("import", mark("Import…"), &[], When::Page, |a| a.act(Action::Import)),
    cmd("export", mark("Export JSON backup…"), &[], When::Page, |a| {
        a.act(Action::Export(Export::Json))
    }),
    cmd("export-csv", mark("Export CSV…"), &[], When::Page, |a| {
        a.act(Action::Export(Export::Csv))
    }),
    cmd("lock", mark("Lock Dolisty (with app lock on)"), &["Ctrl+Shift+L"], When::Always, |a| {
        if a.lock_enabled() {
            a.lock_now();
        }
    }),
    cmd("shortcuts", mark("Keyboard shortcuts"), &["?"], When::Page, |a| {
        a.dialog = Dialog::Cheatsheet
    }),
];

pub fn by_id(id: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.id == id)
}

/// One press of a shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// A letter or sign as typed, whatever the keyboard layout needs for it.
    Char(char),
    Key {
        /// ⌘ on a Mac.
        ctrl: bool,
        alt: bool,
        shift: bool,
        key: Key,
    },
}

/// Signs that some keyboards only give with Shift: there Shift is part of
/// the sign, not of the shortcut.
fn sign(key: Key) -> bool {
    let name = key.symbol_or_name();
    name.chars().count() == 1 && !name.chars().all(char::is_alphanumeric)
}

impl Press {
    fn read(text: &str) -> Option<Press> {
        let mut chars = text.chars();
        if let (Some(c), None) = (chars.next(), chars.next()) {
            return Some(Press::Char(c.to_lowercase().next().unwrap_or(c)));
        }
        // The last part is the key; it can be a plus itself (`Ctrl++`).
        let (mods, key) = match text.strip_suffix("++") {
            Some(mods) => (mods, "+"),
            None => text.rsplit_once('+').unwrap_or(("", text)),
        };
        let key = match key {
            "Del" => Key::Delete,
            key => Key::from_name(key)?,
        };
        let (mut ctrl, mut alt, mut shift) = (false, false, false);
        for part in mods.split('+').filter(|p| !p.is_empty()) {
            match part {
                "Ctrl" => ctrl = true,
                "Alt" => alt = true,
                "Shift" => shift = true,
                _ => return None,
            }
        }
        Some(Press::Key {
            ctrl,
            alt,
            shift: shift && !sign(key),
            key,
        })
    }

    pub fn show(self) -> String {
        match self {
            Press::Char(c) => c.to_uppercase().to_string(),
            Press::Key {
                ctrl,
                alt,
                shift,
                key,
            } => {
                let mut out = String::new();
                for (on, name) in [(ctrl, "Ctrl+"), (alt, "Alt+"), (shift, "Shift+")] {
                    if on {
                        out += name;
                    }
                }
                out + match key {
                    Key::Delete => "Del",
                    Key::Minus => "-",
                    key if sign(key) => key.symbol_or_name(),
                    key => key.name(),
                }
            }
        }
    }

    /// The press an event makes, if it can be (part of) a shortcut.
    pub fn of(event: &Event) -> Option<Press> {
        match event {
            Event::Text(text) => {
                let c = text.chars().next()?;
                (!c.is_whitespace() && !c.is_control())
                    .then(|| Press::Char(c.to_lowercase().next().unwrap_or(c)))
            }
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } => {
                let (ctrl, alt) = (modifiers.command, modifiers.alt);
                // These move about, confirm and close everywhere.
                if matches!(key, Key::Escape | Key::Tab | Key::Enter | Key::Space) && !ctrl && !alt {
                    return None;
                }
                let arrow = matches!(
                    key,
                    Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight
                );
                if arrow && !ctrl && !alt {
                    return None;
                }
                // Keys that write something come as text.
                let writes = key.symbol_or_name().chars().count() == 1 && !arrow;
                if writes && !ctrl && !alt {
                    return None;
                }
                Some(Press::Key {
                    ctrl,
                    alt,
                    shift: modifiers.shift && !sign(*key),
                    key: *key,
                })
            }
            _ => None,
        }
    }
}

/// Reads `G I` or `Ctrl+Z`; `None` when it says nothing usable.
pub fn read(spec: &str) -> Option<Vec<Press>> {
    let presses: Option<Vec<Press>> = spec.split_whitespace().map(Press::read).collect();
    presses.filter(|p| !p.is_empty())
}

pub fn show(presses: &[Press]) -> String {
    presses
        .iter()
        .map(|p| p.show())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The changed shortcuts, by command; empty text is "no shortcut".
pub type Changes = BTreeMap<String, String>;

/// The shortcuts of a command as they are now.
pub fn specs<'a>(command: &Command, changes: &'a Changes) -> Vec<&'a str> {
    match changes.get(command.id) {
        Some(spec) if read(spec).is_some() => vec![spec],
        Some(spec) if spec.trim().is_empty() => Vec::new(),
        // Written by another version, or by hand: the usual one works.
        _ => command.keys.to_vec(),
    }
}

/// What the presses so far lead to.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// This command, by its place in [`COMMANDS`].
    Run(usize),
    /// The start of a longer shortcut.
    Wait,
    Nothing,
}

pub fn find(presses: &[Press], changes: &Changes) -> Found {
    let mut wait = false;
    for (i, command) in COMMANDS.iter().enumerate() {
        for keys in specs(command, changes).iter().filter_map(|s| read(s)) {
            if keys == presses {
                return Found::Run(i);
            }
            wait |= keys.starts_with(presses);
        }
    }
    if wait {
        Found::Wait
    } else {
        Found::Nothing
    }
}

/// What can follow the presses so far: the rest of the keys, and the command.
pub fn following(presses: &[Press], changes: &Changes) -> Vec<(String, &'static Command)> {
    let mut out = Vec::new();
    for command in COMMANDS {
        for keys in specs(command, changes).iter().filter_map(|s| read(s)) {
            if keys.len() > presses.len() && keys.starts_with(presses) {
                out.push((show(&keys[presses.len()..]), command));
            }
        }
    }
    out
}

/// The commands these keys are taken from: the same keys, or one of the two
/// is the start of the other and would hide it.
pub fn taken(id: &str, presses: &[Press], changes: &Changes) -> Vec<&'static Command> {
    COMMANDS
        .iter()
        .filter(|c| c.id != id)
        .filter(|c| {
            specs(c, changes)
                .iter()
                .filter_map(|s| read(s))
                .any(|k| overlap(&k, presses))
        })
        .collect()
}

fn overlap(a: &[Press], b: &[Press]) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

/// Gives a command these keys (none: no shortcut) and takes them away from
/// the commands that had them.
pub fn change(id: &str, presses: &[Press], changes: &mut Changes) {
    if !presses.is_empty() {
        for other in taken(id, presses, changes) {
            let left = specs(other, changes)
                .into_iter()
                .find(|s| read(s).is_some_and(|k| !overlap(&k, presses)))
                .unwrap_or_default()
                .to_string();
            changes.insert(other.id.into(), left);
        }
    }
    let spec = show(presses);
    if by_id(id).is_some_and(|c| c.keys.first().copied().unwrap_or_default() == spec) {
        changes.remove(id);
    } else {
        changes.insert(id.into(), spec);
    }
}

/// How long after a key the ones that can follow are shown, and how long it
/// waits for them, in seconds.
const SHOW_AFTER: f64 = 0.4;
const WAIT: f64 = 6.0;

/// Presses that wait for the rest of their shortcut.
#[derive(Default)]
pub struct Pending {
    pub presses: Vec<Press>,
    at: f64,
}

impl App {
    /// A command's shortcut as shown on hints; `None` when it has none.
    pub fn keys_of(&self, id: &str) -> Option<String> {
        let keys = specs(by_id(id)?, &self.data.settings.shortcuts);
        keys.first().map(|k| k.to_string())
    }

    /// The shortcut the way this system writes it; empty when there is none.
    pub(crate) fn keys_shown(&self, id: &str) -> String {
        let keys = self.keys_of(id).unwrap_or_default();
        if cfg!(target_os = "macos") {
            crate::i18n::mac_keys(&keys)
        } else {
            keys
        }
    }

    /// A tooltip that ends in a shortcut, `Show the sidebar (M)`, with the
    /// keys the command has now.
    pub(crate) fn with_keys(&self, text: &str, id: &str) -> String {
        let bare = match text.rfind(['(', '（']) {
            Some(i) if text.ends_with([')', '）']) => text[..i].trim_end(),
            _ => text,
        };
        match self.keys_shown(id) {
            keys if keys.is_empty() => bare.to_string(),
            keys => format!("{bare} ({keys})"),
        }
    }

    /// A message that says how to undo, with the keys Undo has now.
    pub(crate) fn with_undo_keys(&self, text: String) -> String {
        if !self.data.settings.shortcuts.contains_key("undo") {
            return text;
        }
        let keys = match self.keys_shown("undo") {
            keys if keys.is_empty() => format!("\"{}\"", crate::i18n::t("Undo")),
            keys => keys,
        };
        ["Ctrl+Z", "Strg+Z", "⌘Z"]
            .iter()
            .fold(text, |text, usual| text.replace(usual, &keys))
    }

    /// Whether the command can do anything right now.
    pub(crate) fn can_run(&self, command: &Command) -> bool {
        match command.id {
            "lock" => self.lock_enabled(),
            "delete" => !self.selected.is_empty(),
            "print" => self.page == Page::Tasks,
            "undo" => self.history.can_undo(),
            "redo" => self.history.can_redo(),
            _ => true,
        }
    }

    /// Runs the shortcuts pressed this frame.
    pub(crate) fn shortcut_keys(&mut self, ctx: &egui::Context, typing: bool) {
        let now = ctx.input(|i| i.time);
        let over = !matches!(self.dialog, Dialog::None)
            || self.detail.is_some()
            || self.preview_open.is_some()
            || self.share_ui.open.is_some();
        if typing || over || now - self.pending.at > WAIT {
            self.pending.presses.clear();
        }
        let pressed: Vec<(usize, Press)> = ctx.input(|i| {
            i.events
                .iter()
                .enumerate()
                .filter_map(|(n, e)| Some((n, Press::of(e)?)))
                // With Ctrl held, a text is not a letter being typed.
                .filter(|(_, p)| !(matches!(p, Press::Char(_)) && (typing || i.modifiers.command)))
                .collect()
        });
        if pressed.is_empty() {
            return;
        }
        if let Dialog::Shortcut { presses, .. } = &mut self.dialog {
            for (_, press) in &pressed {
                // A third press starts again.
                if presses.len() == 2 {
                    presses.clear();
                }
                presses.push(*press);
            }
            let used: Vec<usize> = pressed.iter().map(|(n, _)| *n).collect();
            take_events(ctx, &used);
            return;
        }
        let mut used = Vec::new();
        for (n, press) in pressed {
            let mut presses = std::mem::take(&mut self.pending.presses);
            presses.push(press);
            let mut found = find(&presses, &self.data.settings.shortcuts);
            if found == Found::Nothing && presses.len() > 1 {
                // Not a pair: the key counts on its own.
                presses = vec![press];
                found = find(&presses, &self.data.settings.shortcuts);
            }
            match found {
                Found::Run(i) => {
                    let command = &COMMANDS[i];
                    let fits = match command.when {
                        When::Always => true,
                        When::Dialogs => !typing,
                        When::Page => !typing && !over,
                    };
                    if fits && self.can_run(command) {
                        used.push(n);
                        (command.run)(self);
                    }
                }
                Found::Wait if !typing && !over => {
                    used.push(n);
                    self.pending = Pending { presses, at: now };
                }
                _ => {}
            }
        }
        take_events(ctx, &used);
    }

    /// The box with the keys that can follow the one just pressed.
    pub(crate) fn following_keys(&mut self, ctx: &egui::Context) {
        if self.pending.presses.is_empty() {
            return;
        }
        let waited = ctx.input(|i| i.time) - self.pending.at;
        let next = if waited < SHOW_AFTER { SHOW_AFTER } else { WAIT };
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            (next - waited).max(0.0) + 0.02,
        ));
        if waited < SHOW_AFTER || !self.data.settings.keyboard_hints {
            return;
        }
        if waited > WAIT {
            self.pending.presses.clear();
            return;
        }
        let p = self.pal;
        let start = show(&self.pending.presses);
        let mut pick = None;
        egui::Area::new(egui::Id::unique("following-keys"))
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -18.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        super::widgets::keycap(ui, &p, &start);
                        ui.label(
                            egui::RichText::new(crate::i18n::t("and then"))
                                .font(super::theme::body(12.0))
                                .color(p.muted),
                        );
                    });
                    egui::Grid::new("following-keys")
                        .num_columns(2)
                        .spacing(egui::vec2(10.0, 4.0))
                        .show(ui, |ui| {
                            for (keys, command) in
                                following(&self.pending.presses, &self.data.settings.shortcuts)
                            {
                                super::widgets::keycap(ui, &p, &keys);
                                let name = crate::i18n::t(command.name);
                                if super::widgets::quiet_button(ui, &p, name).clicked() {
                                    pick = Some(command);
                                }
                                ui.end_row();
                            }
                        });
                });
            });
        if let Some(command) = pick {
            self.pending.presses.clear();
            (command.run)(self);
        }
    }
}

/// Takes the events at these places out of the input: they were shortcuts.
fn take_events(ctx: &egui::Context, used: &[usize]) {
    if used.is_empty() {
        return;
    }
    ctx.input_mut(|i| {
        let mut n = 0;
        i.events.retain(|_| {
            n += 1;
            !used.contains(&(n - 1))
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(spec: &str) -> Vec<Press> {
        read(spec).unwrap_or_else(|| panic!("cannot read {spec}"))
    }

    fn id(found: Found) -> &'static str {
        match found {
            Found::Run(i) => COMMANDS[i].id,
            _ => "",
        }
    }

    #[test]
    fn every_shortcut_reads_back_and_none_hides_another() {
        let none = Changes::new();
        for c in COMMANDS {
            for spec in c.keys {
                assert_eq!(show(&keys(spec)), *spec);
                let taken: Vec<_> = taken(c.id, &keys(spec), &none).iter().map(|c| c.id).collect();
                assert!(taken.is_empty(), "{spec} of {} is also {taken:?}", c.id);
            }
        }
        let mut ids: Vec<_> = COMMANDS.iter().map(|c| c.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), COMMANDS.len(), "an id is used twice");
    }

    #[test]
    fn signs_and_plus_are_keys_too() {
        for spec in ["Ctrl++", "Ctrl+-", "Alt+Shift+F5", "Ctrl+K Ctrl+S", "É", "+"] {
            assert_eq!(show(&keys(spec)), spec);
        }
        assert!(read("").is_none());
        assert!(read("Hyper+X").is_none());
    }

    #[test]
    fn a_pair_waits_for_its_second_key() {
        let none = Changes::new();
        assert_eq!(find(&keys("G"), &none), Found::Wait);
        assert_eq!(id(find(&keys("G I"), &none)), "inbox");
        assert_eq!(find(&keys("G X"), &none), Found::Nothing);
        let next: Vec<_> = following(&keys("V"), &none).into_iter().map(|(k, _)| k).collect();
        assert_eq!(next, ["L", "B", "C", "M", "T"]);
    }

    #[test]
    fn new_keys_are_taken_from_the_command_that_had_them() {
        let mut changes = Changes::new();
        assert_eq!(taken("today", &keys("Q"), &changes)[0].id, "quick-add");
        change("today", &keys("Q"), &mut changes);
        assert_eq!(id(find(&keys("Q"), &changes)), "today");
        assert_eq!(find(&keys("G T"), &changes), Found::Nothing);
        assert_eq!(changes["quick-add"], "");

        // Redo keeps its other shortcut.
        change("today", &keys("Ctrl+Y"), &mut changes);
        assert_eq!(id(find(&keys("Ctrl+Shift+Z"), &changes)), "redo");

        // One key would hide every pair that begins with it.
        assert!(taken("today", &keys("V"), &changes).len() == 5);

        // Back to the usual keys leaves no trace.
        change("today", &keys("G T"), &mut changes);
        assert!(!changes.contains_key("today"));
        // None at all.
        change("today", &[], &mut changes);
        assert_eq!(find(&keys("G T"), &changes), Found::Nothing);
    }

    #[test]
    fn a_shortcut_nobody_can_read_leaves_the_usual_one() {
        let changes = Changes::from([("today".to_string(), "Hyper+T".to_string())]);
        assert_eq!(id(find(&keys("G T"), &changes)), "today");
    }
}
