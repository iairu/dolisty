// node --test Extension/test
const test = require("node:test");
const assert = require("node:assert");
const s = require("../send.js");

test("desktop link carries the fields the app reads", () => {
  const link = s.dolistyLink({ target: "desktop" }, {
    title: "Rust & egui: a+b?",
    url: "https://example.com/a?b=1&c=2",
    text: " picked text \n",
  });
  assert.strictEqual(
    link,
    "dolisty:add?title=Rust%20%26%20egui%3A%20a%2Bb%3F&url=https%3A%2F%2Fexample.com%2Fa%3Fb%3D1%26c%3D2&text=picked%20text"
  );
});

test("empty fields are left out", () => {
  assert.strictEqual(s.dolistyLink({}, { title: "Only", url: "", text: "" }), "dolisty:add?title=Only");
});

test("web app link", () => {
  assert.strictEqual(
    s.dolistyLink({ target: "web" }, { title: "T", url: "https://x.y/" }),
    "https://dolisty.app/app/?add&title=T&url=https%3A%2F%2Fx.y%2F"
  );
  assert.strictEqual(
    s.dolistyLink({ target: "web", webAddress: "my.host" }, { title: "T" }),
    "https://my.host/?add&title=T"
  );
  assert.strictEqual(
    s.dolistyLink({ target: "web", webAddress: "http://localhost:8080/app/?x=1#top" }, { title: "T" }),
    "http://localhost:8080/app/?x=1&add&title=T"
  );
});

test("long selections are cut", () => {
  const link = s.dolistyLink({}, { title: "T", text: "a".repeat(s.DOLISTY_TEXT_MAX + 50) });
  const text = decodeURIComponent(link.split("text=")[1]);
  assert.strictEqual(text.length, s.DOLISTY_TEXT_MAX + 1);
  assert.ok(text.endsWith("…"));
});

test("fields from a tab, a selection and a link", () => {
  const tab = { title: "Page", url: "https://p.example/" };
  assert.deepStrictEqual(s.dolistyFields(tab, { selectionText: "sel" }), {
    title: "Page", url: "https://p.example/", text: "sel",
  });
  assert.deepStrictEqual(s.dolistyFields(tab, { linkUrl: "https://l.example/", linkText: "Read me" }), {
    title: "Read me", url: "https://l.example/", text: "",
  });
  assert.deepStrictEqual(s.dolistyFields(tab, { linkUrl: "https://l.example/" }).title, "https://l.example/");
  // Browser pages are not sent as links.
  assert.deepStrictEqual(s.dolistyFields({ title: "New Tab", url: "chrome://newtab/" }), {
    title: "New Tab", url: "", text: "",
  });
});
