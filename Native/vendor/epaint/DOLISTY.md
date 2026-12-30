# Vendored epaint 0.38.0 (Dolisty patch)

This is `epaint` 0.38.0 from crates.io with a small patch for right-to-left text.
It is wired in through `[patch.crates-io]` in `Native/Cargo.toml`.

Stock epaint shapes each run with harfrust but places runs left to right in
logical order and has no bidi support, so Arabic and Hebrew sentences come out
backwards once they mix words, numbers or punctuation.

Changes:

- `src/text/bidi.rs` (new): Unicode bidi (via `unicode-bidi`) applied per
  paragraph after line wrapping. Each row's glyphs are moved into visual order
  using the paragraph's embedding levels; brackets are mirrored in RTL runs.
  `set_rtl_interface(true)` makes the paragraph base direction RTL, which the
  app turns on for Arabic and Hebrew.
- `src/text/text_layout.rs`: right-to-left harfrust output is walked in
  logical order, combining marks keep their cluster's pen position, and
  `bidi::reorder_rows` runs before the galley is built.
- `Cargo.toml`: adds `unicode-bidi`; benches and dev-dependencies removed.

To upgrade egui, copy the new epaint release over this folder and re-apply the
three changes above (`git diff` against the pristine crate shows them).

Two more changes, for fonts (0.9.2):

- `src/image.rs`: `FontColorTransferFunction::Threshold`, letters without grey
  edges, for Settings > Appearance > Smooth font > Off.
- `src/text/family.rs`, `src/text/font_face.rs`: characters that are emoji by
  themselves take a font with colour glyphs over an earlier one without, and
  ask the font providers for one.
