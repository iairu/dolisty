// The toolbar button: the page's title, its link and the selected text,
// to change before they go to Dolisty.

/* global chrome, dolistyFields, dolistySelection, dolistySend, dolistySettings */

let tab = null;

async function start() {
  [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  const settings = await dolistySettings();
  document.getElementById("where").textContent =
    settings.target === "web"
      ? "Goes to the Dolisty web app."
      : "Goes to the Dolisty app on this computer.";
  if (!tab) return;
  const fields = dolistyFields(tab, { selectionText: await dolistySelection(tab.id) });
  const title = document.getElementById("title");
  title.value = fields.title;
  document.getElementById("text").value = fields.text;
  document.getElementById("url").textContent = fields.url;
  title.focus();
  title.select();
}

document.getElementById("form").addEventListener("submit", async (e) => {
  e.preventDefault();
  if (!tab) return;
  const button = document.getElementById("send");
  button.disabled = true;
  const fields = {
    title: document.getElementById("title").value,
    url: document.getElementById("url").textContent,
    text: document.getElementById("text").value,
  };
  try {
    await dolistySend(tab, fields);
    window.close();
  } catch (err) {
    button.disabled = false;
    document.getElementById("where").textContent = "Could not send: " + err.message;
  }
});

document.getElementById("options").addEventListener("click", (e) => {
  e.preventDefault();
  chrome.runtime.openOptionsPage();
  window.close();
});

// Ctrl+Enter in the notes sends too.
document.getElementById("text").addEventListener("keydown", (e) => {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
    document.getElementById("form").requestSubmit();
  }
});

start();
