//! The window frame Dolisty draws itself. The system title bar is switched
//! off in `main.rs`; this file draws the title bar with the lockup, the
//! menu button and the minimise / maximise / close buttons, the edges that
//! resize the window, and the sidebar drawer used in narrow windows.
//!
//! The bar is painted on its own layer above dialogs, so the window can be
//! moved, minimised or closed while a task or a dialog is open.

use super::app::{App, SIDEBAR_W};
use super::theme;
use super::widgets;
use crate::i18n::t;
use eframe::egui::accesskit::Role;
use eframe::egui::text::LayoutJob;
use eframe::egui::viewport::ResizeDirection;
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, CursorIcon, Id, LayerId, Order, Rect, Sense, Stroke,
    StrokeKind, TextFormat, Ui, UiBuilder, ViewportCommand, WidgetInfo,
};

pub const TITLEBAR_H: f32 = 36.0;
const BUTTON_W: f32 = 46.0;
/// The room the Mac's window buttons take at the left of the bar.
const MAC_BUTTONS_W: f32 = 70.0;
const EDGE: f32 = 5.0;

/// Room for the sync mark beside the window buttons.
const SYNC_MARK_W: f32 = 40.0;

/// A small cloud with a sign in it: a tick, an arrow up and down (or a bar
/// for the first round), an exclamation mark, or a cross. The signs differ
/// in shape, so nothing depends on telling the colours apart.
fn paint_sync_mark(
    painter: &egui::Painter,
    c: egui::Pos2,
    mark: super::cloud::SyncMark,
    quiet: Color32,
    loud: Color32,
) {
    use super::cloud::SyncMark;
    let colour = match mark {
        SyncMark::Fine | SyncMark::Busy(_) => quiet,
        SyncMark::Needs | SyncMark::Failed => loud,
    };
    // The outline, clockwise from the lower left: three bumps over a base.
    let arc = |centre: egui::Vec2, r: f32, from: f32, to: f32| {
        (0..=8).map(move |i| {
            let a = (from + (to - from) * i as f32 / 8.0).to_radians();
            c + centre + vec2(a.cos(), a.sin()) * r
        })
    };
    let mut points: Vec<egui::Pos2> = Vec::new();
    points.extend(arc(vec2(-5.6, 2.2), 3.8, 90.0, 255.0));
    points.extend(arc(vec2(-0.6, -1.4), 5.2, 195.0, 335.0));
    points.extend(arc(vec2(5.8, 2.0), 4.0, 285.0, 450.0));
    painter.add(egui::Shape::closed_line(points, Stroke::new(1.4, colour)));
    let line = Stroke::new(1.4, colour);
    let s = c + vec2(0.0, 1.4);
    let path = |points: &[(f32, f32)]| {
        painter.line(points.iter().map(|(x, y)| s + vec2(*x, *y)).collect(), line);
    };
    match mark {
        SyncMark::Fine => path(&[(-2.6, 0.0), (-0.8, 1.9), (2.8, -1.9)]),
        SyncMark::Busy(Some(part)) => {
            let bar = Rect::from_center_size(s + vec2(0.0, 0.4), vec2(9.0, 2.6));
            painter.rect_filled(bar, CornerRadius::same(1), colour.gamma_multiply(0.35));
            let done = Rect::from_min_size(bar.min, vec2(bar.width() * part, bar.height()));
            painter.rect_filled(done, CornerRadius::same(1), colour);
        }
        SyncMark::Busy(None) => {
            for dx in [-3.2, 0.0, 3.2] {
                painter.circle_filled(s + vec2(dx, 0.4), 1.0, colour);
            }
        }
        SyncMark::Needs => {
            path(&[(0.0, -3.0), (0.0, 0.8)]);
            painter.circle_filled(s + vec2(0.0, 2.8), 0.95, colour);
        }
        SyncMark::Failed => {
            path(&[(-2.0, -1.8), (2.0, 2.2)]);
            path(&[(2.0, -1.8), (-2.0, 2.2)]);
        }
    }
}

impl App {
    /// Whether the title bar shows the menu button: the sidebar is hidden,
    /// or the window is narrow and the sidebar is a drawer.
    fn wants_menu_button(&self) -> bool {
        self.narrow() || !self.data.settings.sidebar_open
    }

    /// Open or close the sidebar: a drawer in a narrow window, the docked
    /// sidebar otherwise.
    pub(crate) fn toggle_sidebar(&mut self) {
        if self.narrow() {
            self.drawer_open = !self.drawer_open;
        } else {
            self.data.settings.sidebar_open = !self.data.settings.sidebar_open;
            self.settings_changed();
        }
    }

    /// The title bar, drawn into `bar` on a layer above dialogs.
    /// Drag it to move the window, double-click to maximise.
    pub(crate) fn titlebar(&mut self, ctx: &egui::Context, bar: Rect) {
        let p = self.pal;
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let layer = LayerId::new(Order::Tooltip, Id::unique("titlebar"));
        let mut ui = Ui::new(
            ctx.clone(),
            Id::unique("titlebar-ui"),
            UiBuilder::new().layer_id(layer).max_rect(bar),
        );
        let ui = &mut ui;
        let painter = ui.painter().clone();
        painter.rect_filled(bar, 0.0, p.bg);
        let coloured = p.bar.is_some();
        if let Some([from, to]) = p.bar {
            // Older themes paint the bar in their own colours, greyed out
            // while the window is in the background (as their systems did).
            let (from, to) = if focused {
                (from, to)
            } else if p.look == theme::Look::Retro98 {
                (theme::hex(0x808080), theme::hex(0xB5B5B5))
            } else {
                (from.gamma_multiply(0.75), to.gamma_multiply(0.75))
            };
            theme::paint_gradient(&painter, bar, from, to, p.look == theme::Look::Retro98);
        } else if self.data.settings.sidebar_open && !self.narrow() {
            // The bar continues the sidebar's colour above the docked sidebar.
            painter.rect_filled(
                Rect::from_min_max(bar.min, pos2(bar.left() + SIDEBAR_W, bar.bottom())),
                0.0,
                p.sidebar,
            );
        } else {
            painter.hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, p.line));
        }
        if !coloured && !self.lock.locked {
            self.paint_backdrop(&painter, bar);
        }

        // The web app lives in a browser tab, which has its own buttons;
        // on a Mac the system's buttons sit at the left of the bar.
        let own_buttons = !crate::WEB && !self.system_frame;
        let buttons = if own_buttons { BUTTON_W * 3.0 } else { 0.0 };
        let window_buttons = buttons;
        let mark = self.sync_mark().filter(|_| !self.is_locked());
        let buttons = buttons + if mark.is_some() { SYNC_MARK_W } else { 0.0 };
        let strip = Rect::from_min_max(bar.min, pos2(bar.right() - buttons, bar.bottom()));
        // Nothing for the keyboard to do here, so Tab passes it by.
        let drag = ui.interact(strip, Id::unique("titlebar-drag"), Sense::CLICK | Sense::DRAG);
        drag.widget_info(|| WidgetInfo::labeled(Role::TitleBar, true, t("Dolisty title bar")));
        if crate::WEB || self.system_frame {
            // A Mac moves the window from the mouse press itself (see
            // `crate::mac::title`).
        } else if drag.double_clicked() {
            self.window_cmd
                .push(ViewportCommand::Maximized(!self.maximized));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            self.window_cmd.push(ViewportCommand::StartDrag);
        }

        let text = match (coloured, focused) {
            (true, true) => p.bar_text,
            (true, false) => p.bar_text.gamma_multiply(0.8),
            (false, true) => p.text,
            (false, false) => p.muted,
        };
        let hover_fill = if coloured {
            Color32::from_white_alpha(46)
        } else {
            p.hover
        };
        if let Some((mark, text_of)) = mark {
            let r = Rect::from_min_size(
                pos2(bar.right() - buttons, bar.top() + 4.0),
                vec2(
                    buttons - window_buttons - 4.0,
                    bar.height() - 8.0,
                ),
            );
            let response = ui.interact(r, Id::unique("titlebar-sync"), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &text_of));
            if response.hovered() {
                painter.rect_filled(r, CornerRadius::same(p.look.radius()), hover_fill);
            }
            let quiet = if coloured { text } else { p.muted };
            let loud = if coloured { text } else { p.accent_text };
            paint_sync_mark(&painter, r.center(), mark, quiet, loud);
            if response.on_hover_text(text_of).clicked() {
                self.act(super::app::Action::GoPage(super::Page::Integrations));
                self.integration = if self.data.settings.cloud.enabled {
                    super::connect::Integration::Cloud
                } else {
                    super::connect::Integration::Wifi
                };
            }
        }
        let mut x = bar.left()
            + if self.system_frame {
                MAC_BUTTONS_W
            } else {
                8.0
            };
        let mut menu = None;
        if self.wants_menu_button() {
            let r = Rect::from_min_size(pos2(x, bar.top() + 4.0), vec2(36.0, bar.height() - 8.0));
            let response = ui.interact(r, Id::unique("titlebar-menu"), Sense::click());
            let open = self.narrow() && self.drawer_open;
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, open, t("Menu")));
            if response.hovered() || open {
                painter.rect_filled(r, CornerRadius::same(p.look.radius()), hover_fill);
            }
            let c = r.center();
            for dy in [-5.0, 0.0, 5.0] {
                painter.line_segment(
                    [c + vec2(-7.0, dy), c + vec2(7.0, dy)],
                    Stroke::new(1.6, text),
                );
            }
            if response.on_hover_text(self.with_keys(t("Show the sidebar (M)"), "sidebar")).clicked() {
                self.toggle_sidebar();
            }
            x = r.right() + 4.0;
            menu = Some(r);
        }
        #[cfg(target_os = "macos")]
        {
            let zoom = ctx.zoom_factor();
            let width = ctx.content_rect().width();
            // Mirrored for right-to-left languages, the button is on the
            // other side.
            let real = |r: Rect| {
                let r = if super::mirror::on() {
                    Rect::from_x_y_ranges(width - r.right()..=width - r.left(), r.y_range())
                } else {
                    r
                };
                r * zoom
            };
            crate::mac::title::set_zone(real(bar), menu.map(real).into_iter().collect());
        }
        #[cfg(not(target_os = "macos"))]
        let _ = menu;

        // The lockup: the mark, then "do" heavy and "listy" light.
        let mark = Rect::from_center_size(pos2(x + 16.0, bar.center().y - 1.0), vec2(22.0, 22.0));
        let (ring, tick) = if coloured {
            (text, text)
        } else if focused {
            (p.accent, p.accent)
        } else {
            (p.muted, p.muted)
        };
        let mut job = LayoutJob::default();
        job.append("do", 0.0, TextFormat::simple(theme::display(16.0), text));
        job.append("listy", 0.0, TextFormat::simple(theme::body(16.0), text));
        let galley = painter.layout_job(job);
        let word_end = mark.right() + 6.0 + galley.size().x;
        // Mirrored for right-to-left languages, the lockup still reads mark
        // then wordmark: the word takes the mark's place, the mark goes after it.
        let (mark, word_x) = if super::mirror::on() {
            (
                mark.translate(vec2(galley.size().x + 6.0, 0.0)),
                mark.left(),
            )
        } else {
            (mark, mark.right() + 6.0)
        };
        widgets::paint_mark(&painter, mark, ring, tick, false);
        painter.galley(
            pos2(word_x, bar.center().y - galley.size().y / 2.0),
            galley,
            text,
        );
        // When the sidebar is not docked, the bar names the open view.
        if self.wants_menu_button() {
            let title = self.view_title();
            let room = (bar.right() - buttons - 12.0) - (word_end + 16.0);
            if room > 60.0 {
                let colour = if coloured { text } else { p.muted };
                let galley = widgets::fit(&painter, &title, theme::body(12.5), colour, room, false);
                let left = (bar.center().x - galley.size().x / 2.0).max(word_end + 16.0);
                painter.galley(
                    pos2(left, bar.center().y - galley.size().y / 2.0),
                    galley,
                    colour,
                );
            }
        }

        let maximise = if self.maximized {
            t("Restore window")
        } else {
            t("Maximize window")
        };
        for (i, label) in [t("Minimize window"), maximise, t("Close window")]
            .into_iter()
            .enumerate()
            .filter(|_| own_buttons)
        {
            let r = Rect::from_min_size(
                pos2(bar.right() - BUTTON_W * (3 - i) as f32, bar.top()),
                vec2(BUTTON_W, bar.height()),
            );
            let response = ui.interact(r, Id::unique(("window-button", i)), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let hot = response.hovered();
            let pressed = response.is_pointer_button_down_on();
            if let Some(colour) = self.styled_window_button(&painter, r, i, hot, pressed, focused) {
                let stroke = Stroke::new(
                    if p.look == theme::Look::Retro98 {
                        1.6
                    } else {
                        1.8
                    },
                    colour,
                );
                window_glyph(&painter, r.center(), i, self.maximized, stroke);
                if response.on_hover_text(label).clicked() {
                    self.window_cmd.push(match i {
                        0 => ViewportCommand::Minimized(true),
                        1 => ViewportCommand::Maximized(!self.maximized),
                        _ => ViewportCommand::Close,
                    });
                }
                continue;
            }
            if hot {
                let fill = if i == 2 {
                    theme::hex(0xE8321F)
                } else {
                    p.hover
                };
                painter.rect_filled(
                    r,
                    0.0,
                    if response.is_pointer_button_down_on() {
                        fill.gamma_multiply(0.8)
                    } else {
                        fill
                    },
                );
            }
            let colour = if hot && i == 2 {
                Color32::WHITE
            } else if hot {
                p.text
            } else if focused {
                p.text.gamma_multiply(0.8)
            } else {
                p.muted
            };
            let stroke = Stroke::new(1.2, colour);
            window_glyph(&painter, r.center(), i, self.maximized, stroke);
            if response.on_hover_text(label).clicked() {
                self.window_cmd.push(match i {
                    0 => ViewportCommand::Minimized(true),
                    1 => ViewportCommand::Maximized(!self.maximized),
                    _ => ViewportCommand::Close,
                });
            }
        }
    }

    /// The window buttons of the older themes: grey raised keys (98), or
    /// blue and red rounded tiles (XP). Returns the glyph colour, or `None`
    /// for the flat buttons of the other themes.
    fn styled_window_button(
        &self,
        painter: &egui::Painter,
        r: Rect,
        i: usize,
        hot: bool,
        pressed: bool,
        focused: bool,
    ) -> Option<Color32> {
        let p = self.pal;
        match p.look {
            theme::Look::Retro98 => {
                let key = Rect::from_center_size(r.center(), vec2(18.0, 16.0));
                painter.rect_filled(key, 0.0, theme::hex(0xC0C0C0));
                theme::paint_bevel(painter, key, !pressed);
                Some(if focused {
                    Color32::BLACK
                } else {
                    theme::hex(0x808080)
                })
            }
            theme::Look::Xp => {
                let tile = Rect::from_center_size(r.center(), vec2(22.0, 22.0));
                let (from, to) = match (i, hot) {
                    (2, false) => (theme::hex(0xE5805E), theme::hex(0xC4401C)),
                    (2, true) => (theme::hex(0xF29A7B), theme::hex(0xD8542F)),
                    (_, false) => (theme::hex(0x4C8FF5), theme::hex(0x1E5AD6)),
                    (_, true) => (theme::hex(0x6AA6FF), theme::hex(0x3770E8)),
                };
                let (from, to) = if focused {
                    (from, to)
                } else {
                    (from.gamma_multiply(0.7), to.gamma_multiply(0.7))
                };
                let shape = egui::epaint::RectShape::filled(tile, CornerRadius::same(3), to);
                painter.add(shape);
                theme::paint_gradient(painter, tile.shrink(2.0), from, to, false);
                painter.rect_stroke(
                    tile,
                    CornerRadius::same(3),
                    Stroke::new(1.0, Color32::WHITE),
                    StrokeKind::Inside,
                );
                Some(Color32::WHITE)
            }
            _ if p.bar.is_some() => {
                if hot {
                    let fill = if i == 2 {
                        theme::hex(0xE8321F)
                    } else {
                        Color32::from_white_alpha(46)
                    };
                    painter.rect_filled(r, 0.0, fill);
                }
                Some(if focused {
                    p.bar_text
                } else {
                    p.bar_text.gamma_multiply(0.8)
                })
            }
            _ => None,
        }
    }
}

/// Minimise, maximise/restore or close, drawn around `c`.
fn window_glyph(painter: &egui::Painter, c: egui::Pos2, i: usize, maximized: bool, stroke: Stroke) {
    match i {
        0 => {
            painter.line_segment([c + vec2(-5.0, 0.5), c + vec2(5.0, 0.5)], stroke);
        }
        1 if maximized => {
            // Two overlapping squares: back to the earlier size.
            painter.rect_stroke(
                Rect::from_min_size(c + vec2(-5.0, -3.0), vec2(8.0, 8.0)),
                1.0,
                stroke,
                StrokeKind::Inside,
            );
            painter.line_segment([c + vec2(-3.0, -5.0), c + vec2(4.0, -5.0)], stroke);
            painter.line_segment([c + vec2(5.0, -4.0), c + vec2(5.0, 3.0)], stroke);
        }
        1 => {
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(10.0, 10.0)),
                1.0,
                stroke,
                StrokeKind::Inside,
            );
        }
        _ => {
            painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], stroke);
            painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
        }
    }
}

impl App {
    /// The sidebar as a drawer over the page, for narrow windows.
    pub(crate) fn drawer(&mut self, ctx: &egui::Context, area: Rect) {
        let raised = Id::unique("drawer-raised");
        if !self.drawer_open {
            ctx.data_mut(|d| d.remove::<bool>(raised));
            return;
        }
        let p = self.pal;
        // The shade: a click on it closes the drawer.
        let shade = LayerId::new(Order::Foreground, Id::unique("drawer-shade"));
        let ui = Ui::new(
            ctx.clone(),
            Id::unique("drawer-shade-ui"),
            UiBuilder::new().layer_id(shade).max_rect(area),
        );
        let response = ui.interact(area, Id::unique("drawer-shade-click"), Sense::click());
        ui.painter().rect_filled(
            area,
            0.0,
            Color32::from_black_alpha(if p.dark { 120 } else { 70 }),
        );
        if response.clicked() {
            self.drawer_open = false;
        }

        let width = SIDEBAR_W.min(area.width() - 48.0);
        let panel = Rect::from_min_size(area.min, vec2(width, area.height()));
        let layer = LayerId::new(Order::Foreground, Id::unique("drawer"));
        // Raise the drawer once, as it opens. Raising it every frame would
        // put it over the menus and dialogs opened from inside it.
        if !ctx.data(|d| d.get_temp::<bool>(raised).unwrap_or(false)) {
            ctx.move_to_top(shade);
            ctx.move_to_top(layer);
            ctx.data_mut(|d| d.insert_temp(raised, true));
        }
        let mut ui = Ui::new(
            ctx.clone(),
            Id::unique("drawer-ui"),
            UiBuilder::new().layer_id(layer).max_rect(panel),
        );
        ui.painter().rect_filled(panel, 0.0, p.sidebar);
        ui.painter()
            .vline(panel.right(), panel.y_range(), Stroke::new(1.0, p.line));
        ui.set_clip_rect(panel);
        // Swallow clicks that land between the drawer's own controls.
        ui.interact(panel, Id::unique("drawer-body"), Sense::click());
        let inner = panel.shrink2(vec2(10.0, 12.0));
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| self.sidebar(ui));
    }

    /// The window's edges and corners resize it; a hairline shows where it ends.
    pub(crate) fn window_edges(&mut self, ui: &mut Ui, full: Rect) {
        if self.maximized {
            return;
        }
        use ResizeDirection as D;
        let (g, c) = (EDGE, EDGE * 2.5);
        let buttons = full.right() - BUTTON_W * 3.0;
        let zones = [
            (
                Rect::from_min_max(
                    pos2(full.left() + c, full.top()),
                    pos2(buttons, full.top() + g),
                ),
                D::North,
                CursorIcon::ResizeVertical,
            ),
            (
                Rect::from_min_max(
                    pos2(full.left() + c, full.bottom() - g),
                    pos2(full.right() - c, full.bottom()),
                ),
                D::South,
                CursorIcon::ResizeVertical,
            ),
            (
                Rect::from_min_max(
                    pos2(full.left(), full.top() + c),
                    pos2(full.left() + g, full.bottom() - c),
                ),
                D::West,
                CursorIcon::ResizeHorizontal,
            ),
            (
                Rect::from_min_max(
                    pos2(full.right() - g, full.top() + TITLEBAR_H),
                    pos2(full.right(), full.bottom() - c),
                ),
                D::East,
                CursorIcon::ResizeHorizontal,
            ),
            (
                Rect::from_min_size(full.left_top(), vec2(c, c)),
                D::NorthWest,
                CursorIcon::ResizeNwSe,
            ),
            (
                Rect::from_min_max(
                    pos2(full.left(), full.bottom() - c),
                    pos2(full.left() + c, full.bottom()),
                ),
                D::SouthWest,
                CursorIcon::ResizeNeSw,
            ),
            (
                Rect::from_min_max(
                    pos2(full.right() - c, full.bottom() - c),
                    full.right_bottom(),
                ),
                D::SouthEast,
                CursorIcon::ResizeNwSe,
            ),
        ];
        // On their own top layer, so a dialog does not cover them.
        let layer = LayerId::new(Order::Tooltip, Id::unique("window-edges"));
        let edges = Ui::new(
            ui.ctx().clone(),
            Id::unique("window-edges-ui"),
            UiBuilder::new().layer_id(layer).max_rect(full),
        );
        for (i, (rect, direction, cursor)) in zones.into_iter().enumerate() {
            let response = edges
                .interact(rect, Id::unique(("window-edge", i)), Sense::drag())
                .on_hover_cursor(cursor);
            if response.drag_started() {
                self.window_cmd
                    .push(ViewportCommand::BeginResize(direction));
            }
        }
        // Windows draws its own border and shadow around the frameless
        // window; elsewhere a hairline marks the edge.
        if !cfg!(windows) {
            edges.painter().rect_stroke(
                full,
                0.0,
                Stroke::new(1.0, self.pal.line),
                StrokeKind::Inside,
            );
        }
    }
}
