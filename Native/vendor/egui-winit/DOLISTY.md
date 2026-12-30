# Vendored egui-winit 0.38.1 (Dolisty patch)

This is `egui-winit` 0.38.1 from crates.io with a small patch for keyboards
other than the US one. It is wired in through `[patch.crates-io]` in
`Native/Cargo.toml`. License: MIT OR Apache-2.0, as upstream.

Changes, all marked "Dolisty patch":

- `src/lib.rs`, `on_keyboard_input`: a key that is no `egui::Key` with Shift or
  AltGr held is looked up without them before the place on a US keyboard is
  used. Ctrl+Shift+minus on a German, Czech or Slovak keyboard is itself, not
  Ctrl+Shift+slash.
- `src/held_keys.rs` (new): a key is let go under the name it was pressed with,
  so that one typed with Shift or AltGr does not count as held for ever.

To upgrade egui, copy the new egui-winit release over this folder and re-apply
the changes above.
