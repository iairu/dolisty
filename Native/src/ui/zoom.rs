//! The size of everything in the window, from 50% to 300%: Settings >
//! Appearance > Zoom, Ctrl+plus, Ctrl+minus, Ctrl+0 and Ctrl with the mouse
//! wheel. A browser zooms its pages itself, so the web app leaves the keys
//! and the wheel to it.

use super::app::{App, Tab};
use crate::core::model::Settings;
use crate::i18n::tf;
use eframe::egui::{self, Event, MouseWheelUnit};

pub const MIN: u32 = 50;
pub const MAX: u32 = 300;
const STEP: u32 = 10;
/// How far a touchpad moves for one step, in points.
const POINTS_PER_STEP: f32 = 50.0;

/// The zoom in percent. Before it was picked: the text size of 0.9.1 and
/// earlier.
pub fn percent(s: &Settings) -> u32 {
    match (s.interface_zoom, s.font_size.as_str()) {
        (0, "small") => 90,
        (0, "large") => 115,
        (0, _) => 100,
        (zoom, _) => zoom.clamp(MIN, MAX),
    }
}

pub fn factor(s: &Settings) -> f32 {
    percent(s) as f32 / 100.0
}

/// The zoom `steps` steps larger or smaller, on a whole step.
pub fn stepped(percent: u32, steps: i32) -> u32 {
    let mut zoom = percent;
    for _ in 0..steps.unsigned_abs() {
        zoom = if steps > 0 {
            (zoom / STEP + 1) * STEP
        } else {
            zoom.saturating_sub(1) / STEP * STEP
        };
    }
    zoom.clamp(MIN, MAX)
}

/// Whole steps of Ctrl with the mouse wheel in these events; what is left of
/// a step stays in `rest`.
fn wheel_steps(events: &[Event], rest: &mut f32) -> i32 {
    for e in events {
        if let Event::MouseWheel {
            unit,
            delta,
            modifiers,
            ..
        } = e
        {
            if !modifiers.command || modifiers.alt || modifiers.shift {
                continue;
            }
            let steps = match unit {
                MouseWheelUnit::Point => delta.y / POINTS_PER_STEP,
                MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
            };
            // Turning back starts over.
            if steps * *rest < 0.0 {
                *rest = 0.0;
            }
            *rest += steps;
        }
    }
    let whole = rest.trunc();
    *rest -= whole;
    whole as i32
}

impl App {
    pub(crate) fn zoom_input(&mut self, ctx: &egui::Context) {
        if crate::WEB {
            return;
        }
        use egui::gui_zoom::kb_shortcuts as keys;
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let now = percent(&self.data.settings);
        // The mind map zooms itself with the wheel.
        let mind_map = self.detail.as_ref().is_some_and(|d| d.tab == Tab::MindMap);
        let rest = &mut self.zoom_rest;
        let zoom = ctx.input_mut(|i| {
            if i.consume_shortcut(&keys::ZOOM_RESET) {
                return 100;
            }
            let mut steps = 0;
            if i.consume_shortcut(&keys::ZOOM_IN) || i.consume_shortcut(&keys::ZOOM_IN_SECONDARY) {
                steps += 1;
            }
            if i.consume_shortcut(&keys::ZOOM_OUT) {
                steps -= 1;
            }
            if !mind_map {
                steps += wheel_steps(&i.events, rest);
            }
            stepped(now, steps)
        });
        if zoom != now {
            self.set_zoom(zoom);
        }
    }

    /// Zoom to `percent`, and say so for a moment.
    pub fn set_zoom(&mut self, percent: u32) {
        let said = |n: u32| tf!("Zoom {percent}%", percent = n);
        let before = said(self::percent(&self.data.settings));
        self.data.settings.interface_zoom = percent.clamp(MIN, MAX);
        self.settings_changed();
        self.toasts.retain(|t| t.text != before);
        self.toast(said(percent));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{vec2, Modifiers};

    #[test]
    fn the_old_text_sizes_keep_their_size() {
        let mut s = Settings::default();
        assert_eq!(percent(&s), 100);
        s.font_size = "small".into();
        assert_eq!(percent(&s), 90);
        s.font_size = "large".into();
        assert_eq!(percent(&s), 115);
        s.interface_zoom = 200;
        assert_eq!(percent(&s), 200);
        s.interface_zoom = 9000;
        assert_eq!(percent(&s), MAX);
    }

    #[test]
    fn steps_land_on_tens_and_stop_at_the_ends() {
        assert_eq!(stepped(100, 1), 110);
        assert_eq!(stepped(100, -1), 90);
        assert_eq!(stepped(115, 1), 120);
        assert_eq!(stepped(115, -1), 110);
        assert_eq!(stepped(110, -2), 90);
        assert_eq!(stepped(300, 1), MAX);
        assert_eq!(stepped(50, -3), MIN);
        assert_eq!(stepped(115, 0), 115);
    }

    #[test]
    fn the_wheel_zooms_only_with_ctrl() {
        let wheel = |unit, y, modifiers| Event::MouseWheel {
            unit,
            delta: vec2(0.0, y),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers,
        };
        let mut rest = 0.0;
        let up = wheel(MouseWheelUnit::Line, 1.0, Modifiers::COMMAND);
        assert_eq!(wheel_steps(&[up.clone(), up.clone()], &mut rest), 2);
        let plain = wheel(MouseWheelUnit::Line, 1.0, Modifiers::NONE);
        assert_eq!(wheel_steps(&[plain], &mut rest), 0);
        // A touchpad: many small moves make one step.
        let small = wheel(MouseWheelUnit::Point, 20.0, Modifiers::COMMAND);
        assert_eq!(wheel_steps(std::slice::from_ref(&small), &mut rest), 0);
        assert_eq!(wheel_steps(&[small.clone(), small], &mut rest), 1);
        let down = wheel(MouseWheelUnit::Line, -1.0, Modifiers::COMMAND);
        assert_eq!(wheel_steps(&[down], &mut rest), -1);
    }
}
