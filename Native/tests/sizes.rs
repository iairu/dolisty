//! Small screens, large zooms and sharp letters: every dialog keeps its
//! buttons on a laptop's screen, the layout follows the zoom, and each pixel
//! of a letter is one pixel of the screen.

use chrono::NaiveDate;
use dolisty::core::model::AppData;
use dolisty::core::ops::View;
use dolisty::core::store::Store;
use dolisty::ui::app::{Action, Dialog, Layout, Prompt};
use dolisty::ui::{demo, theme, App, Page};
use eframe::egui::{self, accesskit::Role, Key, Modifiers, Rect};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

type H = Harness<'static, App>;

fn noon() -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, 7)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
}

fn app_with(data: AppData, store: Option<Store>) -> App {
    let mut app = App::new(data, store);
    app.fixed_now = Some(noon());
    app.data.settings.theme = "light".into();
    app.view = View::Today;
    app
}

fn window(app: App, width: f32, height: f32, scale: f32) -> H {
    let mut fonts = false;
    let mut h = Harness::builder()
        .with_size((width, height))
        .with_pixels_per_point(scale)
        .with_max_steps(40)
        .build_ui_state(
            move |ui, app: &mut App| {
                if !fonts {
                    theme::install_fonts(ui.ctx());
                    dolisty::fonts::install(ui.ctx(), None);
                    fonts = true;
                }
                app.draw(ui)
            },
            app,
        );
    h.run_steps(4);
    h
}

fn task_id(app: &App, title: &str) -> String {
    app.data
        .tasks
        .iter()
        .find(|t| t.title == title)
        .unwrap()
        .id
        .clone()
}

/// The whole of a button with this name, on screen.
fn button_shows(h: &H, name: &str) -> Result<(), String> {
    let screen = h.ctx.content_rect().expand(0.5);
    let all: Vec<Rect> = h
        .query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some(name))
        .map(|n| n.rect())
        .collect();
    if all.is_empty() {
        return Err(format!("no button {name:?}"));
    }
    if all.iter().any(|r| screen.contains_rect(*r)) {
        return Ok(());
    }
    Err(format!("{name:?} at {all:?} is not on the screen {screen:?}"))
}

/// A dialog, how to open it and the buttons it ends with.
type ToOpen = (&'static str, fn(&mut H), &'static [&'static str]);

fn dialogs() -> Vec<ToOpen> {
    fn prompt(h: &mut H) {
        h.state_mut().dialog = Dialog::Prompt {
            kind: Prompt::NewGroup,
            title: "New group".into(),
            value: String::new(),
        };
    }
    vec![
        ("quick add", |h| h.state_mut().dialog = Dialog::QuickAdd, &[]),
        (
            "shortcuts",
            |h| h.state_mut().dialog = Dialog::Cheatsheet,
            &["Close", "Change shortcuts…"],
        ),
        ("palette", |h| h.state_mut().dialog = Dialog::Palette, &[]),
        (
            "new keys",
            |h| {
                h.state_mut().dialog = Dialog::Shortcut {
                    command: "inbox",
                    presses: Vec::new(),
                }
            },
            &["Save", "No keys", "Cancel"],
        ),
        (
            "delete",
            |h| {
                let id = task_id(h.state(), "Finish the brand book");
                h.state_mut().act(Action::AskDelete(vec![id]));
            },
            &["Cancel"],
        ),
        ("prompt", prompt, &["Save", "Cancel"]),
        (
            "filter",
            |h| h.state_mut().act(Action::EditFilter(None)),
            &["Save filter", "Cancel"],
        ),
        (
            "plan my day",
            |h| h.state_mut().act(Action::PlanDay),
            &["Tomorrow", "Stop planning"],
        ),
        (
            "share",
            |h| {
                let app = h.state_mut();
                let id = app.data.tasks.iter().find_map(|t| t.project_id.clone());
                app.open_share(&id.unwrap());
            },
            &["Create invitation link", "Cancel"],
        ),
        (
            "shared",
            |h| {
                let app = h.state_mut();
                let id = app.data.tasks.iter().find_map(|t| t.project_id.clone());
                app.open_share(&id.unwrap());
                h.run_steps(3);
                h.get_by_label("Create invitation link").click_accesskit();
            },
            &["Copy link", "Stop sharing", "Close"],
        ),
        (
            "shared folder",
            |h| {
                let app = h.state_mut();
                let id = app.data.tasks.iter().find_map(|t| t.project_id.clone());
                app.open_share(&id.unwrap());
                h.run_steps(3);
                h.get_by_label("Use your own WebDAV folder instead…")
                    .click_accesskit();
            },
            &["Share", "Cancel"],
        ),
        (
            "task",
            |h| {
                let id = task_id(h.state(), "Finish the brand book");
                h.state_mut().act(Action::Open(id));
            },
            &["Close"],
        ),
        (
            "fonts",
            |h| {
                h.state_mut().page = Page::Settings;
                h.run_steps(4);
                h.get_by_label("Choose a font").click_accesskit();
            },
            &["Use this font", "Cancel"],
        ),
        (
            "first start",
            |h| h.state_mut().start_setup(),
            &["Start using Dolisty", "Skip"],
        ),
        (
            "reminder",
            |h| {
                let app = h.state_mut();
                app.fixed_now = noon().date().and_hms_opt(15, 31, 0);
                app.check_due(false);
            },
            &["Open", "30 min"],
        ),
    ]
}

#[test]
fn every_dialog_keeps_its_buttons_on_a_small_screen() {
    let mut wrong = Vec::new();
    // A 1366 x 768 screen above the taskbar at 125% and at 150%, that one
    // with a larger zoom, and the smallest window.
    for (width, height, zoom) in [
        (1093.0, 566.0, 100),
        (911.0, 472.0, 100),
        (911.0, 472.0, 130),
        (400.0, 420.0, 100),
    ] {
        for (name, open, buttons) in dialogs() {
            let mut app = app_with(demo::data(noon()), None);
            app.data.settings.interface_zoom = zoom;
            let mut h = window(app, width, height, 1.0);
            open(&mut h);
            h.run_steps(8);
            for b in buttons {
                if let Err(e) = button_shows(&h, b) {
                    wrong.push(format!("{width}x{height} at {zoom}%, {name}: {e}"));
                }
            }
            // No part of any field or button beside the screen either.
            let screen = h.ctx.content_rect();
            let modal = h.ctx.memory(|m| m.top_modal_layer());
            if let Some(area) = modal.and_then(|l| h.ctx.memory(|m| m.area_rect(l.id))) {
                if !screen.expand(0.5).contains_rect(area) {
                    wrong.push(format!(
                        "{width}x{height} at {zoom}%, {name}: {area:?} is larger than {screen:?}"
                    ));
                }
            } else if name != "reminder" {
                wrong.push(format!("{width}x{height} at {zoom}%, {name}: did not open"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_preview_fits_a_small_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path().to_path_buf());
    let picture = dir.path().join("tall.png");
    image::RgbaImage::from_pixel(900, 1600, image::Rgba([232, 50, 31, 255]))
        .save(&picture)
        .unwrap();
    let text = dir.path().join("long.txt");
    std::fs::write(&text, "A line of text\n".repeat(200)).unwrap();
    for file in [picture, text] {
        let kept = store.attach(&file).unwrap();
        for (width, height) in [(911.0, 472.0), (400.0, 420.0)] {
            let mut app = app_with(
                demo::data(noon()),
                Some(Store::new(dir.path().to_path_buf())),
            );
            app.preview_open = Some(kept.clone());
            let h = window(app, width, height, 1.0);
            for b in ["Close", "Open in its app"] {
                button_shows(&h, b).unwrap();
            }
        }
    }
}

#[test]
fn the_layout_follows_the_zoom() {
    for (width, zoom, layout) in [
        (1240.0, 100, Layout::Wide),
        (1240.0, 200, Layout::Narrow),
        (1600.0, 200, Layout::Medium),
        (2180.0, 200, Layout::Medium),
        (2260.0, 200, Layout::Wide),
        (1240.0, 300, Layout::Narrow),
        (560.0, 50, Layout::Wide),
    ] {
        let mut app = app_with(demo::data(noon()), None);
        app.data.settings.interface_zoom = zoom;
        let h = window(app, width, 900.0, 1.0);
        assert_eq!(h.state().layout, layout, "{width} at {zoom}%");
    }
}

#[test]
fn the_zoom_follows_the_keys_the_wheel_and_the_old_text_size() {
    let mut app = app_with(demo::data(noon()), None);
    app.data.settings.font_size = "large".into();
    let mut h = window(app, 1240.0, 800.0, 1.0);
    assert!((h.ctx.zoom_factor() - 1.15).abs() < 0.001);
    let press = |h: &mut H, key| {
        h.key_press_modifiers(Modifiers::COMMAND, key);
        h.run_steps(3);
        (h.ctx.zoom_factor() * 100.0).round() as u32
    };
    assert_eq!(press(&mut h, Key::Num0), 100);
    assert_eq!(press(&mut h, Key::Plus), 110);
    assert_eq!(press(&mut h, Key::Equals), 120);
    assert_eq!(press(&mut h, Key::Minus), 110);
    for _ in 0..12 {
        press(&mut h, Key::Minus);
    }
    assert_eq!(h.state().data.settings.interface_zoom, 50, "no smaller");
    for _ in 0..40 {
        press(&mut h, Key::Plus);
    }
    assert_eq!(h.state().data.settings.interface_zoom, 300, "no larger");
}

/// Of the letters in what was drawn: how many, and those that do not lie on
/// whole pixels or are stretched.
fn letters(h: &H) -> (usize, Vec<String>) {
    let scale = h.ctx.pixels_per_point();
    let [w, height] = h.ctx.fonts(|f| f.font_image_resolution());
    // Circles come from the same picture as the letters; draw them instead.
    h.ctx
        .tessellation_options_mut(|o| o.prerasterized_discs = false);
    let meshes = h
        .ctx
        .tessellate(h.output().shapes.clone(), scale);
    let whole = |x: f32| (x - x.round()).abs() < 0.02;
    let (mut count, mut wrong) = (0, Vec::new());
    for shape in &meshes {
        let egui::epaint::Primitive::Mesh(mesh) = &shape.primitive else {
            continue;
        };
        if mesh.texture_id != egui::TextureId::default() {
            continue;
        }
        for tri in mesh.indices.chunks(3) {
            let v = [0, 1, 2].map(|i| mesh.vertices[tri[i] as usize]);
            // Shapes without a picture point at the white pixel.
            if v.iter().all(|v| v.uv == egui::epaint::WHITE_UV) {
                continue;
            }
            let at = v.map(|v| v.pos.to_vec2() * scale);
            let uv = v.map(|v| egui::vec2(v.uv.x * w as f32, v.uv.y * height as f32));
            let same = |a: egui::Vec2, b: egui::Vec2| (a - b).length() < 0.02;
            count += 1;
            let ok = at.iter().all(|p| whole(p.x) && whole(p.y))
                && same(at[1] - at[0], uv[1] - uv[0])
                && same(at[2] - at[0], uv[2] - uv[0]);
            if !ok {
                wrong.push(format!("{at:?} from {uv:?}"));
            }
        }
    }
    (count, wrong)
}

#[test]
fn a_pixel_of_a_letter_is_a_pixel_of_the_screen() {
    for zoom in [80, 90, 100, 110, 120, 130, 140, 150, 170, 200, 250, 300] {
        // The computer's own scaling multiplies with the zoom.
        for scale in [1.0, 1.25] {
            for smooth in ["on", "off"] {
                let mut app = app_with(demo::data(noon()), None);
                app.data.settings.interface_zoom = zoom;
                app.data.settings.smooth_font = smooth.into();
                let h = window(app, 1500.0, 900.0, scale);
                let shown = h.ctx.pixels_per_point();
                assert!((shown - scale * zoom as f32 / 100.0).abs() < 0.001);
                let (count, wrong) = letters(&h);
                assert!(count > 200, "{count} letters at {zoom}%");
                assert!(
                    wrong.is_empty(),
                    "{} of {count} at {zoom}% of {scale}, smooth {smooth}: {}",
                    wrong.len(),
                    wrong[0]
                );
            }
        }
    }
}
