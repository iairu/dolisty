/* global chrome, dolistySettings, DOLISTY_WEB_APP */

async function load() {
  const s = await dolistySettings();
  for (const radio of document.querySelectorAll("input[name=target]")) {
    radio.checked = radio.value === s.target;
  }
  document.getElementById("webAddress").value = s.webAddress || DOLISTY_WEB_APP;
}

async function save() {
  const target = document.querySelector("input[name=target]:checked");
  await chrome.storage.sync.set({
    target: target ? target.value : "desktop",
    webAddress: document.getElementById("webAddress").value.trim() || DOLISTY_WEB_APP,
  });
  document.getElementById("saved").textContent = "Saved.";
}

for (const input of document.querySelectorAll("input")) {
  input.addEventListener("change", save);
}

load();
