//! The computer's own fonts, on the desktop: for characters the bundled
//! fonts lack (Thai, Bengali, colour emoji…), and for the interface font a
//! person picks in Settings.
//!
//! Listing the installed fonts can take a good part of a second, so one
//! worker thread does it, and only once something asks. The window never
//! waits: a character is a box, and the font list says so, until the answer
//! is there and the window is drawn again.

use eframe::egui::epaint::text::{
    Blob, FallbackRequest, FontInsert, FontPriority, FontProvider, HintingTarget, InsertFontFamily,
    Tag, VariationCoords,
};
use eframe::egui::{self, FontData, FontFamily};
use fontique::{
    Collection, CollectionOptions, FallbackKey, FamilyInfo, FontStyle, FontWeight, FontWidth,
    GenericFamily, Language, SourceCache, SourceCacheOptions, SourceKind,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// What kind of letters a font has, for the filters of the font list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Serif,
    Sans,
    Mono,
}

/// An installed font family that can be the interface font.
#[derive(Clone, Debug, PartialEq)]
pub struct Family {
    pub name: String,
    pub kind: Kind,
}

/// One weight of a font: its file, and where in it.
#[derive(Clone)]
pub struct Face {
    pub blob: Blob,
    pub index: u32,
    /// Settings of a variable font, such as its weight.
    pub coords: Vec<([u8; 4], f32)>,
}

impl Face {
    /// The font as egui takes it, its letters fitted to pixels by `hinting`.
    pub fn data(&self, hinting: HintingTarget) -> FontData {
        let mut data = FontData::from_blob(self.blob.clone(), self.index);
        data.tweak.hinting_target = hinting;
        data.tweak.coords =
            VariationCoords::new(self.coords.iter().map(|(tag, v)| (Tag::new(tag), *v)));
        data
    }
}

/// The interface font in the three weights Dolisty uses.
#[derive(Clone)]
pub struct Faces {
    pub family: String,
    pub regular: Face,
    pub semibold: Face,
    pub bold: Face,
}

impl PartialEq for Faces {
    fn eq(&self, other: &Self) -> bool {
        self.family == other.family
    }
}

/// How far a question to the worker is.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer<T> {
    /// The window is drawn again when it is there.
    Pending,
    /// This computer has no such font.
    Missing,
    Ready(T),
}

enum Ask {
    /// A font that has this character, for text in this language.
    Char(char, String),
    List,
    Preview(String),
    Faces(String),
}

#[derive(Default)]
struct State {
    worker: Option<Sender<Ask>>,
    ctx: Option<egui::Context>,
    asked: HashSet<char>,
    /// Fonts found for missing characters: whether it is a colour emoji
    /// font, its name and its file.
    found: Vec<(bool, String, Face)>,
    list: Option<Arc<Vec<Family>>>,
    list_asked: bool,
    previews: HashMap<String, Option<Face>>,
    previews_asked: HashSet<String>,
    faces: HashMap<String, Option<Arc<Faces>>>,
    faces_asked: HashSet<String>,
    /// The file that remembers where the interface font is.
    remembered: Option<PathBuf>,
}

fn state() -> MutexGuard<'static, State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn ask(&mut self, what: Ask) {
        let worker = self.worker.get_or_insert_with(|| {
            let (tx, rx) = channel();
            let started = std::thread::Builder::new()
                .name("fonts".into())
                .spawn(move || work(rx));
            if let Err(e) = started {
                eprintln!("could not look for fonts: {e}");
            }
            tx
        });
        let _ = worker.send(what);
    }
}

/// Look for characters the bundled fonts lack among the computer's fonts,
/// and draw `ctx` again when the worker found something. `remembered` is the
/// file that keeps where the interface font is, so that the next start has
/// it at once.
pub fn install(ctx: &egui::Context, remembered: Option<PathBuf>) {
    let mut s = state();
    s.ctx = Some(ctx.clone());
    s.remembered = remembered;
    drop(s);
    ctx.set_font_providers(providers());
}

fn providers() -> Vec<Arc<dyn FontProvider>> {
    vec![
        Arc::new(crate::ui::theme::BundledScripts),
        Arc::new(SystemFonts),
    ]
}

/// The font family that draws text in the installed font `name`, once
/// [`preview`] says that it is there.
pub fn preview_family(name: &str) -> FontFamily {
    FontFamily::Name(format!("{PREVIEW}{name}").into())
}

const PREVIEW: &str = "installed:";

struct SystemFonts;

impl FontProvider for SystemFonts {
    fn fonts_for_family(&self, family: &FontFamily) -> Vec<FontInsert> {
        let FontFamily::Name(name) = family else {
            return Vec::new();
        };
        let Some(installed) = name.strip_prefix(PREVIEW) else {
            return Vec::new();
        };
        let s = state();
        let Some(Some(face)) = s.previews.get(installed) else {
            return Vec::new();
        };
        vec![insert(name.to_string(), face, family)]
    }

    fn font_for(&self, request: &FallbackRequest<'_>) -> Option<FontInsert> {
        let c = request.cluster.chars().next()?;
        let mut s = state();
        let emoji = is_emoji(c);
        let known = s
            .found
            .iter()
            .find(|(colour, _, face)| *colour == emoji && has_char(face, c));
        if let Some((_, name, face)) = known {
            return Some(insert(name.clone(), face, request.family));
        }
        if s.asked.insert(c) {
            let language = crate::i18n::current().code.to_string();
            s.ask(Ask::Char(c, language));
        }
        None
    }
}

fn insert(name: String, face: &Face, family: &FontFamily) -> FontInsert {
    FontInsert::new(
        &name,
        face.data(HintingTarget::default()),
        vec![InsertFontFamily {
            family: family.clone(),
            priority: FontPriority::Lowest,
        }],
    )
}

/// Every installed family that can show the interface, by name. `None` while
/// the worker reads them.
pub fn list() -> Option<Arc<Vec<Family>>> {
    let mut s = state();
    if s.list.is_none() && !s.list_asked {
        s.list_asked = true;
        s.ask(Ask::List);
    }
    s.list.clone()
}

/// Whether [`preview_family`] can be used for this font yet.
pub fn preview(name: &str) -> bool {
    let mut s = state();
    if let Some(face) = s.previews.get(name) {
        return face.is_some();
    }
    if s.previews_asked.insert(name.to_string()) {
        s.ask(Ask::Preview(name.to_string()));
    }
    false
}

/// The interface font `name`. At the first call of a start it comes straight
/// from its file, whose place was remembered.
pub fn faces(name: &str) -> Answer<Arc<Faces>> {
    let mut s = state();
    if let Some(found) = s.faces.get(name) {
        return match found {
            Some(faces) => Answer::Ready(faces.clone()),
            None => Answer::Missing,
        };
    }
    if !s.faces_asked.insert(name.to_string()) {
        return Answer::Pending;
    }
    let remembered = s.remembered.as_deref().and_then(|file| recall(file, name));
    if let Some(faces) = remembered {
        let faces = Arc::new(faces);
        s.faces.insert(name.to_string(), Some(faces.clone()));
        return Answer::Ready(faces);
    }
    s.ask(Ask::Faces(name.to_string()));
    Answer::Pending
}

// ---- where the interface font is --------------------------------------

#[derive(Serialize, Deserialize)]
struct Remembered {
    family: String,
    /// Regular, semibold, bold.
    faces: Vec<RememberedFace>,
}

#[derive(Serialize, Deserialize)]
struct RememberedFace {
    path: PathBuf,
    index: u32,
    coords: Vec<([u8; 4], f32)>,
}

fn recall(file: &Path, family: &str) -> Option<Faces> {
    let kept: Remembered = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    if kept.family != family || kept.faces.len() != 3 {
        return None;
    }
    let mut read: Vec<(PathBuf, Blob)> = Vec::new();
    let mut faces = kept.faces.into_iter().map(|f| {
        let known = read.iter().find(|(path, _)| *path == f.path);
        let blob = match known {
            Some((_, blob)) => blob.clone(),
            None => {
                let blob: Blob = Arc::new(std::fs::read(&f.path).ok()?);
                read.push((f.path, blob.clone()));
                blob
            }
        };
        let face = Face {
            blob,
            index: f.index,
            coords: f.coords,
        };
        // The file may be another font by now.
        shows_latin(&face).then_some(face)
    });
    Some(Faces {
        family: family.to_string(),
        regular: faces.next()??,
        semibold: faces.next()??,
        bold: faces.next()??,
    })
}

// ---- the worker -------------------------------------------------------

struct Installed {
    collection: Collection,
    sources: SourceCache,
}

fn work(asked: Receiver<Ask>) {
    let mut fonts: Option<Installed> = None;
    while let Ok(first) = asked.recv() {
        let fonts = fonts.get_or_insert_with(|| Installed {
            collection: Collection::new(CollectionOptions {
                shared: false,
                system_fonts: true,
            }),
            sources: SourceCache::new(SourceCacheOptions::default()),
        });
        // Everything that waits is answered at once: each new font makes
        // egui lay out its text again.
        let mut new_chars = false;
        let mut next = Some(first);
        while let Some(ask) = next {
            // A broken font file must not end the search for good.
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                answer(fonts, ask)
            }));
            new_chars |= done.unwrap_or(false);
            next = asked.try_recv().ok();
        }
        let ctx = state().ctx.clone();
        if let Some(ctx) = ctx {
            if new_chars {
                ctx.set_font_providers(providers());
            }
            ctx.request_repaint();
        }
    }
}

/// Answer one question; whether a font for missing characters was found.
fn answer(fonts: &mut Installed, ask: Ask) -> bool {
    match ask {
        Ask::Char(c, language) => {
            let emoji = is_emoji(c);
            let known = |s: &State| {
                s.found
                    .iter()
                    .any(|(colour, _, face)| *colour == emoji && has_char(face, c))
            };
            // A font found for the last character may have this one too.
            if known(&state()) {
                return true;
            }
            match fonts.with_char(c, &language) {
                Some((name, face)) => {
                    state().found.push((emoji, name, face));
                    true
                }
                None => false,
            }
        }
        Ask::List => {
            let list = Arc::new(fonts.families());
            state().list = Some(list);
            false
        }
        Ask::Preview(name) => {
            let face = fonts.weight(&name, 400.0).map(|(face, _)| face);
            state().previews.insert(name, face);
            false
        }
        Ask::Faces(name) => {
            let found = fonts.faces(&name);
            let (faces, kept) = match found {
                Some((faces, kept)) => (Some(Arc::new(faces)), kept),
                None => (None, None),
            };
            let file = {
                let mut s = state();
                s.faces.insert(name, faces);
                s.remembered.clone()
            };
            if let (Some(file), Some(kept)) = (file, kept) {
                // Without it the next start shows Dolisty's fonts for a moment.
                if let Ok(text) = serde_json::to_vec(&kept) {
                    let _ = std::fs::write(file, text);
                }
            }
            false
        }
    }
}

impl Installed {
    fn load(&mut self, family: &FamilyInfo, weight: f32) -> Option<(Face, Option<PathBuf>)> {
        let weight = FontWeight::new(weight);
        let info = family.match_font(FontWidth::NORMAL, FontStyle::Normal, weight, false)?;
        let synthesis = info.synthesis(FontWidth::NORMAL, FontStyle::Normal, weight);
        let (blob, _) = info.load(Some(&mut self.sources))?.into_raw_parts();
        let path = match info.source().kind() {
            SourceKind::Path(path) => Some(path.to_path_buf()),
            SourceKind::Memory(_) => None,
        };
        Some((
            Face {
                blob,
                index: info.index(),
                coords: synthesis
                    .variation_settings()
                    .iter()
                    .map(|(tag, v)| (tag.to_be_bytes(), *v))
                    .collect(),
            },
            path,
        ))
    }

    fn weight(&mut self, name: &str, weight: f32) -> Option<(Face, Option<PathBuf>)> {
        let family = self.collection.family_by_name(name)?;
        self.load(&family, weight)
    }

    fn faces(&mut self, name: &str) -> Option<(Faces, Option<Remembered>)> {
        let mut kept = Vec::new();
        let mut one = |weight| {
            let (face, path) = self.weight(name, weight)?;
            if let Some(path) = path {
                kept.push(RememberedFace {
                    path,
                    index: face.index,
                    coords: face.coords.clone(),
                });
            }
            shows_latin(&face).then_some(face)
        };
        let faces = Faces {
            family: name.to_string(),
            regular: one(400.0)?,
            semibold: one(600.0)?,
            bold: one(700.0)?,
        };
        let kept = (kept.len() == 3).then(|| Remembered {
            family: name.to_string(),
            faces: kept,
        });
        Some((faces, kept))
    }

    fn families(&mut self) -> Vec<Family> {
        let names: Vec<String> = self
            .collection
            .family_names()
            // Private ones of macOS, and the sideways ones of Windows.
            .filter(|n| !n.starts_with('.') && !n.starts_with('@'))
            .map(str::to_string)
            .collect();
        let mut out: Vec<Family> = names
            .into_iter()
            .filter_map(|name| {
                let (face, _) = self.weight(&name, 400.0)?;
                let kind = kind_of(&face, &name)?;
                Some(Family { name, kind })
            })
            .collect();
        out.sort_by_cached_key(|f| f.name.to_lowercase());
        out.dedup_by(|a, b| a.name == b.name);
        out
    }

    /// A font with a glyph for `c`, as the system would pick it for text in
    /// `language`.
    fn with_char(&mut self, c: char, language: &str) -> Option<(String, Face)> {
        let mut ids = Vec::new();
        if is_emoji(c) {
            ids.extend(self.collection.generic_families(GenericFamily::Emoji));
            // Systems that do not say which font has the emoji.
            for name in ["Segoe UI Emoji", "Apple Color Emoji", "Noto Color Emoji"] {
                ids.extend(self.collection.family_id(name));
            }
        } else {
            if let Some(script) = script_of(c) {
                for locale in locales(script, language) {
                    let key = FallbackKey::new(script, Language::parse(&locale).ok().as_ref());
                    ids.extend(self.collection.fallback_families(key));
                }
            } else {
                for generic in [
                    GenericFamily::SansSerif,
                    GenericFamily::SystemUi,
                    GenericFamily::Math,
                ] {
                    ids.extend(self.collection.generic_families(generic));
                }
                // Punctuation of Chinese, Japanese and Korean.
                for locale in locales(HAN, language) {
                    let key = FallbackKey::new(HAN, Language::parse(&locale).ok().as_ref());
                    ids.extend(self.collection.fallback_families(key));
                }
            }
        }
        let mut seen = HashSet::new();
        ids.retain(|id| seen.insert(*id));
        // The system's list may lack a script it has a font for: then any
        // installed font will do.
        let rest: Vec<_> = self
            .collection
            .family_ids()
            .filter(|id| !seen.contains(id))
            .collect();
        ids.into_iter().chain(rest).find_map(|id| {
            let family = self.collection.family(id)?;
            if family.name().starts_with('@') {
                return None;
            }
            let (face, _) = self.load(&family, 400.0)?;
            (has_char(&face, c) && has_colour(&face) == is_emoji(c)).then(|| {
                (
                    format!("found:{}:{}", family.name(), face.index),
                    face,
                )
            })
        })
    }
}

const HAN: fontique::Script = fontique::Script::from_bytes(*b"Hani");

/// The languages to ask the system's list with, best first. Only Han needs
/// more than one: its fonts are made for one language each, and lack
/// characters of the others.
fn locales(script: fontique::Script, language: &str) -> Vec<String> {
    let mut out = vec![language.to_string()];
    if script == HAN {
        // fontique takes zh-CN for "any language" and may answer with the
        // Japanese font; zh-SG is Simplified Chinese as well.
        if language == "zh-CN" {
            out[0] = "zh-SG".into();
        }
        for other in ["zh-SG", "zh-TW", "ja", "ko"] {
            if out[0] != other {
                out.push(other.into());
            }
        }
    }
    out
}

/// The script of a character; `None` for punctuation, symbols and the like.
fn script_of(c: char) -> Option<fontique::Script> {
    use unicode_script::{Script, UnicodeScript};
    match c.script() {
        Script::Common | Script::Inherited | Script::Unknown => None,
        script => fontique::Script::parse(script.short_name()).ok(),
    }
}

fn is_emoji(c: char) -> bool {
    egui::epaint::text::has_emoji_presentation(c.encode_utf8(&mut [0; 4]))
}

fn parsed(face: &Face) -> Option<skrifa::FontRef<'_>> {
    skrifa::FontRef::from_index((*face.blob).as_ref(), face.index).ok()
}

/// Whether the font can draw `c`.
fn has_char(face: &Face, c: char) -> bool {
    use skrifa::MetadataProvider;
    let Some(font) = parsed(face) else {
        return false;
    };
    font.charmap()
        .map(c)
        .is_some_and(|id| id != skrifa::GlyphId::NOTDEF)
}

fn has_colour(face: &Face) -> bool {
    use skrifa::raw::TableProvider;
    parsed(face).is_some_and(|f| f.colr().is_ok() || f.sbix().is_ok() || f.cbdt().is_ok())
}

/// Whether the interface can be read in this font: letters and digits, and
/// not pictures in their place.
fn shows_latin(face: &Face) -> bool {
    use skrifa::raw::TableProvider;
    let symbols = parsed(face)
        .and_then(|f| f.os2().ok().and_then(|os2| os2.ul_code_page_range_1()))
        .is_some_and(|pages| pages & (1 << 31) != 0 && pages & 1 == 0);
    !symbols && "aegzAGZ059.,".chars().all(|c| has_char(face, c))
}

/// Fonts with pictures where the letters should be that do not say so
/// themselves.
fn draws_pictures(name: &str) -> bool {
    let name = name.to_lowercase();
    ["dingbat", "wingding", "webding", "symbol", "d050000l"]
        .iter()
        .any(|n| name.contains(n))
}

/// Serif, sans serif or monospaced; `None` for a font that cannot show the
/// interface. The font says it itself (its PANOSE numbers); where it does
/// not, its name often does.
fn kind_of(face: &Face, name: &str) -> Option<Kind> {
    use skrifa::raw::TableProvider;
    if !shows_latin(face) || has_colour(face) || draws_pictures(name) {
        return None;
    }
    let font = parsed(face)?;
    let panose = font
        .os2()
        .ok()
        .map(|os2| os2.panose_10().to_vec())
        .unwrap_or_default();
    let of = |i: usize| panose.get(i).copied().unwrap_or(0);
    let fixed = font.post().is_ok_and(|post| post.is_fixed_pitch() != 0);
    let name = name.to_lowercase();
    if fixed || (of(0) == 2 && of(3) == 9) || name.contains("mono") {
        return Some(Kind::Mono);
    }
    if of(0) == 2 && of(1) >= 2 {
        // 2 to 10 have serifs, 11 to 15 none.
        return Some(if of(1) <= 10 { Kind::Serif } else { Kind::Sans });
    }
    let serif = (name.contains("serif") && !name.contains("sans"))
        || ["times", "georgia", "garamond", "roman", "slab", "bookman"]
            .iter()
            .any(|n| name.contains(n));
    Some(if serif { Kind::Serif } else { Kind::Sans })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(bytes: &'static [u8]) -> Face {
        Face {
            blob: Arc::new(bytes),
            index: 0,
            coords: Vec::new(),
        }
    }

    #[test]
    fn kinds_of_fonts() {
        let sans = face(include_bytes!("../assets/fonts/InstrumentSans-Regular.ttf"));
        let mono = face(include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"));
        assert_eq!(kind_of(&sans, "Instrument Sans"), Some(Kind::Sans));
        assert_eq!(kind_of(&mono, "JetBrains Mono"), Some(Kind::Mono));
        // Only the extra letters: nothing to read the interface in.
        let ext = face(include_bytes!(
            "../assets/fonts/InstrumentSans-Regular-ext.ttf"
        ));
        assert_eq!(kind_of(&ext, "Instrument Sans"), None);
        assert_eq!(kind_of(&sans, "ITC Zapf Dingbats"), None);
        let broken = face(b"not a font");
        assert_eq!(kind_of(&broken, "Broken"), None);
    }

    #[test]
    fn han_asks_for_the_own_language_first() {
        assert_eq!(locales(HAN, "ja")[0], "ja");
        assert_eq!(locales(HAN, "zh-CN"), ["zh-SG", "zh-TW", "ja", "ko"]);
        assert_eq!(script_of('日'), Some(HAN));
        assert_eq!(script_of('、'), None);
        assert_eq!(locales(script_of('ก').unwrap(), "sk"), ["sk"]);
    }

    #[test]
    fn emoji_are_told_from_symbols() {
        assert!(is_emoji('🎉'));
        assert!(!is_emoji('✔'));
        assert!(!is_emoji('⌘'));
        assert!(!is_emoji('5'));
    }

    #[test]
    fn the_interface_font_is_found_again_at_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let font = dir.path().join("font.ttf");
        std::fs::write(
            &font,
            include_bytes!("../assets/fonts/InstrumentSans-Regular.ttf"),
        )
        .unwrap();
        let file = dir.path().join("interface-font.json");
        let one = || RememberedFace {
            path: font.clone(),
            index: 0,
            coords: vec![(*b"wght", 400.0)],
        };
        let kept = Remembered {
            family: "Instrument".into(),
            faces: vec![one(), one(), one()],
        };
        std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
        let faces = recall(&file, "Instrument").expect("found");
        assert_eq!(faces.regular.coords, [(*b"wght", 400.0)]);
        // Another font was picked, or the file is gone or damaged.
        assert!(recall(&file, "Arial").is_none());
        std::fs::write(&font, b"damaged").unwrap();
        assert!(recall(&file, "Instrument").is_none());
        std::fs::remove_file(&font).unwrap();
        assert!(recall(&file, "Instrument").is_none());
    }

    /// The fonts of the computer that runs the test, if it has any.
    #[test]
    fn installed_fonts_are_listed_and_load() {
        let mut fonts = Installed {
            collection: Collection::new(CollectionOptions {
                shared: false,
                system_fonts: true,
            }),
            sources: SourceCache::new(SourceCacheOptions::default()),
        };
        let families = fonts.families();
        for f in families.iter().take(12) {
            assert!(fonts.faces(&f.name).is_some(), "{} does not load", f.name);
        }
    }
}
