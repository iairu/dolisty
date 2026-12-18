#!/usr/bin/env node
// Builds the SEO parts of dolisty.app from website/index.html, the one source of truth:
//   - prerenders the comparison bars and table into index.html (so it reads without JavaScript)
//   - writes the JSON-LD block into index.html (SoftwareApplication, WebApplication, FAQ...)
//   - writes website/vs/<app>.html, one comparison page per competitor
//   - writes website/404.html and website/sitemap.xml
// Run after changing the comparison data (CMP) or the FAQ on the home page:
//   node Scripts/website_seo.mjs
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build as buildTranslations, translatedPages } from "./website_i18n.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "website");
const SITE = "https://dolisty.app";
const REPO = "https://github.com/iairu/dolisty";
const TODAY = new Date().toISOString().slice(0, 10);
const CARGO_VERSION = (readFileSync(join(ROOT, "..", "Native", "Cargo.toml"), "utf8").match(/^version\s*=\s*"([^"]+)"/m) || [, "0.3.0"])[1];
// Last commit date of a file under website/, or today if it has uncommitted changes. Used for lastmod and dateModified.
const changed = (rel) => {
  try {
    const f = join(ROOT, rel);
    if (execFileSync("git", ["status", "--porcelain", "--", f], { encoding: "utf8" }).trim()) return TODAY;
    return execFileSync("git", ["log", "-1", "--format=%cs", "--", f], { encoding: "utf8" }).trim() || TODAY;
  } catch { return TODAY; }
};
const created = (rel) => {
  try { return execFileSync("git", ["log", "--diff-filter=A", "--follow", "--format=%cs", "--", join(ROOT, rel)], { encoding: "utf8" }).trim().split("\n").pop() || TODAY; } catch { return TODAY; }
};
// The home page and the generated comparison pages change together, so they share its date.
const HOME_DATE = changed("index.html");
const PLATFORMS = "Windows, macOS, Linux, Android, iPhone and the browser";
const LANGS = ["en", "cs", "de", "es", "fr", "hi", "hu", "id", "it", "ja", "ko", "nl", "pl", "pt-BR", "ro", "ru", "sk", "sv", "tr", "uk", "vi", "zh-CN", "zh-TW"];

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
const N = rows.length;
const cnt = (i, k) => rows.filter((r) => r.s[i] === k).length;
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
    r.s.split("").map((k, i) => `<td class="c${i === 0 ? " me" : ""}"><i class="dot ${k}" role="img" aria-label="${APPS[i]}: ${L[k]}" title="${L[k]}"></i></td>`).join("") + "</tr>";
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
      "@type": "SoftwareApplication", "@id": `${SITE}/#app`, name: "Dolisty", alternateName: "twodolisty",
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
index = index.replace(/<!--JSONLD-->(<script type="application\/ld\+json">[\s\S]*?<\/script>)?/, "<!--JSONLD-->" + ldTag(homeLd));
writeFileSync(indexPath, index);

// ---- 3. comparison pages ----
const C = [
  { i: 1, slug: "todoist", name: "Todoist",
    about: "Todoist is one of the most popular task managers. It is known for fast natural-language input, a clean design and apps on nearly every platform, and many of its features need a Pro or Business subscription.",
    pick: "Pick Todoist if you need to share projects with a team, want polished phone apps from an app store, or rely on its integrations and API.",
    move: "Dolisty imports Todoist's CSV export directly, with projects, sections, labels and repeats. Export a project in Todoist, then open Settings, Data, Import in Dolisty, or run <code>dolisty import todoist.csv</code>.",
    extra: [["Does Dolisty use the same quick-add syntax as Todoist?", "Close to it. Dolisty reads <code>p1</code> to <code>p4</code>, <code>#project</code>, <code>@tag</code>, dates like <code>fri 3pm</code>, repeats like <code>every 2 weeks</code>, deadlines typed as <code>{friday}</code> and lengths like <code>for 1h30m</code>."]] },
  { i: 2, slug: "ticktick", name: "TickTick",
    about: "TickTick is an all-in-one planner with lists, a calendar, a Pomodoro timer, a habit tracker and an Eisenhower matrix, on every major platform. Calendar views and several other features need a Premium subscription.",
    pick: "Pick TickTick if you want its features on your phone today, shared lists, or location reminders.",
    move: "Dolisty imports TickTick's backup CSV, including lists, tags, subtasks and repeats. In TickTick open Settings, Backup &amp; Import, Generate backup, then import it under Settings, Data in Dolisty.",
    extra: [["Does Dolisty have a Pomodoro timer and habits like TickTick?", "Yes. Dolisty has a focus timer with Pomodoro rounds, a habit tracker with streaks, an Eisenhower matrix and a timeline, all free."]] },
  { i: 3, slug: "microsoft-to-do", name: "Microsoft To Do",
    about: "Microsoft To Do is a free list app from Microsoft that syncs through a Microsoft account and ties into Outlook tasks. It keeps things simple: My Day, lists, steps inside a task and one reminder per task.",
    pick: "Pick Microsoft To Do if your work lives in Outlook and Microsoft 365, or you need shared lists with colleagues.",
    move: "Dolisty reads CSV files with the column names Microsoft To Do and Outlook exports use, so titles, due dates, notes and lists come across. Import them under Settings, Data in Dolisty.",
    extra: [["Is Dolisty a good replacement for Microsoft To Do?", "If you use To Do on a computer, yes: Dolisty has My Day style planning (Plan my day), lists and subtasks, and adds boards, a calendar, a matrix, deadlines, several reminders per task, habits and a focus timer. It has no Outlook account sync."]] },
  { i: 4, slug: "things-3", name: "Things 3",
    about: "Things 3 by Cultured Code is a much-loved, carefully designed task manager for Mac, iPhone, iPad and Apple Vision, sold as a one-time purchase per platform. Like Dolisty, it needs no account.",
    pick: "Pick Things 3 if you live entirely on Apple devices and want its calm design and iCloud-style sync through Things Cloud.",
    move: "Dolisty has no importer for Things' own database yet. Paste a list from Things (it copies tasks as plain lines) into Dolisty and each line becomes a task, with indented lines as subtasks. Any CSV file also imports.",
    extra: [["Does Dolisty run on a Mac?", "Yes. Download the native Mac app for macOS 11 or newer from the download section (Apple silicon and Intel), or open the web app at dolisty.app/app in Safari or any browser. The Mac app is not notarized yet, so the first time, right-click it and choose Open. iPhone and iPad get a native app to sideload too."]] },
  { i: 5, slug: "any-do", name: "Any.do",
    about: "Any.do is a task manager and planner with a daily planning ritual, a calendar, WhatsApp reminders and shared family lists, on phones, the web and desktop. Most of its extras need a Premium subscription.",
    pick: "Pick Any.do if you want to share lists with family or a team, or get reminders through WhatsApp.",
    move: "Dolisty reads CSV files with the column names Any.do's export uses, so titles, due dates and notes come across. Import the file under Settings, Data in Dolisty.",
    extra: [["Does Dolisty have a daily planner like Any.do?", "Yes. Plan my day walks you through overdue and upcoming tasks each morning and builds today's list, and the week view shows tasks with a length as blocks."]] },
];
const svgDefs = `<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false"><defs><mask id="gap" maskUnits="userSpaceOnUse" x="0" y="0" width="120" height="120"><rect width="120" height="120" fill="#fff"/><path d="M64 66 L98 4.8" stroke="#000" stroke-width="23"/></mask><symbol id="mark" viewBox="0 0 120 120"><circle cx="56" cy="70" r="34" fill="none" stroke="var(--red)" stroke-width="12" mask="url(#gap)"/><path d="M40 63 L54 84 L94 12" fill="none" stroke="var(--red)" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/></symbol></defs></svg>`;
const header = (cur) => `<header class="top"><div class="wrap"><a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a><nav aria-label="Site"><a href="/#features" class="opt">Features</a><a href="/#compare"${cur === "compare" ? ' aria-current="page"' : ""}>Compare</a><a href="/docs">Docs</a><a href="/#faq">FAQ</a><a href="/feature-gaps" class="opt">Feature gaps</a><a href="${REPO}" class="opt">GitHub</a></nav><a class="btn primary small" href="/#download">Download</a></div></header>`;
const footer = `<footer><div class="wrap"><a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true" style="width:22px;height:22px;margin-top:-4px"><use href="#mark"/></svg><span class="wm" style="font-size:18px"><b>do</b>listy</span></a><span>Free and open source under the MIT license. Other apps are named only for comparison and belong to their owners.</span><nav aria-label="Footer"><a href="${REPO}">GitHub</a><a href="${REPO}/releases">Releases</a><a href="/docs">Docs</a><a href="${REPO}/issues/new/choose">Get help</a><a href="/feature-gaps">Feature gaps</a><a href="/letters/not-the-best">Open letters</a><a href="/brand">Brand</a><a href="/trust">Privacy &amp; trust</a></nav><nav aria-label="Comparisons" class="vs-links"><span>Compare:</span>${C.map((c) => `<a href="/vs/${c.slug}">vs ${c.name}</a>`).join("")}</nav></div></footer>`;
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

mkdirSync(join(ROOT, "vs"), { recursive: true });
for (const c of C) {
  const i = c.i, path = `/vs/${c.slug}`, url = SITE + path;
  const wins = rows.filter((r) => r.s[0] === "y" && r.s[i] !== "y");
  const losses = rows.filter((r) => r.s[i] === "y" && r.s[0] !== "y");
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
    table += `<tr><td class="f">${r.n}${r.note ? "<small>" + r.note + "</small>" : ""}</td>` + [0, i].map((k, j) => `<td class="c${j === 0 ? " me" : ""}"><i class="dot ${r.s[k]}" aria-hidden="true" title="${L[r.s[k]]}"></i><span class="sr">${L[r.s[k]]}</span></td>`).join("") + "</tr>";
  }
  const li = (list) => list.map((r) => `<li>${r.n}${r.note ? `<small>${r.note}</small>` : ""}</li>`).join("");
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
      <p><b>Sync on your terms.</b> Pair devices over your own network with a code, or sync through your own Dropbox or WebDAV folder, end-to-end encrypted with a passphrase only you know. There is no Dolisty server.</p>
      <p><b>Built for the keyboard.</b> Every button shows its shortcut, and <code>Ctrl Alt Space</code> opens quick add over any app.</p>
      <p><b>Fair warning.</b> ${c.pick}</p>
    </div>
  </section>
  <section>
    <h2>Dolisty and ${c.name}, feature by feature</h2>
    <div class="tbl"><table class="cmp"><caption class="sr">Feature comparison of Dolisty and ${c.name}</caption><thead><tr><th scope="col">Feature</th><th scope="col" class="c me">Dolisty</th><th scope="col" class="c">${c.name}</th></tr></thead><tbody>${table}</tbody></table></div>
    <div class="legend"><span><i class="dot y"></i>Has it</span><span><i class="dot p"></i>Partly</span><span><i class="dot n"></i>Missing</span><span>A partial counts as half.</span></div>
    <p class="note">${c.name} is scored on its current paid plans, so a feature behind a paywall still counts. Checked against its help pages and changelog in December 2026. Products change often, so treat a single row as a guide. ${c.name} is a trademark of its owner and is named only for comparison.</p>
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
const PRIORITY = { "/": "0.9", "/feature-gaps": "0.5", "/letters/not-the-best": "0.4", "/letters/take-our-code": "0.4" };
const pages = [
  ["/", "1.0", "weekly"], ["/app/", "0.8", "weekly"],
  ...C.map((c) => [`/vs/${c.slug}`, "0.7", "monthly"]),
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
console.log(`ok: ${N} features, Dolisty ${pct(0)}%, ${C.map((c) => c.name + " " + pct(c.i) + "%").join(", ")}; ${faq.length} FAQ; ${pages.length} sitemap URLs`);
