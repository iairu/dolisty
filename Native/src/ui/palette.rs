//! The command palette (Ctrl+K): one field that finds every command,
//! project, filter, tag, setting and task, and runs or opens the one chosen.

use super::app::{Action, App, Dialog};
use super::commands::COMMANDS;
use super::settings_search::{self, SETTINGS};
use super::{theme, widgets};
use crate::core::ops::View;
use crate::i18n::t;
use eframe::egui::accesskit::Role;
use eframe::egui::{self, pos2, vec2, CornerRadius, Id, Key, Modifiers, Sense, WidgetInfo};

/// What an entry of the palette does.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Pick {
    /// By its place in [`COMMANDS`].
    Command(usize),
    Project(String),
    Filter(String),
    Tag(String),
    /// By its place in [`SETTINGS`].
    Setting(usize),
    Task(String),
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub pick: Pick,
    pub name: String,
    /// What it is, or where: the project of a task, the section of a setting.
    pub place: String,
    score: i32,
}

#[derive(Default)]
pub struct Palette {
    pub query: String,
    /// The entry chosen with the arrow keys.
    pub at: usize,
    pub hits: Vec<Hit>,
    /// What `hits` were found for.
    found: Option<String>,
    /// Commands run from here, the last one first.
    recent: Vec<usize>,
    /// The chosen entry moved: bring it into view.
    moved: bool,
}

/// Entries shown at most.
const MOST: usize = 50;

/// Lower case, without accents: "uloha" finds "Úloha".
pub(crate) fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        out.push(match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ă' | 'ą' | 'ā' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'é' | 'è' | 'ê' | 'ë' | 'ě' | 'ę' | 'ē' => 'e',
            'ğ' => 'g',
            'í' | 'ì' | 'î' | 'ï' | 'ı' | 'ī' => 'i',
            'ĺ' | 'ľ' | 'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ő' | 'ø' | 'ō' | 'ơ' => 'o',
            'ŕ' | 'ř' => 'r',
            'ś' | 'š' | 'ş' | 'ș' => 's',
            'ť' | 'ţ' | 'ț' => 't',
            'ú' | 'ù' | 'û' | 'ü' | 'ů' | 'ű' | 'ū' | 'ư' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ž' | 'ż' => 'z',
            // The dot of a lower-cased "İ".
            '\u{307}' => continue,
            c => c,
        });
    }
    out
}

/// How well a name fits the words typed, `None` when one of them is nowhere
/// in it. Both are [`plain`]. `others` are more words it can be found by.
pub(crate) fn score(words: &[&str], name: &str, others: &str) -> Option<i32> {
    // Nothing typed: all of them, in the order they have.
    if words.is_empty() {
        return Some(0);
    }
    let mut sum = 0;
    for word in words {
        let begins = |text: &str| {
            text.match_indices(word)
                .any(|(i, _)| !text[..i].ends_with(char::is_alphanumeric))
        };
        sum += if name.starts_with(word) {
            100
        } else if begins(name) {
            80
        } else if words.len() == 1 && word.chars().count() > 1 && initials(name).starts_with(word) {
            60
        } else if name.contains(word) {
            50
        } else if begins(others) {
            40
        } else {
            return None;
        };
    }
    // Of two that fit alike, the shorter name is closer to what was typed.
    Some(sum * 10 / words.len() as i32 - (name.chars().count() as i32).min(90) / 3)
}

fn initials(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| w.chars().next())
        .collect()
}

impl App {
    pub fn toggle_palette(&mut self) {
        match self.dialog {
            Dialog::None => {
                self.dialog = Dialog::Palette;
                self.focus_dialog = true;
                self.palette.query.clear();
                self.palette.found = None;
            }
            Dialog::Palette => self.dialog = Dialog::None,
            // A question or a form is not left by the way.
            _ => {}
        }
    }

    /// Everything the words find, best first; for no words, the commands,
    /// those run lately first.
    pub fn palette_hits(&self, query: &str) -> Vec<Hit> {
        let query = plain(query);
        let words: Vec<&str> = query.split_whitespace().collect();
        let mut hits = Vec::new();
        for (i, command) in COMMANDS.iter().enumerate() {
            if command.id == "palette" || !self.can_run(command) {
                continue;
            }
            let name = t(command.name);
            // The English name finds it in every language.
            let Some(mut score) = score(&words, &plain(name), &plain(command.name)) else {
                continue;
            };
            if let Some(n) = self.palette.recent.iter().position(|r| *r == i) {
                score += 90 - n as i32 * 10;
            }
            hits.push(Hit {
                pick: Pick::Command(i),
                name: name.to_string(),
                place: String::new(),
                score: score + 60,
            });
        }
        if !words.is_empty() {
            self.palette_places(&words, &mut hits);
        }
        // Stable: entries that fit alike keep their order.
        hits.sort_by_key(|h| -h.score);
        hits.truncate(MOST);
        hits
    }

    fn palette_places(&self, words: &[&str], hits: &mut Vec<Hit>) {
        let mut add = |pick: Pick, name: String, place: String, others: &str, extra: i32| {
            if let Some(score) = score(words, &plain(&name), others) {
                hits.push(Hit {
                    pick,
                    name,
                    place,
                    score: score + extra,
                });
            }
        };
        let d = &self.data;
        for p in d.projects.iter().filter(|p| !p.archived) {
            add(Pick::Project(p.id.clone()), p.name.clone(), t("Project").into(), "", 50);
        }
        for f in &d.filters {
            add(Pick::Filter(f.id.clone()), f.name.clone(), t("Filter").into(), "", 40);
        }
        let tags: std::collections::BTreeSet<&String> =
            d.tasks.iter().flat_map(|t| &t.tags).collect();
        for tag in tags {
            add(Pick::Tag(tag.clone()), format!("@{tag}"), t("Tag").into(), "", 30);
        }
        for (i, s) in SETTINGS.iter().enumerate().filter(|(_, s)| s.shown()) {
            let place = if s.name == s.section {
                t("Settings").to_string()
            } else {
                format!("{} → {}", t("Settings"), t(s.section))
            };
            add(Pick::Setting(i), t(s.name).into(), place, &s.others(), 20);
        }
        for task in &d.tasks {
            // Open tasks before the done ones.
            let extra = if task.is_checked { -200 } else { 0 };
            add(
                Pick::Task(task.id.clone()),
                task.display_title().to_string(),
                d.project_name(task.project_id.as_deref()),
                "",
                extra,
            );
        }
    }

    pub(crate) fn run_pick(&mut self, ctx: &egui::Context, pick: Pick) {
        self.dialog = Dialog::None;
        // What was open under the palette makes way, but an undo stays with
        // the open task.
        let stays = matches!(pick, Pick::Command(i) if matches!(COMMANDS[i].id, "undo" | "redo"));
        if !stays {
            self.close_detail();
            self.preview_open = None;
            self.share_ui.open = None;
        }
        match pick {
            Pick::Command(i) => {
                self.palette.recent.retain(|r| *r != i);
                self.palette.recent.insert(0, i);
                self.palette.recent.truncate(6);
                (COMMANDS[i].run)(self);
            }
            Pick::Project(id) => self.act(Action::Go(View::Project(id))),
            Pick::Filter(id) => self.act(Action::Go(View::Filter(id))),
            Pick::Tag(tag) => self.act(Action::Go(View::Tag(tag))),
            Pick::Setting(i) => settings_search::open(self, ctx, &SETTINGS[i]),
            Pick::Task(id) => self.open_detail(&id),
        }
    }

    pub(crate) fn palette_dialog(&mut self, ctx: &egui::Context) {
        let p = self.pal;
        let screen = ctx.content_rect();
        let width = 560.0_f32.min(screen.width() - 40.0).max(200.0);
        let height = 380.0_f32.min(screen.height() - 120.0).max(120.0);
        if self.palette.found.as_ref() != Some(&self.palette.query) {
            self.palette.hits = self.palette_hits(&self.palette.query);
            self.palette.found = Some(self.palette.query.clone());
            self.palette.at = 0;
            self.palette.moved = true;
        }
        let count = self.palette.hits.len();
        let (up, down, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        if count > 0 && (up || down) {
            let at = self.palette.at;
            self.palette.at = if down { (at + 1) % count } else { (at + count - 1) % count };
            self.palette.moved = true;
        }
        let mut picked = if enter { self.palette.hits.get(self.palette.at).cloned() } else { None };
        let name = t("Command palette");
        let area = egui::Modal::default_area(Id::unique("palette"))
            .anchor(egui::Align2::CENTER_TOP, vec2(0.0, (screen.height() * 0.12).min(90.0)));
        let response = egui::Modal::new(Id::unique("palette")).area(area).show(ctx, |ui| {
            ui.set_width(width);
            let edit = ui.add(
                egui::TextEdit::singleline(&mut self.palette.query)
                    .hint_text(t("Type a command, project, setting or task"))
                    .font(theme::body(16.0))
                    .desired_width(f32::INFINITY)
                    .id(Id::unique("palette-input")),
            );
            if self.focus_dialog {
                edit.request_focus();
                self.focus_dialog = false;
            }
            ui.add_space(4.0);
            if count == 0 {
                let none = ui.label(egui::RichText::new(t("Nothing found.")).color(p.muted));
                super::a11y::live(&none);
            }
            let mut chosen = None;
            egui::ScrollArea::vertical()
                .max_height(height)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (i, hit) in self.palette.hits.iter().enumerate() {
                        // An id of its own for each entry: a screen reader
                        // then says it when it takes the place of another.
                        let row = ui
                            .push_id(&hit.pick, |ui| {
                                self.palette_row(ui, hit, i == self.palette.at)
                            })
                            .inner;
                        if i == self.palette.at {
                            chosen = Some(row.id);
                            if self.palette.moved {
                                row.scroll_to_me(None);
                            }
                        }
                        if row.clicked() {
                            picked = Some(hit.clone());
                        }
                    }
                });
            // The keyboard stays in the field; a screen reader is told which
            // row the arrow keys are on.
            if let Some(row) = chosen {
                ctx.accesskit_node_builder(edit.id, |node| {
                    node.set_active_descendant(row.accesskit_id());
                });
            }
        });
        super::a11y::dialog(&response.response, name);
        self.palette.moved = false;
        if let Some(hit) = picked {
            self.run_pick(ctx, hit.pick);
        } else if response.should_close() {
            self.dialog = Dialog::None;
        }
    }

    fn palette_row(&self, ui: &mut egui::Ui, hit: &Hit, active: bool) -> egui::Response {
        let p = self.pal;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
        let label = if hit.place.is_empty() {
            hit.name.clone()
        } else {
            format!("{}, {}", hit.name, hit.place)
        };
        response.widget_info(move || WidgetInfo::selected(Role::ListBoxOption, true, active, &label));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let painter = ui.painter();
        if active {
            let fill = p.accent.gamma_multiply(if p.dark { 0.22 } else { 0.12 });
            painter.rect_filled(rect, CornerRadius::same(7), fill);
        } else if response.hovered() {
            painter.rect_filled(rect, CornerRadius::same(7), p.hover);
        }
        let keys = match hit.pick {
            Pick::Command(i) => self.keys_shown(COMMANDS[i].id),
            _ => String::new(),
        };
        let (side, font) = if keys.is_empty() {
            (hit.place.clone(), theme::body(12.0))
        } else {
            (keys, theme::mono(11.0))
        };
        let side = widgets::fit(painter, &side, font, p.muted, rect.width() * 0.4, false);
        let side_x = rect.right() - 10.0 - side.size().x;
        let colour = if active { p.accent_text } else { p.text };
        let room = side_x - rect.left() - 22.0;
        let name = widgets::fit(painter, &hit.name, theme::body(14.0), colour, room, false);
        let y = rect.center().y;
        painter.galley(pos2(rect.left() + 10.0, y - name.size().y / 2.0), name, colour);
        painter.galley(pos2(side_x, y - side.size().y / 2.0), side, p.muted);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_case_do_not_matter() {
        assert_eq!(plain("Úloha Ľudí"), "uloha ludi");
        assert_eq!(plain("İstanbul"), "istanbul");
    }

    #[test]
    fn closer_names_come_first_and_every_word_counts() {
        let s = |q: &str, name: &str| {
            score(&q.split(' ').collect::<Vec<_>>(), &plain(name), "")
        };
        assert!(s("board", "Board view") > s("board", "Open the board"));
        assert!(s("board", "Open the board") > s("board", "Keyboard shortcuts"));
        assert!(s("view board", "Board view").is_some());
        assert!(s("view boards", "Board view").is_none());
        assert_eq!(score(&[], "a longer name", ""), score(&[], "name", ""));
        assert!(s("gi", "Go to Inbox").is_none() && s("gti", "Go to Inbox").is_some());
    }
}
