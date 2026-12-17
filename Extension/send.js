// Send to Dolisty: what the popup, the right-click menu and the keyboard
// shortcut share. A page goes to Dolisty the way the "Save to Dolisty"
// bookmark sends it:
//
// - to the app on this computer (Windows, Linux, Mac) through a
//   `dolisty:add?title=…&url=…&text=…` link, which the app registers when
//   it first starts;
// - or to the web app, opened at `<address>?add&title=…&url=…&text=…`.
//
// The app reads the fields in `core::capture::Capture::from_link`.
//
// Loaded as a plain script by the popup and the background page, and as a
// CommonJS module by the tests (test/send.test.js).

/* global chrome */

const DOLISTY_WEB_APP = "https://dolisty.app/app/";

// Selected text longer than this is cut: links handed to the system stay
// well under the length Windows passes on to an app.
const DOLISTY_TEXT_MAX = 4000;

const DOLISTY_DEFAULTS = { target: "desktop", webAddress: DOLISTY_WEB_APP };

function dolistyClean(s) {
  return String(s == null ? "" : s).trim();
}

/** The query that carries a task: `title=…&url=…&text=…`, empty fields left out. */
function dolistyQuery(fields) {
  let text = dolistyClean(fields.text);
  if (text.length > DOLISTY_TEXT_MAX) {
    text = text.slice(0, DOLISTY_TEXT_MAX).trimEnd() + "…";
  }
  const parts = [];
  for (const [key, value] of [
    ["title", dolistyClean(fields.title)],
    ["url", dolistyClean(fields.url)],
    ["text", text],
  ]) {
    if (value) parts.push(key + "=" + encodeURIComponent(value));
  }
  return parts.join("&");
}

/** Whether an address can carry a page: only web pages are sent as links. */
function dolistyIsWebPage(url) {
  return /^https?:\/\//i.test(dolistyClean(url));
}

/** The web app's address as typed in the options, made usable. */
function dolistyWebBase(address) {
  let base = dolistyClean(address) || DOLISTY_WEB_APP;
  if (!/^[a-z][a-z0-9+.-]*:\/\//i.test(base)) base = "https://" + base;
  base = base.replace(/#.*$/, "");
  // A bare host (`https://dolisty.app`) gets its slash.
  if (/^[a-z]+:\/\/[^/?]+$/i.test(base)) base += "/";
  return base;
}

/** Where a page goes: a `dolisty:` link, or the web app's address. */
function dolistyLink(settings, fields) {
  const s = Object.assign({}, DOLISTY_DEFAULTS, settings || {});
  const query = dolistyQuery(fields);
  if (s.target === "web") {
    const base = dolistyWebBase(s.webAddress);
    const sep = base.includes("?") ? "&" : "?";
    return base + sep + "add" + (query ? "&" + query : "");
  }
  return "dolisty:add?" + query;
}

/** The fields for a page, a link or a selection, from the browser's tab
 * and right-click details. */
function dolistyFields(tab, info) {
  tab = tab || {};
  info = info || {};
  if (info.linkUrl) {
    // A link: its text (Firefox gives it) or its address is the title.
    const title = dolistyClean(info.linkText) || dolistyClean(info.linkUrl);
    return { title, url: info.linkUrl, text: dolistyClean(info.selectionText) };
  }
  const url = dolistyIsWebPage(tab.url) ? tab.url : "";
  return {
    title: dolistyClean(tab.title) || url,
    url,
    text: dolistyClean(info.selectionText),
  };
}

// ---- in the browser ----

async function dolistySettings() {
  try {
    return Object.assign({}, DOLISTY_DEFAULTS, await chrome.storage.sync.get(DOLISTY_DEFAULTS));
  } catch (e) {
    return Object.assign({}, DOLISTY_DEFAULTS);
  }
}

/** The text selected in a tab, if the page lets extensions read it. */
async function dolistySelection(tabId) {
  try {
    const [result] = await chrome.scripting.executeScript({
      target: { tabId },
      func: () => String(getSelection() || ""),
    });
    return dolistyClean(result && result.result);
  } catch (e) {
    // Browser pages, the extension stores, PDFs: nothing to read.
    return "";
  }
}

/** Hand the fields to Dolisty. Resolves to where they went. */
async function dolistySend(tab, fields) {
  const settings = await dolistySettings();
  const link = dolistyLink(settings, fields);
  if (settings.target === "web") {
    await chrome.tabs.create({ url: link, index: tab && tab.index != null ? tab.index + 1 : undefined });
    return "web";
  }
  // The system asks which app opens `dolisty:` links (Dolisty, once it has
  // started once) and the page stays as it is.
  try {
    await chrome.tabs.update(tab.id, { url: link });
  } catch (e) {
    // As the bookmark does it, from the page itself.
    await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: (l) => {
        location.href = l;
      },
      args: [link],
    });
  }
  return "desktop";
}

if (typeof module !== "undefined") {
  module.exports = {
    DOLISTY_WEB_APP,
    DOLISTY_TEXT_MAX,
    dolistyQuery,
    dolistyLink,
    dolistyFields,
    dolistyWebBase,
    dolistyIsWebPage,
  };
}
