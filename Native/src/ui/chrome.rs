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
use eframe::egui::accesskit::Role;
use eframe::egui::text::LayoutJob;
use eframe::egui::viewport::ResizeDirection;
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, CursorIcon, Id, LayerId, Order, Rect, Sense, Stroke,
    StrokeKind, TextFormat, Ui, UiBuilder, ViewportCommand, WidgetInfo,
};

pub const TITLEBAR_H: f32 = 36.0;
const BUTTON_W: f32 = 46.0;
const EDGE: f32 = 5.0;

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
        // The bar continues the sidebar's colour above the docked sidebar.
        if self.data.settings.sidebar_open && !self.narrow() {
            painter.rect_filled(
                Rect::from_min_max(bar.min, pos2(bar.left() + SIDEBAR_W, bar.bottom())),
                0.0,
                p.sidebar,
            );
        } else {
            painter.hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, p.line));
        }

        let buttons = BUTTON_W * 3.0;
        let strip = Rect::from_min_max(bar.min, pos2(bar.right() - buttons, bar.bottom()));
        let drag = ui.interact(strip, Id::unique("titlebar-drag"), Sense::click_and_drag());
        drag.widget_info(|| WidgetInfo::labeled(Role::TitleBar, true, "Dolisty title bar"));
        if drag.double_clicked() {
            self.window_cmd
                .push(ViewportCommand::Maximized(!self.maximized));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            self.window_cmd.push(ViewportCommand::StartDrag);
        }

        let text = if focused { p.text } else { p.muted };
        let mut x = bar.left() + 8.0;
        if self.wants_menu_button() {
            let r = Rect::from_min_size(pos2(x, bar.top() + 4.0), vec2(36.0, bar.height() - 8.0));
            let response = ui.interact(r, Id::unique("titlebar-menu"), Sense::click());
            let open = self.narrow() && self.drawer_open;
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, open, "Menu"));
            if response.hovered() || open {
                painter.rect_filled(r, CornerRadius::same(6), p.hover);
            }
            let c = r.center();
            for dy in [-5.0, 0.0, 5.0] {
                painter.line_segment(
                    [c + vec2(-7.0, dy), c + vec2(7.0, dy)],
                    Stroke::new(1.6, text),
                );
            }
            if response.on_hover_text("Show the sidebar (M)").clicked() {
                self.toggle_sidebar();
            }
            x = r.right() + 4.0;
        }

        // The lockup: the mark, then "do" heavy and "listy" light.
        let mark = Rect::from_center_size(pos2(x + 16.0, bar.center().y - 1.0), vec2(22.0, 22.0));
        let (ring, tick) = if focused {
            (p.accent, p.accent)
        } else {
            (p.muted, p.muted)
        };
        widgets::paint_mark(&painter, mark, ring, tick, false);
        let mut job = LayoutJob::default();
        job.append("do", 0.0, TextFormat::simple(theme::display(16.0), text));
        job.append("listy", 0.0, TextFormat::simple(theme::body(16.0), text));
        let galley = painter.layout_job(job);
        let word_end = mark.right() + 6.0 + galley.size().x;
        painter.galley(
            pos2(mark.right() + 6.0, bar.center().y - galley.size().y / 2.0),
            galley,
            text,
        );
        // When the sidebar is not docked, the bar names the open view.
        if self.wants_menu_button() {
            let title = self.view_title();
            let room = (bar.right() - buttons - 12.0) - (word_end + 16.0);
            if room > 60.0 {
                let galley =
                    widgets::fit(&painter, &title, theme::body(12.5), p.muted, room, false);
                let left = (bar.center().x - galley.size().x / 2.0).max(word_end + 16.0);
                painter.galley(
                    pos2(left, bar.center().y - galley.size().y / 2.0),
                    galley,
                    p.muted,
                );
            }
        }

        let maximise = if self.maximized {
            "Restore window"
        } else {
            "Maximize window"
        };
        for (i, label) in ["Minimize window", maximise, "Close window"]
            .into_iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                pos2(bar.right() - BUTTON_W * (3 - i) as f32, bar.top()),
                vec2(BUTTON_W, bar.height()),
            );
            let response = ui.interact(r, Id::unique(("window-button", i)), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let hot = response.hovered();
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
            let c = r.center();
            match i {
                0 => {
                    painter.line_segment([c + vec2(-5.0, 0.5), c + vec2(5.0, 0.5)], stroke);
                }
                1 if self.maximized => {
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
            if response.on_hover_text(label).clicked() {
                self.window_cmd.push(match i {
                    0 => ViewportCommand::Minimized(true),
                    1 => ViewportCommand::Maximized(!self.maximized),
                    _ => ViewportCommand::Close,
                });
            }
        }
    }

    /// The sidebar as a drawer over the page, for narrow windows.
    pub(crate) fn drawer(&mut self, ctx: &egui::Context, area: Rect) {
        if !self.drawer_open {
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
        ctx.move_to_top(shade);
        ctx.move_to_top(layer);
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
