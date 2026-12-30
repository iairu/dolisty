//! Small drawn pieces shared by the views: the Dolisty mark, the round
//! checkbox, keycaps, chips, a month grid and a light Markdown renderer.

use super::theme::{self, Pal};
use crate::i18n::t;
use crate::i18n::LocalFormat;
use chrono::{Datelike, Duration, NaiveDate};
use eframe::egui::accesskit::Role;
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, Galley, Painter, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, WidgetInfo,
};
use std::sync::Arc;

/// The Dolisty mark: a ring with a tick that breaks out of it. Drawn on the
/// brand book's 120-unit grid. `small` is the cut for sizes under 24 px:
/// heavier strokes and a closed ring.
pub fn paint_mark(painter: &Painter, rect: Rect, ring: Color32, tick: Color32, small: bool) {
    let s = rect.width().min(rect.height()) / 120.0;
    let o = rect.center() - vec2(60.0, 60.0) * s;
    // The logo is never mirrored: drawn flipped here when the whole
    // interface is mirrored (right-to-left languages), it shows as it is.
    let flip = super::mirror::on();
    let at = |x: f32, y: f32| pos2(o.x + if flip { 120.0 - x } else { x } * s, o.y + y * s);
    let (width, radius, top) = if small {
        (15.0, 33.0, 14.0)
    } else {
        (12.0, 34.0, 12.0)
    };
    let centre = at(56.0, 70.0);
    // The tick crosses the ring at about -52°; the standard cut leaves a gap there.
    let (from, to) = if small {
        (0.0f32, 360.0f32)
    } else {
        (-30.0f32, 286.0f32)
    };
    let steps = 72;
    let arc: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / steps as f32).to_radians();
            let dx = if flip { -a.cos() } else { a.cos() };
            centre + vec2(dx, a.sin()) * radius * s
        })
        .collect();
    painter.line(arc, Stroke::new(width * s, ring));
    let points = [at(40.0, 63.0), at(54.0, 84.0), at(94.0, top)];
    painter.line(points.to_vec(), Stroke::new(width * s, tick));
    for p in points {
        painter.circle_filled(p, width * s / 2.0, tick);
    }
}

/// The fold arrow next to a row with children: right when folded, down when open.
pub fn paint_arrow(painter: &Painter, centre: Pos2, collapsed: bool, colour: Color32) {
    let r = 3.6;
    let points = if collapsed {
        vec![
            centre + vec2(-r * 0.6, -r),
            centre + vec2(r * 0.8, 0.0),
            centre + vec2(-r * 0.6, r),
        ]
    } else {
        vec![
            centre + vec2(-r, -r * 0.6),
            centre + vec2(r, -r * 0.6),
            centre + vec2(0.0, r * 0.8),
        ]
    };
    painter.add(eframe::egui::Shape::convex_polygon(
        points,
        colour,
        Stroke::NONE,
    ));
}

/// The app icon: the mark in white on a Tick Red tile.
pub fn paint_app_icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(
        rect,
        CornerRadius::same((rect.width() * 0.225) as u8),
        theme::hex(0xE8321F),
    );
    paint_mark(
        painter,
        rect.shrink(rect.width() * 0.15)
            .translate(vec2(rect.width() * 0.01, -rect.width() * 0.02)),
        Color32::WHITE,
        Color32::WHITE,
        rect.width() < 40.0,
    );
}

/// Paint the round checkbox: a ring in the priority colour, or the mark
/// itself once checked.
pub fn paint_checkbox(
    painter: &Painter,
    p: &Pal,
    centre: Pos2,
    checked: bool,
    priority: u8,
    hovered: bool,
) {
    let colour = (priority < 4).then(|| p.priority(priority));
    paint_checkbox_in(painter, p, centre, checked, colour, hovered);
}

/// The round checkbox with its ring in `colour` (the priority's or the
/// project's, as the colour switch says); `None` is the plain grey ring.
pub fn paint_checkbox_in(
    painter: &Painter,
    p: &Pal,
    centre: Pos2,
    checked: bool,
    colour: Option<Color32>,
    hovered: bool,
) {
    let size = 18.0;
    if p.look.square_checkbox() {
        paint_square_checkbox(painter, p, centre, checked, colour, hovered);
        return;
    }
    if checked {
        paint_mark(
            painter,
            Rect::from_center_size(centre + vec2(1.0, -2.0), vec2(size + 8.0, size + 8.0)),
            p.accent,
            p.accent,
            true,
        );
        return;
    }
    let strong = colour.is_some();
    let colour = colour.unwrap_or(p.priority(4));
    if hovered {
        painter.circle_filled(centre, size / 2.0, colour.gamma_multiply(0.18));
    } else if strong {
        painter.circle_filled(centre, size / 2.0, colour.gamma_multiply(0.08));
    }
    painter.circle_stroke(
        centre,
        size / 2.0 - 1.0,
        Stroke::new(if strong { 2.0 } else { 1.6 }, colour),
    );
}

/// The square checkbox of the Retro 98 and Retro XP themes.
fn paint_square_checkbox(
    painter: &Painter,
    p: &Pal,
    centre: Pos2,
    checked: bool,
    colour: Option<Color32>,
    hovered: bool,
) {
    let rect = Rect::from_center_size(centre, vec2(14.0, 14.0));
    let retro = p.look == theme::Look::Retro98;
    painter.rect_filled(
        rect,
        CornerRadius::same(if retro { 0 } else { 2 }),
        if hovered && !retro {
            theme::hex(0xFFF0CF)
        } else {
            Color32::WHITE
        },
    );
    if retro {
        theme::paint_bevel(painter, rect, false);
    } else {
        painter.rect_stroke(
            rect,
            CornerRadius::same(2),
            Stroke::new(1.0, theme::hex(0x1C5180)),
            StrokeKind::Inside,
        );
    }
    // The priority (or project) shows as an inner frame.
    if let Some(colour) = colour.filter(|_| !checked) {
        painter.rect_stroke(
            rect.shrink(2.5),
            CornerRadius::ZERO,
            Stroke::new(1.5, colour),
            StrokeKind::Inside,
        );
    }
    if checked {
        let tick = if retro {
            Color32::BLACK
        } else {
            theme::hex(0x21A121)
        };
        let c = rect.center();
        painter.add(egui::Shape::line(
            vec![
                c + vec2(-4.0, 0.0),
                c + vec2(-1.0, 3.0),
                c + vec2(4.5, -3.5),
            ],
            Stroke::new(2.2, tick),
        ));
    }
}

/// The round checkbox as a widget of its own.
pub fn checkbox(ui: &mut Ui, p: &Pal, checked: bool, priority: u8, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    let label = label.to_string();
    response.widget_info(move || WidgetInfo::selected(Role::CheckBox, true, checked, &label));
    if ui.is_rect_visible(rect) {
        paint_checkbox(
            ui.painter(),
            p,
            rect.center(),
            checked,
            priority,
            response.hovered(),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A keyboard hint drawn as a keycap, e.g. `G I`.
pub fn keycap(ui: &mut Ui, p: &Pal, keys: &str) -> Response {
    // A Mac says ⌘ for Ctrl, and its Delete key is ⌫.
    let keys = if cfg!(target_os = "macos") {
        crate::i18n::mac_keys(keys).replace("Del", "⌫")
    } else {
        keys.to_string()
    };
    let galley = ui
        .painter()
        .layout_no_wrap(keys, theme::mono(10.0), p.muted);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(10.0, 5.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, galley.text())
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(4),
            p.sidebar,
            Stroke::new(1.0, p.line),
            StrokeKind::Inside,
        );
        painter.hline(
            rect.x_range().shrink(2.0),
            rect.bottom() - 1.0,
            Stroke::new(1.0, p.line),
        );
        painter.galley(rect.center() - galley.size() / 2.0, galley, p.muted);
    }
    response
}

/// A small rounded label: tags, repeat rules, counts.
pub fn chip(ui: &mut Ui, text: &str, colour: Color32, fill: Color32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), theme::body(11.5), colour);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(12.0, 4.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, text.trim_end_matches(" ×").trim_end())
    });
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, CornerRadius::same(9), fill);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, colour);
    }
    response
}

/// One line of text cut with an ellipsis at `width`.
pub fn fit(
    painter: &Painter,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
    strike: bool,
) -> Arc<Galley> {
    let mut format = TextFormat::simple(font, colour);
    if strike {
        format.strikethrough = Stroke::new(1.0, colour);
    }
    let mut job = LayoutJob::single_section(text.to_string(), format);
    job.wrap = TextWrapping::truncate_at_width(width.max(8.0));
    painter.layout_job(job)
}

/// A filled button in the accent colour.
/// A dialog in the middle of the window. One that is taller than the window
/// scrolls, so that its buttons can be reached on a small screen.
pub fn dialog<R>(
    ctx: &egui::Context,
    id: egui::Id,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::ModalResponse<R> {
    let room = (ctx.content_rect().height() - 40.0).max(60.0);
    egui::Modal::new(id).show(ctx, |ui| {
        egui::ScrollArea::vertical()
            .id_salt("dialog")
            .max_height(room)
            // Grows with what is in it: not held to the size it had before.
            .min_scrolled_height(room)
            .show(ui, add)
            .inner
    })
}

/// The part of a dialog above its buttons: scrolls when the window is too
/// low for it and `below` (the height the buttons and the title need).
pub fn dialog_body<R>(ui: &mut Ui, below: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = (ui.ctx().content_rect().height() - 40.0 - below).max(60.0);
    egui::ScrollArea::vertical()
        .id_salt("dialog-body")
        .max_height(room)
        .min_scrolled_height(room)
        .show(ui, add)
        .inner
}

pub fn primary_button(ui: &mut Ui, p: &Pal, text: &str) -> Response {
    let button = egui::Button::new(
        egui::RichText::new(text)
            .color(p.on_accent)
            .font(theme::semi(13.5)),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE);
    if p.look == theme::Look::Retro98 {
        // A grey raised key with black text.
        let button = egui::Button::new(
            egui::RichText::new(text)
                .color(Color32::BLACK)
                .font(theme::semi(13.5)),
        )
        .fill(theme::hex(0xC0C0C0))
        .stroke(Stroke::NONE);
        let response = ui.add(button);
        theme::paint_bevel(
            ui.painter(),
            response.rect,
            !response.is_pointer_button_down_on(),
        );
        return response;
    }
    ui.add(button)
}

/// A flat button that only shows its background on hover.
pub fn quiet_button(ui: &mut Ui, p: &Pal, text: &str) -> Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).color(p.muted))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
}

pub fn first_of_month(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

pub fn shift_month(d: NaiveDate, by: i32) -> NaiveDate {
    let months = d.year() * 12 + d.month0() as i32 + by;
    NaiveDate::from_ymd_opt(months.div_euclid(12), months.rem_euclid(12) as u32 + 1, 1).unwrap_or(d)
}

/// The first day shown in a month grid: the week start on or before the 1st.
pub fn grid_start(month: NaiveDate, first_dow: u8) -> NaiveDate {
    let first = first_of_month(month);
    let offset = (first.weekday().num_days_from_sunday() as i64 - first_dow as i64).rem_euclid(7);
    first - Duration::days(offset)
}

pub fn weekday_names(first_dow: u8) -> Vec<&'static str> {
    let names = [
        t("Sun"),
        t("Mon"),
        t("Tue"),
        t("Wed"),
        t("Thu"),
        t("Fri"),
        t("Sat"),
    ];
    (0..7)
        .map(|i| names[(i + first_dow as usize) % 7])
        .collect()
}

/// A compact month grid for picking a date. Returns the day clicked.
pub fn date_picker(
    ui: &mut Ui,
    p: &Pal,
    month: &mut NaiveDate,
    selected: Option<NaiveDate>,
    today: NaiveDate,
    first_dow: u8,
) -> Option<NaiveDate> {
    let mut picked = None;
    ui.horizontal(|ui| {
        if quiet_button(ui, p, "‹")
            .on_hover_text(t("Previous month"))
            .clicked()
        {
            *month = shift_month(*month, -1);
        }
        ui.label(
            egui::RichText::new(month.lformat(crate::i18n::t("%B %Y")).to_string())
                .font(theme::semi(13.0)),
        );
        if quiet_button(ui, p, "›")
            .on_hover_text(t("Next month"))
            .clicked()
        {
            *month = shift_month(*month, 1);
        }
    });
    let cell = vec2(30.0, 26.0);
    egui::Grid::new("date-picker-grid")
        .spacing(vec2(2.0, 2.0))
        .show(ui, |ui| {
            for name in weekday_names(first_dow) {
                ui.allocate_ui(vec2(cell.x, 16.0), |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new(&name[..2])
                                .font(theme::body(11.0))
                                .color(p.muted),
                        )
                    })
                });
            }
            ui.end_row();
            let start = grid_start(*month, first_dow);
            for i in 0..42 {
                let day = start + Duration::days(i);
                let (rect, response) = ui.allocate_exact_size(cell, Sense::click());
                let in_month = day.month() == month.month();
                let label = day.lformat(t("%-d %B %Y")).to_string();
                response.widget_info(move || WidgetInfo::labeled(Role::Button, true, &label));
                if ui.is_rect_visible(rect) {
                    let painter = ui.painter();
                    let is_selected = selected == Some(day);
                    if is_selected {
                        painter.rect_filled(rect, CornerRadius::same(6), p.accent);
                    } else if response.hovered() {
                        painter.rect_filled(rect, CornerRadius::same(6), p.hover);
                    }
                    if day == today && !is_selected {
                        painter.rect_stroke(
                            rect.shrink(1.0),
                            CornerRadius::same(6),
                            Stroke::new(1.5, p.accent),
                            StrokeKind::Inside,
                        );
                    }
                    let colour = if is_selected {
                        p.on_accent
                    } else if in_month {
                        p.text
                    } else {
                        p.muted.gamma_multiply(0.6)
                    };
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        day.day().to_string(),
                        theme::body(12.5),
                        colour,
                    );
                }
                if response.clicked() {
                    picked = Some(day);
                }
                if i % 7 == 6 {
                    ui.end_row();
                }
            }
        });
    picked
}

/// Append `text` to a job, turning `**bold**`, `*italic*` and `` `code` ``
/// into formatting.
fn inline(job: &mut LayoutJob, text: &str, p: &Pal, size: f32, base: Color32) {
    let plain = TextFormat::simple(theme::body(size), base);
    let mut rest = text;
    while !rest.is_empty() {
        let next = [("**", 0u8), ("`", 1), ("*", 2), ("_", 2)]
            .iter()
            .filter_map(|(mark, kind)| rest.find(mark).map(|i| (i, *mark, *kind)))
            .min_by_key(|(i, mark, _)| (*i, usize::MAX - mark.len()));
        let Some((start, mark, kind)) = next else {
            job.append(rest, 0.0, plain.clone());
            break;
        };
        let after = &rest[start + mark.len()..];
        match after.find(mark) {
            Some(end) if end > 0 => {
                job.append(&rest[..start], 0.0, plain.clone());
                let format = match kind {
                    0 => TextFormat::simple(theme::semi(size), base),
                    1 => TextFormat {
                        background: p.sidebar,
                        ..TextFormat::simple(theme::mono(size - 1.0), p.accent_text)
                    },
                    _ => TextFormat {
                        italics: true,
                        ..plain.clone()
                    },
                };
                job.append(&after[..end], 0.0, format);
                rest = &after[end + mark.len()..];
            }
            _ => {
                job.append(&rest[..start + mark.len()], 0.0, plain.clone());
                rest = after;
            }
        }
    }
}

/// Render notes written in Markdown: headings, lists, check items, quotes,
/// bold, italic, inline code and links (`[label](address)` and bare web
/// addresses), which open in the browser when clicked. Returns the address
/// under the pointer, for a caller that covers the text with its own click
/// area.
pub fn markdown(ui: &mut Ui, p: &Pal, text: &str) -> Option<String> {
    let width = ui.available_width();
    let mut hovered = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let indent = (line.len() - trimmed.len()) as f32 * 6.0;
        let mut job = LayoutJob::default();
        job.wrap.max_width = (width - indent - 18.0).max(40.0);
        let (lead, body, size, colour): (&str, &str, f32, Color32) =
            if let Some(h) = trimmed.strip_prefix("### ") {
                ("", h, 15.0, p.text)
            } else if let Some(h) = trimmed.strip_prefix("## ") {
                ("", h, 17.0, p.text)
            } else if let Some(h) = trimmed.strip_prefix("# ") {
                ("", h, 20.0, p.text)
            } else if let Some(item) = trimmed
                .strip_prefix("- [x] ")
                .or_else(|| trimmed.strip_prefix("- [X] "))
            {
                ("[x]  ", item, 14.0, p.muted)
            } else if let Some(item) = trimmed.strip_prefix("- [ ] ") {
                ("[  ]  ", item, 14.0, p.text)
            } else if let Some(item) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                ("•  ", item, 14.0, p.text)
            } else if let Some(quote) = trimmed.strip_prefix("> ") {
                ("|  ", quote, 14.0, p.muted)
            } else {
                ("", trimmed, 14.0, p.text)
            };
        if trimmed.is_empty() {
            ui.add_space(6.0);
            continue;
        }
        let heading = trimmed.starts_with('#');
        if !lead.is_empty() {
            job.append(lead, 0.0, TextFormat::simple(theme::body(size), p.muted));
        }
        let plain = if heading {
            TextFormat::simple(theme::display(size), colour)
        } else {
            TextFormat::simple(theme::body(size), colour)
        };
        let mut links = Vec::new();
        let mut from = 0;
        // Addresses first, so a `_` or `*` inside one is not read as emphasis.
        for link in crate::core::weblinks::find(body, true) {
            let gap = &body[from..link.range.start];
            if heading {
                job.append(gap, 0.0, plain.clone());
            } else {
                inline(&mut job, gap, p, size, colour);
            }
            let start = job.text.chars().count();
            job.append(
                &body[link.shown.clone()],
                0.0,
                link_format(&plain, p.accent_text),
            );
            links.push((start..job.text.chars().count(), link.url));
            from = link.range.end;
        }
        if heading {
            job.append(&body[from..], 0.0, plain.clone());
        } else {
            inline(&mut job, &body[from..], p, size, colour);
        }
        ui.horizontal(|ui| {
            ui.add_space(indent);
            // Wrap at the width set above; a row on its own would not.
            let (_, over) = label_with_links(ui, job, &links, true);
            hovered = hovered.take().or(over);
        });
    }
    hovered
}

/// How a link reads inside text of `format`.
fn link_format(format: &TextFormat, colour: Color32) -> TextFormat {
    TextFormat {
        color: colour,
        underline: Stroke::new(1.0, colour),
        ..format.clone()
    }
}

/// A label like `ui.label`, with the web addresses in it underlined and
/// opened in the browser when clicked (`ollama.com`, `https://…`).
pub fn link_label(ui: &mut Ui, text: impl Into<egui::WidgetText>) -> Response {
    let text: egui::WidgetText = text.into();
    let found = crate::core::weblinks::find(text.text(), false);
    if found.is_empty() {
        return ui.label(text);
    }
    let job = text.into_layout_job(ui.style(), egui::FontSelection::Default, ui.text_valign());
    let job = Arc::unwrap_or_clone(job);
    let Some(base) = job.sections.first().map(|s| s.format.clone()) else {
        return ui.label(job);
    };
    let colour = ui.visuals().hyperlink_color;
    let mut out = LayoutJob {
        text: String::new(),
        sections: Vec::new(),
        ..job.clone()
    };
    let mut links = Vec::new();
    let mut from = 0;
    for link in found {
        out.append(&job.text[from..link.range.start], 0.0, base.clone());
        let start = out.text.chars().count();
        out.append(
            &job.text[link.shown.clone()],
            0.0,
            link_format(&base, colour),
        );
        links.push((start..out.text.chars().count(), link.url));
        from = link.range.end;
    }
    out.append(&job.text[from..], 0.0, base);
    label_with_links(ui, out, &links, false).0
}

/// Lay out `job` as a label in which the character ranges of `links` open
/// their address when clicked. Returns the label's response and the address
/// under the pointer, which is found even when another widget covers the
/// label.
pub fn label_with_links(
    ui: &mut Ui,
    job: LayoutJob,
    links: &[(std::ops::Range<usize>, String)],
    wrap: bool,
) -> (Response, Option<String>) {
    let mut label = egui::Label::new(job)
        .sense(Sense::click())
        .selectable(false);
    if wrap {
        label = label.wrap();
    }
    let (pos, galley, response) = label.layout_in_ui(ui);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), galley.text()));
    if ui.is_rect_visible(response.rect) {
        ui.painter()
            .galley(pos, galley.clone(), ui.visuals().text_color());
    }
    let over = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|_| ui.rect_contains_pointer(response.rect))
        .and_then(|at| link_at(&galley, at - pos.to_vec2(), links));
    if let Some(url) = &over {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if response.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
    }
    let response = match &over {
        Some(url) => response.on_hover_text_at_pointer(url.as_str()),
        None => response,
    };
    (response, over)
}

/// The link under `at`, a point relative to the galley.
fn link_at(
    galley: &Galley,
    at: Pos2,
    links: &[(std::ops::Range<usize>, String)],
) -> Option<String> {
    galley.rows.iter().find(|r| r.rect().contains(at))?;
    let cursor = galley.cursor_from_pos(at.to_vec2());
    let mut index = cursor.index.0;
    // The cursor lands between characters: the one under the pointer is
    // the one before it when the pointer is left of the cursor.
    if index > 0 && galley.pos_from_cursor(cursor).min.x > at.x {
        index -= 1;
    }
    links
        .iter()
        .find(|(range, _)| range.contains(&index))
        .map(|(_, url)| url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn month_grid_starts_on_the_chosen_weekday() {
        // December 2026 starts on a Tuesday.
        assert_eq!(grid_start(day(2026, 12, 15), 1), day(2026, 11, 30));
        assert_eq!(grid_start(day(2026, 12, 15), 0), day(2026, 11, 29));
        // A month that starts on the week start shows no days before it.
        assert_eq!(grid_start(day(2027, 2, 10), 1), day(2027, 2, 1));
        assert_eq!(weekday_names(1)[0], "Mon");
        assert_eq!(weekday_names(0)[6], "Sat");
    }

    #[test]
    fn months_shift_across_years() {
        assert_eq!(shift_month(day(2026, 12, 7), 1), day(2027, 1, 1));
        assert_eq!(shift_month(day(2026, 1, 31), -1), day(2025, 12, 1));
        assert_eq!(shift_month(day(2026, 5, 31), 13), day(2027, 6, 1));
    }

    #[test]
    fn inline_markdown_splits_into_runs() {
        let p = Pal::light();
        let mut job = LayoutJob::default();
        inline(
            &mut job,
            "Take **two** `pills` at *noon*, 2 * 3 = 6",
            &p,
            14.0,
            p.text,
        );
        let runs: Vec<&str> = job
            .sections
            .iter()
            .map(|s| &job.text[s.byte_range.start.0..s.byte_range.end.0])
            .collect();
        assert_eq!(
            runs,
            vec!["Take ", "two", " ", "pills", " at ", "noon", ", 2 * 3 = 6"]
        );
        assert!(job.sections[5].format.italics);
    }
}
