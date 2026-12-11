//! The web app's way to Ollama: the browser's `fetch`, streamed. Ollama
//! must allow the page's origin (`OLLAMA_ORIGINS`), and the browser must
//! allow a secure page to reach a local server (Chrome and Edge ask for
//! permission once; Safari does not allow it).

use super::{api_error, candidates, ChatLine, Event, Message, Server};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver, Sender};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

async fn fetch(
    url: &str,
    method: &str,
    body: Option<&str>,
    signal: Option<&web_sys::AbortSignal>,
) -> Result<web_sys::Response, String> {
    let init = web_sys::RequestInit::new();
    init.set_method(method);
    if let Some(body) = body {
        init.set_body(&JsValue::from_str(body));
    }
    if let Some(signal) = signal {
        init.set_signal(Some(signal));
    }
    let window = web_sys::window().ok_or("No window")?;
    let response = JsFuture::from(window.fetch_with_str_and_init(url, &init))
        .await
        .map_err(|_| {
            crate::i18n::t(
                "No answer. Is Ollama running, and does it allow this page (OLLAMA_ORIGINS)?",
            )
            .to_string()
        })?;
    response
        .dyn_into::<web_sys::Response>()
        .map_err(|_| "Not a response".to_string())
}

async fn text(response: &web_sys::Response) -> Result<String, String> {
    let promise = response.text().map_err(|e| format!("{e:?}"))?;
    JsFuture::from(promise)
        .await
        .map_err(|e| format!("{e:?}"))?
        .as_string()
        .ok_or_else(|| "Not text".to_string())
}

async fn get(url: &str, path: &str) -> Result<String, String> {
    let response = fetch(&format!("{url}{path}"), "GET", None, None).await?;
    let status = response.status();
    let body = text(&response).await?;
    if status != 200 {
        return Err(api_error(status, &body));
    }
    Ok(body)
}

async fn probe(url: &str) -> Result<(String, Vec<String>), String> {
    #[derive(serde::Deserialize)]
    struct Version {
        version: String,
    }
    #[derive(serde::Deserialize)]
    struct Tags {
        #[serde(default)]
        models: Vec<Model>,
    }
    #[derive(serde::Deserialize)]
    struct Model {
        name: String,
    }
    let version = serde_json::from_str::<Version>(&get(url, "/api/version").await?)
        .map_err(|_| crate::i18n::t("This is not an Ollama server").to_string())?
        .version;
    let mut models: Vec<String> = serde_json::from_str::<Tags>(&get(url, "/api/tags").await?)
        .map_err(|e| crate::i18n::tf!("Could not read the model list: {error}", error = e))?
        .models
        .into_iter()
        .map(|m| m.name)
        .collect();
    models.sort();
    Ok((version, models))
}

/// Looks for a server without blocking the page.
pub fn find_in_background(custom: String, wake: impl Fn() + Send + 'static) -> Receiver<Event> {
    let (tx, rx) = channel();
    wasm_bindgen_futures::spawn_local(async move {
        let mut tried = Vec::new();
        let mut found = None;
        for c in candidates(&custom) {
            match probe(&c.url).await {
                Ok((version, models)) => {
                    found = Some(Event::Found(Server {
                        url: c.url.clone(),
                        version,
                        models,
                        found_by: c.label.clone(),
                    }));
                    break;
                }
                Err(e) => tried.push((c.url.clone(), e)),
            }
        }
        let _ = tx.send(found.unwrap_or(Event::NotFound(tried)));
        wake();
    });
    rx
}

/// A chat answer being streamed in.
pub struct Chat {
    pub events: Receiver<Event>,
    stop: Rc<Cell<bool>>,
    abort: Option<web_sys::AbortController>,
}

impl Chat {
    pub fn start(
        url: String,
        model: String,
        messages: Vec<Message>,
        wake: impl Fn() + Send + 'static,
    ) -> Chat {
        let (tx, rx) = channel();
        let stop = Rc::new(Cell::new(false));
        let abort = web_sys::AbortController::new().ok();
        let signal = abort.as_ref().map(|a| a.signal());
        let flag = stop.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = chat(&url, &model, &messages, &flag, signal.as_ref(), &tx, &wake).await;
            if !flag.get() {
                let _ = tx.send(match result {
                    Ok(()) => Event::Done,
                    Err(e) => Event::Failed(e),
                });
            }
            wake();
        });
        Chat {
            events: rx,
            stop,
            abort,
        }
    }

    pub fn stop(&self) {
        self.stop.set(true);
        if let Some(abort) = &self.abort {
            abort.abort();
        }
    }
}

impl Drop for Chat {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn chat(
    url: &str,
    model: &str,
    messages: &[Message],
    stop: &Cell<bool>,
    signal: Option<&web_sys::AbortSignal>,
    tx: &Sender<Event>,
    wake: &impl Fn(),
) -> Result<(), String> {
    let body =
        serde_json::json!({ "model": model, "messages": messages, "stream": true }).to_string();
    let response = fetch(&format!("{url}/api/chat"), "POST", Some(&body), signal).await?;
    if response.status() != 200 {
        let status = response.status();
        return Err(api_error(
            status,
            &text(&response).await.unwrap_or_default(),
        ));
    }
    let stream = response.body().ok_or("No answer")?;
    let reader: web_sys::ReadableStreamDefaultReader = stream
        .get_reader()
        .dyn_into()
        .map_err(|_| "No reader".to_string())?;
    let mut pending: Vec<u8> = Vec::new();
    let mut thinking = false;
    loop {
        if stop.get() {
            return Ok(());
        }
        let chunk = JsFuture::from(reader.read()).await.map_err(|e| {
            crate::i18n::tf!("The answer broke off: {error}", error = format!("{e:?}"))
        })?;
        let done = js_sys::Reflect::get(&chunk, &JsValue::from_str("done"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        if let Ok(value) = js_sys::Reflect::get(&chunk, &JsValue::from_str("value")) {
            if let Some(bytes) = value.dyn_ref::<js_sys::Uint8Array>() {
                pending.extend(bytes.to_vec());
            }
        }
        while let Some(end) = pending.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            if line.trim().is_empty() {
                continue;
            }
            let parsed: ChatLine = serde_json::from_str(line.trim())
                .map_err(|e| crate::i18n::tf!("Could not read the answer: {error}", error = e))?;
            if let Some(error) = parsed.error {
                return Err(error);
            }
            if let Some(piece) = parsed.message {
                if !piece.content.is_empty() {
                    let _ = tx.send(Event::Token(piece.content));
                    wake();
                } else if piece.thinking.is_some_and(|t| !t.is_empty()) && !thinking {
                    thinking = true;
                    let _ = tx.send(Event::Thinking);
                    wake();
                }
            }
            if parsed.done {
                return Ok(());
            }
        }
        if done {
            return Ok(());
        }
    }
}
