# Dolisty in the browser

The same Rust app as the desktop one, compiled to WebAssembly with
[trunk](https://trunkrs.dev) and drawn by egui on a canvas. It is served at
[dolisty.app/app](https://dolisty.app/app/) from `website/app`.

* **Local only.** Tasks (the same JSON as the desktop app's `data.json`)
  and attached files are kept in the browser's IndexedDB, in the database
  `dolisty` (see `src/web/kept.rs`). There is no server and no account. Each
  save also goes into `localStorage` until IndexedDB has it, so closing the
  tab loses nothing. Calendar files and background pictures stay in
  `localStorage`, which holds a few megabytes.
* **Files.** Export downloads the file; Import, Attach a file and Add .ics
  file open the browser's file picker.
* **Reminders** show inside the app, with a sound, and as system notifications
  while the tab is in the background once allowed in Settings. On iPhone
  that needs the app added to the Home Screen first.
* **Phones.** Below 760 points the sidebar becomes a drawer; the page can be
  added to the Home Screen and works offline (`sw.js` caches the app's files).
* **Ollama.** The assistant pane talks to Ollama with `fetch`. Start Ollama
  with `OLLAMA_ORIGINS=https://dolisty.app` (Chrome and Edge; Safari
  blocks a secure page from reaching a local server).
* **Calendar sync** is a work in progress: most calendar servers do not let
  web pages reach them (CORS), so Settings → Calendar sync takes the address
  of a relay you run yourself ([`calendar-relay/`](calendar-relay/README.md)).
  Without one, a calendar that cannot be reached shows a notice once; the
  rest of the app works as usual. No live .ics files in the browser.
* **Not in the browser:** network sync between computers, the global quick add
  shortcut, the tray, the command line, auto export to a folder and the .ics
  copy kept on disk. Another tab of the app picks up changes by itself.

Build:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
Scripts/build_web_app.sh     # builds into website/app
```

Each release does this by itself: `web-app.yml` builds the app and
`website-links.yml` commits it to `website/app` on `master`. Changes here
reach dolisty.app/app with the next release.

`?demo` opens the sample data (nothing saved); `?page=settings` (or any
`DOLISTY_PAGE` value) opens a page, for screenshots and tests.
