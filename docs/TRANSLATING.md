# Translating the documentation

The English pages in `docs/en/` are the source. Each language has a copy of every page in
`docs/<code>/`, with the same file names, and `docs/i18n/<code>.json` for the page frame
(header, sidebar, search, footer). `node Scripts/website_docs.mjs` builds English at `/docs` and
each language at `/<code>/docs` (lower case: `/pt-br/docs`, `/zh-cn/docs`, `/zh-tw/docs`).

Codes: `cs de es fr id it hu nl pl pt-BR ro sk sv vi tr ru uk hi ja ko zh-CN zh-TW`.

## What to translate

For every file in `docs/en/` (`index.html`, the ten `<section>.html` files and every
`<section>/<page>.html`, 58 in all), write the same path under `docs/<code>/`.

* **Front matter.** Translate the values of `title`, `nav`, `seo` and `description`. Keep the keys
  in English, and copy `new: 0.5.7` unchanged. Keep `description` under about 160 characters
  (about 80 for Chinese, Japanese and Korean), because search engines show it as the snippet.
  Write `seo` as the phrase people in that language would type into a search engine.
* **Everything a reader sees:** paragraphs, list items, table cells, headings, `<figcaption>`,
  the `alt` text of every image, `data-label="…"` on platform panels, FAQ questions and answers.
* **Interface labels** (usually in `<span class="path">…</span>`, `<b>` or `<em>`): use the
  app's own translation, so the docs say exactly what the reader sees on screen. Look up the
  English text in `i18n/<code>.json` at the repository root. Each key is the English text and its
  value is the translation, for example `"Settings": "Einstellungen"`. Use the value from that file
  when the text is there. Translate it yourself only when it is not.
* **`docs/i18n/<code>.json`.** Copy `docs/i18n/en.json` and translate every value. Keep the
  keys and the `{placeholders}` (`{q}`, `{issues}`, `{v}`, `{date}`). Keep the `<a href="{issues}">`
  in `searchNone`, and translate only the text inside it.

## What to keep exactly as it is

* **The HTML structure.** Keep the same tags, the same classes and the same `h2`/`h3` headings,
  in the same order and the same number. Heading anchors are taken from the English page by
  position, so a link like `/docs/tasks/quick-add#durations` works in every language. Do not add
  or remove headings, and do not add `id`s.
* Platform selectors: `<div class="os">`, `<div data-os="…">`, `<!-- /panel -->` and `<!-- /os -->`.
* Every `href` and `src`. Internal links stay `/docs/...`; the build points them at the
  reader's language.
* Everything inside `<code>`, `<pre>` and `<kbd>`: commands, paths, file names, JSON, key names
  and quick-add examples. Quick-add words such as `tomorrow` and `every friday` are English in
  every interface language, and the pages say so.
* Product and brand names: Dolisty, Google Calendar, Dropbox, WebDAV, Ollama, Claude, Todoist,
  GitHub, iCloud, Windows, macOS, Linux, Android, iPhone, iPad, and so on.

## Style

Write as a native speaker would write a good software manual, not a word-for-word translation.
Keep it short, plain and friendly, like the English. Address the reader the way the app does in
that language (check `i18n/<code>.json`: for example, German uses "du" or "Sie", and Czech
uses "vy" or "ty"), and use the same terms everywhere.

## Check

```
node Scripts/website_docs.mjs <code>
```

It must print `ok: <code> 58/58 pages`, with no warnings for that language. Warnings about
headings mean that a page has a different number of `h2`/`h3` headings than the English page.
