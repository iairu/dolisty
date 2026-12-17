# Dolisty translations

One JSON file per language, shared by every Dolisty app (the native app in
`Native/` reads them at build time; the web and mobile apps can import the
same files).

- `en.json` lists every text the interface shows, in English. It is
  generated: run `python3 Scripts/i18n.py` after changing text in the code.
- `<code>.json` maps each English text to its translation. A text that is
  missing (or empty) shows in English, so a new feature can land before its
  translations.
- Keys starting with `@` are notes for translators and are ignored.

## Placeholders

`{name}` slots are filled in by the code and must be kept, unchanged, in the
translation (their order can change): `"Due {date}": "Termín {date}"`. A test
in `Native/src/i18n.rs` checks this for every file.

## Plurals

A text that depends on a count has the English plural as its key and, in
`en.json`, the value `[one, other]`. A translation gives the forms its
language needs, in CLDR order:

| Forms | Languages |
| --- | --- |
| `[other]` | ja, ko, zh-CN, zh-TW, id, vi |
| `[one, other]` (one = 1) | en, de, es, it, hu, nl, sv, tr |
| `[one, other]` (one = 0 or 1) | fr, pt-BR, hi |
| `[one, few, other]` (few = 2–4) | cs, sk |
| `[one, few, many]` | pl, ru, uk |
| `[one, few, other]` | ro |
| `[one, two, other]` | he |
| `[zero, one, two, few, many, other]` | ar |

```json
"{n} tasks": ["{n} úloha", "{n} úlohy", "{n} úloh"]
```

In JavaScript, `new Intl.PluralRules(code).select(n)` gives the category;
map it to the position above.

## In the native app

```rust
use crate::i18n::{t, tf, tn};
ui.label(t("Settings"));
ui.label(tf!("Due {date}", date = date));
ui.label(tn!("{n} task", "{n} tasks", count));
```

`mark("Text")` marks text in a `const` table; call `t()` on it where it is
shown. Settings → Appearance → Language picks the language; "Match the
system" follows the computer's language.

## Adding a language

1. Add `<code>.json` here (copy `en.json` as a start).
2. Add a line to `LANGS` in `Native/src/i18n.rs` with its name, plural rule
   and script.

A right-to-left language (Arabic, Hebrew; Persian or Urdu would follow the
same way) gets `Script::Arabic` or `Script::Hebrew`. Its `is_rtl()` turns on
two things in the desktop and web app: the bidi layout in the patched text
engine (`Native/vendor/epaint`, see its `DOLISTY.md`), and `ui/mirror.rs`,
which mirrors the whole window. The phones mirror on their own. Bundled Noto
fonts cover both scripts, so no system font is needed.
