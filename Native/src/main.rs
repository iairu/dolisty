//! Dolisty: a native to-do list. Tasks live in one JSON file in the
//! user's data folder; nothing leaves the machine.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// The desktop app.
#[cfg(not(target_arch = "wasm32"))]
include!("desktop.rs");

// The web app: the same interface on a canvas in the page (Web/app).
#[cfg(target_arch = "wasm32")]
fn main() {
    dolisty::web::start();
}
