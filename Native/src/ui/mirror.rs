//! The interface mirrored for right-to-left languages (Arabic, Hebrew).
//!
//! The screens are drawn left to right as always; this plugin flips what
//! they paint, and the pointer, around the middle of the window. The sidebar
//! then sits on the right, rows start at the right, arrows point the other
//! way and time runs right to left in the calendar, as in other apps in
//! these languages. Text is not flipped: each piece of text moves as a
//! block, and its letters are laid out by the text layout itself (see
//! `vendor/epaint/src/text/bidi.rs`). Pictures move without being flipped.
//!
//! The text field being typed in moves as a block too, with its cursor and
//! selection, so that clicking and selecting in it work as everywhere else.
//!
//! With a left-to-right language the plugin does nothing.

use eframe::egui::{
    self, epaint, CursorIcon, Event, FullOutput, Key, Pos2, RawInput, Rect, Shape, ViewportCommand,
};
use egui::viewport::ResizeDirection;

/// Mirrors the interface while the language is written right to left.
#[derive(Default)]
pub struct Mirror {
    /// The text field being typed in (unmirrored coordinates), which moves
    /// as a block instead of being flipped.
    zone: Option<Rect>,
}

/// Mirror the interface of `ctx` whenever the language is right to left.
pub fn install(ctx: &egui::Context) {
    let id = egui::Id::unique("dolisty-mirror-installed");
    if ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, true));
    ctx.add_plugin(Mirror::default());
}

/// Whether the interface is mirrored now.
pub fn on() -> bool {
    crate::i18n::current().script.is_rtl()
}

/// `x` mirrored in a window `width` wide.
fn flip(x: f32, width: f32) -> f32 {
    width - x
}

fn flip_rect(r: Rect, width: f32) -> Rect {
    if !r.is_finite() {
        return r;
    }
    Rect::from_x_y_ranges(flip(r.max.x, width)..=flip(r.min.x, width), r.y_range())
}

fn flip_pos(p: Pos2, width: f32) -> Pos2 {
    Pos2::new(flip(p.x, width), p.y)
}

/// Where a point of the window is in the interface's own coordinates.
fn unflip_pos(p: Pos2, width: f32, zone: Option<Rect>) -> Pos2 {
    if let Some(z) = zone {
        let shown = flip_rect(z, width);
        if shown.contains(p) {
            return Pos2::new(p.x - (shown.min.x - z.min.x), p.y);
        }
    }
    flip_pos(p, width)
}

impl egui::Plugin for Mirror {
    fn debug_name(&self) -> &'static str {
        "Dolisty right-to-left mirror"
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut RawInput) {
        if !on() {
            self.zone = None;
            return;
        }
        let width = input
            .screen_rect
            .map(|r| r.max.x + r.min.x)
            .unwrap_or_else(|| {
                let r = ctx.viewport_rect();
                r.max.x + r.min.x
            });
        let typing = self.zone.is_some();
        for event in &mut input.events {
            match event {
                Event::PointerMoved(p) => *p = unflip_pos(*p, width, self.zone),
                Event::PointerButton { pos, .. }
                | Event::Touch { pos, .. }
                | Event::MiddleClickPaste { pos, .. } => *pos = unflip_pos(*pos, width, self.zone),
                Event::MouseMoved(delta) => delta.x = -delta.x,
                Event::MouseWheel { delta, .. } => delta.x = -delta.x,
                // Left and right keep pointing where they point on screen,
                // except in the text being typed (which is not mirrored).
                Event::Key { key, .. } if !typing => {
                    *key = match *key {
                        Key::ArrowLeft => Key::ArrowRight,
                        Key::ArrowRight => Key::ArrowLeft,
                        other => other,
                    };
                }
                _ => {}
            }
        }
    }

    fn output_hook(&mut self, ctx: &egui::Context, output: &mut FullOutput) {
        if !on() {
            self.zone = None;
            return;
        }
        let r = ctx.viewport_rect();
        let width = r.max.x + r.min.x;
        // The text field being typed in.
        self.zone = ctx
            .memory(|m| m.focused())
            .filter(|id| egui::text_edit::TextEditState::load(ctx, *id).is_some())
            .and_then(|id| ctx.read_response(id))
            .map(|response| response.rect)
            .filter(|rect| rect.is_positive());
        let zone = self.zone;
        for clipped in &mut output.shapes {
            let in_zone = zone.is_some_and(|z| {
                let z = z.expand(2.0);
                z.contains_rect(clipped.clip_rect)
                    || z.contains_rect(clipped.shape.visual_bounding_rect())
            });
            match zone.filter(|_| in_zone) {
                Some(z) => {
                    let dx = flip_rect(z, width).min.x - z.min.x;
                    clipped.clip_rect = clipped.clip_rect.translate(egui::vec2(dx, 0.0));
                    clipped.shape.translate(egui::vec2(dx, 0.0));
                }
                None => {
                    clipped.clip_rect = flip_rect(clipped.clip_rect, width);
                    flip_shape(&mut clipped.shape, width);
                }
            }
        }
        let platform = &mut output.platform_output;
        if let Some(ime) = &mut platform.ime {
            ime.rect = unzone_rect(ime.rect, width, zone);
            ime.cursor_rect = unzone_rect(ime.cursor_rect, width, zone);
        }
        platform.cursor_icon = flip_cursor(platform.cursor_icon);
        // Where screen readers (and the UI tests) find each control.
        if let Some(update) = &mut platform.accesskit_update {
            for (_, node) in &mut update.nodes {
                if let Some(b) = node.bounds() {
                    let r = Rect::from_min_max(
                        Pos2::new(b.x0 as f32, b.y0 as f32),
                        Pos2::new(b.x1 as f32, b.y1 as f32),
                    );
                    let r = unzone_rect(r, width, zone);
                    node.set_bounds(egui::accesskit::Rect {
                        x0: r.min.x as f64,
                        y0: b.y0,
                        x1: r.max.x as f64,
                        y1: b.y1,
                    });
                }
            }
        }
        for viewport in output.viewport_output.values_mut() {
            for command in &mut viewport.commands {
                if let ViewportCommand::BeginResize(direction) = command {
                    *direction = flip_direction(*direction);
                }
            }
        }
    }
}

/// A rectangle of the interface where it shows on screen.
fn unzone_rect(r: Rect, width: f32, zone: Option<Rect>) -> Rect {
    match zone {
        Some(z) if z.expand(2.0).contains_rect(r) => {
            r.translate(egui::vec2(flip_rect(z, width).min.x - z.min.x, 0.0))
        }
        _ => flip_rect(r, width),
    }
}

fn flip_direction(d: ResizeDirection) -> ResizeDirection {
    use ResizeDirection as D;
    match d {
        D::East => D::West,
        D::West => D::East,
        D::NorthEast => D::NorthWest,
        D::NorthWest => D::NorthEast,
        D::SouthEast => D::SouthWest,
        D::SouthWest => D::SouthEast,
        other => other,
    }
}

fn flip_cursor(c: CursorIcon) -> CursorIcon {
    use CursorIcon as C;
    match c {
        C::ResizeEast => C::ResizeWest,
        C::ResizeWest => C::ResizeEast,
        C::ResizeNorthEast => C::ResizeNorthWest,
        C::ResizeNorthWest => C::ResizeNorthEast,
        C::ResizeSouthEast => C::ResizeSouthWest,
        C::ResizeSouthWest => C::ResizeSouthEast,
        C::ResizeNeSw => C::ResizeNwSe,
        C::ResizeNwSe => C::ResizeNeSw,
        other => other,
    }
}

/// Mirror a shape in place. Text and pictures move as a block, unflipped.
pub fn flip_shape(shape: &mut Shape, width: f32) {
    match shape {
        Shape::Noop => {}
        Shape::Vec(shapes) => {
            for s in shapes {
                flip_shape(s, width);
            }
        }
        Shape::Circle(c) => c.center = flip_pos(c.center, width),
        Shape::Ellipse(e) => e.center = flip_pos(e.center, width),
        Shape::LineSegment { points, .. } => {
            for p in points {
                *p = flip_pos(*p, width);
            }
        }
        Shape::Path(path) => {
            for p in &mut path.points {
                *p = flip_pos(*p, width);
            }
        }
        Shape::Band(band) => {
            for p in &mut band.points {
                p.x = flip(p.x, width);
            }
            band.angle = -band.angle;
        }
        Shape::Rect(rect) => {
            rect.rect = flip_rect(rect.rect, width);
            let c = rect.corner_radius;
            rect.corner_radius = epaint::CornerRadius {
                nw: c.ne,
                ne: c.nw,
                sw: c.se,
                se: c.sw,
            };
            rect.angle = -rect.angle;
        }
        Shape::Text(text) => {
            let r = text.galley.rect;
            text.pos.x = width - text.pos.x - r.max.x - r.min.x;
            text.angle = -text.angle;
        }
        Shape::Mesh(mesh) => {
            let mesh = std::sync::Arc::make_mut(mesh);
            if mesh.texture_id == egui::TextureId::default() {
                for v in &mut mesh.vertices {
                    v.pos = flip_pos(v.pos, width);
                }
            } else {
                // A picture: moved, not flipped.
                let bounds = mesh.calc_bounds();
                let dx = flip_rect(bounds, width).min.x - bounds.min.x;
                mesh.translate(egui::vec2(dx, 0.0));
            }
        }
        Shape::QuadraticBezier(b) => {
            for p in &mut b.points {
                *p = flip_pos(*p, width);
            }
        }
        Shape::CubicBezier(b) => {
            for p in &mut b.points {
                *p = flip_pos(*p, width);
            }
        }
        Shape::Callback(cb) => cb.rect = flip_rect(cb.rect, width),
        Shape::Clear(rect) => *rect = flip_rect(*rect, width),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flips_around_the_middle() {
        let r = Rect::from_min_max(Pos2::new(10.0, 5.0), Pos2::new(30.0, 8.0));
        assert_eq!(
            flip_rect(r, 100.0),
            Rect::from_min_max(Pos2::new(70.0, 5.0), Pos2::new(90.0, 8.0))
        );
        let zone = Rect::from_min_max(Pos2::new(10.0, 0.0), Pos2::new(40.0, 20.0));
        // Inside the text field, positions move with it; elsewhere they flip.
        assert_eq!(
            unflip_pos(Pos2::new(65.0, 10.0), 100.0, Some(zone)),
            Pos2::new(15.0, 10.0)
        );
        assert_eq!(
            unflip_pos(Pos2::new(20.0, 10.0), 100.0, Some(zone)),
            Pos2::new(80.0, 10.0)
        );
    }
}
