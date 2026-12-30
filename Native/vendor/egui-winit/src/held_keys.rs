//! Which [`egui::Key`] each physical key was pressed as (Dolisty patch).
//!
//! The name of a key depends on the modifiers held at that moment: on a US
//! keyboard the same key is "+" with Shift and "=" without. With Shift let go
//! first, the release said "=", and egui thought "+" was still held down.

use std::collections::HashMap;

use winit::keyboard::PhysicalKey;

#[derive(Default)]
pub struct HeldKeys(HashMap<PhysicalKey, egui::Key>);

impl HeldKeys {
    /// The key to report for a press or release of `physical`, which is
    /// called `key` with the modifiers held now.
    pub fn key(
        &mut self,
        physical: PhysicalKey,
        key: egui::Key,
        pressed: bool,
        repeat: bool,
    ) -> egui::Key {
        if pressed {
            // A key that repeats keeps its first name. Any other press is a
            // new one: macOS does not tell of keys let go while Cmd is held.
            if !repeat {
                self.0.insert(physical, key);
            }
            *self.0.entry(physical).or_insert(key)
        } else {
            self.0.remove(&physical).unwrap_or(key)
        }
    }

    /// The window lost or got the keyboard: releases in between are not seen.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::keyboard::KeyCode;

    #[test]
    fn a_key_is_let_go_under_the_name_it_was_pressed_with() {
        let mut held = HeldKeys::default();
        let plus = PhysicalKey::Code(KeyCode::Equal);
        assert_eq!(held.key(plus, egui::Key::Plus, true, false), egui::Key::Plus);
        // Shift is let go; the key repeats and is then let go as well.
        assert_eq!(held.key(plus, egui::Key::Equals, true, true), egui::Key::Plus);
        assert_eq!(held.key(plus, egui::Key::Equals, false, false), egui::Key::Plus);
        // Pressed again without Shift.
        assert_eq!(held.key(plus, egui::Key::Equals, true, false), egui::Key::Equals);
        held.clear();
        assert_eq!(held.key(plus, egui::Key::Plus, false, false), egui::Key::Plus);
    }
}
