//! The window frame Dolisty draws itself: a title bar with the lockup and
//! the minimise, maximise and close buttons, and the edges that resize the
//! window. The system title bar is switched off in `main.rs`.

use super::app::App;
use super::theme;
use super::widgets;
use eframe::egui::accesskit::Role;
use eframe::egui::text::LayoutJob;
use eframe::egui::viewport::ResizeDirection;
use eframe::egui::{self, pos2, vec2, Align2, Color32, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind, TextFormat, Ui, ViewportCommand, WidgetInfo};

pub const TITLEBAR_H: f32 = 36.0;
const BUTTON_W: f32 = 46.0;
const EDGE: f32 = 5.0;

impl App {
    /// The title bar: drag it to move the window, double-click to maximise.
    pub(crate) fn titlebar(&mut self, ui: &mut Ui) {
        let p = self.pal;
        let rect = ui.max_rect();
        let painter = ui.painter().clone();
        // The bar continues the sidebar's colour above it, and the page's above the page.
        if self.data.settings.sidebar_open {
            painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.left() + super::app::SIDEBAR_W, rect.bottom())), 0.0, p.sidebar);
        }

        let buttons = BUTTON_W * 3.0;
        let strip = Rect::from_min_max(rect.min, pos2(rect.right() - buttons, rect.bottom()));
        let drag = ui.interact(strip, Id::unique("titlebar-drag"), Sense::click_and_drag());
        drag.widget_info(|| WidgetInfo::labeled(Role::TitleBar, true, "Dolisty title bar"));
        if drag.double_clicked() {
            self.window_cmd.push(ViewportCommand::Maximized(!self.maximized));
        } else if drag.drag_started() {
            self.window_cmd.push(ViewportCommand::StartDrag);
        }

        // The lockup: the mark, then "do" heavy and "listy" light.
        let mark = Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y - 1.0), vec2(22.0, 22.0));
        widgets::paint_mark(&painter, mark, p.accent, p.accent, false);
        let mut job = LayoutJob::default();
        job.append("do", 0.0, TextFormat::simple(theme::display(16.0), p.text));
        job.append("listy", 0.0, TextFormat::simple(theme::body(16.0), p.text));
        let galley = painter.layout_job(job);
        painter.galley(pos2(mark.right() + 6.0, rect.center().y - galley.size().y / 2.0), galley, p.text);
        // Without the sidebar its place in the bar names the open view.
        if !self.data.settings.sidebar_open {
            painter.text(rect.center(), Align2::CENTER_CENTER, self.view_title(), theme::body(12.5), p.muted);
        }

        let maximise = if self.maximized { "Restore window" } else { "Maximize window" };
        for (i, label) in ["Minimize window", maximise, "Close window"].into_iter().enumerate() {
            let r = Rect::from_min_size(pos2(rect.right() - BUTTON_W * (3 - i) as f32, rect.top()), vec2(BUTTON_W, rect.height()));
            let response = ui.interact(r, Id::unique(("window-button", i)), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
            let hot = response.hovered();
            if hot {
                painter.rect_filled(r, 0.0, if i == 2 { theme::hex(0xE8321F) } else { p.hover });
            }
            let stroke = Stroke::new(1.2, if hot && i == 2 { Color32::WHITE } else if hot { p.text } else { p.muted });
            let c = r.center();
            match i {
                0 => {
                    painter.line_segment([c + vec2(-5.0, 0.5), c + vec2(5.0, 0.5)], stroke);
                }
                1 if self.maximized => {
                    // Two overlapping squares: back to the earlier size.
                    painter.rect_stroke(Rect::from_min_size(c + vec2(-5.0, -3.0), vec2(8.0, 8.0)), 0.0, stroke, StrokeKind::Inside);
                    painter.line_segment([c + vec2(-3.0, -5.0), c + vec2(5.0, -5.0)], stroke);
                    painter.line_segment([c + vec2(5.0, -5.0), c + vec2(5.0, 3.0)], stroke);
                }
                1 => {
                    painter.rect_stroke(Rect::from_center_size(c, vec2(10.0, 10.0)), 0.0, stroke, StrokeKind::Inside);
                }
                _ => {
                    painter.line_segment([c + vec2(-4.5, -4.5), c + vec2(4.5, 4.5)], stroke);
                    painter.line_segment([c + vec2(-4.5, 4.5), c + vec2(4.5, -4.5)], stroke);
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

    /// The window's edges and corners resize it; a hairline shows where it ends.
    pub(crate) fn window_edges(&mut self, ui: &mut Ui, full: Rect) {
        if self.maximized {
            return;
        }
        use ResizeDirection as D;
        let (g, c) = (EDGE, EDGE * 2.5);
        let buttons = full.right() - BUTTON_W * 3.0;
        let zones = [
            (Rect::from_min_max(pos2(full.left() + c, full.top()), pos2(buttons, full.top() + g)), D::North, CursorIcon::ResizeVertical),
            (Rect::from_min_max(pos2(full.left() + c, full.bottom() - g), pos2(full.right() - c, full.bottom())), D::South, CursorIcon::ResizeVertical),
            (Rect::from_min_max(pos2(full.left(), full.top() + c), pos2(full.left() + g, full.bottom() - c)), D::West, CursorIcon::ResizeHorizontal),
            (Rect::from_min_max(pos2(full.right() - g, full.top() + TITLEBAR_H), pos2(full.right(), full.bottom() - c)), D::East, CursorIcon::ResizeHorizontal),
            (Rect::from_min_size(full.left_top(), vec2(c, c)), D::NorthWest, CursorIcon::ResizeNwSe),
            (Rect::from_min_max(pos2(full.left(), full.bottom() - c), pos2(full.left() + c, full.bottom())), D::SouthWest, CursorIcon::ResizeNeSw),
            (Rect::from_min_max(pos2(full.right() - c, full.bottom() - c), full.right_bottom()), D::SouthEast, CursorIcon::ResizeNwSe),
        ];
        for (i, (rect, direction, cursor)) in zones.into_iter().enumerate() {
            let response = ui.interact(rect, Id::unique(("window-edge", i)), Sense::drag()).on_hover_cursor(cursor);
            if response.drag_started() {
                self.window_cmd.push(ViewportCommand::BeginResize(direction));
            }
        }
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, Id::unique("window-outline")));
        painter.rect_stroke(full, 0.0, Stroke::new(1.0, self.pal.line), StrokeKind::Inside);
    }
}
