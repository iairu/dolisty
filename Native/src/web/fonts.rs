//! Letters that neither Dolisty's fonts nor the browser's can draw. The
//! browser draws most scripts with the fonts of the computer (eframe asks
//! it to); a computer without fonts for Hindi, Chinese, Japanese, Korean and
//! a few others gets them from Dolisty's own site, a file for each script
//! (`web/fonts`), when the first such letter shows up. The service worker
//! keeps them for later.

use eframe::egui::epaint::text::{
    Blob, FallbackRequest, FontInsert, FontPriority, FontProvider, InsertFontFamily,
};
use eframe::egui::{self, FontData};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

enum File {
    Loading,
    Ready(Blob),
    /// Not there, or no connection: asked for again with the next letter.
    Failed,
}

#[derive(Default)]
struct State {
    ctx: Option<egui::Context>,
    files: HashMap<&'static str, File>,
    canvas: Option<web_sys::CanvasRenderingContext2d>,
    /// What the browser draws for a character that no font has.
    missing: Option<Vec<u8>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

pub fn install(ctx: &egui::Context) {
    STATE.with(|s| s.borrow_mut().ctx = Some(ctx.clone()));
    ctx.set_font_providers(providers());
}

fn providers() -> Vec<Arc<dyn FontProvider>> {
    vec![
        Arc::new(crate::ui::theme::BundledScripts),
        Arc::new(FetchedFonts),
    ]
}

/// The files that may have `c`, the best first. Chinese and Japanese share
/// characters that each writes a little differently.
fn files_for(c: char, language: &str) -> &'static [&'static str] {
    match c as u32 {
        0x0900..=0x097F | 0xA8E0..=0xA8FF => &["devanagari.ttf"],
        0x0980..=0x09FF => &["bengali.ttf"],
        0x0B80..=0x0BFF => &["tamil.ttf"],
        0x0E00..=0x0E7F => &["thai.ttf"],
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7A3 => &["ko.otf"],
        0x3040..=0x30FF => &["ja.otf"],
        0x3000..=0x303F | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF => {
            match language {
                "ja" => &["ja.otf", "zh-CN.otf", "zh-TW.otf"],
                "zh-TW" => &["zh-TW.otf", "zh-CN.otf", "ja.otf"],
                _ => &["zh-CN.otf", "ja.otf", "zh-TW.otf"],
            }
        }
        _ => &[],
    }
}

/// The interface language, or the browser's where that one says nothing
/// about how Chinese characters look.
fn language() -> &'static str {
    let ours = crate::i18n::current().code;
    if matches!(ours, "ja" | "zh-CN" | "zh-TW") {
        return ours;
    }
    let listed = super::window()
        .map(|w| w.navigator().languages())
        .unwrap_or_default();
    listed
        .iter()
        .filter_map(|l| crate::i18n::matching(&l.as_string()?))
        .find(|code| matches!(*code, "ja" | "zh-CN" | "zh-TW"))
        .unwrap_or(ours)
}

struct FetchedFonts;

impl FontProvider for FetchedFonts {
    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        let files = files_for(c, language());
        if files.is_empty() {
            return None;
        }
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            for name in files {
                if let Some(File::Ready(blob)) = s.files.get(name) {
                    if has_char(blob, c) {
                        return Some(insert(name, blob, request));
                    }
                }
            }
            if s.browser_draws(c) {
                return None;
            }
            for name in files {
                match s.files.get(name) {
                    // It does not have this one: on to the next file.
                    Some(File::Ready(_)) => continue,
                    Some(File::Loading) => {}
                    Some(File::Failed) | None => {
                        s.files.insert(name, File::Loading);
                        wasm_bindgen_futures::spawn_local(load(name));
                    }
                }
                break;
            }
            None
        })
    }
}

fn insert(name: &str, blob: &Blob, request: &FallbackRequest<'_>) -> FontInsert {
    FontInsert::new(
        name,
        FontData::from_blob(blob.clone(), 0),
        vec![InsertFontFamily {
            family: request.family.clone(),
            priority: FontPriority::Lowest,
        }],
    )
}

fn has_char(blob: &Blob, c: char) -> bool {
    use skrifa::MetadataProvider;
    skrifa::FontRef::new((**blob).as_ref()).is_ok_and(|font| {
        font.charmap()
            .map(c)
            .is_some_and(|id| id != skrifa::GlyphId::NOTDEF)
    })
}

/// Fetch a font, then draw the window again with it.
async fn load(name: &'static str) {
    let got = fetch(name).await;
    let ctx = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let file = match got {
            Ok(bytes) if skrifa::FontRef::new(&bytes).is_ok() => File::Ready(Arc::new(bytes)),
            Ok(_) => {
                log::warn!("{name} is not a font");
                File::Failed
            }
            Err(e) => {
                log::warn!("could not fetch {name}: {e:?}");
                File::Failed
            }
        };
        let ready = matches!(file, File::Ready(_));
        s.files.insert(name, file);
        s.ctx.clone().filter(|_| ready)
    });
    if let Some(ctx) = ctx {
        // Asks for every missing letter anew.
        ctx.set_font_providers(providers());
        ctx.request_repaint();
    }
}

async fn fetch(name: &str) -> Result<Vec<u8>, JsValue> {
    let window = super::window().ok_or("no window")?;
    let response = JsFuture::from(window.fetch_with_str(&format!("/app/fonts/{name}"))).await?;
    let response: web_sys::Response = response.dyn_into()?;
    if !response.ok() {
        return Err(format!("status {}", response.status()).into());
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

impl State {
    /// Whether the browser has a font for `c`. It does not say: a character
    /// it lacks looks like one that does not exist.
    fn browser_draws(&mut self, c: char) -> bool {
        const NO_SUCH: &str = "\u{0378}";
        if self.canvas.is_none() {
            self.canvas = canvas();
        }
        let Some(canvas) = &self.canvas else {
            return true;
        };
        if self.missing.is_none() {
            self.missing = drawn(canvas, NO_SUCH);
        }
        drawn(canvas, c.encode_utf8(&mut [0; 4])) != self.missing
    }
}

const SIDE: u32 = 40;

fn canvas() -> Option<web_sys::CanvasRenderingContext2d> {
    let canvas: web_sys::HtmlCanvasElement = super::window()?
        .document()?
        .create_element("canvas")
        .ok()?
        .dyn_into()
        .ok()?;
    canvas.set_width(SIDE);
    canvas.set_height(SIDE);
    let options = js_sys::Object::new();
    js_sys::Reflect::set(&options, &"willReadFrequently".into(), &true.into()).ok()?;
    canvas
        .get_context_with_context_options("2d", &options)
        .ok()??
        .dyn_into()
        .ok()
}

/// The pixels of `text`, drawn as eframe has the browser draw it.
fn drawn(canvas: &web_sys::CanvasRenderingContext2d, text: &str) -> Option<Vec<u8>> {
    let side = f64::from(SIDE);
    canvas.clear_rect(0.0, 0.0, side, side);
    canvas.set_font("20px system-ui, sans-serif");
    canvas.fill_text(text, 8.0, 28.0).ok()?;
    let pixels = canvas.get_image_data(0.0, 0.0, side, side).ok()?;
    Some(pixels.data().0)
}
