//! Where the web app keeps its data: the browser's IndexedDB, which holds
//! hundreds of megabytes where localStorage holds about five.
//!
//! IndexedDB answers later, and a tab can be closed at any moment. So each
//! save also goes into localStorage at once, when it fits, and is taken out
//! again when IndexedDB has it. What is found there at the start is a save
//! that was cut off, or comes from a Dolisty that kept its data there.
//!
//! Several tabs share the data. Each save checks, in one step with the
//! writing, that nobody saved since this tab last looked. When somebody did,
//! nothing is written: the window takes the other save in and saves again.

use super::{base64_decode, base64_encode, storage, wake, window, DATA_KEY};
use crate::core::model::new_id;
use crate::i18n::{mark, t, tf};
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{IdbDatabase, IdbObjectStore, IdbOpenDbRequest, IdbRequest, IdbTransaction};

const DATABASE: &str = "dolisty";
/// The data file and its mark.
const KEPT: &str = "kept";
/// Attached files by their stored names, and how big each one is.
const FILES: &str = "files";
const SIZES: &str = "sizes";
const DATA: &str = "data";
/// Changes with every save, so a tab knows when another one saved.
const MARK: &str = "mark";

/// localStorage: the mark of the last save, for the other tabs.
const MARK_KEY: &str = "dolisty.data.mark";
/// localStorage: the mark that the save waiting under `DATA_KEY` builds on.
const BASE_KEY: &str = "dolisty.data.base";
/// localStorage: attached files of a browser without IndexedDB, and of
/// earlier versions.
const FILE_KEY: &str = "dolisty.attachment.";

/// Attached files held in memory, so that pictures show without a wait.
const IN_MEMORY: usize = 48 << 20;

const NOT_ALLOWED: &str = mark("This browser does not allow the app to keep data.");
const FULL: &str = mark("The browser's storage for this page is full.");
const NO_ANSWER: &str = mark("The browser's storage does not answer.");

#[derive(Clone, Debug, PartialEq, Default)]
enum Place {
    #[default]
    Opening,
    /// In IndexedDB.
    Database,
    /// This browser has none: in localStorage, as far as it goes.
    Small,
    /// The data is in IndexedDB, which cannot be read now.
    Failed(String),
}

#[derive(Default)]
struct Kept {
    place: Place,
    db: Option<IdbDatabase>,
    /// The data file as last read or written.
    text: Option<Rc<str>>,
    /// Its mark: what the next save builds on.
    mark: String,
    /// The newest save, while another one is being written.
    waiting: Option<Rc<str>>,
    writing: bool,
    /// What this tab put into localStorage until IndexedDB has it.
    safe: Option<Rc<str>>,
    /// How the last save went, until the window looks.
    saved: Option<Result<(), String>>,
    /// Data saved by somebody else, for the window to take in.
    outside: Vec<Rc<str>>,
    /// A save gave way to somebody else's: save again after taking it in.
    again: bool,
    looking: bool,
    sizes: HashMap<String, u64>,
    /// Attached files in memory, the last used one at the end.
    files: Vec<(String, Rc<Vec<u8>>)>,
    loading: HashSet<String>,
    /// Files that could not be read; not tried again by themselves.
    gone: HashSet<String>,
    attached: Vec<Attached>,
    troubles: Vec<String>,
}

/// A file picked for a task: kept under a stored name, or why not.
pub struct Attached {
    pub task: String,
    pub name: String,
    pub stored: Result<String, String>,
}

thread_local! {
    static STATE: RefCell<Kept> = RefCell::default();
    static OPENING: Cell<bool> = const { Cell::new(false) };
}

fn with<R>(f: impl FnOnce(&mut Kept) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// What the browser says went wrong, in words for the person where there
/// are any.
fn reason(e: &JsValue) -> String {
    match e.dyn_ref::<web_sys::DomException>() {
        Some(e) if e.name() == "QuotaExceededError" => t(FULL).into(),
        Some(e) => format!("{}: {}", e.name(), e.message()),
        None => format!("{e:?}"),
    }
}

// --- IndexedDB, as futures

/// Done when `ok` is called; failed when `no` is.
fn when(set: impl FnOnce(Function, Function)) -> JsFuture {
    let mut set = Some(set);
    JsFuture::from(Promise::new(&mut |ok, no| {
        if let Some(set) = set.take() {
            set(ok, no);
        }
    }))
}

async fn connect() -> Result<IdbDatabase, JsValue> {
    let factory = window()
        .ok_or(JsValue::NULL)?
        .indexed_db()?
        .ok_or(JsValue::NULL)?;
    let request: IdbOpenDbRequest = factory.open_with_u32(DATABASE, 1)?;
    let new = request.clone();
    let upgrade = Closure::once_into_js(move || {
        let db = new
            .result()
            .ok()
            .and_then(|r| r.dyn_into::<IdbDatabase>().ok());
        if let Some(db) = db {
            for store in [KEPT, FILES, SIZES] {
                let _ = db.create_object_store(store);
            }
        }
    });
    request.set_onupgradeneeded(Some(upgrade.unchecked_ref()));
    let asked = request.clone();
    let done = when(move |ok, no| {
        asked.set_onsuccess(Some(&ok));
        asked.set_onerror(Some(&no));
    });
    if done.await.is_err() {
        return Err(request.error()?.map_or(JsValue::NULL, Into::into));
    }
    let db: IdbDatabase = request.result()?.dyn_into()?;
    // A newer Dolisty in another tab changes the database: let go of it.
    let old = db.clone();
    let let_go = Closure::<dyn FnMut()>::new(move || old.close()).into_js_value();
    db.set_onversionchange(Some(let_go.unchecked_ref()));
    Ok(db)
}

fn begin(db: &IdbDatabase, stores: &[&str], write: bool) -> Result<IdbTransaction, JsValue> {
    let names: Array = stores.iter().map(|s| JsValue::from_str(s)).collect();
    let mode = if write { "readwrite" } else { "readonly" };
    // On the disk when it says so, not only on its way there.
    let options = Object::new();
    Reflect::set(&options, &"durability".into(), &"strict".into())?;
    Reflect::get(db, &"transaction".into())?
        .dyn_into::<Function>()?
        .call3(db, &names, &mode.into(), &options)?
        .dyn_into()
}

/// Run `work` in one transaction, and wait until all of it is done. A
/// connection the browser dropped (Safari does so) is opened again.
async fn transaction<R>(
    stores: &[&str],
    write: bool,
    work: impl FnOnce(&IdbTransaction) -> Result<R, JsValue>,
) -> Result<R, String> {
    let open = with(|k| k.db.clone()).and_then(|db| begin(&db, stores, write).ok());
    let tx = match open {
        Some(tx) => tx,
        None => {
            let db = connect().await.map_err(|e| reason(&e))?;
            let tx = begin(&db, stores, write).map_err(|e| reason(&e))?;
            with(|k| k.db = Some(db));
            tx
        }
    };
    let on = tx.clone();
    let done = when(move |ok, no| {
        on.set_oncomplete(Some(&ok));
        on.set_onabort(Some(&no));
    });
    let out = work(&tx).map_err(|e| {
        let _ = tx.abort();
        reason(&e)
    })?;
    match done.await {
        Ok(_) => Ok(out),
        Err(_) => Err(tx.error().map_or(t(NO_ANSWER).into(), |e| reason(&e))),
    }
}

fn text_of(request: &IdbRequest) -> Option<String> {
    request.result().ok()?.as_string()
}

// --- Opening

/// Open the storage and look at what is there. Comes back within a few
/// seconds, whether the browser answers or not: the window can wait for the
/// data, and says so.
pub async fn open() {
    open_soon();
    for _ in 0..100 {
        if with(|k| k.place != Place::Opening) {
            return;
        }
        let pause = when(|ok, _| {
            if let Some(w) = window() {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&ok, 50);
            }
        });
        let _ = pause.await;
    }
}

fn open_soon() {
    if OPENING.replace(true) {
        return;
    }
    spawn_local(async {
        let place = match look_inside().await {
            Ok(()) => Place::Database,
            // Nothing was ever kept in IndexedDB here, so nothing is missed.
            Err(_) if read(MARK_KEY).is_none() => {
                with(|k| {
                    k.text = read(DATA_KEY).map(Into::into);
                    k.sizes = old_files()
                        .into_iter()
                        .map(|(n, b)| (n, b.len() as u64))
                        .collect();
                });
                Place::Small
            }
            Err(e) => Place::Failed(e),
        };
        with(|k| k.place = place);
        OPENING.set(false);
        if with(|k| k.place == Place::Database && k.waiting.is_some()) {
            write_soon();
        }
        wake();
    });
}

async fn look_inside() -> Result<(), String> {
    let (text, mark) = read_all().await?;
    let left = read(DATA_KEY);
    let base = read(BASE_KEY);
    with(|k| {
        k.mark = mark.unwrap_or_default();
        k.text = text.map(Into::into);
        let Some(left) = left else {
            return;
        };
        let left: Rc<str> = left.into();
        k.safe = Some(left.clone());
        if k.text.is_none() || base.as_deref() == Some(k.mark.as_str()) {
            // From before IndexedDB, or a save that was cut off.
            k.text = Some(left.clone());
            k.waiting = Some(left);
        } else if k.text.as_ref() == Some(&left) {
            clear_safe(k);
        } else {
            // Both have changes the other has not.
            k.outside.push(left);
        }
    });
    // Attached files move over one by one; one that does not fit stays.
    for (name, bytes) in old_files() {
        if keep(&name, &bytes).await.is_ok() {
            remove(&format!("{FILE_KEY}{name}"));
        } else {
            with(|k| k.sizes.insert(name, bytes.len() as u64));
        }
    }
    Ok(())
}

/// The data file and its mark; the sizes of the attached files go straight
/// to where they are looked up.
async fn read_all() -> Result<(Option<String>, Option<String>), String> {
    let (text, mark, names, sizes) = transaction(&[KEPT, SIZES], false, |tx| {
        let kept = tx.object_store(KEPT)?;
        let sizes = tx.object_store(SIZES)?;
        Ok((
            kept.get(&DATA.into())?,
            kept.get(&MARK.into())?,
            sizes.get_all_keys()?,
            sizes.get_all()?,
        ))
    })
    .await?;
    let list = |r: IdbRequest| r.result().map(|l| Array::from(&l)).unwrap_or_default();
    let sizes = list(names)
        .iter()
        .zip(list(sizes).iter())
        .filter_map(|(n, s)| Some((n.as_string()?, s.as_f64()? as u64)))
        .collect();
    with(|k| k.sizes = sizes);
    Ok((text_of(&text), text_of(&mark)))
}

// --- localStorage

fn read(key: &str) -> Option<String> {
    super::read_key(key)
}

fn remove(key: &str) {
    super::remove_key(key);
}

fn old_files() -> Vec<(String, Vec<u8>)> {
    super::keys_starting(FILE_KEY)
        .into_iter()
        .filter_map(|key| {
            let bytes = base64_decode(&read(&key)?);
            Some((key[FILE_KEY.len()..].to_string(), bytes))
        })
        .collect()
}

/// Put a save into localStorage until IndexedDB has it. One that does not
/// fit is on its way to IndexedDB all the same.
fn put_safe(k: &mut Kept, text: &Rc<str>) {
    let Some(storage) = storage() else {
        return;
    };
    // A tab with an earlier version saves there and nowhere else.
    if let Some(theirs) = read(DATA_KEY).filter(|_| read(BASE_KEY).is_none()) {
        if k.safe.as_deref() != Some(theirs.as_str()) {
            k.outside.push(theirs.into());
        }
    }
    let kept =
        storage.set_item(DATA_KEY, text).is_ok() && storage.set_item(BASE_KEY, &k.mark).is_ok();
    k.safe = kept.then(|| text.clone());
    if !kept {
        remove(DATA_KEY);
        remove(BASE_KEY);
    }
}

/// IndexedDB has it: take this tab's save out of localStorage.
fn clear_safe(k: &mut Kept) {
    if let Some(safe) = k.safe.take() {
        if read(DATA_KEY).as_deref() == Some(&*safe) {
            remove(DATA_KEY);
            remove(BASE_KEY);
        }
    }
}

// --- The data file

/// The saved data file, as the desktop app would have it in data.json, or
/// `None` before the first save. An error while the browser does not let
/// the page look.
pub fn read_data() -> Result<Option<String>, String> {
    let place = with(|k| k.place.clone());
    match place {
        Place::Database | Place::Small => Ok(with(|k| k.text.as_deref().map(str::to_string))),
        Place::Opening => Err(t(NO_ANSWER).into()),
        Place::Failed(e) => {
            open_soon();
            Err(e)
        }
    }
}

/// Keep the data file. An error when it cannot be kept at all; how the
/// writing went is told by [`take_saved`].
pub fn write_data(text: &str) -> Result<(), String> {
    let text: Rc<str> = text.into();
    match with(|k| k.place.clone()) {
        Place::Database => {
            with(|k| {
                put_safe(k, &text);
                k.text = Some(text.clone());
                k.waiting = Some(text);
            });
            write_soon();
            Ok(())
        }
        Place::Small => {
            let storage = storage().ok_or(t(NOT_ALLOWED))?;
            storage.set_item(DATA_KEY, &text).map_err(|e| reason(&e))?;
            with(|k| {
                k.text = Some(text);
                k.saved = Some(Ok(()));
            });
            Ok(())
        }
        Place::Opening => Err(t(NO_ANSWER).into()),
        Place::Failed(e) => Err(e),
    }
}

/// Write what waits, one save after the other.
fn write_soon() {
    if with(|k| std::mem::replace(&mut k.writing, true)) {
        return;
    }
    spawn_local(async {
        while let Some(text) = with(|k| k.waiting.take()) {
            let went = write_once(&text).await;
            with(|k| match went {
                Ok(Went::Written(mark)) => {
                    k.mark = mark;
                    k.saved = Some(Ok(()));
                    if let Some(s) = storage() {
                        let _ = s.set_item(MARK_KEY, &k.mark);
                    }
                    if k.waiting.is_none() {
                        clear_safe(k);
                    } else if k.safe.is_some() {
                        if let Some(s) = storage() {
                            let _ = s.set_item(BASE_KEY, &k.mark);
                        }
                    }
                }
                Ok(Went::Outside { text, mark }) => {
                    k.mark = mark;
                    k.waiting = None;
                    k.again = true;
                    if let Some(text) = text {
                        k.text = Some(text.clone());
                        k.outside.push(text);
                    }
                }
                // Safe in localStorage: written with the next save, or when
                // the page is opened again.
                Err(_) if k.safe.is_some() && k.waiting.is_none() => k.saved = Some(Ok(())),
                Err(e) => k.saved = Some(Err(e)),
            });
        }
        with(|k| k.writing = false);
        wake();
    });
}

enum Went {
    Written(String),
    /// Somebody saved since this tab last looked: this is what.
    Outside {
        text: Option<Rc<str>>,
        mark: String,
    },
}

/// Write the data file if nobody else has since; both in one transaction,
/// so no tab can come in between.
async fn write_once(text: &str) -> Result<Went, String> {
    let base = with(|k| k.mark.clone());
    let mark = new_id();
    let (theirs, now, written) = transaction(&[KEPT], true, |tx| {
        let kept: IdbObjectStore = tx.object_store(KEPT)?;
        let theirs = kept.get(&DATA.into())?;
        let now = kept.get(&MARK.into())?;
        let written = Rc::new(Cell::new(false));
        let (asked, said, tx) = (now.clone(), written.clone(), tx.clone());
        let (text, new) = (JsValue::from_str(text), JsValue::from_str(&mark));
        let decide = Closure::once_into_js(move || {
            if text_of(&asked).unwrap_or_default() != base {
                return;
            }
            let put = kept
                .put_with_key(&text, &DATA.into())
                .and_then(|_| kept.put_with_key(&new, &MARK.into()));
            match put {
                Ok(_) => said.set(true),
                Err(_) => {
                    let _ = tx.abort();
                }
            }
        });
        now.set_onsuccess(Some(decide.unchecked_ref()));
        Ok((theirs, now, written))
    })
    .await?;
    Ok(if written.get() {
        Went::Written(mark)
    } else {
        Went::Outside {
            text: text_of(&theirs).map(Into::into),
            mark: text_of(&now).unwrap_or_default(),
        }
    })
}

/// How the last save went, once.
pub fn take_saved() -> Option<Result<(), String>> {
    with(|k| k.saved.take())
}

/// Whether another tab saved. What it saved comes with [`take_outside`].
pub fn look() {
    match with(|k| k.place.clone()) {
        Place::Database => {}
        Place::Small => {
            with(|k| {
                if let Some(now) = read(DATA_KEY).filter(|n| k.text.as_deref() != Some(n)) {
                    let now: Rc<str> = now.into();
                    k.text = Some(now.clone());
                    k.outside.push(now);
                    wake();
                }
            });
            return;
        }
        _ => return,
    }
    // A tab with an earlier version, which knows only localStorage.
    if let Some(theirs) = read(DATA_KEY).filter(|_| read(BASE_KEY).is_none()) {
        with(|k| {
            if k.safe.as_deref() != Some(theirs.as_str()) {
                let theirs: Rc<str> = theirs.into();
                k.safe = Some(theirs.clone());
                k.outside.push(theirs);
                wake();
            }
        });
    }
    let news =
        |k: &mut Kept| !k.writing && !k.looking && read(MARK_KEY).is_some_and(|m| m != k.mark);
    if !with(news) {
        return;
    }
    with(|k| k.looking = true);
    spawn_local(async {
        let got = read_all().await;
        with(|k| {
            k.looking = false;
            // A save of this tab finds out by itself.
            if k.writing {
                return;
            }
            if let Ok((Some(text), Some(mark))) = got {
                if mark != k.mark {
                    let text: Rc<str> = text.into();
                    k.mark = mark;
                    k.text = Some(text.clone());
                    k.outside.push(text);
                } else if let Some(s) = storage() {
                    // The mark in localStorage is an old one.
                    let _ = s.set_item(MARK_KEY, &mark);
                }
            }
        });
        wake();
    });
}

pub fn has_outside() -> bool {
    with(|k| !k.outside.is_empty() || k.again)
}

/// Data saved by others since the last call, and whether a save of this tab
/// gave way to it.
pub fn take_outside() -> (Vec<String>, bool) {
    with(|k| {
        let texts = k.outside.drain(..).map(|t| t.to_string()).collect();
        (texts, std::mem::take(&mut k.again))
    })
}

/// What was taken in is all in the data: no need to find it here again.
pub fn settled() {
    with(|k| {
        if !k.writing && k.waiting.is_none() {
            clear_safe(k);
        }
    });
}

/// Whether closing the tab now would lose a save: it is still being written
/// and was too big for localStorage.
fn at_risk() -> bool {
    with(|k| (k.writing || k.waiting.is_some()) && k.safe.is_none())
}

/// Hear at once when another tab saves, also while this one is idle.
pub fn listen() {
    let heard = Closure::<dyn FnMut()>::new(look).into_js_value();
    if let Some(w) = window() {
        let _ = w.add_event_listener_with_callback("storage", heard.unchecked_ref());
    }
}

/// Let the browser ask before it closes a tab that is still saving.
pub fn guard_closing() {
    let ask = Closure::<dyn FnMut(web_sys::Event)>::new(|event: web_sys::Event| {
        if at_risk() {
            event.prevent_default();
        }
    })
    .into_js_value();
    if let Some(w) = window() {
        let _ = w.add_event_listener_with_callback("beforeunload", ask.unchecked_ref());
    }
}

/// Set a broken copy aside under its own key, as the desktop app renames a
/// file it cannot read.
pub fn keep_aside(key: &str, text: &str) -> bool {
    if with(|k| k.place != Place::Database) {
        return storage().is_some_and(|s| s.set_item(key, text).is_ok());
    }
    let (key, text) = (JsValue::from_str(key), JsValue::from_str(text));
    spawn_local(async move {
        let kept = transaction(&[KEPT], true, |tx| {
            tx.object_store(KEPT)?.put_with_key(&text, &key).map(|_| ())
        });
        if let Err(e) = kept.await {
            tell(e);
        }
    });
    true
}

// --- Attached files

fn tell(trouble: String) {
    with(|k| k.troubles.push(trouble));
    wake();
}

/// What went wrong with attached files, to show.
pub fn take_troubles() -> Vec<String> {
    with(|k| std::mem::take(&mut k.troubles))
}

pub fn file_size(name: &str) -> Option<u64> {
    with(|k| k.sizes.get(name).copied())
}

fn remember(name: &str, bytes: Rc<Vec<u8>>) {
    with(|k| {
        k.files.retain(|(n, _)| n != name);
        k.files.push((name.into(), bytes));
        let mut all: usize = k.files.iter().map(|(_, b)| b.len()).sum();
        while all > IN_MEMORY && k.files.len() > 1 {
            all -= k.files.remove(0).1.len();
        }
    });
}

fn in_memory(name: &str) -> Option<Rc<Vec<u8>>> {
    with(|k| {
        let at = k.files.iter().position(|(n, _)| n == name)?;
        let file = k.files.remove(at);
        let bytes = file.1.clone();
        k.files.push(file);
        Some(bytes)
    })
}

/// The bytes of an attached file.
pub async fn file(name: &str) -> Option<Rc<Vec<u8>>> {
    if let Some(bytes) = in_memory(name) {
        return Some(bytes);
    }
    let mut bytes = None;
    if with(|k| k.place == Place::Database) {
        let got = transaction(&[FILES], false, |tx| {
            tx.object_store(FILES)?.get(&name.into())
        });
        bytes = got
            .await
            .ok()
            .and_then(|r| r.result().ok()?.dyn_into::<Uint8Array>().ok())
            .map(|a| a.to_vec());
    }
    let bytes = bytes.or_else(|| Some(base64_decode(&read(&format!("{FILE_KEY}{name}"))?)))?;
    let bytes = Rc::new(bytes);
    remember(name, bytes.clone());
    Some(bytes)
}

/// The bytes of an attached file if they are in memory. If not, they are
/// fetched, and the window is drawn again then.
pub fn file_now(name: &str) -> Option<Rc<Vec<u8>>> {
    if let Some(bytes) = in_memory(name) {
        return Some(bytes);
    }
    if file_size(name).is_none() || with(|k| k.gone.contains(name)) {
        return None;
    }
    if with(|k| k.loading.insert(name.into())) {
        let name = name.to_string();
        spawn_local(async move {
            let got = file(&name).await.is_some();
            with(|k| {
                k.loading.remove(&name);
                if !got {
                    k.gone.insert(name);
                }
            });
            wake();
        });
    }
    None
}

pub fn on_its_way(name: &str) -> bool {
    with(|k| k.loading.contains(name))
}

/// Hand an attached file to the browser as a download.
pub fn download_file(name: &str, label: &str) {
    let (name, label) = (name.to_string(), label.to_string());
    spawn_local(async move {
        let went = match file(&name).await {
            Some(bytes) => super::download(&label, &bytes, "application/octet-stream"),
            None => Err(tf!(
                "Could not read {path}: {error}",
                path = label,
                error = t(NO_ANSWER)
            )),
        };
        if let Err(e) = went {
            tell(e);
        }
    });
}

async fn keep(name: &str, bytes: &[u8]) -> Result<(), String> {
    if with(|k| k.place == Place::Small) {
        super::write_key(&format!("{FILE_KEY}{name}"), &base64_encode(bytes))?;
    } else {
        let array = Uint8Array::from(bytes);
        transaction(&[FILES, SIZES], true, |tx| {
            tx.object_store(FILES)?.put_with_key(&array, &name.into())?;
            tx.object_store(SIZES)?
                .put_with_key(&(bytes.len() as f64).into(), &name.into())
                .map(|_| ())
        })
        .await?;
    }
    with(|k| k.sizes.insert(name.into(), bytes.len() as u64));
    Ok(())
}

/// Keep a picked file for a task. It comes back with [`take_attached`] once
/// the browser has it, so a task never names a file that is not there.
pub fn attach(task: String, name: String, bytes: Vec<u8>) {
    spawn_local(async move {
        let stored = format!("{}-{name}", &new_id()[..8]);
        let went = keep(&stored, &bytes).await;
        if went.is_ok() {
            remember(&stored, Rc::new(bytes));
        }
        with(|k| {
            k.attached.push(Attached {
                task,
                name,
                stored: went.map(|()| stored),
            })
        });
        wake();
    });
}

pub fn take_attached() -> Vec<Attached> {
    with(|k| std::mem::take(&mut k.attached))
}

fn forget_files(
    work: impl FnOnce(&IdbObjectStore) -> Result<IdbRequest, JsValue> + Clone + 'static,
) {
    if with(|k| k.place != Place::Database) {
        return;
    }
    spawn_local(async move {
        let gone = transaction(&[FILES, SIZES], true, |tx| {
            work.clone()(&tx.object_store(FILES)?)?;
            work(&tx.object_store(SIZES)?).map(|_| ())
        });
        if let Err(e) = gone.await {
            tell(e);
        }
    });
}

pub fn remove_file(name: &str) {
    remove(&format!("{FILE_KEY}{name}"));
    with(|k| {
        k.sizes.remove(name);
        k.files.retain(|(n, _)| n != name);
    });
    let name = JsValue::from_str(name);
    forget_files(move |store| store.delete(&name));
}

pub fn remove_all_files() {
    super::remove_keys_starting(FILE_KEY);
    with(|k| {
        k.sizes.clear();
        k.files.clear();
    });
    forget_files(|store| store.clear());
}
