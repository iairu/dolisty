# Vendored eframe 0.38.1 (Dolisty patch)

This is `eframe` 0.38.1 from crates.io (MIT OR Apache-2.0) with small changes.
It is wired in through `[patch.crates-io]` in `Native/Cargo.toml`.

Changes:

- `src/native/graphics.rs` (new, public as `eframe::graphics`): whether the
  graphics driver was reset (`lost`), whether it is at work right now
  (`at_work`, for crash and freeze reports), and `on_window_created`, which
  hands over the main window before the driver is loaded for it. The main
  window's AccessKit adapter is made just before that, as it has to exist
  before the window is shown.
- `src/native/glow_integration.rs`: asks for an OpenGL context that reports a
  reset (falling back to the stock list of contexts), asks for the reset after
  each frame, and ends `run_native` with `Error::GraphicsLost` instead of
  panicking when the context or its surface stops working.
- `src/native/wgpu_integration.rs`: the same for a lost Direct3D device.
- `src/lib.rs`: `Error::GraphicsLost` and the export of `graphics`.
- `Cargo.toml`: dev-dependencies removed.

To upgrade egui, copy the new eframe release over this folder and re-apply
the changes (`git diff` against the pristine crate shows them). Keep further
Dolisty changes to eframe in this folder, and list them here.
