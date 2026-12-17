//! Translations of the interface.
//!
//! The English text in the code is the key: `t("Add task")` returns the
//! translation for the language picked in Settings, or the English text when
//! the language has none. The translations live in `i18n/<code>.json` at the
//! top of the repository (see `i18n/README.md`), so the web and mobile apps
//! can read the same files.
//!
//! - `t("Text")` for fixed text,
//! - `tf!("Due {date}", date = d)` for text with values in it,
//! - `tn!("{n} task", "{n} tasks", n)` for text that changes with a count.
//!
//! The language is kept per thread, with a process-wide default, so the
//! window (and each UI test, which runs on its own thread) can set its own.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

/// How a language picks between the forms of a counted word. The forms in a
/// catalog are listed in this order (CLDR plural categories).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plural {
    /// One form: Chinese, Japanese, Korean, Indonesian, Vietnamese.
    None,
    /// `[one, other]`, one is exactly 1: English, German, Dutch, Swedish,
    /// Italian, Spanish, Hungarian, Turkish.
    One,
    /// `[one, other]`, one is 0 or 1: French, Portuguese (Brazil), Hindi.
    ZeroOne,
    /// `[one, few, other]`: Czech and Slovak (few is 2 to 4).
    CzechSlovak,
    /// `[one, few, many]`: Russian and Ukrainian.
    EastSlavic,
    /// `[one, few, many]`: Polish.
    Polish,
    /// `[one, few, other]`: Romanian.
    Romanian,
    /// `[zero, one, two, few, many, other]`: Arabic (few is 3 to 10, many
    /// 11 to 99, counted in the last two digits).
    Arabic,
    /// `[one, two, other]`: Hebrew.
    Hebrew,
}

impl Plural {
    /// Which of the catalog's forms fits `n`.
    pub fn form(self, n: i64) -> usize {
        let n = n.unsigned_abs();
        let (m10, m100) = (n % 10, n % 100);
        match self {
            Plural::None => 0,
            Plural::One => usize::from(n != 1),
            Plural::ZeroOne => usize::from(n > 1),
            Plural::CzechSlovak => match n {
                1 => 0,
                2..=4 => 1,
                _ => 2,
            },
            Plural::EastSlavic => {
                if m10 == 1 && m100 != 11 {
                    0
                } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Plural::Polish => {
                if n == 1 {
                    0
                } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Plural::Romanian => {
                if n == 1 {
                    0
                } else if n == 0 || (1..=19).contains(&m100) {
                    1
                } else {
                    2
                }
            }
            Plural::Arabic => match n {
                0 => 0,
                1 => 1,
                2 => 2,
                _ if (3..=10).contains(&m100) => 3,
                _ if (11..=99).contains(&m100) => 4,
                _ => 5,
            },
            Plural::Hebrew => match n {
                1 => 0,
                2 => 1,
                _ => 2,
            },
        }
    }
}

/// The writing system, for the fonts a language needs beyond the bundled ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// Latin, Cyrillic and Greek: the bundled fonts cover them.
    Bundled,
    Japanese,
    Korean,
    ChineseSimplified,
    ChineseTraditional,
    Devanagari,
    /// Written right to left, like Hebrew.
    Arabic,
    /// Written right to left, like Arabic.
    Hebrew,
}

impl Script {
    /// Whether the script is written right to left, and the interface
    /// mirrored for it.
    pub fn is_rtl(self) -> bool {
        matches!(self, Script::Arabic | Script::Hebrew)
    }
}

pub struct Lang {
    /// BCP 47 code, and the catalog's file name.
    pub code: &'static str,
    /// The language's name in the language itself.
    pub name: &'static str,
    /// The name in English.
    pub english: &'static str,
    pub plural: Plural,
    pub script: Script,
    catalog: &'static str,
}

macro_rules! lang {
    ($code:literal, $name:literal, $english:literal, $plural:ident, $script:ident) => {
        Lang {
            code: $code,
            name: $name,
            english: $english,
            plural: Plural::$plural,
            script: Script::$script,
            catalog: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../i18n/",
                $code,
                ".json"
            )),
        }
    };
}

/// Every language, English first.
pub static LANGS: &[Lang] = &[
    lang!("en", "English", "English", One, Bundled),
    lang!("cs", "Čeština", "Czech", CzechSlovak, Bundled),
    lang!("de", "Deutsch", "German", One, Bundled),
    lang!("es", "Español", "Spanish", One, Bundled),
    lang!("fr", "Français", "French", ZeroOne, Bundled),
    lang!("id", "Bahasa Indonesia", "Indonesian", None, Bundled),
    lang!("it", "Italiano", "Italian", One, Bundled),
    lang!("hu", "Magyar", "Hungarian", One, Bundled),
    lang!("nl", "Nederlands", "Dutch", One, Bundled),
    lang!("pl", "Polski", "Polish", Polish, Bundled),
    lang!(
        "pt-BR",
        "Português (Brasil)",
        "Portuguese (Brazil)",
        ZeroOne,
        Bundled
    ),
    lang!("ro", "Română", "Romanian", Romanian, Bundled),
    lang!("sk", "Slovenčina", "Slovak", CzechSlovak, Bundled),
    lang!("sv", "Svenska", "Swedish", One, Bundled),
    lang!("vi", "Tiếng Việt", "Vietnamese", None, Bundled),
    lang!("tr", "Türkçe", "Turkish", One, Bundled),
    lang!("ru", "Русский", "Russian", EastSlavic, Bundled),
    lang!("uk", "Українська", "Ukrainian", EastSlavic, Bundled),
    lang!("hi", "हिन्दी", "Hindi", ZeroOne, Devanagari),
    lang!("ja", "日本語", "Japanese", None, Japanese),
    lang!("ko", "한국어", "Korean", None, Korean),
    lang!(
        "zh-CN",
        "简体中文",
        "Chinese (Simplified)",
        None,
        ChineseSimplified
    ),
    lang!(
        "zh-TW",
        "繁體中文",
        "Chinese (Traditional)",
        None,
        ChineseTraditional
    ),
    lang!("ar", "العربية", "Arabic", Arabic, Arabic),
    lang!("he", "עברית", "Hebrew", Hebrew, Hebrew),
];

/// A catalog entry: one text, or one per plural form.
enum Entry {
    One(&'static str),
    Forms(Vec<&'static str>),
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn parse(json: &str) -> HashMap<&'static str, Entry> {
    let map: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(json).unwrap_or_default();
    let mut out = HashMap::new();
    for (key, value) in map {
        if key.starts_with('@') {
            continue; // notes for translators
        }
        let entry = match value {
            serde_json::Value::String(s) if !s.is_empty() => Entry::One(leak(s)),
            serde_json::Value::Array(forms) => Entry::Forms(
                forms
                    .into_iter()
                    .filter_map(|f| f.as_str().map(|s| leak(s.to_string())))
                    .collect(),
            ),
            _ => continue,
        };
        out.insert(leak(key), entry);
    }
    out
}

fn catalog(index: usize) -> &'static HashMap<&'static str, Entry> {
    static CATALOGS: OnceLock<Vec<OnceLock<HashMap<&'static str, Entry>>>> = OnceLock::new();
    let all = CATALOGS.get_or_init(|| LANGS.iter().map(|_| OnceLock::new()).collect());
    all[index].get_or_init(|| parse(LANGS[index].catalog))
}

static DEFAULT: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static CURRENT: Cell<Option<usize>> = const { Cell::new(None) };
}

fn current_index() -> usize {
    CURRENT
        .with(|c| c.get())
        .unwrap_or_else(|| DEFAULT.load(Ordering::Relaxed))
}

/// The language in use on this thread.
pub fn current() -> &'static Lang {
    &LANGS[current_index()]
}

/// Use `code` (a code from [`LANGS`], or `system`) on this thread, and from
/// now on in threads that have not picked one.
pub fn set(code: &str) {
    let index = index_of(&resolve(code)).unwrap_or(0);
    CURRENT.with(|c| c.set(Some(index)));
    DEFAULT.store(index, Ordering::Relaxed);
}

/// Use `code` on this thread only (tests).
pub fn set_thread(code: &str) {
    let index = index_of(&resolve(code)).unwrap_or(0);
    CURRENT.with(|c| c.set(Some(index)));
}

fn index_of(code: &str) -> Option<usize> {
    LANGS.iter().position(|l| l.code == code)
}

pub fn by_code(code: &str) -> Option<&'static Lang> {
    index_of(code).map(|i| &LANGS[i])
}

/// The language code for a setting: `system` (or empty) becomes the
/// computer's language when Dolisty has it, otherwise English.
pub fn resolve(setting: &str) -> String {
    if setting.is_empty() || setting == "system" {
        return system_locales()
            .iter()
            .find_map(|l| matching(l))
            .unwrap_or("en")
            .to_string();
    }
    matching(setting).unwrap_or("en").to_string()
}

/// The closest language for a locale such as `sk-SK`, `zh-Hant-TW` or `pt_PT`.
pub fn matching(locale: &str) -> Option<&'static str> {
    let locale = locale.replace('_', "-");
    let locale = locale.split(['.', '@']).next().unwrap_or("");
    let lower = locale.to_ascii_lowercase();
    let mut parts = lower.split('-');
    let base = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    let code = match base {
        "zh" => {
            let traditional = rest
                .iter()
                .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"));
            if traditional {
                "zh-TW"
            } else {
                "zh-CN"
            }
        }
        "pt" => "pt-BR",
        // Indonesian's and Hebrew's old codes.
        "in" => "id",
        "iw" => "he",
        other => other,
    };
    by_code(code).map(|l| l.code)
}

fn lookup(index: usize, key: &str) -> Option<&'static Entry> {
    if index == 0 {
        return None;
    }
    catalog(index).get(key)
}

/// The translation of a fixed text.
pub fn t(key: &'static str) -> &'static str {
    keys(tr(key).unwrap_or(key))
}

/// On a Mac, shortcuts are said the Mac way: "⌘Z" where the other systems
/// say "Ctrl+Z" (and German "Strg+Z"). Elsewhere the text as it is.
pub fn keys(text: &'static str) -> &'static str {
    if !cfg!(target_os = "macos") || !(text.contains("Ctrl+") || text.contains("Strg+")) {
        return text;
    }
    use std::sync::Mutex;
    static MAC: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let Ok(mut cache) = MAC.get_or_init(Default::default).lock() else {
        return text;
    };
    cache.entry(text).or_insert_with(|| leak(mac_keys(text)))
}

/// "Ctrl+Y" (redo) becomes "⇧⌘Z", any other "Ctrl+" becomes "⌘".
pub fn mac_keys(text: &str) -> String {
    text.replace("Ctrl+Y", "⇧⌘Z")
        .replace("Ctrl+", "⌘")
        .replace("Strg+", "⌘")
}

/// The translation of a text that is not known at compile time, such as a
/// label kept in data. `None` when the language has none.
pub fn tr(key: &str) -> Option<&'static str> {
    match lookup(current_index(), key)? {
        Entry::One(s) => Some(keys(s)),
        Entry::Forms(f) => f.first().copied().map(keys),
    }
}

/// Marks text for translation where it cannot be translated yet, such as in
/// a `const` table: the text goes to the catalogs, and the code calls
/// [`t`] or [`t_dyn`] on it where it is shown.
pub const fn mark(key: &'static str) -> &'static str {
    key
}

/// Like [`tr`], falling back to the text itself.
pub fn t_dyn(key: &str) -> String {
    tr(key)
        .map(str::to_string)
        .unwrap_or_else(|| key.to_string())
}

/// Put values into `{name}` slots.
pub fn fill(text: &str, args: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let name = &after[..close];
                match args.iter().find(|(n, _)| *n == name) {
                    Some((_, v)) => out.push_str(v),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[close + 1..];
            }
            None => {
                out.push_str(&rest[open..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

/// Used by [`tf!`].
pub fn format(key: &'static str, args: &[(&str, String)]) -> String {
    fill(t(key), args)
}

/// Used by [`tn!`]: the form for `n`, with `{n}` and the other slots filled.
/// The catalog key is the English plural (`other`) form.
pub fn plural(one: &'static str, other: &'static str, n: i64, args: &[(&str, String)]) -> String {
    let index = current_index();
    let text = match lookup(index, other) {
        Some(Entry::One(s)) => s,
        Some(Entry::Forms(forms)) if !forms.is_empty() => {
            let i = LANGS[index].plural.form(n).min(forms.len() - 1);
            forms[i]
        }
        _ => {
            if n == 1 {
                one
            } else {
                other
            }
        }
    };
    let mut all = vec![("n", n.to_string())];
    all.extend(args.iter().cloned());
    fill(keys(text), &all)
}

/// The current language for chrono's month and day names.
pub fn chrono_locale() -> chrono::Locale {
    use chrono::Locale as L;
    match current().code {
        "cs" => L::cs_CZ,
        "de" => L::de_DE,
        "es" => L::es_ES,
        "fr" => L::fr_FR,
        "id" => L::id_ID,
        "it" => L::it_IT,
        "hu" => L::hu_HU,
        "nl" => L::nl_NL,
        "pl" => L::pl_PL,
        "pt-BR" => L::pt_BR,
        "ro" => L::ro_RO,
        "sk" => L::sk_SK,
        "sv" => L::sv_SE,
        "vi" => L::vi_VN,
        "tr" => L::tr_TR,
        "ru" => L::ru_RU,
        "uk" => L::uk_UA,
        "hi" => L::hi_IN,
        "ja" => L::ja_JP,
        "ko" => L::ko_KR,
        "zh-CN" => L::zh_CN,
        "zh-TW" => L::zh_TW,
        "ar" => L::ar_SA,
        "he" => L::he_IL,
        _ => L::en_US,
    }
}

/// Dates with month and day names in the current language. Pass the
/// pattern through [`t`] so each language can order it its own way:
/// `day.lformat(t("%-d %b %Y"))`.
pub trait LocalFormat {
    fn lformat(&self, pattern: &str) -> String;
}

impl LocalFormat for chrono::NaiveDate {
    fn lformat(&self, pattern: &str) -> String {
        self.format_localized(pattern, chrono_locale()).to_string()
    }
}

impl LocalFormat for chrono::NaiveDateTime {
    fn lformat(&self, pattern: &str) -> String {
        use chrono::TimeZone;
        chrono::Utc
            .from_utc_datetime(self)
            .format_localized(pattern, chrono_locale())
            .to_string()
    }
}

impl<Tz: chrono::TimeZone> LocalFormat for chrono::DateTime<Tz>
where
    Tz::Offset: std::fmt::Display,
{
    fn lformat(&self, pattern: &str) -> String {
        self.format_localized(pattern, chrono_locale()).to_string()
    }
}

/// Translated text with values: `tf!("Due {date}", date = d)`.
#[macro_export]
macro_rules! tf {
    ($key:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::format($key, &[$((stringify!($name), ($value).to_string())),*])
    };
}

/// Translated text for a count: `tn!("{n} task", "{n} tasks", count)`.
#[macro_export]
macro_rules! tn {
    ($one:expr, $other:expr, $n:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::plural($one, $other, ($n) as i64, &[$((stringify!($name), ($value).to_string())),*])
    };
}

pub use crate::{tf, tn};

/// The languages the computer (or, in the web app, the browser) prefers.
#[cfg(not(target_arch = "wasm32"))]
fn system_locales() -> Vec<String> {
    sys_locale::get_locales().collect()
}

#[cfg(target_arch = "wasm32")]
fn system_locales() -> Vec<String> {
    web_sys::window()
        .map(|w| {
            w.navigator()
                .languages()
                .iter()
                .filter_map(|l| l.as_string())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plural_rules() {
        let sk: Vec<usize> = [0, 1, 2, 4, 5, 22]
            .iter()
            .map(|n| Plural::CzechSlovak.form(*n))
            .collect();
        assert_eq!(sk, [2, 0, 1, 1, 2, 2]);
        let ru: Vec<usize> = [1, 2, 5, 11, 21, 22, 25, 112]
            .iter()
            .map(|n| Plural::EastSlavic.form(*n))
            .collect();
        assert_eq!(ru, [0, 1, 2, 2, 0, 1, 2, 2]);
        let pl: Vec<usize> = [1, 2, 5, 21, 22, 112]
            .iter()
            .map(|n| Plural::Polish.form(*n))
            .collect();
        assert_eq!(pl, [0, 1, 2, 2, 1, 2]);
        assert_eq!(Plural::ZeroOne.form(0), 0);
        let ar: Vec<usize> = [0, 1, 2, 3, 10, 11, 99, 100, 101, 102, 103, 111]
            .iter()
            .map(|n| Plural::Arabic.form(*n))
            .collect();
        assert_eq!(ar, [0, 1, 2, 3, 3, 4, 4, 5, 5, 5, 3, 4]);
        let he: Vec<usize> = [1, 2, 3, 10, 20]
            .iter()
            .map(|n| Plural::Hebrew.form(*n))
            .collect();
        assert_eq!(he, [0, 1, 2, 2, 2]);
        assert_eq!(Plural::One.form(0), 1);
    }

    #[test]
    fn locales_match() {
        assert_eq!(matching("sk_SK.UTF-8"), Some("sk"));
        assert_eq!(matching("zh-Hant-HK"), Some("zh-TW"));
        assert_eq!(matching("zh-CN"), Some("zh-CN"));
        assert_eq!(matching("pt-PT"), Some("pt-BR"));
        assert_eq!(matching("en-US"), Some("en"));
        assert_eq!(matching("ar-EG"), Some("ar"));
        assert_eq!(matching("iw_IL"), Some("he"));
        assert_eq!(matching("he"), Some("he"));
        assert_eq!(matching("xx"), None);
    }

    #[test]
    fn fills_slots() {
        assert_eq!(
            fill("{a} and {b} {c}", &[("a", "1".into()), ("b", "2".into())]),
            "1 and 2 {c}"
        );
        assert_eq!(fill("brace {", &[]), "brace {");
    }

    #[test]
    fn translates_on_this_thread() {
        set_thread("sk");
        assert_eq!(current().code, "sk");
        assert_eq!(t("Settings"), "Nastavenia");
        assert_eq!(tn!("{n} task", "{n} tasks", 3), "3 úlohy");
        assert_eq!(tn!("{n} task", "{n} tasks", 5), "5 úloh");
        set_thread("en");
        assert_eq!(t("Settings"), "Settings");
        assert_eq!(tn!("{n} task", "{n} tasks", 1), "1 task");
    }

    /// Every catalog parses, and keeps the `{slots}` of the English text.
    #[test]
    fn catalogs_keep_slots() {
        fn slots(s: &str) -> Vec<String> {
            let mut v: Vec<String> = s
                .split('{')
                .skip(1)
                .filter_map(|p| p.split_once('}').map(|(n, _)| n.to_string()))
                .collect();
            v.sort();
            v.dedup();
            v
        }
        let mut bad = Vec::new();
        for lang in LANGS.iter().skip(1) {
            let map: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(lang.catalog).unwrap_or_else(|e| panic!("{}: {e}", lang.code));
            for (key, value) in map {
                if key.starts_with('@') {
                    continue;
                }
                let texts: Vec<String> = match value {
                    serde_json::Value::String(s) => vec![s],
                    serde_json::Value::Array(a) => a
                        .into_iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect(),
                    _ => vec![],
                };
                for text in texts {
                    // A plural form may leave out {n} ("one task" for 1).
                    let mut want = slots(&key);
                    let got = slots(&text);
                    if !got.contains(&"n".to_string()) {
                        want.retain(|s| s != "n");
                    }
                    if want != got {
                        bad.push(format!("{}: {key:?} -> {text:?}", lang.code));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "slots differ:\n{}", bad.join("\n"));
    }
}
