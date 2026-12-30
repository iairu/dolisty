//! Settings > Appearance > Font: the installed fonts, each name in its own
//! letters, with a search, filters, the fonts picked last and a preview.
//! The fonts are read by the worker in `crate::fonts`; rows appear in the
//! interface font until theirs is there.

use super::app::App;
use super::{theme, widgets};
use crate::fonts::{self, Answer, Family, Kind};
use crate::i18n::{t, tn};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, pos2, vec2, FontId, Id, Key, Sense, Stroke, Ui, WidgetInfo};

const RECENT: usize = 5;
const ROW: f32 = 30.0;

/// The open list.
#[derive(Default)]
pub(crate) struct FontList {
    search: String,
    kind: Option<Kind>,
    /// The marked font; `None` until one is marked: the one in use.
    marked: Option<String>,
    /// The search field has the keyboard already.
    focused: bool,
}

/// The button in Settings that names the font in use; whether it was pressed.
pub(crate) fn font_button(ui: &mut Ui, font: &str) -> bool {
    let mut pressed = false;
    ui.horizontal(|ui| {
        let button = ui.button(shown_name(font)).on_hover_text(t("Choose a font"));
        button.widget_info(|| WidgetInfo::labeled(Role::Button, true, t("Choose a font")));
        pressed = button.clicked();
        if !font.is_empty() && fonts::faces(font) == Answer::Missing {
            ui.label(t("This computer does not have it"));
        }
    });
    pressed
}

fn shown_name(font: &str) -> String {
    if font.is_empty() {
        t("Dolisty's own fonts").into()
    } else {
        font.to_string()
    }
}

/// The fonts that fit the search and the filter. Every word must be in the
/// name.
fn matching<'a>(all: &'a [Family], search: &str, kind: Option<Kind>) -> Vec<&'a str> {
    let search = search.to_lowercase();
    let words: Vec<&str> = search.split_whitespace().collect();
    all.iter()
        .filter(|f| kind.is_none_or(|k| f.kind == k))
        .filter(|f| {
            let name = f.name.to_lowercase();
            words.iter().all(|w| name.contains(w))
        })
        .map(|f| f.name.as_str())
        .collect()
}

/// `font` first, the others after it, a few at most.
fn remember(recent: &mut Vec<String>, font: &str) {
    if font.is_empty() {
        return;
    }
    recent.retain(|f| f != font);
    recent.insert(0, font.to_string());
    recent.truncate(RECENT);
}

/// `name` in its own letters once they are read.
fn own_letters(name: &str, size: f32) -> FontId {
    if !name.is_empty() && fonts::preview(name) {
        FontId::new(size, fonts::preview_family(name))
    } else {
        theme::body(size)
    }
}

impl App {
    pub(crate) fn font_dialog(&mut self, ctx: &egui::Context) {
        let Some(list) = &mut self.font_list else {
            return;
        };
        let p = self.pal;
        let used = self.data.settings.interface_font.clone();
        let recent = self.data.settings.recent_fonts.clone();
        let installed = fonts::list();
        let mut picked: Option<String> = None;
        let mut close = false;
        let screen = ctx.content_rect().size();
        let response = egui::Modal::new(Id::unique("font-list")).show(ctx, |ui| {
            ui.set_width(460.0_f32.min(screen.x - 56.0).max(120.0));
            ui.label(egui::RichText::new(t("Font")).font(theme::display(18.0)));
            let search = ui.add(
                egui::TextEdit::singleline(&mut list.search)
                    .hint_text(t("Search fonts"))
                    .desired_width(f32::INFINITY)
                    .id(Id::unique("font-search")),
            );
            super::a11y::field(&search, t("Search fonts"));
            if !list.focused {
                search.request_focus();
                list.focused = true;
            }
            ui.horizontal_wrapped(|ui| {
                for (kind, label) in [
                    (None, t("All fonts")),
                    (Some(Kind::Sans), t("Sans serif")),
                    (Some(Kind::Serif), t("Serif")),
                    (Some(Kind::Mono), t("Monospaced")),
                ] {
                    ui.selectable_value(&mut list.kind, kind, label);
                }
            });
            let marked = list.marked.clone().unwrap_or_else(|| used.clone());
            // Dolisty's own fonts, the recent ones, then all of them.
            let mut rows: Vec<String> = Vec::new();
            let plain = list.search.trim().is_empty() && list.kind.is_none();
            if plain {
                rows.push(String::new());
                rows.extend(recent);
            }
            let first = rows.len();
            if let Some(all) = &installed {
                let found = matching(all, &list.search, list.kind);
                rows.extend(found.into_iter().map(str::to_string));
            }
            let count = rows.len() - first;
            // The preview and the buttons below stay in the window.
            let height = (screen.y - 330.0).clamp(ROW * 2.0, ROW * 11.0);
            let mut mark = None;
            if ui.memory(|m| m.has_focus(Id::unique("font-search"))) || search.lost_focus() {
                let at = rows.iter().position(|r| *r == marked);
                let (down, up, enter) = ui.input(|i| {
                    (
                        i.key_pressed(Key::ArrowDown),
                        i.key_pressed(Key::ArrowUp),
                        i.key_pressed(Key::Enter),
                    )
                });
                let to = match at {
                    Some(at) if down => (at + 1).min(rows.len() - 1),
                    Some(at) if up => at.saturating_sub(1),
                    None if down => 0,
                    _ => usize::MAX,
                };
                mark = rows.get(to).cloned();
                if enter {
                    picked = Some(marked.clone());
                }
            }
            let mut area = egui::ScrollArea::vertical()
                .id_salt("font-rows")
                .max_height(height)
                .min_scrolled_height(height)
                .auto_shrink([false, false]);
            if let Some(at) = mark.as_ref().and_then(|m| rows.iter().position(|r| r == m)) {
                let step = ROW + ui.spacing().item_spacing.y;
                let (top, last) = list_view(ui.ctx());
                let y = at as f32 * step;
                if y < top || y + ROW > top + last {
                    area = area.vertical_scroll_offset((y - height / 2.0).max(0.0));
                }
            }
            let out = area.show_rows(ui, ROW, rows.len(), |ui, range| {
                for i in range {
                    let name = &rows[i];
                    let on = *mark.as_ref().unwrap_or(&marked) == *name;
                    let row = font_row(ui, &p, name, on, *name == used);
                    if row.clicked() {
                        mark = Some(name.clone());
                    }
                    if row.double_clicked() {
                        picked = Some(name.clone());
                    }
                    if plain && i + 1 == first {
                        let r = row.rect;
                        ui.painter().hline(
                            r.x_range(),
                            r.bottom() + 3.0,
                            Stroke::new(1.0, p.line),
                        );
                    }
                }
            });
            ui.data_mut(|d| {
                d.insert_temp(
                    Id::unique("font-rows-view"),
                    (out.state.clamped_offset().y, out.inner_rect.height()),
                )
            });
            let said = match &installed {
                None => t("Reading the installed fonts…").to_string(),
                Some(_) => tn!("{n} font", "{n} fonts", count),
            };
            ui.label(
                egui::RichText::new(said)
                    .font(theme::body(12.0))
                    .color(p.muted),
            );
            if mark.is_some() {
                list.marked = mark;
            }
            let marked = list.marked.clone().unwrap_or(used.clone());
            ui.separator();
            for size in [14.0, 20.0] {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(t("Buy milk tomorrow at 9:30, 0123456789"))
                            .font(own_letters(&marked, size)),
                    )
                    .truncate(),
                );
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if widgets::primary_button(ui, &p, t("Use this font")).clicked() {
                    picked = Some(marked.clone());
                }
                if widgets::quiet_button(ui, &p, t("Cancel")).clicked() {
                    close = true;
                }
            });
        });
        super::a11y::dialog(&response.response, t("Choose a font"));
        close |= response.should_close();
        if let Some(font) = picked {
            let s = &mut self.data.settings;
            remember(&mut s.recent_fonts, &font);
            if s.interface_font != font {
                s.interface_font = font;
                self.settings_changed();
            }
            close = true;
        }
        if close {
            self.font_list = None;
        }
    }
}

/// Where the list was scrolled to in the last frame, and its height.
fn list_view(ctx: &egui::Context) -> (f32, f32) {
    ctx.data(|d| d.get_temp(Id::unique("font-rows-view")))
        .unwrap_or((0.0, f32::INFINITY))
}

fn font_row(ui: &mut Ui, p: &theme::Pal, name: &str, on: bool, used: bool) -> egui::Response {
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    let shown = shown_name(name);
    row.widget_info(|| WidgetInfo::selected(Role::Button, true, on, &shown));
    let fill = if on {
        p.accent.gamma_multiply(0.16)
    } else if row.hovered() || row.has_focus() {
        p.hover
    } else {
        egui::Color32::TRANSPARENT
    };
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect_filled(rect, p.look.radius(), fill);
    let mut room = rect.width() - 20.0;
    if used {
        let note = painter.layout_no_wrap(t("In use").into(), theme::body(12.0), p.muted);
        let at = pos2(
            rect.right() - 10.0 - note.size().x,
            rect.center().y - note.size().y / 2.0,
        );
        room -= note.size().x + 10.0;
        painter.galley(at, note, p.muted);
    }
    let text = widgets::fit(&painter, &shown, own_letters(name, 15.0), p.text, room, false);
    let at = pos2(rect.left() + 10.0, rect.center().y - text.size().y / 2.0);
    painter.galley(at, text, p.text);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_and_filter() {
        let f = |name: &str, kind| Family {
            name: name.into(),
            kind,
        };
        let all = [
            f("Arial", Kind::Sans),
            f("Courier New", Kind::Mono),
            f("Times New Roman", Kind::Serif),
        ];
        assert_eq!(matching(&all, "", None).len(), 3);
        assert_eq!(matching(&all, " NEW ", None), ["Courier New", "Times New Roman"]);
        assert_eq!(matching(&all, "roman times", None), ["Times New Roman"]);
        assert_eq!(matching(&all, "new", Some(Kind::Mono)), ["Courier New"]);
        assert!(matching(&all, "comic", None).is_empty());
    }

    #[test]
    fn recent_fonts_are_few_and_each_there_once() {
        let mut recent = Vec::new();
        for f in ["A", "B", "", "C", "A", "D", "E", "F"] {
            remember(&mut recent, f);
        }
        assert_eq!(recent, ["F", "E", "D", "A", "C"]);
    }
}
