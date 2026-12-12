# Website translations

One JSON file per language translates the home page, the feature gaps page and the two open letters. `Scripts/website_i18n.mjs` builds the translated pages from them (see `website/README.md`).

* `en.json` is written by the script: every English string, in page order. Do not edit it; change the English page instead and rerun the script.
* `<code>.json` (`de`, `pt-BR`, `zh-TW`, ...) maps each English string to its translation. The codes and language names match the app and the docs.

Rules for a translation:

* Keep every tag from the English string, with the same attributes, in an order that reads naturally. Keep `{0}`, `{1}`, ... exactly; they are numbers filled in from the English page.
* Leave product names (Dolisty, Todoist, Things, Dropbox, ...), file names and paths, keyboard keys and code as they are. Quick-add examples such as `Pay rent fri p1 #Home` stay in English, since quick add only understands English.
* Use the app's own terms for its views and features (Today, Upcoming, Someday, Plan my day, ...), as in `Strings/` and the docs.
* `<span class="nw">` and `<em class="nw">` in the headline are phrases kept on one line on wide screens in Chinese, Japanese and Korean, so keep them short there.

When the English pages change, run `node Scripts/website_i18n.mjs --check` to list the strings each language is missing; until they are translated they show in English.
