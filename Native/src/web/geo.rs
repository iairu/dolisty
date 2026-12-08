//! Where the phone is, from the browser's Geolocation API, for location
//! reminders. Browsers only tell a page where it is while the page is open
//! (on iPhone, while it is on screen), so location reminders in the web
//! app fire only then. The browser asks for permission the first time; the
//! app first calls this when a location reminder is set.

use super::{wake, window};
use js_sys::{Function, Object, Reflect};
use std::cell::{Cell, RefCell};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fix {
    pub latitude: f64,
    pub longitude: f64,
    /// Metres.
    pub accuracy: f64,
}

thread_local! {
    static LATEST: Cell<Option<Fix>> = const { Cell::new(None) };
    static LOCATED: RefCell<Vec<Result<Fix, String>>> = const { RefCell::new(Vec::new()) };
    static WATCH: Cell<Option<f64>> = const { Cell::new(None) };
    static DENIED: Cell<bool> = const { Cell::new(false) };
    static CALLBACKS: RefCell<Option<(Closure<dyn FnMut(JsValue)>, Closure<dyn FnMut(JsValue)>)>> =
        const { RefCell::new(None) };
}

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

fn geolocation() -> Option<JsValue> {
    let navigator = get(window()?.as_ref(), "navigator");
    let geo = get(&navigator, "geolocation");
    (!geo.is_undefined() && !geo.is_null()).then_some(geo)
}

fn call(target: &JsValue, method: &str, args: &[&JsValue]) -> Result<JsValue, JsValue> {
    let f: Function = get(target, method).dyn_into()?;
    let list = js_sys::Array::new();
    for a in args {
        list.push(a);
    }
    f.apply(target, &list)
}

fn fix_of(position: &JsValue) -> Option<Fix> {
    let coords = get(position, "coords");
    Some(Fix {
        latitude: get(&coords, "latitude").as_f64()?,
        longitude: get(&coords, "longitude").as_f64()?,
        accuracy: get(&coords, "accuracy").as_f64().unwrap_or(50.0),
    })
}

/// 1 is "permission denied" in the Geolocation API.
fn error_of(error: &JsValue) -> (bool, String) {
    let denied = get(error, "code").as_f64() == Some(1.0);
    let message = get(error, "message").as_string().unwrap_or_default();
    (denied, message)
}

fn options(high_accuracy: bool) -> Object {
    let o = Object::new();
    let _ = Reflect::set(
        &o,
        &"enableHighAccuracy".into(),
        &JsValue::from_bool(high_accuracy),
    );
    let _ = Reflect::set(&o, &"maximumAge".into(), &JsValue::from_f64(30_000.0));
    let _ = Reflect::set(&o, &"timeout".into(), &JsValue::from_f64(30_000.0));
    o
}

pub fn supported() -> bool {
    geolocation().is_some()
}

/// The user said no, now or before.
pub fn denied() -> bool {
    DENIED.with(|d| d.get())
}

/// Find where the phone is once ("Use my location"). The answer comes
/// through [`take_located`].
pub fn locate() {
    let Some(geo) = geolocation() else {
        LOCATED.with(|l| l.borrow_mut().push(Err(String::new())));
        return;
    };
    let ok = Closure::once_into_js(move |position: JsValue| {
        if let Some(fix) = fix_of(&position) {
            DENIED.with(|d| d.set(false));
            LATEST.with(|l| l.set(Some(fix)));
            LOCATED.with(|l| l.borrow_mut().push(Ok(fix)));
        }
        wake();
    });
    let failed = Closure::once_into_js(move |error: JsValue| {
        let (denied, message) = error_of(&error);
        if denied {
            DENIED.with(|d| d.set(true));
        }
        LOCATED.with(|l| l.borrow_mut().push(Err(message)));
        wake();
    });
    let _ = call(
        &geo,
        "getCurrentPosition",
        &[&ok, &failed, &options(true).into()],
    );
}

/// Answers to [`locate`] since the last call.
pub fn take_located() -> Vec<Result<Fix, String>> {
    LOCATED.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

pub fn watching() -> bool {
    WATCH.with(|w| w.get().is_some())
}

/// Follow where the phone is while the page is open.
pub fn watch() {
    if watching() {
        return;
    }
    let Some(geo) = geolocation() else {
        return;
    };
    CALLBACKS.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            let ok = Closure::<dyn FnMut(JsValue)>::new(|position: JsValue| {
                if let Some(fix) = fix_of(&position) {
                    DENIED.with(|d| d.set(false));
                    LATEST.with(|l| l.set(Some(fix)));
                    wake();
                }
            });
            let failed = Closure::<dyn FnMut(JsValue)>::new(|error: JsValue| {
                if error_of(&error).0 {
                    DENIED.with(|d| d.set(true));
                    unwatch();
                }
            });
            *c = Some((ok, failed));
        }
        if let Some((ok, failed)) = c.as_ref() {
            if let Ok(id) = call(
                &geo,
                "watchPosition",
                &[ok.as_ref(), failed.as_ref(), &options(false).into()],
            ) {
                WATCH.with(|w| w.set(id.as_f64()));
            }
        }
    });
}

pub fn unwatch() {
    if let (Some(id), Some(geo)) = (WATCH.with(|w| w.take()), geolocation()) {
        let _ = call(&geo, "clearWatch", &[&JsValue::from_f64(id)]);
    }
}

/// The newest position, once; `None` when there is nothing new.
pub fn take_fix() -> Option<Fix> {
    LATEST.with(|l| l.take())
}

/// Start following the phone only if the browser already allows it, so
/// opening the app never asks out of the blue.
pub fn watch_if_allowed() {
    let Some(w) = window() else {
        return;
    };
    let permissions = get(&get(w.as_ref(), "navigator"), "permissions");
    if permissions.is_undefined() {
        return;
    }
    let query = Object::new();
    let _ = Reflect::set(&query, &"name".into(), &"geolocation".into());
    let Ok(promise) = call(&permissions, "query", &[&query.into()]) else {
        return;
    };
    let Ok(promise) = promise.dyn_into::<js_sys::Promise>() else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(status) = wasm_bindgen_futures::JsFuture::from(promise).await {
            match get(&status, "state").as_string().as_deref() {
                Some("granted") => watch(),
                Some("denied") => DENIED.with(|d| d.set(true)),
                _ => {}
            }
        }
    });
}
