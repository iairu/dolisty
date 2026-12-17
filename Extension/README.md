# Send to Dolisty (browser extension)

Saves the page you are reading, a link or the text you selected as a task in
Dolisty's Inbox. One Manifest V3 extension for Chrome, Edge, Brave, Opera and
Firefox (140 or newer).

- **Toolbar button** (<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>D</kbd>): shows the
  page's title and the selected text, to change before sending.
- **Right-click menu:** *Send page to Dolisty*, *Send link to Dolisty* and
  *Send "…" to Dolisty* for selected text.
- **<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>S</kbd>** sends the page at once.

It sends what the *Save to Dolisty* bookmark sends, the same way:

- to the Windows, Linux or Mac app through a
  `dolisty:add?title=…&url=…&text=…` link (Dolisty registers the `dolisty:`
  link type when it first starts; the browser asks once whether to open it);
- or, if you choose so in the extension's options, to the web app, opened at
  `https://dolisty.app/app/?add&title=…&url=…&text=…` (or your own address).

The app reads those fields in `Native/src/core/capture.rs`
(`Capture::from_link`). The extension keeps nothing and talks to no server;
its only setting (where pages go) is kept in the browser's extension storage.

## Install

Download `Dolisty-<version>-browser-extension.zip` from the
[latest release](https://github.com/iairu/dolisty/releases) and unzip it.

- **Chrome, Edge, Brave, Opera:** open `chrome://extensions` (`edge://extensions`),
  turn on *Developer mode*, click *Load unpacked* and pick the unzipped folder.
- **Firefox:** open `about:debugging#/runtime/this-firefox`, click
  *Load Temporary Add-on…* and pick `manifest.json` in the folder. Firefox
  keeps it until it closes; a lasting install needs the add-on signed by
  Mozilla (`web-ext sign`).

To try it from a clone, load this `Extension/` folder the same way.

## Files

| File | What it does |
| --- | --- |
| `manifest.json` | The extension. `background.service_worker` is Chrome's, `background.scripts` Firefox's; each browser ignores the other. |
| `send.js` | Builds the links and sends them; shared by every part and the tests |
| `background.js` | The right-click menu and the send-at-once shortcut |
| `popup.html`, `popup.js` | The toolbar button's window |
| `options.html`, `options.js` | Where pages go: the app on this computer or the web app |

## Develop

```sh
node --test Extension/test/*.test.js     # the links match what the app reads
npx web-ext lint --source-dir Extension --ignore-files test dist   # Firefox's checks
Scripts/package_extension.sh             # Extension/dist/Dolisty-<version>-browser-extension.zip
```

The release workflow (`.github/workflows/builds.yml`) packs the extension with
the app's version and adds the zip to each release.
