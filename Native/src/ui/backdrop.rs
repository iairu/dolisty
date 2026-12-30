//! A picture behind the pages, as faint as the person likes.
//!
//! It is scaled down once, when it is picked, and drawn as one rectangle
//! for the title bar, the sidebar and the page each, so it costs next to
//! nothing per frame. The parts line up as one picture across the window.

use super::settings_search::Named;
use super::app::App;
use super::theme;
use crate::core::model::BACKGROUND_STRENGTH;
use crate::i18n::{t, tf};
use eframe::egui::{self, pos2, Color32, ColorImage, Painter, Rect, TextureHandle, Ui, Vec2};
use std::sync::mpsc::{channel, Receiver};

/// Largest side of a kept picture, in pixels. The browser's storage is small.
const MAX_SIDE: u32 = if crate::WEB { 1600 } else { 2560 };
/// How strong the picture may be, in percent: beyond this the text on it
/// gets hard to read.
pub const STRENGTH: std::ops::RangeInclusive<u8> = 3..=50;

#[derive(Default)]
pub struct Backdrop {
    /// The stored name of the picture shown or being read.
    name: String,
    texture: Option<TextureHandle>,
    reading: Option<Receiver<Option<ColorImage>>>,
    /// A picked picture being scaled down.
    picking: Option<Receiver<Result<Vec<u8>, String>>>,
}

/// Run slow work beside the window; in the browser, which has one thread
/// for the page, at once.
fn beside<T: Send + 'static>(
    ctx: &egui::Context,
    work: impl FnOnce() -> T + Send + 'static,
) -> Receiver<T> {
    let (send, receive) = channel();
    let ctx = ctx.clone();
    let run = move || {
        let _ = send.send(work());
        ctx.request_repaint();
    };
    #[cfg(target_arch = "wasm32")]
    run();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(run);
    receive
}

/// A picture as it is kept: upright, no larger than needed, as a JPEG.
pub fn prepare(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use image::ImageDecoder;
    let read = || -> image::ImageResult<Vec<u8>> {
        let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()?
            .into_decoder()?;
        let turn = decoder.orientation()?;
        let mut picture = image::DynamicImage::from_decoder(decoder)?;
        picture.apply_orientation(turn);
        if picture.width() > MAX_SIDE || picture.height() > MAX_SIDE {
            picture = picture.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle);
        }
        // A JPEG has no see-through parts: they become white.
        let mut flat = image::RgbImage::new(picture.width(), picture.height());
        for (to, from) in flat.pixels_mut().zip(picture.to_rgba8().pixels()) {
            let a = u32::from(from[3]);
            for i in 0..3 {
                to[i] = ((u32::from(from[i]) * a + 255 * (255 - a)) / 255) as u8;
            }
        }
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 82).encode_image(&flat)?;
        Ok(out)
    };
    read().map_err(|e| e.to_string())
}

fn decode(bytes: &[u8]) -> Option<ColorImage> {
    let rgb = image::load_from_memory(bytes).ok()?.to_rgb8();
    let size = [rgb.width() as usize, rgb.height() as usize];
    Some(ColorImage::from_rgb(size, rgb.as_raw()))
}

/// The part of a picture of `size` that shows in `part` of the window, when
/// it covers the whole of `window` and keeps its proportions.
fn cover(size: Vec2, window: Rect, part: Rect) -> Rect {
    let scale = (window.width() / size.x)
        .max(window.height() / size.y)
        .max(f32::EPSILON);
    let shown = size * scale;
    let at = window.center() - shown / 2.0;
    Rect::from_min_max(
        pos2(
            (part.left() - at.x) / shown.x,
            (part.top() - at.y) / shown.y,
        ),
        pos2(
            (part.right() - at.x) / shown.x,
            (part.bottom() - at.y) / shown.y,
        ),
    )
}

impl App {
    /// Whether a picture is behind the pages now.
    pub fn has_backdrop(&self) -> bool {
        self.backdrop.texture.is_some()
    }

    /// Once per frame: read the picture Settings name, and take in one that
    /// was just picked.
    pub(crate) fn backdrop_tick(&mut self, ctx: &egui::Context) {
        if let Some(done) = self
            .backdrop
            .picking
            .as_ref()
            .and_then(|r| r.try_recv().ok())
        {
            self.backdrop.picking = None;
            let kept = done.and_then(|jpeg| match &self.store {
                Some(store) => store.keep_background(&jpeg).map_err(|e| e.to_string()),
                None => Err(t("Demo mode: nothing is saved.").into()),
            });
            match kept {
                Ok(name) => self.set_background(name),
                Err(e) => self.toast(tf!("Could not use this picture: {error}", error = e)),
            }
        }
        let want = &self.data.settings.background;
        if *want != self.backdrop.name {
            self.backdrop.name = want.clone();
            self.backdrop.texture = None;
            // Not on this device (settings from a copied data file): none.
            self.backdrop.reading = self
                .store
                .as_ref()
                .filter(|_| !want.is_empty())
                .and_then(|store| store.read_background(want))
                .map(|bytes| beside(ctx, move || decode(&bytes)));
        }
        if let Some(image) = self
            .backdrop
            .reading
            .as_ref()
            .and_then(|r| r.try_recv().ok())
        {
            self.backdrop.reading = None;
            self.backdrop.texture = image
                .map(|image| ctx.load_texture("backdrop", image, egui::TextureOptions::LINEAR));
        }
    }

    /// Paint the picture over `part` of the window, on the colour that is
    /// already there.
    pub(crate) fn paint_backdrop(&self, painter: &Painter, part: Rect) {
        let Some(texture) = &self.backdrop.texture else {
            return;
        };
        let window = painter.ctx().content_rect();
        // Right-to-left languages mirror where things are, not pictures.
        let seen = if super::mirror::on() {
            let sides = window.left() + window.right();
            Rect::from_x_y_ranges(
                (sides - part.right())..=(sides - part.left()),
                part.y_range(),
            )
        } else {
            part
        };
        let strength = self
            .data
            .settings
            .background_strength
            .clamp(*STRENGTH.start(), *STRENGTH.end());
        painter.image(
            texture.id(),
            part,
            cover(texture.resolution_vec2(), window, seen),
            Color32::from_white_alpha((f32::from(strength) * 2.55).round() as u8),
        );
    }

    /// Lists fade into the plain page colour at their ends, which would show
    /// as a pale band on a picture.
    pub(crate) fn plain_scroll_edges(&self, ui: &mut Ui) {
        if self.has_backdrop() {
            ui.spacing_mut().scroll.fade.strength = 0.0;
        }
    }

    /// Use a stored picture, or (empty) none. The one before is deleted
    /// unless another profile still shows it.
    fn set_background(&mut self, name: String) {
        let before = std::mem::replace(&mut self.data.settings.background, name);
        self.drop_background(&before);
        self.settings_changed();
    }

    /// Delete a stored picture that neither the settings in use nor another
    /// profile shows.
    pub(crate) fn drop_background(&self, name: &str) {
        let s = &self.data.settings;
        let used = s.background == name
            || s.profiles.iter().any(|p| {
                p.id != s.active_profile()
                    && p.settings.get("background").and_then(|v| v.as_str()) == Some(name)
            });
        if let Some(store) = self.store.as_ref().filter(|_| !used && !name.is_empty()) {
            store.remove_background(name);
        }
    }

    /// Take a picture file's bytes as the new background.
    pub fn pick_background(&mut self, ctx: &egui::Context, bytes: Vec<u8>) {
        self.backdrop.picking = Some(beside(ctx, move || prepare(&bytes)));
    }

    /// The picture's row in Settings > Appearance.
    pub(crate) fn settings_background(&mut self, ui: &mut Ui) {
        let p = self.pal;
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(t("Background picture"))
                .named("Background picture");
            if self.backdrop.picking.is_some() {
                App::busy(ui);
            } else if ui.button(t("Choose picture…")).clicked() {
                self.choose_background(ui.ctx());
            }
            if !self.data.settings.background.is_empty() && ui.button(t("Remove picture")).clicked()
            {
                self.set_background(String::new());
            }
        });
        if self.has_backdrop() {
            ui.horizontal(|ui| {
                let label = ui.label(t("Strength"));
                ui.add(
                    egui::Slider::new(&mut self.data.settings.background_strength, STRENGTH)
                        .suffix(" %"),
                )
                .labelled_by(label.id);
                if self.data.settings.background_strength != BACKGROUND_STRENGTH
                    && ui.button(t("Reset")).clicked()
                {
                    self.data.settings.background_strength = BACKGROUND_STRENGTH;
                }
            });
        }
        ui.label(
            egui::RichText::new(t(
                "Shows faintly behind your tasks. The picture stays on this device.",
            ))
            .font(theme::body(12.0))
            .color(p.muted),
        );
    }

    #[cfg(target_arch = "wasm32")]
    fn choose_background(&mut self, _ctx: &egui::Context) {
        crate::web::pick_files(crate::web::Purpose::Background, "image/*", false);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn choose_background(&mut self, ctx: &egui::Context) {
        let Some(path) = crate::freeze::file_dialog()
            .add_filter(t("Pictures"), &["png", "jpg", "jpeg", "webp", "gif", "bmp"])
            .pick_file()
        else {
            return;
        };
        self.backdrop.picking = Some(beside(ctx, move || {
            prepare(&std::fs::read(path).map_err(|e| e.to_string())?)
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(w, h, image::Rgba([255, 0, 0, 0]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        out.into_inner()
    }

    #[test]
    fn a_picture_is_scaled_down_and_flattened() {
        let kept = prepare(&png(MAX_SIDE * 2, 100)).unwrap();
        let back = image::load_from_memory(&kept).unwrap().to_rgb8();
        assert_eq!(back.dimensions(), (MAX_SIDE, 50));
        assert!(back.get_pixel(5, 5).0.iter().all(|c| *c > 250));
        assert!(prepare(b"not a picture").is_err());
    }

    #[test]
    fn the_picture_covers_the_window() {
        let window = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 400.0));
        // Twice as tall as needed: the middle half shows.
        let all = cover(vec2(100.0, 100.0), window, window);
        assert_eq!(all, Rect::from_min_max(pos2(0.0, 0.25), pos2(1.0, 0.75)));
        let left = cover(
            vec2(100.0, 100.0),
            window,
            Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 400.0)),
        );
        assert_eq!(left, Rect::from_min_max(pos2(0.0, 0.25), pos2(0.25, 0.75)));
    }
}
