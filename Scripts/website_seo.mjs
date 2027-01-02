#!/usr/bin/env node
// Builds the SEO parts of dolisty.app from website/index.html, the one source of truth:
//   - prerenders the comparison bars and table into index.html (so it reads without JavaScript)
//   - writes the JSON-LD block into index.html (SoftwareApplication, WebApplication, FAQ...)
//   - writes website/vs/<app>.html, one comparison page per competitor
//   - prerenders the matrix of website/feature-gaps.html, for crawlers that run no JavaScript
//   - writes website/guides.html and website/guides/<slug>.html from Scripts/website_guides.mjs
//   - writes website/llms-full.txt: the FAQ, comparison, guides and English docs as plain text
//   - writes website/404.html and website/sitemap.xml
// Run after changing the comparison data (CMP) or the FAQ on the home page:
//   node Scripts/website_seo.mjs
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build as buildTranslations, translatedPages } from "./website_i18n.mjs";
import { GUIDES, CHECKED } from "./website_guides.mjs";
import { sections as docSections } from "../docs/nav.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "website");
const SITE = "https://dolisty.app";
const REPO = "https://github.com/iairu/dolisty";
const TODAY = new Date().toISOString().slice(0, 10);
const CARGO_VERSION = (readFileSync(join(ROOT, "..", "Native", "Cargo.toml"), "utf8").match(/^version\s*=\s*"([^"]+)"/m) || [, "0.3.0"])[1];
// Last commit date of a file under website/, or today if it has uncommitted changes. Used for lastmod and dateModified.
// Read once for all of website/, since asking git file by file takes minutes for 1,500 pages.
const git = (...args) => { try { return execFileSync("git", ["-c", "core.quotePath=false", "-C", join(ROOT, ".."), ...args], { encoding: "utf8", maxBuffer: 1 << 28 }); } catch { return ""; } };
const lastCommit = new Map();
{ let date = ""; for (const l of git("log", "--format=@%cs", "--name-only", "--", "website").split("\n")) { if (l[0] === "@") date = l.slice(1); else if (l && !lastCommit.has(l)) lastCommit.set(l, date); } }
const dirtyNow = () => new Set(git("status", "--porcelain", "-uall", "--", "website").split("\n").filter(Boolean).map((l) => l.slice(3)));
let dirty = dirtyNow();
const changed = (rel) => (dirty.has("website/" + rel) ? TODAY : lastCommit.get("website/" + rel) || TODAY);
const created = (rel) => {
  try { return execFileSync("git", ["log", "--diff-filter=A", "--follow", "--format=%cs", "--", join(ROOT, rel)], { encoding: "utf8" }).trim().split("\n").pop() || TODAY; } catch { return TODAY; }
};
// The home page and the generated comparison pages change together, so they share its date.
const HOME_DATE = changed("index.html");
const PLATFORMS = "Windows, macOS, Linux, Android, iPhone and the browser";
const LANGS = ["en", "ar", "cs", "de", "es", "fr", "he", "hi", "hu", "id", "it", "ja", "ko", "nl", "pl", "pt-BR", "ro", "ru", "sk", "sv", "tr", "uk", "vi", "zh-CN", "zh-TW"];

const indexPath = join(ROOT, "index.html");
let index = readFileSync(indexPath, "utf8");
// The version people can download: the hero's "Version" (Scripts/website_release_links.mjs keeps it current), else the release the buttons link to, else Cargo.toml's.
const VERSION = (index.match(/id="hero-ver">Version ([0-9][0-9.]*)</) || index.match(/releases\/download\/dolisty-v([0-9][0-9.]*)[^/"]*\//) || [, CARGO_VERSION])[1];

// ---- comparison data ----
// The feature gaps page (website/feature-gaps.html, data in its APPS and D arrays) is the one source.
// The home page shows the same rows for its first six apps, so both pages give the same percentages.
const grabFrom = (src, re, what) => { const m = src.match(re); if (!m) throw new Error("could not find " + what); return Function('"use strict";return (' + m[1] + ")")(); };
const grab = (re, what) => grabFrom(index, re, what);
{
  const gaps = readFileSync(join(ROOT, "feature-gaps.html"), "utf8");
  const GAPPS = grabFrom(gaps, /const APPS=(\[[^\]]*\]);/, "APPS in feature-gaps.html");
  const D = grabFrom(gaps, /const D=(\[[\s\S]*?\n\]);/, "D in feature-gaps.html");
  const HOME_APPS = grab(/var APPS = (\[[^\]]*\]);/, "APPS");
  const cols = HOME_APPS.map((a) => { const i = GAPPS.indexOf(a); if (i < 0) throw new Error(a + " is not on the feature gaps page"); return i; });
  const lit = (t) => JSON.stringify(t);
  const cmp = "[\n" + D.map(([cat, fs]) => `    [${lit(cat)}, [\n` + fs.map(([n, st, note]) => `      [${lit(n)}, ${lit(cols.map((i) => st[i]).join(""))}, ${lit(note)}]`).join(",\n") + "\n    ]]").join(",\n") + "\n  ]";
  const re = /var CMP = \[[\s\S]*?\n  \];/;
  if (!re.test(index)) throw new Error("could not find CMP");
  index = index.replace(re, () => "var CMP = " + cmp + ";");
}

// ---- README.md: the feature gaps comparison, from the same data ----
{
  const gaps = readFileSync(join(ROOT, "feature-gaps.html"), "utf8");
  const GA = grabFrom(gaps, /const APPS=(\[[^\]]*\]);/, "APPS in feature-gaps.html");
  const GD = grabFrom(gaps, /const D=(\[[\s\S]*?\n\]);/, "D in feature-gaps.html");
  const rs = [];
  GD.forEach(([c, fs]) => fs.forEach(([n, st, note]) => rs.push({ c, n, st, note })));
  const n = rs.length;
  const pts = (i, list = rs) => list.reduce((a, r) => a + (r.st[i] === "y" ? 1 : r.st[i] === "p" ? 0.5 : 0), 0);
  const num = (x) => (Number.isInteger(x) ? String(x) : x.toFixed(1).replace(/\.5$/, ".5"));
  const md = (t) => String(t).replace(/<[^>]+>/g, "").replace(/&#8217;/g, "’").replace(/&amp;/g, "&").replace(/\|/g, "\\|");
  const ord = GA.map((_, i) => i).sort((a, b) => pts(b) - pts(a));
  const bar = (i) => { const f = Math.round((pts(i) / n) * 20); return "`" + "█".repeat(f) + "░".repeat(20 - f) + "`"; };
  const name = (i) => (i === 0 ? `**${GA[i]}**` : GA[i]);
  const sym = { y: "●", p: "◐", n: "○" };
  let out = `From the [feature gaps page on dolisty.app](https://dolisty.app/feature-gaps): Dolisty against ${GA.length - 1} to-do and notes apps across **${n} features** in ${GD.length} categories. A feature counts as 1, a partial one as ½. The other apps are scored on their current paid plans, so a feature behind a paywall still counts; Dolisty is free. The [home page](https://dolisty.app/#compare) has the same rows for five of them, with a page for each ([vs Todoist](https://dolisty.app/vs/todoist) · [vs TickTick](https://dolisty.app/vs/ticktick) · [vs Microsoft To Do](https://dolisty.app/vs/microsoft-to-do) · [vs Things 3](https://dolisty.app/vs/things-3) · [vs Any.do](https://dolisty.app/vs/any-do)).\n\n`;
  out += "This section is generated from `website/feature-gaps.html` by `node Scripts/website_seo.mjs`; edit the data there.\n\n";
  out += "| App | Score | | Has it | Partly |\n| --- | ---: | --- | ---: | ---: |\n";
  for (const i of ord) {
    const p = Math.round((pts(i) / n) * 100) + "%";
    out += `| ${name(i)} | ${i === 0 ? "**" + p + "**" : p} | ${bar(i)} | ${rs.filter((r) => r.st[i] === "y").length} | ${rs.filter((r) => r.st[i] === "p").length} |\n`;
  }
  out += `\n**By category** (points out of the number of features; 🏆 marks the best score):\n\n`;
  out += `| Category | Features | ${GA.map((_, i) => name(i)).join(" | ")} |\n| --- | ---: |${" ---: |".repeat(GA.length)}\n`;
  for (const [c] of GD) {
    const list = rs.filter((r) => r.c === c);
    const sc = GA.map((_, i) => pts(i, list));
    const best = Math.max(...sc);
    out += `| ${c} | ${list.length} | ${sc.map((x, i) => (i === 0 ? `**${num(x)}**` : num(x)) + (x === best ? " 🏆" : "")).join(" | ")} |\n`;
  }
  const lead = rs.filter((r) => r.st[0] === "y" && [...r.st.slice(1)].filter((x) => x === "y").length <= 1);
  const miss = rs.filter((r) => r.st[0] !== "y");
  out += `\n**Dolisty has, at most one other app does:** ${lead.map((r) => r.n).join(" · ")}.\n\n`;
  out += `**Dolisty missing or partial:** ${miss.length ? miss.map((r) => r.n + (r.st[0] === "p" ? " (partly)" : "")).join(" · ") : "nothing"}.\n\n`;
  out += `<details>\n<summary><b>Full feature table</b> (● has it, ◐ partly, ○ missing)</summary>\n\n`;
  out += `| Feature | ${GA.join(" | ")} |\n| --- |${" :---: |".repeat(GA.length)}\n`;
  let lastc = "";
  for (const r of rs) {
    if (r.c !== lastc) { out += `| **${r.c}** |${" |".repeat(GA.length)}\n`; lastc = r.c; }
    out += `| ${md(r.n)} | ${[...r.st].map((k) => sym[k]).join(" | ")} |\n`;
  }
  out += `\n**Notes**\n\n` + rs.filter((r) => r.note).map((r) => `* **${md(r.n)}:** ${md(r.note)}`).join("\n") + "\n\n</details>\n";
  const readmePath = join(ROOT, "..", "README.md");
  const readme = readFileSync(readmePath, "utf8");
  if (readme.includes("<!--GAPS-->")) {
    const a = "<!--GAPS-->", b = "<!--/GAPS-->";
    writeFileSync(readmePath, readme.slice(0, readme.indexOf(a) + a.length) + "\n" + out + readme.slice(readme.indexOf(b)));
  }
}
const APPS = grab(/var APPS = (\[[^\]]*\]);/, "APPS");
const CMP = grab(/var CMP = (\[[\s\S]*?\n  \]);/, "CMP");
const rows = [];
CMP.forEach(([cat, fs]) => fs.forEach(([n, s, note, nw]) => rows.push({ cat, n, s, note, nw })));
// r.s has the home page's six apps; r.all every app of the feature gaps page, in its order (the
// first six are the same), for the comparison pages.
const gapsSrc = readFileSync(join(ROOT, "feature-gaps.html"), "utf8");
const GAPS_APPS = grabFrom(gapsSrc, /const APPS=(\[[^\]]*\]);/, "APPS in feature-gaps.html");
const GAPS_BUILDING = grabFrom(gapsSrc, /const B=(\{[\s\S]*?\});\n/, "B in feature-gaps.html");
{
  const all = new Map(grabFrom(gapsSrc, /const D=(\[[\s\S]*?\n\]);/, "D in feature-gaps.html").flatMap(([, fs]) => fs.map(([n, st]) => [n, st])));
  rows.forEach((r) => { r.all = all.get(r.n); });
}
const N = rows.length;
const cnt = (i, k) => rows.filter((r) => r.all[i] === k).length;
const score = (i) => cnt(i, "y") + cnt(i, "p") / 2;
const pct = (i) => Math.round((score(i) / N) * 100);
const L = { y: "Has it", p: "Partly", n: "Missing" };

const esc = (t) => String(t).replace(/&(?![a-z#0-9]+;)/gi, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const strip = (t) => String(t).replace(/<[^>]+>/g, "").replace(/&shy;/g, "").replace(/&amp;/g, "&").replace(/&nbsp;/g, " ").replace(/\s+/g, " ").trim();
const between = (src, tag, html) => {
  const a = `<!--${tag}-->`, b = `<!--/${tag}-->`;
  const i = src.indexOf(a), j = src.indexOf(b);
  if (i < 0 || j < 0) throw new Error("marker " + tag + " missing");
  return src.slice(0, i + a.length) + html + src.slice(j);
};

// ---- 1. prerender the home page comparison ----
const HEAD = { "TickTick": "Tick&shy;Tick" };
const order = APPS.map((_, i) => i).sort((a, b) => score(b) - score(a));
const bars = order.map((i) => `<div class="cbar${i === 0 ? " me" : ""}"><span class="nm">${APPS[i]}</span><span class="track" title="${cnt(i, "y")} yes, ${cnt(i, "p")} partly"><i class="y" data-w="${(cnt(i, "y") / N) * 100}" style="width:${(cnt(i, "y") / N) * 100}%"></i><i class="p" data-w="${(cnt(i, "p") / N) * 50}" style="width:${(cnt(i, "p") / N) * 50}%"></i></span><span class="v">${pct(i)}%</span></div>`).join("");
const thead = "<th>Feature</th>" + APPS.map((a, i) => `<th class="c${i === 0 ? " me" : ""}">${HEAD[a] || a}</th>`).join("");
let tbody = "", last = "";
for (const r of rows) {
  if (r.cat !== last) { tbody += `<tr class="cat"><td colspan="7">${r.cat}</td></tr>`; last = r.cat; }
  tbody += `<tr><td class="f">${r.n}${r.nw ? '<span class="new">new in 0.4</span>' : ""}${r.note ? "<small>" + r.note + "</small>" : ""}</td>` +
    r.s.split("").map((k, i) => `<td class="c${i === 0 ? " me" : ""}"><i class="dot ${k}" aria-hidden="true" title="${L[k]}"></i><span class="sr">${L[k]}</span></td>`).join("") + "</tr>";
}
index = between(index, "CMPBARS", bars);
index = between(index, "CMPHEAD", thead);
index = between(index, "CMPBODY", tbody);
index = between(index, "CMPN", String(N));

// ---- 2. JSON-LD for the home page ----
const faq = [...index.matchAll(/<details><summary><h3>([\s\S]*?)<\/h3><\/summary><div class="a">([\s\S]*?)<\/div><\/details>/g)].map((m) => ({ q: strip(m[1]), a: m[2].trim() }));
if (faq.length < 5) throw new Error("FAQ not found on the home page");
const faqLd = (list, id) => ({
  "@type": "FAQPage", "@id": id,
  mainEntity: list.map((f) => ({ "@type": "Question", name: f.q, acceptedAnswer: { "@type": "Answer", text: f.a.replace(/<(?!\/?(a|p|code|b)\b)[^>]+>/g, "").replace(/\s+/g, " ").trim() } })),
});
const shots = ["today", "upcoming", "board", "calendar", "matrix", "timeline", "plan", "task", "karma", "focus", "stats"].map((s) => `${SITE}/assets/shots/${s}-light.webp`);
const features = [
  "Natural-language quick add with dates, times, deadlines, durations, priorities, projects, tags and repeats",
  "Unlimited nested subtasks", "A mind map for every task", "List, board, calendar, Eisenhower matrix and timeline views",
  "Plan my day", "Reminders with snooze and early reminders", "Recurring tasks", "Saved filters with a query language",
  "Focus (Pomodoro) timer", "Habit tracker", "Karma, levels, streaks and achievements", "Productivity statistics",
  "Encrypted sync over your network or your own Dropbox or WebDAV folder, no account", "Quick add from any app with a global shortcut",
  "Command line", "Import from Todoist, TickTick, Microsoft To Do, Outlook, CSV and .ics", "Calendar (.ics) feed export",
  "Private AI assistant through local Ollama", "20 themes", "25 languages",
];
// The two videos in the Watch section, for video results in search.
const videos = [
  { id: "intro", name: "Dolisty in 2:43", duration: "PT2M43S", description: "A tour of Dolisty filmed in the real app: views, quick add, the task window and mind map, game mode, themes, sync, and adding the web app to an iPhone Home Screen." },
  { id: "sync", file: "dolisty-dropbox-sync", name: "Dropbox sync between iPhone and Windows", duration: "PT1M40S", description: "How to sync Dolisty between an iPhone and a Windows PC through your own Dropbox: Settings, Cloud sync, the same passphrase on both, sign in, done." },
].map((v) => {
  const file = v.file || "dolisty-" + v.id;
  return { "@type": "VideoObject", "@id": `${SITE}/#video-${v.id}`, name: v.name, description: v.description, thumbnailUrl: `${SITE}/assets/video/${file}.webp`, contentUrl: `${SITE}/assets/video/${file}.mp4`, embedUrl: `${SITE}/#watch`, uploadDate: created(`assets/video/${file}.mp4`), duration: v.duration, inLanguage: "en", publisher: { "@id": `${SITE}/#org` } };
});
const org = { "@type": "Organization", "@id": `${SITE}/#org`, name: "Dolisty", url: `${SITE}/`, logo: { "@type": "ImageObject", url: `${SITE}/assets/icon-512.png`, width: 512, height: 512 }, sameAs: [REPO] };
const homeLd = {
  "@context": "https://schema.org",
  "@graph": [
    org,
    { "@type": "WebSite", "@id": `${SITE}/#website`, url: `${SITE}/`, name: "Dolisty", inLanguage: "en", publisher: { "@id": `${SITE}/#org` } },
    { "@type": "WebPage", "@id": `${SITE}/#webpage`, url: `${SITE}/`, name: strip(index.match(/<title>([^<]*)<\/title>/)[1]), isPartOf: { "@id": `${SITE}/#website` }, about: { "@id": `${SITE}/#app` }, primaryImageOfPage: `${SITE}/assets/og.png`, inLanguage: "en", dateModified: HOME_DATE, video: [{ "@id": `${SITE}/#video-intro` }, { "@id": `${SITE}/#video-sync` }] },
    {
      "@type": "SoftwareApplication", "@id": `${SITE}/#app`, name: "Dolisty", alternateName: ["2DoListy", "twodolisty"],
      description: strip(index.match(/<meta name="description" content="([^"]*)"/)[1]),
      url: `${SITE}/`, downloadUrl: `${REPO}/releases/latest`, installUrl: `${SITE}/#download`,
      applicationCategory: "ProductivityApplication", applicationSubCategory: "Task manager",
      operatingSystem: "Windows, Linux, macOS, Android, iOS, Web browser",
      softwareVersion: VERSION, releaseNotes: `${REPO}/releases`, license: `${REPO}/blob/master/LICENSE`,
      isAccessibleForFree: true, offers: { "@type": "Offer", price: "0", priceCurrency: "USD", availability: "https://schema.org/InStock" },
      image: `${SITE}/assets/og.png`, screenshot: shots, featureList: features, inLanguage: LANGS,
      author: { "@id": `${SITE}/#org` }, publisher: { "@id": `${SITE}/#org` },
      sameAs: [REPO],
    },
    {
      "@type": "WebApplication", "@id": `${SITE}/app/#webapp`, name: "Dolisty for the web", url: `${SITE}/app/`,
      applicationCategory: "ProductivityApplication", operatingSystem: "Any", browserRequirements: "Requires a modern browser with WebAssembly",
      isAccessibleForFree: true, offers: { "@type": "Offer", price: "0", priceCurrency: "USD" }, isPartOf: { "@id": `${SITE}/#app` },
    },
    { "@type": "SoftwareSourceCode", "@id": `${SITE}/#source`, name: "Dolisty source code", codeRepository: REPO, programmingLanguage: ["Rust", "Swift", "Kotlin"], license: `${REPO}/blob/master/LICENSE`, targetProduct: { "@id": `${SITE}/#app` } },
    ...videos,
    faqLd(faq, `${SITE}/#faq`),
  ],
};
const ldTag = (o) => `<script type="application/ld+json">${JSON.stringify(o).replace(/</g, "\\u003c")}</script>`;
{
  const re = /(?:<!--JSONLD-->)?<script type="application\/ld\+json">[\s\S]*?<\/script>/;
  if (!re.test(index)) throw new Error("no JSON-LD block on the home page");
  index = index.replace(re, () => "<!--JSONLD-->" + ldTag(homeLd));
}
writeFileSync(indexPath, index);

// ---- 3. comparison pages ----
const link = (url, text) => `<a href="${url}">${text}</a>`;
const C = [
  { i: 1, slug: "todoist", name: "Todoist",
    facts: { price: `Free plan with up to 5 personal projects. Pro is $5 a month billed yearly ($60), or $7 month to month (${link("https://www.todoist.com/pricing", "pricing")}).`, account: "Required", store: "On Todoist's servers", platforms: "Windows, macOS, Linux, Android, iPhone, iPad, web" },
    about: "Todoist is one of the most popular task managers. It is known for fast natural-language input, a clean design and apps on nearly every platform, and many of its features need a Pro or Business subscription.",
    pick: "Pick Todoist if you need to share projects with a team, want polished phone apps from an app store, or rely on its integrations and API.",
    move: "Dolisty imports Todoist's CSV export directly, with projects, sections, labels and repeats. Export a project in Todoist, then open Settings, Data, Import in Dolisty, or run <code>dolisty import todoist.csv</code>.",
    extra: [["Does Dolisty use the same quick-add syntax as Todoist?", "Close to it. Dolisty reads <code>p1</code> to <code>p4</code>, <code>#project</code>, <code>@tag</code>, dates like <code>fri 3pm</code>, repeats like <code>every 2 weeks</code>, deadlines typed as <code>{friday}</code> and lengths like <code>for 1h30m</code>."]] },
  { i: 2, slug: "ticktick", name: "TickTick",
    facts: { price: `Free plan with up to 9 lists. Premium is $49.99 a year (${link("https://ticktick.com/upgrade", "pricing")}).`, account: "Required", store: "On TickTick's servers", platforms: "Windows, macOS, Linux, Android, iPhone, iPad, web" },
    about: "TickTick is an all-in-one planner with lists, a calendar, a Pomodoro timer, a habit tracker and an Eisenhower matrix, on every major platform. Calendar views and several other features need a Premium subscription.",
    pick: "Pick TickTick if you want its features on your phone today, shared lists, or location reminders.",
    move: "Dolisty imports TickTick's backup CSV, including lists, tags, subtasks and repeats. In TickTick open Settings, Backup &amp; Import, Generate backup, then import it under Settings, Data in Dolisty.",
    extra: [["Does Dolisty have a Pomodoro timer and habits like TickTick?", "Yes. Dolisty has a focus timer with Pomodoro rounds, a habit tracker with streaks, an Eisenhower matrix and a timeline, all free."]] },
  { i: 3, slug: "microsoft-to-do", name: "Microsoft To Do",
    facts: { price: "Free", account: "Microsoft account", store: "On Microsoft's servers", platforms: "Windows, macOS, Android, iPhone, iPad, web", more: [["Future", "In active development", `Retires on June 30, 2027 (${link("https://support.microsoft.com/en-us/planner/to-do-to-planner", "Microsoft Support")})`]] },
    about: "Microsoft To Do is a free list app that Microsoft retires on June 30, 2027. It syncs through a Microsoft account and ties into Outlook tasks. It keeps things simple: My Day, lists, steps inside a task and one reminder per task.",
    pick: "If your work lives in Microsoft 365, Microsoft's own replacement is Planner, for work and school accounts only.",
    move: "Dolisty reads CSV files with the column names Microsoft To Do and Outlook exports use, so titles, due dates, notes and lists come across. Import them under Settings, Data in Dolisty. <a href=\"/guides/microsoft-to-do-retirement\">How to get your tasks out of To Do</a> has the steps.",
    extra: [["Is Microsoft To Do being discontinued?", "Yes. Microsoft retires the To Do apps on June 30, 2027, on every platform. Tasks do not move to Planner by themselves, and personal accounts cannot use Planner."], ["Is Dolisty a good replacement for Microsoft To Do?", "If you use To Do on a computer, yes: Dolisty has My Day style planning (Plan my day), lists and subtasks, and adds boards, a calendar, a matrix, deadlines, several reminders per task, habits and a focus timer. It has no Outlook account sync."]] },
  { i: 4, slug: "things-3", name: "Things 3",
    facts: { price: `Paid once per platform: $49.99 on Mac, $9.99 on iPhone, $19.99 on iPad (${link("https://apps.apple.com/us/app/things-3/id904280696", "App Store")}).`, account: "Not needed, except for sync", store: "On your device, synced through Things Cloud", platforms: "Mac, iPhone, iPad, Apple Watch, Vision Pro" },
    about: "Things 3 by Cultured Code is a much-loved, carefully designed task manager for Mac, iPhone, iPad and Apple Vision, sold as a one-time purchase per platform. Like Dolisty, it needs no account.",
    pick: "Pick Things 3 if you live entirely on Apple devices and want its calm design and iCloud-style sync through Things Cloud.",
    move: "Dolisty has no importer for Things' own database yet. Paste a list from Things (it copies tasks as plain lines) into Dolisty and each line becomes a task, with indented lines as subtasks. Any CSV file also imports.",
    extra: [["Does Dolisty run on a Mac?", "Yes. Download the native Mac app for macOS 11 or newer from the download section (Apple silicon and Intel), or open the web app at dolisty.app/app in Safari or any browser. The Mac app is not notarized yet, so the first time, right-click it and choose Open. iPhone and iPad get a native app to sideload too."]] },
  { i: 5, slug: "any-do", name: "Any.do",
    facts: { price: `Free plan. Premium is $4.99 a month billed yearly, or $7.99 month to month (${link("https://www.any.do/pricing", "pricing")}).`, account: "Required", store: "On Any.do's servers", platforms: "Windows, macOS, Android, iPhone, iPad, web" },
    about: "Any.do is a task manager and planner with a daily planning ritual, a calendar, WhatsApp reminders and shared family lists, on phones, the web and desktop. Most of its extras need a Premium subscription.",
    pick: "Pick Any.do if you want to share lists with family or a team, or get reminders through WhatsApp.",
    move: "Dolisty reads CSV files with the column names Any.do's export uses, so titles, due dates and notes come across. Import the file under Settings, Data in Dolisty.",
    extra: [["Does Dolisty have a daily planner like Any.do?", "Yes. Plan my day walks you through overdue and upcoming tasks each morning and builds today's list, and the week view shows tasks with a length as blocks."]] },
  { i: 7, slug: "google-tasks", name: "Google Tasks",
    facts: { price: "Free", account: "Google account", store: "On Google's servers", platforms: "Android, iPhone, iPad, web" },
    about: "Google Tasks is Google's simple task list, built into Gmail and Google Calendar. It has lists, one level of subtasks, due dates and repeats, and no desktop app.",
    pick: "Pick Google Tasks if a plain list beside your Gmail and Google Calendar is all you need.",
    move: "Copy your tasks and paste them into Dolisty's add field: each line becomes a task, and indented lines become subtasks. A CSV file with a title column imports too, under Settings, Data.",
    extra: [["Does Dolisty work with Google Calendar?", "Yes. Any calendar view in Dolisty can sync both ways with a Google calendar, so dated tasks show up there. <a href=\"/docs/integrations/google-calendar\">Google Calendar sync</a> explains the setup."]] },
  { i: 8, slug: "apple-reminders", name: "Apple Reminders",
    facts: { price: "Comes with Apple devices", account: "Apple Account, for sync", store: "On your device or in iCloud", platforms: "iPhone, iPad, Mac, Apple Watch, iCloud on the web" },
    about: "Apple Reminders comes with every iPhone, iPad and Mac. It has smart lists, tags, sections and location reminders, and it syncs through iCloud. There is no app for Windows, Linux or Android.",
    pick: "Pick Apple Reminders if you only use Apple devices and want Siri and shared family lists with nothing to install.",
    move: "Select your reminders on a Mac, copy them, and paste them into Dolisty's add field: each line becomes a task, and indented lines become subtasks.",
    extra: [["Is there an app like Apple Reminders for Windows or Android?", "Dolisty runs on both, as well as on Mac, Linux, iPhone and the web, with reminders, tags, sections, smart lists and location reminders on phones. It does not read iCloud reminders."]] },
  { i: 9, slug: "notion", name: "Notion",
    facts: { price: `Free plan. Plus is $10 a seat per month (${link("https://www.notion.com/pricing", "pricing")}).`, account: "Required", store: "On Notion's servers", platforms: "Windows, macOS, Android, iPhone, iPad, web" },
    about: "Notion is a workspace for documents, wikis and databases. A to-do list in Notion is a database you set up yourself or start from a template, which makes it flexible and slower to use than a dedicated task app.",
    pick: "Pick Notion if your tasks belong next to documents and databases, or a team works in the same workspace.",
    move: "Export the database from Notion as CSV and import it under Settings, Data in Dolisty. The title column becomes the task, and due date, priority, tags and notes come along when those columns exist.",
    extra: [["Is Dolisty a replacement for Notion?", "Only for the to-do list part. Dolisty has Markdown notes, files and a mind map on every task, but no wiki pages or databases. Many people keep documents in one app and tasks in another."]] },
];
const svgDefs = `<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false"><defs><mask id="gap" maskUnits="userSpaceOnUse" x="0" y="0" width="120" height="120"><rect width="120" height="120" fill="#fff"/><path d="M64 66 L98 4.8" stroke="#000" stroke-width="23"/></mask><symbol id="mark" viewBox="0 0 120 120"><circle cx="56" cy="70" r="34" fill="none" stroke="var(--red)" stroke-width="12" mask="url(#gap)"/><path d="M40 63 L54 84 L94 12" fill="none" stroke="var(--red)" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/></symbol></defs></svg>`;
const header = (cur) => `<header class="top"><div class="wrap"><a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a><nav aria-label="Site"><a href="/#features" class="opt">Features</a><a href="/#compare"${cur === "compare" ? ' aria-current="page"' : ""}>Compare</a><a href="/docs">Docs</a><a href="/#faq">FAQ</a><a href="/guides" class="opt"${cur === "guides" ? ' aria-current="page"' : ""}>Guides</a><a href="/feature-gaps" class="opt">Feature gaps</a><a href="${REPO}" class="opt">GitHub</a></nav><a class="btn primary small" href="/#download">Download</a></div></header>`;
const footer = `<footer><div class="wrap"><a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true" style="width:22px;height:22px;margin-top:-4px"><use href="#mark"/></svg><span class="wm" style="font-size:18px"><b>do</b>listy</span></a><span>Free and open source under the MIT license. Other apps are named only for comparison and belong to their owners.</span><nav aria-label="Footer"><a href="${REPO}">GitHub</a><a href="${REPO}/releases">Releases</a><a href="/docs">Docs</a><a href="${REPO}/issues/new/choose">Get help</a><a href="/guides">Guides</a><a href="/feature-gaps">Feature gaps</a><a href="/letters/not-the-best">Open letters</a><a href="/brand">Brand</a><a href="/trust">Privacy &amp; trust</a></nav><nav aria-label="Comparisons" class="vs-links"><span>Compare:</span>${C.map((c) => `<a href="/vs/${c.slug}">vs ${c.name}</a>`).join("")}</nav></div></footer>`;
const head = ({ title, desc, path, ld, og = "og.png", ogAlt = "Dolisty: Finishing should feel like something. A free, open-source to-do list app shown on its Today view.", robots = "index, follow, max-image-preview:large, max-snippet:-1" }) => `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(desc)}">
<meta name="robots" content="${robots}">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#E8321F">
${path ? `<link rel="canonical" href="${SITE}${path}">\n<link rel="alternate" hreflang="en" href="${SITE}${path}">\n<link rel="alternate" hreflang="x-default" href="${SITE}${path}">\n` : ""}<link rel="icon" href="/assets/icon.svg" type="image/svg+xml">
<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="apple-touch-icon" href="/assets/apple-touch-icon.png" sizes="180x180">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Dolisty">
<meta property="og:locale" content="en_US">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(desc)}">
${path ? `<meta property="og:url" content="${SITE}${path}">\n` : ""}<meta property="og:image" content="${SITE}/assets/${og}">
<meta property="og:image:type" content="image/png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${esc(ogAlt)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(title)}">
<meta name="twitter:description" content="${esc(desc)}">
<meta name="twitter:image" content="${SITE}/assets/${og}">
<meta name="twitter:image:alt" content="${esc(ogAlt)}">
<link rel="preload" href="/assets/fonts/bricolage-grotesque-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/assets/fonts/instrument-sans-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/assets/fonts/fonts.css">
<link rel="stylesheet" href="/assets/site.css">
${ld ? ldTag(ld) + "\n" : ""}</head>
<body>
${svgDefs}
`;

// The notes cover all the apps. A comparison page keeps the sentences about Dolisty and its own
// app and drops those only about others; "It ..." follows the sentence before it.
const ALIAS = { Todoist: ["Todoist"], TickTick: ["TickTick"], "Microsoft To Do": ["To Do"], "Things 3": ["Things"], "Any.do": ["Any.do"], "Google Tasks": ["Google Tasks"], "Apple Reminders": ["Reminders"], Notion: ["Notion"], OneNote: ["OneNote"], Evernote: ["Evernote"] };
const noteFor = (note, name) => {
  let keep = true;
  return String(note || "").split(/(?<=\.)\s+(?=[A-Z])/).filter((t) => {
    if (/^(It|Its|They) /.test(t)) return keep;
    const named = Object.keys(ALIAS).filter((k) => ALIAS[k].some((x) => t.includes(x)));
    return (keep = !named.length || named.includes(name) || t.includes("Dolisty"));
  }).join(" ");
};
// "At a glance" on each comparison page. Prices from the linked pages, read on CHECKED.
const MINE = { price: "Free, with every feature. No paid plan.", account: "Not needed", store: "In one file on your device", platforms: "Windows, macOS, Linux, Android, iPhone, iPad, web", source: `Open source (${link(`${REPO}/blob/master/LICENSE`, "MIT")})` };
const GLANCE = [["Price", "price"], ["Account", "account"], ["Where tasks are kept", "store"], ["Platforms", "platforms"], ["Source code", "source"]];

mkdirSync(join(ROOT, "vs"), { recursive: true });
for (const c of C) {
  const i = c.i, path = `/vs/${c.slug}`, url = SITE + path;
  const wins = rows.filter((r) => r.all[0] === "y" && r.all[i] !== "y");
  const losses = rows.filter((r) => r.all[i] === "y" && r.all[0] !== "y");
  let title = `Dolisty vs ${c.name}: a free, open-source ${c.name} alternative`;
  if (title.length > 62) title = `Dolisty vs ${c.name}: a free, open-source alternative`;
  const desc = `Dolisty vs ${c.name} across ${N} features: ${pct(0)}% to ${pct(i)}%. Dolisty is free, needs no account, and adds mind maps, unlimited subtasks and private sync.`;
  const faqs = [
    [`Is Dolisty a good alternative to ${c.name}?`, `For one person working mostly on a computer, often yes. Across the ${N} features we compare, Dolisty scores ${pct(0)}% and ${c.name} ${pct(i)}%. Dolisty is free with every feature, keeps your tasks on your own device and needs no account. ${c.pick}`],
    [`Can I move my tasks from ${c.name} to Dolisty?`, c.move],
    ...c.extra,
    ["Is Dolisty free?", "Yes. Dolisty is free and open source under the MIT license, with no paid plan, no ads and no account."],
  ];
  const ld = {
    "@context": "https://schema.org",
    "@graph": [
      { "@type": "WebPage", "@id": url + "#webpage", url, name: title, description: desc, inLanguage: "en", datePublished: created(`vs/${c.slug}.html`), dateModified: HOME_DATE, primaryImageOfPage: `${SITE}/assets/og/vs-${c.slug}.png`, isPartOf: { "@id": `${SITE}/#website` }, about: [{ "@id": `${SITE}/#app` }, { "@type": "SoftwareApplication", name: c.name, applicationCategory: "ProductivityApplication" }], breadcrumb: { "@id": url + "#crumbs" } },
      { "@type": "BreadcrumbList", "@id": url + "#crumbs", itemListElement: [{ "@type": "ListItem", position: 1, name: "Dolisty", item: SITE + "/" }, { "@type": "ListItem", position: 2, name: "Compare", item: SITE + "/#compare" }, { "@type": "ListItem", position: 3, name: `Dolisty vs ${c.name}`, item: url }] },
      faqLd(faqs.map(([q, a]) => ({ q, a })), url + "#faq"),
    ],
  };
  let table = "", lastc = "";
  for (const r of rows) {
    if (r.cat !== lastc) { table += `<tr class="cat"><td colspan="3">${r.cat}</td></tr>`; lastc = r.cat; }
    table += `<tr><td class="f">${r.n}${noteFor(r.note, c.name) ? "<small>" + noteFor(r.note, c.name) + "</small>" : ""}</td>` + [0, i].map((k, j) => `<td class="c${j === 0 ? " me" : ""}"><i class="dot ${r.all[k]}" aria-hidden="true" title="${L[r.all[k]]}"></i><span class="sr">${L[r.all[k]]}</span></td>`).join("") + "</tr>";
  }
  const li = (list) => list.map((r) => `<li>${r.n}${noteFor(r.note, c.name) ? `<small>${noteFor(r.note, c.name)}</small>` : ""}</li>`).join("");
  const html = head({ title, desc, path, ld, og: `og/vs-${c.slug}.png`, ogAlt: `Dolisty vs ${c.name}: ${pct(0)}% to ${pct(i)}% across ${N} features. A free, open-source ${c.name} alternative.` }) + header("compare") + `
<main>
<div class="wrap">
  <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Dolisty</a></li><li><a href="/#compare">Compare</a></li><li aria-current="page">vs ${c.name}</li></ol></nav>
  <section class="hero">
    <div class="eyebrow">Dolisty vs ${c.name}</div>
    <h1>A free, open-source ${c.name} alternative</h1>
    <p class="lead">${c.about} Dolisty is a fast, free to-do list app for ${PLATFORMS} that keeps your tasks on your own device. Here is how the two compare, feature by feature.</p>
    <div class="score">
      <div class="me"><b>${pct(0)}%</b><span>Dolisty, ${cnt(0, "y")} of ${N} features, ${cnt(0, "p")} more in part</span></div>
      <div><b>${pct(i)}%</b><span>${c.name}, ${cnt(i, "y")} of ${N} features, ${cnt(i, "p")} more in part</span></div>
    </div>
    <div class="ctas"><a class="btn primary" href="/#download">Download Dolisty</a><a class="btn ghost" href="/app/">Try it in your browser</a></div>
  </section>
  <section>
    <h2>At a glance</h2>
    <div class="tbl"><table class="cmp"><caption class="sr">Dolisty and ${c.name} at a glance</caption><thead><tr><th scope="col"></th><th scope="col">Dolisty</th><th scope="col">${c.name}</th></tr></thead><tbody>${[...GLANCE.map(([t, k]) => [t, MINE[k], c.facts[k] || "Closed source"]), ...(c.facts.more || [])].map(([t, x, y]) => `<tr><th scope="row">${t}</th><td class="me">${x}</td><td>${y}</td></tr>`).join("")}</tbody></table></div>
    <p class="note">Prices in US dollars, checked on ${CHECKED}.</p>
  </section>
  <section>
    <h2>The short version</h2>
    <div class="cols">
      <div class="me"><h3>Where Dolisty is ahead (${wins.length})</h3><ul>${li(wins)}</ul></div>
      <div><h3>Where ${c.name} is ahead (${losses.length})</h3><ul>${li(losses)}</ul></div>
    </div>
  </section>
  <section>
    <h2>Why people switch from ${c.name} to Dolisty</h2>
    <div class="prose" style="margin-top:16px">
      <p><b>It costs nothing and asks for nothing.</b> Every Dolisty feature is free, there is no account, and your tasks live in one JSON file on your computer that you can back up or read with any tool.</p>
      <p><b>Structure as deep as your work.</b> Subtasks go as many levels deep as you need, and every task can open as a mind map, which ${c.name} does not offer.</p>
      <p><b>Sync on your terms.</b> Pair devices over your own network with a code, or sync through your own Dropbox or WebDAV folder, end-to-end encrypted with a passphrase only you know. Neither way goes through a Dolisty server.</p>
      <p><b>Built for the keyboard.</b> Every button shows its shortcut, and <code>Ctrl Alt Space</code> opens quick add over any app.</p>
      <p><b>Fair warning.</b> ${c.pick}</p>
    </div>
  </section>
  <section>
    <h2>Dolisty and ${c.name}, feature by feature</h2>
    <div class="tbl"><table class="cmp"><caption class="sr">Feature comparison of Dolisty and ${c.name}</caption><thead><tr><th scope="col">Feature</th><th scope="col" class="c me">Dolisty</th><th scope="col" class="c">${c.name}</th></tr></thead><tbody>${table}</tbody></table></div>
    <div class="legend"><span><i class="dot y"></i>Has it</span><span><i class="dot p"></i>Partly</span><span><i class="dot n"></i>Missing</span><span>A partial counts as half.</span></div>
    <p class="note">${/^(Microsoft|Google|Apple)/.test(c.name) ? "" : `${c.name} is scored on its current paid plans, so a feature behind a paywall still counts. `} Checked against its help pages and changelog in December 2026. Products change often, so treat a single row as a guide. ${c.name} is a trademark of its owner and is named only for comparison.</p>
  </section>
  <section>
    <h2>Questions</h2>
    <div class="faq">${faqs.map(([q, a]) => `<details><summary><h3>${q}</h3></summary><div class="a"><p>${a}</p></div></details>`).join("")}</div>
  </section>
  <section>
    <h2>Other comparisons</h2>
    <div class="others">${C.filter((o) => o !== c).map((o) => `<a class="btn ghost small" href="/vs/${o.slug}">Dolisty vs ${o.name}</a>`).join("")}<a class="btn ghost small" href="/#compare">All six apps side by side</a></div>
  </section>
  <section>
    <div class="cta-band"><div><h2>Try Dolisty in a minute.</h2><p>Free for Windows, macOS, Linux, Android, iPhone and any browser. No account, no sign-up, and your ${c.name} tasks come along.</p></div><div class="ctas"><a class="btn primary" href="/#download">Download</a><a class="btn ghost" href="/app/">Open in the browser</a></div></div>
  </section>
</div>
</main>
${footer}
</body>
</html>
`;
  writeFileSync(join(ROOT, "vs", c.slug + ".html"), html);
}

// ---- 3b. guides (content in Scripts/website_guides.mjs) ----
const gaps = (src, re, html) => { if (!re.test(src)) throw new Error("feature-gaps.html: no " + re); return src.replace(re, (m, x, y) => x + html + y); };
const crumbsLd = (url, list) => ({ "@type": "BreadcrumbList", "@id": url + "#crumbs", itemListElement: [["Dolisty", SITE + "/"], ...list].map(([name, item], k) => ({ "@type": "ListItem", position: k + 1, name, item })) });
mkdirSync(join(ROOT, "guides"), { recursive: true });
for (const g of GUIDES) {
  const path = `/guides/${g.slug}`, url = SITE + path, image = `${SITE}/assets/og/guide-${g.slug}.png`;
  const published = created(`guides/${g.slug}.html`), checked = new Date(CHECKED + " UTC").toISOString().slice(0, 10);
  const ld = { "@context": "https://schema.org", "@graph": [
    { "@type": "WebPage", "@id": url + "#webpage", url, name: g.title, description: g.desc, inLanguage: "en", datePublished: published, dateModified: checked, primaryImageOfPage: image, isPartOf: { "@id": `${SITE}/#website` }, breadcrumb: { "@id": url + "#crumbs" } },
    { "@type": "Article", "@id": url + "#article", headline: g.h1, description: g.desc, url, mainEntityOfPage: { "@id": url + "#webpage" }, image, inLanguage: "en", articleSection: "Guides", datePublished: published, dateModified: checked, author: org, publisher: org },
    crumbsLd(url, [["Guides", SITE + "/guides"], [g.nav, url]]),
    faqLd(g.faqs.map(([q, a]) => ({ q, a: `<p>${a}</p>` })), url + "#faq"),
  ] };
  writeFileSync(join(ROOT, "guides", g.slug + ".html"), head({ title: g.title, desc: g.desc, path, ld, og: `og/guide-${g.slug}.png`, ogAlt: g.h1 }) + header("guides") + `
<main>
<div class="wrap">
  <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Dolisty</a></li><li><a href="/guides">Guides</a></li><li aria-current="page">${g.nav}</li></ol></nav>
  <article>
  <section class="hero">
    <div class="eyebrow">Guide · checked <time datetime="${checked}">${CHECKED}</time></div>
    <h1>${g.h1}</h1>
    <p class="lead">${g.answer}</p>
  </section>
${g.sections.map(([h, html]) => `  <section>\n    <h2>${h}</h2>\n    ${html}\n  </section>`).join("\n")}
  <section>
    <h2>Questions</h2>
    <div class="faq">${g.faqs.map(([q, a]) => `<details open><summary><h3>${q}</h3></summary><div class="a"><p>${a}</p></div></details>`).join("")}</div>
  </section>
  </article>
  <section>
    <h2>More guides</h2>
    <div class="others">${GUIDES.filter((o) => o !== g).map((o) => `<a class="btn ghost small" href="/guides/${o.slug}">${o.nav}</a>`).join("")}<a class="btn ghost small" href="/feature-gaps">All eleven apps compared</a></div>
  </section>
  <section>
    <div class="cta-band"><div><h2>Try Dolisty in a minute.</h2><p>Free for Windows, macOS, Linux, Android, iPhone and any browser. No account, no sign-up.</p></div><div class="ctas"><a class="btn primary" href="/#download">Download</a><a class="btn ghost" href="/app/">Open in the browser</a></div></div>
  </section>
</div>
</main>
${footer}
</body>
</html>
`);
}
{
  const title = "Guides to choosing and switching to-do apps · Dolisty", url = SITE + "/guides";
  const desc = "Short, sourced answers about to-do apps: what to do about Microsoft To Do's retirement, which apps are open source and which need no account.";
  const ld = { "@context": "https://schema.org", "@graph": [
    { "@type": "CollectionPage", "@id": url + "#webpage", url, name: title, description: desc, inLanguage: "en", isPartOf: { "@id": `${SITE}/#website` }, breadcrumb: { "@id": url + "#crumbs" }, hasPart: GUIDES.map((g) => ({ "@id": `${url}/${g.slug}#article` })) },
    crumbsLd(url, [["Guides", url]]),
  ] };
  writeFileSync(join(ROOT, "guides.html"), head({ title, desc, path: "/guides", ld }) + header("guides") + `
<main><div class="wrap">
  <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Dolisty</a></li><li aria-current="page">Guides</li></ol></nav>
  <section class="hero"><h1>Guides</h1><p class="lead">Short answers about choosing a to-do app and moving between them. We make Dolisty, so each guide names where another app is the better pick and links to its sources.</p></section>
  ${GUIDES.map((g) => `<section><h2><a href="/guides/${g.slug}">${g.h1}</a></h2><div class="prose" style="margin-top:12px"><p>${g.desc}</p></div></section>`).join("\n  ")}
  <section><h2>Dolisty next to one other app</h2><div class="others">${C.map((c) => `<a class="btn ghost small" href="/vs/${c.slug}">Dolisty vs ${c.name}</a>`).join("")}</div></section>
</div></main>
${footer}
</body>
</html>
`);
}

// ---- 3c. the feature gaps page without JavaScript: the same bars, numbers and matrix its script draws ----
{
  const W = { y: "Has it", p: "Partial", n: "Missing" }, n = GAPS_APPS.length;
  const by = GAPS_APPS.map((_, i) => i).sort((a, b) => score(b) - score(a));
  let src = readFileSync(join(ROOT, "feature-gaps.html"), "utf8"), body = "", cat = "";
  for (const r of rows) {
    if (r.cat !== cat) { body += `<tr class="cat"><td colspan="${n + 1}">${r.cat}</td></tr>`; cat = r.cat; }
    const b = GAPS_BUILDING[r.n];
    body += `<tr><td class="f">${r.n}${b ? '<small class="bld">In progress</small>' : ""}${r.note ? `<small>${r.note}</small>` : ""}${b ? `<small class="b">${b}</small>` : ""}</td>` + [...r.all].map((k, i) => `<td class="c${i === 0 ? " me" : ""}"><i class="dot ${k}" aria-hidden="true" title="${W[k]}"></i><span class="sr">${W[k]}</span></td>`).join("") + "</tr>";
  }
  const put = (id, tag, html) => { src = gaps(src, new RegExp(`(<${tag}[^>]* id="${id}"[^>]*>)[\\s\\S]*?(</${tag}><!--/${id}-->)`), html); };
  put("bars", "div", by.map((i) => `<div class="bar${i === 0 ? " me" : ""}"><span class="nm">${GAPS_APPS[i]}</span><span class="track"><i class="y" style="width:${(cnt(i, "y") / N) * 100}%"></i><i class="p" style="width:${(cnt(i, "p") / N) * 50}%"></i></span><span class="v">${pct(i)}%</span></div>`).join(""));
  put("head", "tr", "<th>Feature</th>" + GAPS_APPS.map((a, i) => `<th class="c${i === 0 ? " me" : ""}">${a}</th>`).join(""));
  put("body", "tbody", body);
  put("kDol", "b", pct(0) + "%");
  put("kN", "span", String(N));
  put("kMiss", "b", String(cnt(0, "n")));
  put("kOnly", "b", String(rows.filter((r) => r.all[0] === "y" && [...r.all.slice(1)].filter((x) => x === "y").length <= 1).length));
  put("kBld", "b", String(rows.filter((r) => GAPS_BUILDING[r.n]).length));
  writeFileSync(join(ROOT, "feature-gaps.html"), src);
}

// ---- 4. JSON-LD for the hand-written pages ----
// Reads each page's own title, description, canonical URL and preview image, so only the page needs editing.
const handPages = [
  { file: "feature-gaps.html", type: "Article", crumb: "Feature gaps", section: "Research" },
  { file: "letters/not-the-best.html", type: "Article", crumb: "We don't want to be the best", section: "Open letters" },
  { file: "letters/take-our-code.html", type: "Article", crumb: "You're free to take our code", section: "Open letters" },
  { file: "trust.html", type: "WebPage", crumb: "Privacy and trust" },
];
for (const hp of handPages) {
  const f = join(ROOT, hp.file);
  if (!existsSync(f)) continue;
  let src = readFileSync(f, "utf8");
  const meta = (re, what) => { const m = src.match(re); if (!m) throw new Error(`${hp.file}: no ${what}`); return strip(m[1]).replace(/&#8217;/g, "\u2019").replace(/&#039;|&#39;/g, "'"); };
  const url = meta(/<link rel="canonical" href="([^"]+)"/, "canonical");
  const title = meta(/<title>([^<]*)<\/title>/, "title");
  const desc = meta(/<meta name="description" content="([^"]*)"/, "description");
  const image = meta(/<meta property="og:image" content="([^"]+)"/, "og:image");
  const crumbs = [{ "@type": "ListItem", position: 1, name: "Dolisty", item: SITE + "/" }];
  if (hp.section === "Open letters") crumbs.push({ "@type": "ListItem", position: 2, name: "Open letters", item: SITE + "/#letters" });
  crumbs.push({ "@type": "ListItem", position: crumbs.length + 1, name: hp.crumb, item: url });
  const page = { "@type": "WebPage", "@id": url + "#webpage", url, name: title, description: desc, inLanguage: "en", isPartOf: { "@id": `${SITE}/#website` }, about: { "@id": `${SITE}/#app` }, primaryImageOfPage: image, breadcrumb: { "@id": url + "#crumbs" }, datePublished: created(hp.file), dateModified: changed(hp.file) };
  const graph = [page, { "@type": "BreadcrumbList", "@id": url + "#crumbs", itemListElement: crumbs }];
  if (hp.type === "Article") {
    graph.push({ "@type": "Article", "@id": url + "#article", headline: title.replace(/ · .*$/, "").slice(0, 110), description: desc, url, mainEntityOfPage: { "@id": url + "#webpage" }, image, inLanguage: "en", articleSection: hp.section, datePublished: page.datePublished, dateModified: page.dateModified, author: org, publisher: org });
  }
  const tag = "<!--JSONLD-->" + ldTag({ "@context": "https://schema.org", "@graph": graph });
  src = src.includes("<!--JSONLD-->") ? src.replace(/<!--JSONLD-->(<script type="application\/ld\+json">[\s\S]*?<\/script>)?/, tag) : src.replace("</head>", tag + "\n</head>");
  writeFileSync(f, src);
}

// ---- 5. 404 ----
writeFileSync(join(ROOT, "404.html"), head({ title: "Page not found · Dolisty", desc: "This page does not exist. Head back to Dolisty, the free, open-source to-do app.", robots: "noindex, follow" }) + header("") + `
<main><div class="wrap"><section class="hero" style="min-height:52vh;justify-content:center">
  <div class="eyebrow">404</div>
  <h1>This page didn't make the list.</h1>
  <p class="lead">The address may be mistyped, or the page has moved. Everything about Dolisty is one click away.</p>
  <div class="ctas"><a class="btn primary" href="/">Go to the home page</a><a class="btn ghost" href="/app/">Open the web app</a><a class="btn ghost" href="/#compare">Compare apps</a></div>
</section></div></main>
${footer}
</body>
</html>
`);

// ---- 5b. joining a shared project by invitation ----
// The link the apps make is /join#<id>.<secret>. The part after "#" never
// reaches the server; this page only hands it to the web app or tells how to
// paste it into the other apps (Native/src/cloud/invite.rs).
writeFileSync(join(ROOT, "join.html"), head({ title: "Join a shared project · Dolisty", desc: "Someone invited you to a shared project in Dolisty, the free, open-source to-do app.", robots: "noindex, nofollow" }) + header("") + `
<main><div class="wrap"><section class="hero" style="min-height:52vh;justify-content:center">
  <div class="eyebrow">Invitation</div>
  <h1>You're invited to a shared project.</h1>
  <p class="lead" id="join-lead">On your phone, open it in the Dolisty app. On a computer, copy this page's link and paste it in Dolisty under <b>Settings → Shared projects → Join a shared project</b>, or open it in the web app.</p>
  <div class="ctas"><a class="btn primary" id="join-app" href="dolisty://join">Open in the Dolisty app</a><a class="btn ghost" id="join-web" href="/app/">Open in the web app</a><button class="btn ghost" id="join-copy" type="button">Copy the invitation link</button><a class="btn ghost" href="/#download">Get Dolisty</a></div>
  <p class="lead" style="font-size:15px">The tasks are encrypted on each device with the secret in this link. The relay on dolisty.app keeps only an encrypted copy it cannot read. Anyone with the link can join, so keep it among the people you mean.</p>
</section></div></main>
<script>
(function () {
  var code = location.hash.replace(/^#/, "");
  var ok = /^[A-Za-z0-9_-]{16,86}\\.[A-Za-z0-9_-]{32,86}$/.test(code);
  if (!ok) {
    document.getElementById("join-lead").textContent = "This invitation link is incomplete. Ask for the whole link again: it ends with a long code after the # sign.";
    document.getElementById("join-web").style.display = "none";
    document.getElementById("join-app").style.display = "none";
    document.getElementById("join-copy").style.display = "none";
    return;
  }
  document.getElementById("join-web").href = "/app/#join=" + code;
  document.getElementById("join-app").href = "dolisty://join#" + code;
  document.getElementById("join-copy").addEventListener("click", function () {
    var b = this;
    navigator.clipboard.writeText(location.href).then(function () { b.textContent = "Copied"; });
  });
})();
</script>
${footer}
</body>
</html>
`);

// ---- 6. the translated pages ----
// The home page, feature gaps and the letters in every language of website-i18n/ (Scripts/website_i18n.mjs).
buildTranslations();

// ---- 7. sitemap ----
dirty = dirtyNow();
const PRIORITY = { "/": "0.9", "/feature-gaps": "0.5", "/letters/not-the-best": "0.4", "/letters/take-our-code": "0.4" };
const pages = [
  ["/", "1.0", "weekly"], ["/app/", "0.8", "weekly"],
  ...C.map((c) => [`/vs/${c.slug}`, "0.7", "monthly"]),
  ["/guides", "0.6", "monthly"], ...GUIDES.map((g) => [`/guides/${g.slug}`, "0.7", "monthly"]),
  ["/feature-gaps", "0.6", "monthly"], ["/letters/not-the-best", "0.5", "yearly"], ["/letters/take-our-code", "0.5", "yearly"],
  ["/brand", "0.4", "yearly"], ["/trust", "0.4", "yearly"],
  ...translatedPages().map((t) => [t.path, PRIORITY[t.path.replace(/^\/[a-z-]+/, "") || "/"] || "0.4", t.path.split("/").length === 2 ? "weekly" : "monthly"]),
  // The docs, built by Scripts/website_docs.mjs (run it first).
  // English at /docs, other languages at /<lang>/docs, each with its own search index.
  ...["", "cs/", "de/", "es/", "fr/", "id/", "it/", "hu/", "nl/", "pl/", "pt-br/", "ro/", "sk/", "sv/", "vi/", "tr/", "ru/", "uk/", "hi/", "ja/", "ko/", "zh-cn/", "zh-tw/"]
    .filter((l) => existsSync(join(ROOT, l + "docs", "search-index.json")))
    .flatMap((l) => JSON.parse(readFileSync(join(ROOT, l + "docs", "search-index.json"), "utf8")).map((d) => [d.u, /^(\/[a-z-]+)?\/docs$/.test(d.u) ? (l ? "0.6" : "0.8") : d.u.split("/").length === (l ? 4 : 3) ? (l ? "0.5" : "0.6") : (l ? "0.4" : "0.5"), "monthly"])),
].filter(([p]) => p === "/" || p === "/app/" || existsSync(join(ROOT, p.replace(/^\//, "") + (p.endsWith("/") ? "index.html" : ".html"))));
const img = (p) => p === "/" ? shots.map((s) => `\n    <image:image><image:loc>${s}</image:loc></image:image>`).join("") : "";
const fileOf = (p) => p === "/" ? "index.html" : p === "/app/" ? "app/index.html" : p.replace(/^\//, "") + ".html";
writeFileSync(join(ROOT, "sitemap.xml"), `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">
${pages.map(([p, pr, f]) => `  <url>\n    <loc>${SITE}${p}</loc>\n    <lastmod>${p === "/" || p.startsWith("/vs/") ? HOME_DATE : changed(fileOf(p))}</lastmod>\n    <changefreq>${f}</changefreq>\n    <priority>${pr}</priority>${img(p)}\n  </url>`).join("\n")}
</urlset>
`);
// ---- 8. llms-full.txt: everything a question about Dolisty needs, as one plain-text file ----
// llms.txt is written by hand; it has to list every comparison page and guide.
{
  const llms = readFileSync(join(ROOT, "llms.txt"), "utf8");
  for (const p of [...C.map((c) => `/vs/${c.slug}`), ...GUIDES.map((g) => `/guides/${g.slug}`)]) if (!llms.includes(`${SITE}${p})`)) throw new Error(`llms.txt does not list ${p}`);
  const dec = (t) => t.replace(/&nbsp;/g, " ").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#0?39;|&rsquo;|&#8217;/g, "'").replace(/&#822[01];/g, '"').replace(/&amp;/g, "&");
  const inline = (t) => t.replace(/<a [^>]*href="([^"]*)"[^>]*>([\s\S]*?)<\/a>/g, (m, u, x) => `[${x}](${u.startsWith("/") ? SITE + u : u})`).replace(/<(b|strong)>([\s\S]*?)<\/\1>/g, "**$2**").replace(/<(code|kbd)[^>]*>([\s\S]*?)<\/\1>/g, "`$2`").replace(/<small[^>]*>/g, ". ").replace(/<[^>]+>/g, "").replace(/\s+/g, " ").trim();
  const text = (html) => {
    const pre = [];
    return dec(html.replace(/<!--[\s\S]*?-->|<figure[\s\S]*?<\/figure>/g, "")
      .replace(/<pre[^>]*>([\s\S]*?)<\/pre>/g, (m, x) => `\n\u0001${pre.push(x.replace(/<[^>]+>/g, "").trim()) - 1}\u0001\n`)
      .replace(/<table[^>]*>([\s\S]*?)<\/table>/g, (m, t) => {
        const trs = [...t.replace(/<caption[\s\S]*?<\/caption>/, "").matchAll(/<tr[^>]*>([\s\S]*?)<\/tr>/g)].map((x) => [...x[1].matchAll(/<t[hd][^>]*>([\s\S]*?)<\/t[hd]>/g)].map((y) => inline(y[1]).replace(/\|/g, "\\|")));
        return "\n\n" + trs.map((x, k) => `| ${x.join(" | ")} |` + (k ? "" : `\n|${" --- |".repeat(x.length)}`)).join("\n") + "\n\n";
      })
      .replace(/<h([23])[^>]*>([\s\S]*?)<\/h\1>/g, (m, l, x) => `\n\n${"#".repeat(+l + 1)} ${inline(x)}\n\n`)
      .replace(/<summary[^>]*>([\s\S]*?)<\/summary>/g, (m, x) => `\n\n#### ${inline(x)}\n\n`)
      .replace(/<div data-os="[^"]*"(?: data-label="([^"]*)")?[^>]*>/g, (m, label) => { const x = label || m.match(/data-os="([^"]*)"/)[1].split(",").map((k) => ({ windows: "Windows", mac: "Mac", linux: "Linux", android: "Android", ios: "iPhone and iPad", web: "Web" })[k.trim()]).join(", "); return (x ? `\n\n**${x}:**\n\n` : "\n\n"); })
      .replace(/<li[^>]*>([\s\S]*?)<\/li>/g, (m, x) => `\n- ${inline(x)}`)
      .replace(/<p[^>]*>([\s\S]*?)<\/p>/g, (m, x) => `\n\n${inline(x)}\n\n`)
      .replace(/<\/?(?:ul|ol|div|details|section|figure|img|a|span|br|dl|dt|dd|table)\b[^>]*>/g, "\n"))
      .replace(/\u0001(\d+)\u0001/g, (m, k) => "```\n" + dec(pre[k]) + "\n```").replace(/[ \t]+\n/g, "\n").replace(/\n{3,}/g, "\n\n").trim();
  };
  const out = [llms.trim(), `# Questions and answers\n\n${faq.map((f) => `## ${dec(f.q)}\n\n${text(f.a)}`).join("\n\n")}`,
    ...GUIDES.map((g) => `# ${g.h1}\n\nSource: ${SITE}/guides/${g.slug} (checked ${CHECKED})\n\n${text(`<p>${g.answer}</p>${g.sections.map(([h, x]) => `<h2>${h}</h2>${x}`).join("")}${g.faqs.map(([q, a]) => `<h2>${q}</h2><p>${a}</p>`).join("")}`)}`),
    `# Dolisty compared with ten other apps\n\nSource: ${SITE}/feature-gaps. ${N} features; a partial one counts as half. Other apps are scored on their paid plans.\n\n${GAPS_APPS.map((a, i) => `- ${a}: ${pct(i)}%`).join("\n")}\n\n| Feature | ${GAPS_APPS.join(" | ")} |\n|${" --- |".repeat(GAPS_APPS.length + 1)}\n${rows.map((r) => `| ${dec(r.n)} | ${[...r.all].map((k) => ({ y: "yes", p: "partly", n: "no" })[k]).join(" | ")} |`).join("\n")}`];
  const doc = (rel) => {
    const raw = readFileSync(join(ROOT, "..", "docs", "en", rel + ".html"), "utf8").replace(/\r\n/g, "\n");
    const m = raw.match(/^<!--\n([\s\S]*?)\n-->\n?/), meta = (k) => (m[1].match(new RegExp(`^${k}: *(.*)$`, "m")) || [, ""])[1];
    return `# ${meta("title")}\n\nSource: ${SITE}/docs/${rel}\n\n${meta("description")}\n\n${text(raw.slice(m[0].length))}`;
  };
  for (const s of docSections) for (const p of s.pages) out.push(doc(`${s.slug}/${p}`));
  writeFileSync(join(ROOT, "llms-full.txt"), out.join("\n\n---\n\n") + "\n");
}
console.log(`ok: ${N} features, Dolisty ${pct(0)}%, ${C.map((c) => c.name + " " + pct(c.i) + "%").join(", ")}; ${faq.length} FAQ; ${pages.length} sitemap URLs`);
