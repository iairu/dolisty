// The right-click menu and the "send at once" shortcut. Chrome runs this as
// a service worker (and loads send.js here); Firefox loads both scripts as
// its background page.

/* global chrome, importScripts, dolistyFields, dolistySelection, dolistySend */

if (typeof dolistySend === "undefined" && typeof importScripts === "function") {
  importScripts("send.js");
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({
      id: "dolisty-page",
      title: "Send page to Dolisty",
      contexts: ["page"],
    });
    chrome.contextMenus.create({
      id: "dolisty-selection",
      title: "Send “%s” to Dolisty",
      contexts: ["selection"],
    });
    chrome.contextMenus.create({
      id: "dolisty-link",
      title: "Send link to Dolisty",
      contexts: ["link"],
    });
  });
});

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (!tab) return;
  // A selected text goes with the page it was found on.
  const fields =
    info.menuItemId === "dolisty-link"
      ? dolistyFields(tab, { linkUrl: info.linkUrl, linkText: info.linkText })
      : dolistyFields(tab, { selectionText: info.selectionText });
  dolistySend(tab, fields).catch((e) => console.error("Send to Dolisty:", e));
});

chrome.commands.onCommand.addListener(async (command, tab) => {
  if (command !== "send-page") return;
  if (!tab) {
    [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  }
  if (!tab) return;
  const selectionText = await dolistySelection(tab.id);
  dolistySend(tab, dolistyFields(tab, { selectionText })).catch((e) =>
    console.error("Send to Dolisty:", e)
  );
});
