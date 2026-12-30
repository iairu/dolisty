//! The browser side of the web app (`Web/app`, served at
//! dolisty.vercel.app/app): where the data is kept, files going in and out,
//! sounds and notifications. Nothing here talks to a server; the page is
//! static and the tasks never leave the browser.

pub mod fonts;
pub mod geo;
pub mod hotkey;
pub mod net;
pub mod speech;

use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

/// The localStorage key that holds the whole data file.
pub const DATA_KEY: &str = "dolisty.data";

pub(crate) fn window() -> Option<web_sys::Window> {
    web_sys::window()
}

fn storage() -> Option<web_sys::Storage> {
    window()?.local_storage().ok().flatten()
}

/// The saved data file, as the desktop app would have it in data.json, or
/// `None` before the first save. An error when the browser does not let the
/// page look.
pub fn read_data() -> Result<Option<String>, String> {
    storage()
        .ok_or("This browser does not allow the app to keep data.")?
        .get_item(DATA_KEY)
        .map_err(|e| format!("The browser did not give the data: {e:?}"))
}

/// Keep the data file. Fails when the browser refuses (storage full or
/// switched off, as in some private windows).
pub fn write_data(text: &str) -> Result<(), String> {
    LAST_WRITTEN.with(|w| w.set(hash(text)));
    let storage = storage().ok_or("This browser does not allow the app to keep data.")?;
    storage
        .set_item(DATA_KEY, text)
        .map_err(|e| format!("The browser did not keep the data: {e:?}"))
}

thread_local! {
    static LAST_WRITTEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A hash of the data this tab saved last.
pub fn last_written() -> u64 {
    LAST_WRITTEN.with(|w| w.get())
}

/// A quick fingerprint of a text (FNV-1a), never 0.
pub fn hash(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h.max(1)
}

/// Any other value the app keeps (attachments, calendar files).
pub fn read_key(key: &str) -> Option<String> {
    storage()?.get_item(key).ok().flatten()
}

pub fn write_key(key: &str, text: &str) -> Result<(), String> {
    let storage = storage().ok_or("This browser does not allow the app to keep data.")?;
    storage
        .set_item(key, text)
        .map_err(|_| "The browser's storage for this page is full.".to_string())
}

/// Remove every key that starts with `prefix`.
pub fn remove_keys_starting(prefix: &str) {
    let Some(s) = storage() else {
        return;
    };
    let keys: Vec<String> = (0..s.length().unwrap_or(0))
        .filter_map(|i| s.key(i).ok().flatten())
        .filter(|k| k.starts_with(prefix))
        .collect();
    for key in keys {
        let _ = s.remove_item(&key);
    }
}

pub fn remove_key(key: &str) {
    if let Some(s) = storage() {
        let _ = s.remove_item(key);
    }
}

/// Set a broken copy aside under its own key, as the desktop app renames a
/// file it cannot read.
pub fn keep_aside(key: &str, text: &str) -> bool {
    storage().is_some_and(|s| s.set_item(key, text).is_ok())
}

/// Ask the browser not to clear the app's storage when space runs low.
pub fn persist_storage() {
    if let Some(w) = window() {
        let storage = w.navigator().storage();
        let _ = storage.persist();
    }
}

/// Hand a file to the browser as a download.
pub fn download(name: &str, bytes: &[u8], mime: &str) -> Result<(), String> {
    let fail = |e: JsValue| format!("The download did not start: {e:?}");
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&array);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let blob =
        web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(fail)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(fail)?;
    let document = window()
        .and_then(|w| w.document())
        .ok_or("No page to download from.")?;
    let a: web_sys::HtmlAnchorElement = document
        .create_element("a")
        .map_err(fail)?
        .dyn_into()
        .map_err(|_| "No link element.".to_string())?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    // Give the browser a moment to start the download before letting go.
    let revoke = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    if let Some(w) = window() {
        let _ =
            w.set_timeout_with_callback_and_timeout_and_arguments_0(revoke.unchecked_ref(), 10_000);
    }
    Ok(())
}

/// Print a page of HTML (one that prints itself once loaded, see
/// `core::print`) from a hidden frame, so no pop-up is needed. The browser's
/// print dialog can also save it as a PDF.
pub fn print_html(page: &str) -> bool {
    let Some(document) = window().and_then(|w| w.document()) else {
        return false;
    };
    let Some(body) = document.body() else {
        return false;
    };
    if let Some(old) = document.get_element_by_id("dolisty-print") {
        old.remove();
    }
    let Ok(frame) = document.create_element("iframe") else {
        return false;
    };
    frame.set_id("dolisty-print");
    let _ = frame.set_attribute("title", "Print");
    let _ = frame.set_attribute(
        "style",
        "position:fixed;right:0;bottom:0;width:1px;height:1px;border:0;opacity:0",
    );
    let _ = frame.set_attribute("srcdoc", page);
    body.append_child(&frame).is_ok()
}

/// What a file picker was opened for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Import into the task list (JSON backups, CSV, .ics).
    Import,
    /// Attach to the task with this id.
    Attach(String),
    /// A calendar whose events show in the calendar views.
    Calendar,
    /// The picture behind the pages.
    Background,
}

/// A file the person picked, read into memory.
pub struct Picked {
    pub purpose: Purpose,
    pub name: String,
    pub bytes: Vec<u8>,
}

thread_local! {
    static PICKED: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
    static WAKE: RefCell<Option<eframe::egui::Context>> = const { RefCell::new(None) };
}

/// The window to wake when a picked file has been read.
pub fn set_context(ctx: &eframe::egui::Context) {
    WAKE.with(|w| *w.borrow_mut() = Some(ctx.clone()));
}

pub(crate) fn wake() {
    WAKE.with(|w| {
        if let Some(ctx) = &*w.borrow() {
            ctx.request_repaint();
        }
    });
}

/// Open the browser's file picker. The files arrive later through
/// [`take_picked`], once the browser has read them.
pub fn pick_files(purpose: Purpose, accept: &str, multiple: bool) {
    let Some(document) = window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(input) = document
        .create_element("input")
        .map(|e| e.unchecked_into::<web_sys::HtmlInputElement>())
    else {
        return;
    };
    input.set_type("file");
    input.set_multiple(multiple);
    if !accept.is_empty() {
        input.set_accept(accept);
    }
    let held = input.clone();
    let on_change = Closure::once_into_js(move || {
        let Some(files) = held.files() else {
            return;
        };
        for i in 0..files.length() {
            let Some(file) = files.get(i) else {
                continue;
            };
            let purpose = purpose.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let name = file.name();
                let Ok(buffer) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await
                else {
                    return;
                };
                let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
                PICKED.with(|p| {
                    p.borrow_mut().push(Picked {
                        purpose,
                        name,
                        bytes,
                    })
                });
                wake();
            });
        }
    });
    input.set_onchange(Some(on_change.unchecked_ref()));
    input.click();
}

/// Files read since the last call.
pub fn take_picked() -> Vec<Picked> {
    PICKED.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

/// Open a web address in a new tab.
pub fn open_url(url: &str) {
    if let Some(w) = window() {
        let _ = w.open_with_url_and_target(url, "_blank");
    }
}

/// The app's own address, without a query (the Dropbox redirect address).
pub fn page_address() -> String {
    window()
        .map(|w| {
            let l = w.location();
            format!(
                "{}{}",
                l.origin().unwrap_or_default(),
                l.pathname().unwrap_or_default()
            )
        })
        .unwrap_or_default()
}

/// Leave for another page in this tab (signing in to Dropbox).
pub fn go_to(url: &str) {
    if let Some(w) = window() {
        let _ = w.location().set_href(url);
    }
}

/// Take `code` and `state` off the address after a sign-in came back.
fn take_sign_in(query: &str) -> Option<(String, String)> {
    let code = crate::cloud::query_value(query, "code")?;
    let state = crate::cloud::query_value(query, "state").unwrap_or_default();
    if let Some(w) = window() {
        if let Ok(history) = w.history() {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&page_address()));
        }
    }
    Some((code, state))
}

/// Play a short WAV tone.
pub fn play_wav(wav: &[u8]) {
    use base64_lite::encode;
    if let Ok(audio) =
        web_sys::HtmlAudioElement::new_with_src(&format!("data:audio/wav;base64,{}", encode(wav)))
    {
        // Browsers refuse sound before the first tap; that is fine.
        if let Ok(promise) = audio.play() {
            wasm_bindgen_futures::spawn_local(async move {
                let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
            });
        }
    }
}

/// Whether the page is in a background tab or the phone's screen is off.
pub fn page_hidden() -> bool {
    window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden())
}

/// Whether the browser has notifications at all (iPhone Safari only in a
/// page added to the Home Screen).
fn has_notifications() -> bool {
    window().is_some_and(|w| {
        js_sys::Reflect::has(&w, &JsValue::from_str("Notification")).unwrap_or(false)
    })
}

/// "granted", "denied", "default" or "unsupported".
pub fn notification_state() -> &'static str {
    if !has_notifications() {
        return "unsupported";
    }
    match web_sys::Notification::permission() {
        web_sys::NotificationPermission::Granted => "granted",
        web_sys::NotificationPermission::Denied => "denied",
        _ => "default",
    }
}

/// Ask whether the app may show notifications for reminders.
pub fn ask_notifications() {
    if notification_state() == "default" {
        let _ = web_sys::Notification::request_permission();
    }
}

/// A system notification, for a reminder that comes due while the tab is
/// in the background. Nothing happens without permission.
pub fn notify(title: &str, body: &str) {
    if notification_state() != "granted" {
        return;
    }
    if web_sys::Notification::permission() != web_sys::NotificationPermission::Granted {
        return;
    }
    let options = web_sys::NotificationOptions::new();
    options.set_body(body);
    options.set_tag("dolisty-reminder");
    let _ = web_sys::Notification::new_with_options(title, &options);
}

/// Whether the browser runs on a phone or tablet (a coarse pointer).
pub fn touch_screen() -> bool {
    window()
        .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
        .is_some_and(|m| m.matches())
}

mod base64_lite {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    pub fn encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b = [
                chunk[0],
                *chunk.get(1).unwrap_or(&0),
                *chunk.get(2).unwrap_or(&0),
            ];
            let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
            for i in 0..4 {
                if i <= chunk.len() {
                    out.push(TABLE[(n >> (18 - 6 * i)) as usize & 63] as char);
                } else {
                    out.push('=');
                }
            }
        }
        out
    }

    #[allow(dead_code)]
    pub fn decode(text: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len() / 4 * 3);
        let mut buf = 0u32;
        let mut bits = 0;
        for c in text.bytes() {
            let v = match TABLE.iter().position(|t| *t == c) {
                Some(v) => v as u32,
                None => continue,
            };
            buf = buf << 6 | v;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((buf >> bits) as u8);
            }
        }
        out
    }
}

pub use base64_lite::{decode as base64_decode, encode as base64_encode};

/// Start the app on the page's canvas (`<canvas id="dolisty">`).
pub fn start() {
    console_error_panic_hook::set_once();
    log::set_max_level(log::LevelFilter::Warn);
    persist_storage();
    wasm_bindgen_futures::spawn_local(async {
        let Some(document) = window().and_then(|w| w.document()) else {
            return;
        };
        let Some(canvas) = document
            .get_element_by_id("dolisty")
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        else {
            return;
        };
        let query = window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        let demo = query.contains("demo");
        // `?page=settings` and so on, as DOLISTY_PAGE in the desktop app.
        let page = query
            .trim_start_matches('?')
            .split('&')
            .find_map(|kv| kv.strip_prefix("page="))
            .map(str::to_string);
        let mut sign_in = take_sign_in(&query);
        // An invitation to a shared project, from dolisty.app/join
        // (`/app/#join=<code>`): the code stays in the "#" part, off the server.
        let mut join = window()
            .and_then(|w| w.location().hash().ok())
            .and_then(|h| h.strip_prefix("#join=").map(str::to_string))
            .filter(|code| !demo && crate::cloud::invite::parse(code).is_some());
        if join.is_some() {
            if let Some(w) = window() {
                if let Ok(history) = w.history() {
                    let _ =
                        history.replace_state_with_url(&JsValue::NULL, "", Some(&page_address()));
                }
            }
        }
        // A page sent with the bookmarklet, or shared to the installed app.
        let mut capture = crate::core::capture::Capture::from_link(&query).filter(|_| !demo);
        if capture.is_some() {
            if let Some(w) = window() {
                if let Ok(history) = w.history() {
                    let _ =
                        history.replace_state_with_url(&JsValue::NULL, "", Some(&page_address()));
                }
            }
        }
        let result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    crate::ui::theme::install_fonts(&cc.egui_ctx);
                    fonts::install(&cc.egui_ctx);
                    set_context(&cc.egui_ctx);
                    let mut app = app(demo);
                    if let Some(page) = &page {
                        crate::ui::open_page(&mut app, page);
                    }
                    if let Some(c) = capture.take() {
                        app.capture(c);
                    }
                    if let Some(code) = join.take() {
                        app.share_ui = crate::ui::share::ShareUi {
                            open: Some(String::new()),
                            invitation: code,
                            ..Default::default()
                        };
                    }
                    if let Some((code, state)) = sign_in.take() {
                        app.finish_cloud_redirect(code, state, page_address());
                    }
                    Ok(Box::new(crate::ui::Window::new(app, None)))
                }),
            )
            .await;
        // Take the loading note away, or say what went wrong.
        if let Some(loading) = document.get_element_by_id("loading") {
            match result {
                Ok(()) => loading.remove(),
                Err(e) => loading.set_inner_html(&format!(
                    "<p>Dolisty could not start in this browser.</p><p class=\"detail\">{}</p>",
                    format!("{e:?}").replace('<', "&lt;")
                )),
            }
        }
    });
}

/// The saved tasks, or the sample set for `?demo`.
fn app(demo: bool) -> crate::ui::App {
    use crate::core::ops;
    use crate::core::store::{self, Store};
    use crate::ui::{demo as sample, App};
    if demo {
        let now = ops::now();
        let mut app = App::new(sample::data(now), None);
        app.view = ops::View::Today;
        return app;
    }
    let store = Store::new(store::data_dir());
    let first = store.is_new();
    let (data, note) = store.load();
    let mut app = App::new(data, Some(store));
    app.load_note = note;
    if first {
        app.start_setup();
    }
    app
}
