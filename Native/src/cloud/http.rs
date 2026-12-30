//! The few HTTP requests cloud sync makes, and running it in the
//! background: ureq on a thread of its own in the desktop app, the
//! browser's `fetch` on the page's event loop in the web app.

use std::future::Future;
use std::time::Duration;

/// Told how many bytes of an answer have come, and of how many.
#[derive(Clone)]
pub struct Watch(pub std::sync::Arc<dyn Fn(u64, u64) + Send + Sync>);

impl std::fmt::Debug for Watch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Watch")
    }
}

#[derive(Clone, Debug)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    /// Follow redirects (the desktop app). CalDAV follows them itself, to
    /// keep the method and the sign-in across them.
    pub follow: bool,
    /// Longer than the usual minute, for a piece of an attached file.
    pub patient: bool,
    /// Follow the answer as it comes in (the desktop and phone apps).
    pub watch: Option<Watch>,
}

impl Request {
    pub fn new(method: &str, url: &str) -> Request {
        Request {
            method: method.into(),
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
            follow: true,
            patient: false,
            watch: None,
        }
    }
    pub fn form(url: &str, body: String) -> Request {
        let mut r = Request::new("POST", url);
        r.header("Content-Type", "application/x-www-form-urlencoded");
        r.body = body.into_bytes();
        r
    }
    pub fn header(&mut self, name: &str, value: &str) {
        self.headers.push((name.into(), value.into()));
    }
}

#[derive(Clone, Debug, Default)]
pub struct Response {
    /// 0 when there was no answer at all.
    pub status: u16,
    /// Names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    }
}

// ------------------------------------------------------------ desktop

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::*;
    use std::sync::{Arc, OnceLock};

    fn agent(follow: bool) -> &'static ureq::Agent {
        static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
        static STAY: OnceLock<ureq::Agent> = OnceLock::new();
        (if follow { &AGENT } else { &STAY }).get_or_init(|| {
            let tls = ureq::tls::TlsConfig::builder()
                .unversioned_rustls_crypto_provider(Arc::new(
                    // ring builds everywhere without extra tools.
                    #[allow(deprecated)]
                    rustls::crypto::ring::default_provider(),
                ))
                .build();
            ureq::Agent::config_builder()
                .http_status_as_error(false)
                // WebDAV and CalDAV: MKCOL, PROPFIND, REPORT, MKCALENDAR.
                .allow_non_standard_methods(true)
                .max_redirects(if follow { 10 } else { 0 })
                .timeout_global(Some(Duration::from_secs(60)))
                .tls_config(tls)
                .user_agent(concat!("Dolisty/", env!("CARGO_PKG_VERSION")))
                .build()
                .new_agent()
        })
    }

    pub async fn send(req: Request) -> Result<Response, String> {
        let method =
            ureq::http::Method::from_bytes(req.method.as_bytes()).map_err(|e| e.to_string())?;
        let mut builder = ureq::http::Request::builder().method(method).uri(&req.url);
        for (k, v) in &req.headers {
            builder = builder.header(k, v);
        }
        let request = builder.body(req.body).map_err(|e| e.to_string())?;
        let agent = agent(req.follow);
        let request = agent
            .configure_request(request)
            .timeout_global(Some(Duration::from_secs(if req.patient {
                300
            } else {
                60
            })))
            .build();
        let mut response = agent.run(request).map_err(|e| match e {
            ureq::Error::Io(e) => e.to_string(),
            e => e.to_string(),
        })?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(k, v)| {
                (
                    k.as_str().to_ascii_lowercase(),
                    v.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        let total = response.body().content_length();
        let body = response.body_mut().with_config().limit(64 << 20);
        let body = match (&req.watch, total) {
            (Some(watch), Some(total)) if total > 0 => {
                use std::io::Read;
                let mut reader = body.reader();
                let mut got = Vec::new();
                let mut piece = vec![0; 64 << 10];
                loop {
                    match reader.read(&mut piece) {
                        Ok(0) => break got,
                        Ok(n) => got.extend_from_slice(&piece[..n]),
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                        Err(e) => return Err(e.to_string()),
                    }
                    (watch.0)(got.len() as u64, total);
                }
            }
            _ => body.read_to_vec().map_err(|e| e.to_string())?,
        };
        Ok(Response {
            status,
            headers,
            body,
        })
    }

    pub async fn sleep(d: Duration) {
        std::thread::sleep(d);
    }

    pub fn spawn(f: impl Future<Output = ()> + Send + 'static) {
        std::thread::Builder::new()
            .name("cloud-sync".into())
            .spawn(move || pollster::block_on(f))
            .ok();
    }
}

// ------------------------------------------------------------ browser

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::*;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    pub async fn send(req: Request) -> Result<Response, String> {
        let window = web_sys::window().ok_or("No window")?;
        let init = web_sys::RequestInit::new();
        init.set_method(&req.method);
        let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
        for (k, v) in &req.headers {
            headers.append(k, v).map_err(|e| format!("{e:?}"))?;
        }
        init.set_headers(&headers);
        if !req.body.is_empty() {
            let bytes = js_sys::Uint8Array::from(req.body.as_slice());
            init.set_body(&bytes);
        }
        let response = match JsFuture::from(window.fetch_with_str_and_init(&req.url, &init)).await {
            Ok(r) => r,
            // fetch only fails without an answer: offline, refused or CORS.
            Err(_) => return Ok(Response::default()),
        };
        let response: web_sys::Response = response.dyn_into().map_err(|_| "Not a response")?;
        let mut out_headers = Vec::new();
        for name in ["etag", "dropbox-api-result"] {
            if let Ok(Some(v)) = response.headers().get(name) {
                out_headers.push((name.to_string(), v));
            }
        }
        let buffer = JsFuture::from(response.array_buffer().map_err(|e| format!("{e:?}"))?)
            .await
            .map_err(|e| format!("{e:?}"))?;
        Ok(Response {
            status: response.status(),
            headers: out_headers,
            body: js_sys::Uint8Array::new(&buffer).to_vec(),
        })
    }

    pub async fn sleep(d: Duration) {
        let promise = js_sys::Promise::new(&mut |resolve, _| {
            if let Some(w) = web_sys::window() {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(
                    &resolve,
                    d.as_millis() as i32,
                );
            }
        });
        let _ = JsFuture::from(promise).await;
    }

    pub fn spawn(f: impl Future<Output = ()> + 'static) {
        wasm_bindgen_futures::spawn_local(f);
    }

    #[allow(dead_code)]
    fn _unused(_: JsValue) {}
}

pub(crate) use imp::send;
pub use imp::{sleep, spawn};
