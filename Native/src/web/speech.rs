//! Voice capture in the browser, through the Web Speech API
//! (`SpeechRecognition`, `webkitSpeechRecognition` in Safari and Chrome).
//! Where the browser has no such API, or it fails (as Safari can in a page
//! added to the Home Screen), the mic button is not shown or says so, and
//! the keyboard's own dictation key still works in the text field.

use super::{wake, window};
use js_sys::{Function, Reflect};
use std::cell::{Cell, RefCell};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[derive(Clone, Debug, PartialEq)]
pub enum Heard {
    /// What was understood so far.
    Partial(String),
    Final(String),
    /// The browser's error code: "not-allowed", "no-speech", "network" …
    Failed(String),
}

thread_local! {
    static HEARD: RefCell<Vec<Heard>> = const { RefCell::new(Vec::new()) };
    static ACTIVE: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    static LISTENING: Cell<bool> = const { Cell::new(false) };
}

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

fn constructor() -> Option<Function> {
    let w = window()?;
    ["SpeechRecognition", "webkitSpeechRecognition"]
        .into_iter()
        .map(|name| get(w.as_ref(), name))
        .find(|c| c.is_function())
        .and_then(|c| c.dyn_into().ok())
}

pub fn supported() -> bool {
    constructor().is_some()
}

pub fn listening() -> bool {
    LISTENING.with(|l| l.get())
}

fn push(h: Heard) {
    HEARD.with(|x| x.borrow_mut().push(h));
    wake();
}

/// Start listening in `lang` (a BCP 47 code such as "sk-SK"; empty for the
/// browser's own).
pub fn start(lang: &str) {
    stop();
    let Some(ctor) = constructor() else {
        push(Heard::Failed("unsupported".into()));
        return;
    };
    let Ok(rec) = Reflect::construct(&ctor, &js_sys::Array::new()) else {
        push(Heard::Failed("unsupported".into()));
        return;
    };
    if !lang.is_empty() {
        let _ = Reflect::set(&rec, &"lang".into(), &lang.into());
    }
    let _ = Reflect::set(&rec, &"interimResults".into(), &JsValue::TRUE);
    let _ = Reflect::set(&rec, &"continuous".into(), &JsValue::FALSE);
    let _ = Reflect::set(&rec, &"maxAlternatives".into(), &JsValue::from_f64(1.0));

    let on_result = Closure::<dyn FnMut(JsValue)>::new(|event: JsValue| {
        let results = get(&event, "results");
        let n = get(&results, "length").as_f64().unwrap_or(0.0) as u32;
        let mut text = String::new();
        let mut last_final = false;
        for i in 0..n {
            let result = Reflect::get_u32(&results, i).unwrap_or(JsValue::UNDEFINED);
            let best = Reflect::get_u32(&result, 0).unwrap_or(JsValue::UNDEFINED);
            text.push_str(&get(&best, "transcript").as_string().unwrap_or_default());
            last_final = get(&result, "isFinal").as_bool().unwrap_or(false);
        }
        push(if last_final {
            Heard::Final(text)
        } else {
            Heard::Partial(text)
        });
    });
    let on_error = Closure::<dyn FnMut(JsValue)>::new(|event: JsValue| {
        let code = get(&event, "error").as_string().unwrap_or_default();
        if code != "aborted" {
            push(Heard::Failed(code));
        }
    });
    let on_end = Closure::<dyn FnMut(JsValue)>::new(|_: JsValue| {
        LISTENING.with(|l| l.set(false));
        ACTIVE.with(|a| a.borrow_mut().take());
        wake();
    });
    let _ = Reflect::set(&rec, &"onresult".into(), on_result.as_ref());
    let _ = Reflect::set(&rec, &"onerror".into(), on_error.as_ref());
    let _ = Reflect::set(&rec, &"onend".into(), on_end.as_ref());
    // The handlers live as long as the page; one set per press of the button.
    on_result.forget();
    on_error.forget();
    on_end.forget();
    let started = get(&rec, "start")
        .dyn_into::<Function>()
        .and_then(|f| f.call0(&rec));
    match started {
        Ok(_) => {
            LISTENING.with(|l| l.set(true));
            ACTIVE.with(|a| *a.borrow_mut() = Some(rec));
        }
        Err(_) => push(Heard::Failed("unsupported".into())),
    }
}

/// Stop listening; what was heard so far still arrives as final.
pub fn stop() {
    ACTIVE.with(|a| {
        if let Some(rec) = a.borrow().as_ref() {
            if let Ok(f) = get(rec, "stop").dyn_into::<Function>() {
                let _ = f.call0(rec);
            }
        }
    });
}

/// What was heard since the last call.
pub fn take() -> Vec<Heard> {
    HEARD.with(|x| std::mem::take(&mut *x.borrow_mut()))
}
